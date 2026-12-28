use core_rules::model::{CommitId, ModelError, Problem};
use core_rules::steps::StepsError;
use core_rules::touched::TouchedError;
use core_rules::world::WorldError;
use git::changes::DiffError;
use git::commits::CommitError;
use git::repo::RepoError;
use thiserror::Error;

use crate::snapshot::SnapshotError;

/// Why a Pull request can't be opened. No slot was given to a Package or a group.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OpenError {
    /// The folder is no checkout, or a Commit or something in it can't be read, whichever stage
    /// came upon it.
    #[error(transparent)]
    Repo(#[from] RepoError),
    /// The Commit is the first of its history, so there is nothing to compare it with.
    #[error("the Commit {0} has no parent to compare it with")]
    NoParent(CommitId),
    /// The two Commits have the same Files, as far as they can be listed.
    #[error("nothing changed that can be shown")]
    EmptyChange {
        /// What was left out of the Commits. A change may be among it.
        problems: Vec<Problem>,
    },
    /// The Commit can't be read as a Pull request for another reason.
    #[error(transparent)]
    Commit(CommitError),
    /// The two Commits can't be compared.
    #[error(transparent)]
    Diff(DiffError),
    /// The Core refuses a Snapshot. No Commit is known that brings it.
    #[error("the Snapshot does not fit together: {0}")]
    Snapshot(ModelError),
    /// The Core refuses the Steps. No Commit is known that brings it.
    #[error(transparent)]
    Steps(StepsError),
    /// The Core refuses the World. No Commit is known that brings it.
    #[error(transparent)]
    World(#[from] WorldError),
    /// The Core refuses to say what was touched. No Commit is known that brings it.
    #[error(transparent)]
    Touched(#[from] TouchedError),
}

impl From<CommitError> for OpenError {
    fn from(error: CommitError) -> Self {
        match error {
            CommitError::Repo(error) => Self::Repo(error),
            CommitError::NoParent(commit) => Self::NoParent(commit),
            other => Self::Commit(other),
        }
    }
}

impl From<DiffError> for OpenError {
    fn from(error: DiffError) -> Self {
        match error {
            DiffError::Repo(error) => Self::Repo(error),
            other => Self::Diff(other),
        }
    }
}

impl From<SnapshotError> for OpenError {
    fn from(error: SnapshotError) -> Self {
        match error {
            SnapshotError::Repo(error) => Self::Repo(error),
            SnapshotError::Refused(error) => Self::Snapshot(error),
        }
    }
}
