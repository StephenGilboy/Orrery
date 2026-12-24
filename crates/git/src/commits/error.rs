use core_rules::model::CommitId;
use thiserror::Error;

use crate::repo::RepoError;

/// Why a Commit can't be read as a Pull request.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CommitError {
    /// A Commit can't be read.
    #[error(transparent)]
    Repo(#[from] RepoError),
    /// The Commit is the first of its history, so there is nothing to compare it with.
    #[error("the Commit {0} has no parent to compare it with")]
    NoParent(CommitId),
    /// What is asked for takes more reading than one answer may do.
    #[error("the Commits to read are too many or too large")]
    TooManyBytes,
}
