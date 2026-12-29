//! The lines of a diff: what changed in a File, with a few unchanged lines around it or all of
//! them, and with some of the changes hidden or none.
//!
//! All lines of the File are put in order first. Then what is hidden is taken out, and the lines
//! to show are picked after that, so nothing is shown for the sake of a hidden change (D-73).

mod changes;
mod error;
mod hide;
mod none;
mod noted;
pub(super) mod order;
mod runs;
mod within;

use std::collections::BTreeSet;
use std::sync::Arc;

pub use changes::{ChangeInFile, ChangedPart, changes_in};
pub use error::LinesError;
pub use none::{NoHunks, why_no_hunks};
pub(crate) use runs::line_text;
pub use runs::{CONTEXT_LINES, DiffLine, Extent, LineMark, LineRun};
pub use within::changed_within;

use crate::map::BlockId;
use crate::steps::ChangedFile;
use crate::walk::Lines;

/// The changed lines of a File with the lines around them, from the top down. Within a Hunk the
/// removed lines come before the added ones.
///
/// Takes the bytes of the File in the base and in the head, with none for a side that doesn't
/// have it, and the ids of the changes to hide. Of a hidden change the removed lines are left
/// out, and the added ones are context. If no changed line is left, there are no lines at all,
/// whatever the extent. A File with no Hunks gives none, and its bytes are not looked at.
///
/// Refuses to hide a change that the File doesn't have, a Hunk that ends past the last line of
/// its text, and texts that can't be the ones the Hunks came from. It can't notice every wrong
/// text, so the caller vouches for them.
pub fn diff_lines(
    file: &ChangedFile,
    base: &[u8],
    head: &[u8],
    hidden: &BTreeSet<BlockId>,
    extent: Extent,
) -> Result<Vec<LineRun>, LinesError> {
    let changes: BTreeSet<_> = changes_in(file)
        .into_iter()
        .map(|change| change.id)
        .collect();
    if let Some(unknown) = hidden.difference(&changes).next() {
        return Err(LinesError::UnknownChange(unknown.clone()));
    }
    if file.change().hunks().is_empty() {
        return Ok(Vec::new());
    }
    let lines = order::in_order(file.change(), base, head)?;
    let lines = hide::hide(lines, file, hidden);
    Ok(runs::pick(&lines, extent))
}

/// The lines of a File by its changes, with those that somebody has something to say about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinesByChange {
    /// The runs of one change after those of another.
    pub runs: Vec<LineRun>,
    /// For each of the lines noted the change it stands under, in the order they were asked for.
    /// None if the File doesn't have all of them on their side.
    pub under: Vec<Option<Arc<BlockId>>>,
}

/// The lines of a File by its changes: the runs of one after those of another, in the order of
/// [`changes_in`]. Under a change stand its own changed lines with those around them. A run ends
/// before a line of another change, so each changed line is there once, and an unchanged one near
/// two changes is under both (D-130). A change without a line has no run.
///
/// With them come the unchanged ones among the `noted` lines, wherever they are in the File, under
/// the change that these stand under (D-153). Lines of another File are passed over. It takes time
/// for each of the lines noted, so the caller limits how many there are.
///
/// Refuses what [`diff_lines`] does, but for the changes to hide, which it isn't given.
pub fn diff_lines_by_change(
    file: &ChangedFile,
    base: &[u8],
    head: &[u8],
    noted: &[Lines],
) -> Result<LinesByChange, LinesError> {
    if file.change().hunks().is_empty() {
        return Ok(LinesByChange {
            runs: Vec::new(),
            under: vec![None; noted.len()],
        });
    }
    let lines = order::in_order(file.change(), base, head)?;
    let lines = hide::hide(lines, file, &BTreeSet::new());
    let noted = noted::place(file.change(), &lines, noted);
    Ok(LinesByChange {
        runs: runs::pick_by_change(&lines, noted.iter().flatten()),
        under: noted
            .into_iter()
            .map(|one| one.map(|one| one.change))
            .collect(),
    })
}
