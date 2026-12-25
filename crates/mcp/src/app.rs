//! The client of the running app's socket (D-96).

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;

use service::folder::{DataFolder, FolderError};
use service::socket::{Answer, Message, Reason, Refusal, Reply, path_in};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::time::{Instant, sleep, timeout};

/// The running app, or the place where it would be.
#[derive(Debug, Clone)]
pub struct App {
    /// None for the usual one.
    data: Option<PathBuf>,
    limits: Limits,
}

/// What a call may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// How long the app may take, all in all. The Claude app was seen to wait for 90 seconds. The
    /// folder is looked for before that, and nothing works if its drive hangs.
    pub call: Duration,
    /// For how long an app that is busy is asked again.
    pub busy: Duration,
    /// How many bytes an answer may have. The largest that is known of takes less, and it is of a
    /// Repository made for it.
    pub answer: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            call: Duration::from_secs(60),
            busy: Duration::from_secs(10),
            answer: 256_000_000,
        }
    }
}

/// How long to wait before a busy app is asked again.
const PAUSE: Duration = Duration::from_millis(100);

/// Why there is no answer. The words in it can hold a path and are for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskError {
    /// Nobody listens. On macOS it may also be that too many wait, and trying again helps then too.
    NotRunning,
    /// The data folder or the socket can't be used.
    Unreachable(String),
    /// The app says no, and nothing changed.
    Refused(Refusal),
    /// The message may have reached the app, and what came back is no answer to it.
    NoAnswer(Missing),
}

/// What there was in place of an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// The time was up.
    InTime,
    /// The connection ended.
    AtTheEnd,
    /// Something else was there, or more than an answer may have.
    InWhatCame,
}

impl App {
    /// The one that `ORRERY_DATA_FOLDER` names, or else the usual one (D-91).
    pub fn usual() -> Self {
        Self {
            data: None,
            limits: Limits::default(),
        }
    }

    /// The one with this data folder.
    pub fn at(data: &Path, limits: Limits) -> Self {
        Self {
            data: Some(data.to_owned()),
            limits,
        }
    }

    /// Sends a message over a connection of its own, so that an idle server holds none of the few
    /// places. The folder is looked for each time, because it may be put right in between.
    pub async fn ask(&self, message: &Message) -> Result<Answer, AskError> {
        let folder = self.folder().map_err(unreachable)?;
        let mut line = serde_json::to_vec(message).map_err(unreachable)?;
        line.push(b'\n');
        let asked = timeout(self.limits.call, self.until_not_busy(&folder, &line)).await;
        match asked.unwrap_or(Err(AskError::NoAnswer(Missing::InTime)))? {
            Reply::Refused(refusal) => Err(AskError::Refused(refusal)),
            Reply::Answer(answer) if fits(message, &answer) => Ok(answer),
            Reply::Answer(_) => Err(AskError::NoAnswer(Missing::InWhatCame)),
        }
    }

    fn folder(&self) -> Result<PathBuf, FolderError> {
        let found = match &self.data {
            Some(data) => DataFolder::at(data),
            None => DataFolder::find(),
        };
        Ok(path_in(&found?))
    }

    /// An app that is busy has not read the message, so it can be sent again.
    async fn until_not_busy(&self, socket: &Path, line: &[u8]) -> Result<Reply, AskError> {
        let start = Instant::now();
        loop {
            let reply = once(socket, line, self.limits.answer).await;
            let busy = matches!(&reply, Ok(Reply::Refused(no)) if no.reason == Reason::Busy);
            if !busy || start.elapsed() >= self.limits.busy {
                return reply;
            }
            sleep(PAUSE).await;
        }
    }
}

fn unreachable(error: impl ToString) -> AskError {
    AskError::Unreachable(error.to_string())
}

async fn once(socket: &Path, line: &[u8], limit: u64) -> Result<Reply, AskError> {
    match UnixStream::connect(socket).await {
        Ok(stream) => over(stream, line, limit).await,
        Err(error) => refused_by_the_system(&error),
    }
}

async fn over(mut stream: UnixStream, line: &[u8], limit: u64) -> Result<Reply, AskError> {
    // A busy app closes without reading. What it says is there to be read all the same.
    let _ = stream.write_all(line).await;
    let mut reply = Vec::new();
    let mut from = BufReader::new(stream).take(limit);
    let read = from.read_until(b'\n', &mut reply).await;
    if reply.last() != Some(&b'\n') {
        let full = read.is_ok() && from.limit() == 0;
        let missing = if full {
            Missing::InWhatCame
        } else {
            Missing::AtTheEnd
        };
        return Err(AskError::NoAnswer(missing));
    }
    serde_json::from_slice(&reply).map_err(|_| AskError::NoAnswer(Missing::InWhatCame))
}

fn refused_by_the_system(error: &io::Error) -> Result<Reply, AskError> {
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::ConnectionRefused => Err(AskError::NotRunning),
        // Linux says so if too many wait already.
        ErrorKind::WouldBlock => Ok(Reply::Refused(Refusal {
            reason: Reason::Busy,
            words: error.to_string(),
        })),
        _ => Err(unreachable(error)),
    }
}

/// Whether this can be the answer to that.
fn fits(message: &Message, answer: &Answer) -> bool {
    match message {
        Message::PullRequest {} => matches!(answer, Answer::PullRequest(_)),
        Message::Steps {} => matches!(answer, Answer::Steps(_)),
        Message::Step { .. } => matches!(answer, Answer::Step(_)),
        Message::FunctionSource { .. } => matches!(answer, Answer::FunctionSource(_)),
        Message::SetNarration { .. } | Message::MoveMarker { .. } => {
            matches!(answer, Answer::Changed(_))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No test brings it about over a socket: thousands of connections would have to wait.
    #[test]
    fn a_socket_with_too_many_waiting_is_a_busy_app() {
        let reply = refused_by_the_system(&ErrorKind::WouldBlock.into()).unwrap();
        assert!(matches!(reply, Reply::Refused(no) if no.reason == Reason::Busy));
    }

    /// Over a socket it is a matter of time whether writing fails.
    #[test]
    fn the_answer_is_read_even_if_the_message_can_not_be_written() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let reply = runtime.block_on(async {
            let (mut here, mut there) = UnixStream::pair().unwrap();
            let busy = br#"{"refused":{"reason":"busy","words":""}}"#;
            there.write_all(&[&busy[..], b"\n"].concat()).await.unwrap();
            drop(there);
            assert!(here.write_all(b"x").await.is_err());
            over(here, b"x", 1_000).await.unwrap()
        });
        assert!(matches!(reply, Reply::Refused(no) if no.reason == Reason::Busy));
    }
}
