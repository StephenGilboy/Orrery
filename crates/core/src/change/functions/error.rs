use thiserror::Error;

use crate::model::{CommitId, ModelError, RepoPath};

/// Why it can't be said what happened to the Functions.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FunctionsError {
    /// A Snapshot is of another Commit than the Diff starts or ends with.
    #[error("the Diff needs a Snapshot of {expected} and was given one of {found}")]
    OtherCommit {
        /// The Commit the Diff names.
        expected: CommitId,
        /// The Commit the Snapshot is of.
        found: CommitId,
    },
    /// A File of the Diff is not in the Snapshot of a Commit that has it.
    #[error("{0} is in the Diff and not in its Snapshot")]
    FileMissing(RepoPath),
    /// The model refused a Function change that was worked out here, which would be a mistake
    /// in this module.
    #[error(transparent)]
    Refused(#[from] ModelError),
}
