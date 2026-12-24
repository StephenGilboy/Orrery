use std::path::PathBuf;

use core_rules::model::CommitId;
use thiserror::Error;

/// Why a Repository can't be opened or read.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RepoError {
    /// The folder has no `.git` of its own, or it is a bare repository.
    #[error("{} is not a git checkout", .0.display())]
    NotARepository(PathBuf),
    /// It is a checkout, and its `.git` can't be made sense of.
    #[error("{} can't be opened: {reason}", folder.display())]
    CannotOpen {
        /// The checkout.
        folder: PathBuf,
        /// What stands in the way, in the words of the library that reads it.
        reason: String,
    },
    /// No Commit has this id.
    #[error("there is no Commit {0:?}")]
    UnknownCommit(String),
    /// The Repository needs this object and doesn't have it, as in a shallow clone.
    #[error("the Repository does not have the object {0}")]
    MissingObject(String),
    /// The object can't be unpacked, makes no sense or isn't what its id says.
    #[error("the object {0} is damaged")]
    Damaged(String),
    /// The Commit holds more Files than one listing may take.
    #[error("the Commit {0} holds too many Files to list")]
    TreeTooLarge(CommitId),
}
