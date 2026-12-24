use std::path::PathBuf;

use core_rules::model::{BlobId, CommitId};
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
        /// What stands in the way, in our own words, since the config may hold a password.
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
    /// The object is a tree, a Commit or a tag.
    #[error("the object {0} is not a File")]
    NotABlob(BlobId),
    /// A short id needs four characters.
    #[error("{0:?} is too short for the id of a Commit")]
    TooShort(String),
    /// More than one Commit has an id that begins like this.
    #[error("{} Commits have an id that begins with {id:?}", candidates.len())]
    AmbiguousId {
        /// The text that was given.
        id: String,
        /// The Commits, by id.
        candidates: Vec<CommitId>,
    },
}
