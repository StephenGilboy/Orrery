use std::path::PathBuf;

use thiserror::Error;

use super::State;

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

/// Why an explanation of a Function isn't kept. What is there stays as it was.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ExplanationNotKept {
    /// It is for one Function more than a Pull request can have explanations of.
    #[error("{max} Functions of the Pull request have an explanation, and that is the most", max = State::MOST_EXPLANATIONS)]
    TooMany,
    /// The state file can't be used.
    #[error(transparent)]
    State(#[from] StateError),
}
