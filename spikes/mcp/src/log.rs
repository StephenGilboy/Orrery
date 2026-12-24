//! What each copy of the server writes down.

use std::fs::{File, OpenOptions};
use std::hash::{BuildHasher, RandomState};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// Something that happened to one copy.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "event", rename_all = "kebab-case")]
pub enum Event {
    Started,
    Connected {
        app: String,
        version: String,
        protocol: String,
    },
    ToolsListed,
    Called {
        call: u32,
        seconds: u64,
        bytes: usize,
    },
    Answered {
        call: u32,
        after_ms: u64,
    },
    Cancelled {
        call: u32,
        after_ms: u64,
    },
    StdinClosed,
    Terminated,
}

/// One line of the log.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Entry {
    pub at_ms: u64,
    pub copy: String,
    #[serde(flatten)]
    pub event: Event,
}

/// Where one copy writes its lines: to stderr, which the app keeps, and to a file of our own.
#[derive(Clone, Debug)]
pub struct Log {
    copy: String,
    file: Arc<File>,
}

impl Log {
    pub fn new(path: PathBuf) -> Result<Self, String> {
        let file = OpenOptions::new().append(true).create(true).open(&path);
        // The gate lets nothing here ask for the id of the process (D-35).
        let copy = format!("{:016x}", RandomState::new().hash_one(0));
        Ok(Self {
            copy,
            file: Arc::new(file.map_err(|e| format!("{}: {e}", path.display()))?),
        })
    }

    /// Writes one line at once, since the copies share the file.
    pub fn write(&self, event: Event) {
        let at_ms = SystemTime::UNIX_EPOCH
            .elapsed()
            .map_or(0, |now| now.as_millis() as u64);
        let entry = Entry {
            at_ms,
            copy: self.copy.clone(),
            event,
        };
        let line = serde_json::to_string(&entry).unwrap_or_else(|e| e.to_string()) + "\n";
        // Not eprint!, which panics when the app has closed its end.
        let _ = std::io::stderr().write_all(line.as_bytes());
        let _ = (&*self.file).write_all(line.as_bytes());
    }
}

/// The lines of a log, none if there is no file.
pub fn read(path: &Path) -> Result<Vec<Entry>, String> {
    let text = match std::fs::read_to_string(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        text => text.map_err(|e| format!("{}: {e}", path.display()))?,
    };
    let entry = |line| serde_json::from_str(line).map_err(|e| format!("{}: {e}", path.display()));
    text.lines().map(entry).collect()
}
