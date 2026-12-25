use std::path::PathBuf;

use thiserror::Error;

/// Why the state file can't be used.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StateError {
    /// It can't be made, read or written. What it holds stays as it was.
    #[error("the state file in {} can't be used: {reason}", folder.display())]
    Unavailable {
        /// The folder it is in.
        folder: PathBuf,
        /// What stands in the way, in the words of the system or SQLite. It holds nothing of
        /// what is stored, because it is logged.
        reason: String,
    },
    /// A newer Orrery made the file, and it stays where it is.
    #[error("{} is from a newer Orrery (version {version})", .file.display())]
    NewerSchema {
        /// Its real path, which can differ from the folder that was given.
        file: PathBuf,
        /// Of its schema.
        version: i64,
    },
    /// Another Orrery gave a slot since the table was read. Nothing is stored: read it and lay
    /// out again.
    #[error("another Orrery gave a slot in the meantime")]
    SlotsChanged,
}
