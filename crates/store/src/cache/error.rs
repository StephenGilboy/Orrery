use std::path::PathBuf;

use thiserror::Error;

/// Why the cache can't be used.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CacheError {
    /// Its file can't be made, read or written. Everything in it can be made again, so the work
    /// goes on without it.
    #[error("the cache in {} can't be used: {reason}", folder.display())]
    CacheUnavailable {
        /// The folder it was to be in.
        folder: PathBuf,
        /// What stands in the way, in the words of the system or SQLite. It holds no entry.
        reason: String,
    },
}
