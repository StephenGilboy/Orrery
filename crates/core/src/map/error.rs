use thiserror::Error;

use super::{BlockId, Slot};
use crate::model::{CommitId, RepoPath};

/// Why there is no layout, or no slot table to make one from.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MapError {
    /// An id is `package:`, `file:` or `function:` and what it names (D-68).
    #[error("{0:?} is not the id of a Block")]
    NotABlockId(String),
    /// A slot table gives one child two slots under one parent.
    #[error("{0} has two slots under one parent")]
    ChildTwice(BlockId),
    /// A slot table gives one slot to two children of one parent.
    #[error("slot {0} is given to two Blocks under one parent")]
    SlotTwice(Slot),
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
}
