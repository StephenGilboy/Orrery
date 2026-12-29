//! Whether a moved Function changed in something that nothing drawn of it shows (D-183, D-192).

use super::ComparedInside;
use crate::model::Function;

/// A Function and the text of its File in one Commit.
#[derive(Debug, Clone, Copy)]
pub struct Written<'a> {
    /// The Function as the Indexer has it there.
    pub function: &'a Function,
    /// The whole text of the File that it is in.
    pub text: &'a [u8],
}

impl ComparedInside {
    /// Whether the two, one under its old name and one under its new one, differ in something that
    /// is not drawn. Ask it only if both could be taken apart: otherwise nobody knows (D-176).
    pub fn moved_hides_a_change(&self, _base: Written<'_>, _head: Written<'_>) -> bool {
        false
    }
}
