//! The lines of a diff: what changed in a File, with a few unchanged lines around it.
//!
//! All lines of the File are put in order first, and the ones to show are picked after that.

mod error;
mod order;
mod runs;

pub use error::LinesError;
pub use runs::{CONTEXT_LINES, DiffLine, LineMark, LineRun};

use crate::model::FileChange;

/// The changed lines of a File with their context, from the top down. Within a Hunk the removed
/// lines come before the added ones.
///
/// Takes the bytes of the File in the base and in the head, with none for a side that doesn't
/// have it. A File with no Hunks gives no lines, and its bytes are not looked at.
///
/// Refuses a Hunk that ends past the last line of its text, and texts that can't be the ones the
/// Hunks came from. It can't notice every wrong text, so the caller vouches for them.
pub fn diff_lines(file: &FileChange, base: &[u8], head: &[u8]) -> Result<Vec<LineRun>, LinesError> {
    if file.hunks().is_empty() {
        return Ok(Vec::new());
    }
    let lines = order::in_order(file, base, head)?;
    Ok(runs::pick(&lines))
}
