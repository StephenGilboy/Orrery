use std::io::{self, BufWriter, ErrorKind, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;

use super::lines::{LINE_LIMIT, Line, Lines};
use super::{Reason, Refusal, Reply, Socket, SocketError, reply_to};
use crate::api::Service;

/// How many programs can be connected at once. Claude's app takes two.
pub const CONNECTIONS: usize = 4;
/// How long to wait after the system refused a connection, such as for too many open files.
const PAUSE: Timespec = Timespec {
    tv_sec: 1,
    tv_nsec: 0,
};

/// Answers what comes over the socket, until it is dropped.
///
/// Then nobody is connected any more and the socket is gone. A message that is being answered at
/// that moment may still be carried out, and none after it.
#[derive(Debug)]
pub struct Serving {
    /// Closing it ends the wait of the thread that accepts.
    stop: Option<UnixStream>,
    accepting: Option<JoinHandle<()>>,
}

impl Socket {
    /// Answers with [`reply_to`], on threads of its own.
    pub fn serve(self, service: Service) -> Result<Serving, SocketError> {
        let path = self.path().to_owned();
        let fail = |error| SocketError::at(&path, &error);
        self.listener().set_nonblocking(true).map_err(fail)?;
        let (stop, stopped) = UnixStream::pair().map_err(fail)?;
        let accept = move || {
            log::info!("the Narrator's socket is open");
            let places = Arc::<Places>::default();
            let take = |from: &UnixListener| from.accept().map(|(stream, _)| stream);
            let seat = |stream| places.seat(stream, &service);
            accept(self.listener(), &stopped, take, seat);
            places.close();
            // Now its file goes, and then its lock.
            drop(self);
            log::info!("the Narrator's socket is closed");
        };
        let accepting = thread::Builder::new().name("narrator".to_owned());
        Ok(Serving {
            stop: Some(stop),
            accepting: Some(accepting.spawn(accept).map_err(fail)?),
        })
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(accepting) = self.accepting.take() {
            // If it panicked, that was told when it did, and the socket is gone as well.
            let _ = accepting.join();
        }
    }
}

/// Takes each connection and hands it on, until the other end of `stopped` is closed.
fn accept(
    listener: &UnixListener,
    stopped: &UnixStream,
    mut take: impl FnMut(&UnixListener) -> io::Result<UnixStream>,
    mut hand_on: impl FnMut(UnixStream) -> io::Result<()>,
) {
    loop {
        let done = match wait(listener, stopped) {
            Ok(Waited::Stopped) => return,
            Ok(Waited::Somebody) => match take(listener) {
                Ok(stream) => hand_on(stream),
                Err(error) if is_gone(error.kind()) => Ok(()),
                Err(error) => Err(error),
            },
            Err(error) => Err(error),
        };
        if let Err(error) = done {
            let reason = error.to_string();
            log::warn!(reason:?; "a program can't connect to the Narrator's socket");
            // It would fail again at once. The wait ends early when all of it does.
            let _ = poll(&mut [PollFd::new(stopped, PollFlags::IN)], Some(&PAUSE));
        }
    }
}

/// Whether whoever wanted to connect is gone again. It means that only of taking a connection:
/// the system says `WouldBlock` too when it has no thread to give.
fn is_gone(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::WouldBlock | ErrorKind::Interrupted | ErrorKind::ConnectionAborted
    )
}

#[derive(Debug, PartialEq, Eq)]
enum Waited {
    Stopped,
    /// Somebody wants to connect, or did.
    Somebody,
}

/// Uses no time until there is something to do.
fn wait(listener: &UnixListener, stopped: &UnixStream) -> io::Result<Waited> {
    let mut both = [
        PollFd::new(stopped, PollFlags::IN),
        PollFd::new(listener, PollFlags::IN),
    ];
    loop {
        match poll(&mut both, None) {
            Err(Errno::INTR) => {}
            Err(error) => return Err(error.into()),
            Ok(_) => break,
        }
    }
    let [stop, _] = &both;
    Ok(if stop.revents().is_empty() {
        Waited::Somebody
    } else {
        Waited::Stopped
    })
}

/// Those that are connected.
#[derive(Default)]
struct Places {
    /// Each has a second handle on its connection, to end it from outside.
    taken: Mutex<[Option<UnixStream>; CONNECTIONS]>,
    closed: AtomicBool,
}

impl Places {
    /// Answers this connection on a thread of its own, or says that there is no place for it.
    fn seat(self: &Arc<Self>, stream: UnixStream, service: &Service) -> io::Result<()> {
        // On macOS it has this from the listener.
        stream.set_nonblocking(false)?;
        let Some(place) = self.take(&stream)? else {
            refuse(&stream);
            return Ok(());
        };
        let service = service.clone();
        let connection = thread::Builder::new().name("narrator connection".to_owned());
        let answer = move || {
            // Let go when this ends, however it does. The second handle goes with it, so whoever
            // sees the end of the connection finds a place.
            let place = place;
            // Its end is all there is to know: whoever was there is gone.
            let _ = answer(&service, &stream, &place.of.closed);
        };
        connection.spawn(answer).map(drop)
    }

    fn take(self: &Arc<Self>, stream: &UnixStream) -> io::Result<Option<Place>> {
        let mut taken = self.taken();
        let Some(at) = taken.iter().position(Option::is_none) else {
            return Ok(None);
        };
        if let Some(free) = taken.get_mut(at) {
            *free = Some(stream.try_clone()?);
        }
        let of = self.clone();
        Ok(Some(Place { of, at }))
    }

    /// Ends all connections. It doesn't wait for their threads, which a checkout that hangs can
    /// hold for good.
    fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        for stream in self.taken().iter().flatten() {
            // It fails if the other side is gone, and then it has ended.
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    fn taken(&self) -> MutexGuard<'_, [Option<UnixStream>; CONNECTIONS]> {
        self.taken.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A place that is taken, until this is dropped, after a panic too.
struct Place {
    of: Arc<Places>,
    at: usize,
}

impl Drop for Place {
    fn drop(&mut self) {
        if let Some(taken) = self.of.taken().get_mut(self.at) {
            *taken = None;
        }
    }
}

fn answer(service: &Service, stream: &UnixStream, closed: &AtomicBool) -> io::Result<()> {
    let mut lines = Lines::new(stream);
    while let Some(line) = lines.next()? {
        // Many can come at once, and be here already when it ends.
        if closed.load(Ordering::SeqCst) {
            break;
        }
        let reply = match line {
            Line::Whole(line) => reply_to(service, &line),
            Line::TooLong => Reply::Refused(Refusal {
                reason: Reason::LineTooLong,
                words: format!("a line can have {LINE_LIMIT} bytes, and this one has more"),
            }),
        };
        write(stream, &reply)?;
    }
    Ok(())
}

/// Says that there is no place. It doesn't have to wait for whoever it is, because a connection
/// that is new holds more than this.
fn refuse(stream: &UnixStream) {
    let words = format!("{CONNECTIONS} programs are connected already, and no more can be");
    let busy = Reply::Refused(Refusal {
        reason: Reason::Busy,
        words,
    });
    // It may be gone.
    let _ = write(stream, &busy);
}

/// Writes as it goes, so that there is no second copy of a large answer.
fn write(stream: &UnixStream, reply: &Reply) -> io::Result<()> {
    let mut to = BufWriter::new(stream);
    serde_json::to_writer(&mut to, reply)?;
    to.write_all(b"\n")?;
    to.flush()
}

/// A test from outside can't make the system refuse a connection.
#[cfg(test)]
mod tests {
    use std::os::unix::net::SocketAddr;
    use std::time::{Duration, Instant};

    use super::*;

    /// The lines of the log, for each thread.
    static LINES: Mutex<Vec<(thread::ThreadId, String)>> = Mutex::new(Vec::new());

    struct Log;

    impl log::Log for Log {
        fn enabled(&self, _: &log::Metadata) -> bool {
            true
        }

        fn log(&self, record: &log::Record) {
            let line = (thread::current().id(), record.args().to_string());
            LINES.lock().unwrap().push(line);
        }

        fn flush(&self) {}
    }

    /// One of a name that nobody has, and its path.
    fn listener() -> (UnixListener, std::path::PathBuf) {
        // An earlier run may have left others.
        let names = (0..).map(|at| std::env::temp_dir().join(format!("orrery-a{at}.sock")));
        let mut bound = names.filter_map(|path| match UnixListener::bind(&path) {
            Err(error) if error.kind() == ErrorKind::AddrInUse => None,
            bound => Some((bound.unwrap(), path)),
        });
        bound.next().unwrap()
    }

    /// Handles as many connections as there are kinds, each failing with its own once it is taken
    /// or already when it should be. Gives the time between them.
    fn times(kinds: &[ErrorKind], once_taken: bool) -> Vec<Duration> {
        let (listener, path) = listener();
        let address = SocketAddr::from_pathname(&path).unwrap();
        let connect = || UnixStream::connect_addr(&address).unwrap();
        let _clients: Vec<_> = kinds.iter().map(|_| connect()).collect();
        let (stop, stopped) = UnixStream::pair().unwrap();
        let (mut stop, mut left) = (Some(stop), kinds.iter());
        let mut last = Instant::now();
        let mut times = Vec::new();
        let mut fail = || {
            times.push(last.elapsed());
            last = Instant::now();
            let kind = *left.next().unwrap();
            if left.len() == 0 {
                stop = None;
            }
            io::Error::from(kind)
        };
        let take = |from: &UnixListener| from.accept().map(|(stream, _)| stream);
        if once_taken {
            accept(&listener, &stopped, take, |_| Err(fail()));
        } else {
            let take = |from: &UnixListener| take(from).and_then(|_| Err(fail()));
            accept(&listener, &stopped, take, |_| Ok(()));
        }
        times.push(last.elapsed());
        std::fs::remove_file(&path).unwrap();
        times
    }

    #[test]
    fn after_a_connection_that_the_system_refuses_it_waits_but_not_with_its_end() {
        let _ = log::set_logger(&Log);
        log::set_max_level(log::LevelFilter::Trace);
        let second = Duration::from_secs(1);
        // `WouldBlock` is what it says without a thread to give.
        for (kinds, once_taken) in [
            ([ErrorKind::WouldBlock, ErrorKind::OutOfMemory], true),
            ([ErrorKind::Other, ErrorKind::OutOfMemory], false),
        ] {
            let times = times(&kinds, once_taken);
            assert!(times[0] < second);
            assert!(times[1] >= second, "{kinds:?}");
            assert!(times[2] < second, "{times:?}");
        }
        let (all, own) = (LINES.lock().unwrap().clone(), thread::current().id());
        let own: Vec<_> = all.iter().filter(|(thread, _)| *thread == own).collect();
        assert_eq!(own.len(), 4);
        let words = "a program can't connect to the Narrator's socket";
        assert!(own.iter().all(|(_, line)| line == words));
    }

    #[test]
    fn it_waits_until_somebody_comes_or_it_is_over() {
        let (listener, path) = listener();
        let (stop, stopped) = UnixStream::pair().unwrap();
        let still = Duration::from_millis(100);
        thread::scope(|scope| {
            let waits = scope.spawn(|| wait(&listener, &stopped).unwrap());
            thread::sleep(still);
            assert!(!waits.is_finished());
            let _client = UnixStream::connect(&path).unwrap();
            assert_eq!(waits.join().unwrap(), Waited::Somebody);
            listener.accept().unwrap();
            let waits = scope.spawn(|| wait(&listener, &stopped).unwrap());
            thread::sleep(still);
            assert!(!waits.is_finished());
            drop(stop);
            assert_eq!(waits.join().unwrap(), Waited::Stopped);
        });
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn it_does_not_wait_for_one_that_is_gone_again() {
        let gone = [
            ErrorKind::WouldBlock,
            ErrorKind::Interrupted,
            ErrorKind::ConnectionAborted,
            // After the last one it would not wait whatever it was.
            ErrorKind::WouldBlock,
        ];
        let times = times(&gone, false);
        assert!(times.iter().sum::<Duration>() < Duration::from_secs(1));
    }

    /// What it does with twenty messages that each move the Marker, from a client that stays to
    /// read or doesn't: how often something changed, and what came back.
    #[cfg(feature = "fixtures")]
    fn after_twenty(places: &Places, stays: bool) -> (usize, String) {
        use std::io::Read;
        use std::sync::atomic::AtomicUsize;

        use crate::fixtures::PullRequestFixture;
        use crate::folder::DataFolder;

        let fixture = PullRequestFixture::new().unwrap();
        let checkout = fixture.repository.folder();
        let data = DataFolder::at(&checkout.join("data")).unwrap();
        let told = Arc::<AtomicUsize>::default();
        let count = told.clone();
        let service = Service::new(data, move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        service.open_repository(checkout).unwrap();
        service.open_pull_request(&fixture.head).unwrap();
        let before = told.load(Ordering::SeqCst);

        let (base, head) = (fixture.base.as_str(), fixture.head.as_str());
        let id = format!(r#"{{"base":"{base}","head":"{head}"}}"#);
        let line = format!(r#"{{"message":"move_marker","pull_request":{id},"step":2}}"#);
        let (mut client, stream) = UnixStream::pair().unwrap();
        client
            .write_all(format!("{line}\n").repeat(20).as_bytes())
            .unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        let mut client = stays.then_some(client);
        let _ = answer(&service, &stream, &places.closed);
        drop(stream);
        let mut back = String::new();
        if let Some(client) = &mut client {
            // What wasn't read is told as an error on Linux.
            let _ = client.read_to_string(&mut back);
        }
        (told.load(Ordering::SeqCst) - before, back)
    }

    #[test]
    #[cfg(feature = "fixtures")]
    fn no_message_is_carried_out_once_it_is_closed() {
        let places = Places::default();
        let (changed, back) = after_twenty(&places, true);
        assert_eq!((changed, back.lines().count()), (20, 20));
        places.close();
        assert_eq!(after_twenty(&places, true), (0, String::new()));
    }

    /// Whoever can't be told what came of a message sends no more of them.
    #[test]
    #[cfg(feature = "fixtures")]
    fn it_ends_at_the_first_answer_that_cannot_be_written() {
        assert_eq!(after_twenty(&Places::default(), false).0, 1);
    }
}
