use thiserror::Error;

use super::{BlockId, Slot};

/// Why a text is no id, or entries make no slot table.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MapError {
    /// An id is `package:`, `file:`, `function:` or `group:` and what it names, or `system:`
    /// (D-68, D-140).
    #[error("{0:?} is not the id of anything on the map")]
    NotABlockId(String),
    /// A slot table gives one child two slots under one parent.
    #[error("{0} has two slots under one parent")]
    ChildTwice(BlockId),
    /// A slot table gives one slot to two children of one parent.
    #[error("slot {0} is given to two Blocks under one parent")]
    SlotTwice(Slot),
}
