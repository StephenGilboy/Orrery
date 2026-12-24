use core_rules::model::CommitId;
use thiserror::Error;

use super::PullRequestNumber;
use crate::repo::RepoError;

/// Why a Commit can't be read as a Pull request, or the history can't be listed or searched.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CommitError {
    /// A Commit can't be read.
    #[error(transparent)]
    Repo(#[from] RepoError),
    /// The Commit is the first of its history, so there is nothing to compare it with.
    #[error("the Commit {0} has no parent to compare it with")]
    NoParent(CommitId),
    /// No Commit carries this number, from HEAD to where the history ends. A shallow clone may
    /// only lack it.
    #[error("no Commit in the history that is here carries the number #{0}")]
    UnknownPullRequest(PullRequestNumber),
    /// Which Commit HEAD stands for can't be told, and this is why. A Commit can still be opened
    /// by its id.
    #[error("the history can't be listed: {0}")]
    CannotReadHead(&'static str),
    /// What is asked for takes more reading than one answer may do. After a search it means that
    /// the number is not on the Commits that were read, and may be on an older one.
    #[error("the Commits to read are too many or too large")]
    TooManyBytes,
}
