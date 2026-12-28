use thiserror::Error;

use crate::model::{CommitId, RepoPath};

/// Why it can't be said what a Pull request touched.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TouchedError {
    /// A Snapshot is of another Commit than the Diff starts or ends with.
    #[error("the Diff needs a Snapshot of {expected} and was given one of {found}")]
    OtherCommit {
        /// The Commit the Diff names.
        expected: CommitId,
        /// The Commit the Snapshot is of.
        found: CommitId,
    },
    /// The Steps are of another Pull request. This is the first File, by path, that only one of
    /// Steps and Diff has, that isn't the same in both, or that the Steps have in another Package
    /// than the Snapshots.
    #[error("{0} is not the same in the Steps as in the Diff and its Snapshots")]
    OtherSteps(RepoPath),
    /// The Packages of the two Commits have no root among them, which would be a mistake in the
    /// model.
    #[error("neither Commit has its root Package")]
    NoRoot,
}
