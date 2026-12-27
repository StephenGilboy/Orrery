use thiserror::Error;

use crate::model::{CommitId, RepoPath};
use crate::steps::StepsError;

/// Why there is no World.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WorldError {
    /// A Snapshot is of another Commit than the Diff starts or ends with.
    #[error("the Diff needs a Snapshot of {expected} and was given one of {found}")]
    OtherCommit {
        /// The Commit the Diff names.
        expected: CommitId,
        /// The Commit the Snapshot is of.
        found: CommitId,
    },
    /// The Steps are not the whole Diff, or not of this one.
    #[error(transparent)]
    Steps(#[from] StepsError),
    /// A File of the Diff is not in the Snapshot of a Commit that has it.
    #[error("{0} is in the Diff and not in its Snapshot")]
    FileMissing(RepoPath),
    /// The Diff says that a File came or went, and by the Snapshots it was there all along.
    #[error("the Diff and the Snapshots disagree about which Commit has {0}")]
    Contradiction(RepoPath),
}
