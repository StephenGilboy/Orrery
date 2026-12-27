use thiserror::Error;

use super::{BlockId, Slot};
use crate::model::{CommitId, FunctionId, RepoPath};

/// Why there is no layout, or no slot table to make one from.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MapError {
    /// An id is `package:`, `file:`, `function:` or `group:` and what it names, or `system:`
    /// (D-68, D-140).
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
    /// A Function that changed is not in the Snapshot of the Commit that has it.
    #[error("{} changed in {} and is not in its Snapshot", .0.name, .0.path)]
    FunctionMissing(FunctionId),
    /// A Function changed in a File that the Diff does not have, or not on that side.
    #[error("{} changed in {}, which the Diff does not have in that Commit", .0.name, .0.path)]
    FunctionOutsideDiff(FunctionId),
    /// Two changes would be one Block.
    #[error("{} of {} has two changes", .0.name, .0.path)]
    FunctionTwice(FunctionId),
}
