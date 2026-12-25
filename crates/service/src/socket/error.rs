use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

use super::Socket;
use crate::folder::FolderError;

/// Why Claude can't connect. Nothing that was there has changed, but for a socket that nobody
/// listened on.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SocketError {
    /// The data folder is open to others, or belongs to somebody else.
    #[error(transparent)]
    Folder(#[from] FolderError),
    /// The system would not take it. A shorter data folder helps.
    #[error("the socket's path {} has {bytes} bytes, and {max} is the most", path.display(), max = Socket::LONGEST_PATH)]
    PathTooLong {
        /// The path.
        path: PathBuf,
        /// How many bytes it has.
        bytes: usize,
    },
    /// Another Orrery has the same data folder, and Claude talks to that one.
    #[error("another Orrery is running, and Claude can only talk to that one")]
    AlreadyListening,
    /// Something that isn't Orrery's stands where the socket or its lock should be.
    #[error("something else is at {}, and was left as it is", .0.display())]
    InTheWay(PathBuf),
    /// The system refuses it.
    #[error("{} can't be used: {reason}", path.display())]
    Unavailable {
        /// The socket or its lock.
        path: PathBuf,
        /// What stands in the way, in the words of the system.
        reason: String,
    },
}

impl SocketError {
    pub(super) fn at(path: &Path, error: &io::Error) -> Self {
        Self::Unavailable {
            path: path.to_owned(),
            reason: error.to_string(),
        }
    }
}
