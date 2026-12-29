//! Which Function of the base a new one comes from (D-183, D-192).

use crate::model::{FileChange, Function, QualifiedName};

use super::lines::LinesError;

/// A File as one Commit has it.
#[derive(Debug, Clone, Copy)]
pub struct FileSide<'a> {
    /// Its Functions, in any order.
    pub functions: &'a [Function],
    /// Its text.
    pub text: &'a [u8],
}

/// Where a Function comes from that only the head has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// The new Function.
    pub function: QualifiedName,
    /// The one in the base that at least half of its lines were in. It is in the same File, or in
    /// the one of the old path if that was renamed.
    pub from: QualifiedName,
    /// Whether the lines have left that one.
    pub kind: OriginKind,
}

/// What became of the lines in the Function that they came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OriginKind {
    /// The head has no Function of the old name in that File, or one with fewer than half of them.
    Moved,
    /// The one of the old name still has at least half of them.
    Copied,
}

/// Where the new Functions of a File come from.
pub fn comes_from(
    _file: &FileChange,
    _base: FileSide<'_>,
    _head: FileSide<'_>,
) -> Result<Vec<Origin>, LinesError> {
    Ok(vec![])
}
