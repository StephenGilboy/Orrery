//! What changed within some lines of a File.

use crate::model::{FileChange, LineRange, Side};

/// Those of these lines that only this Commit has, from the top down: in the head the added ones
/// and in the base the removed ones. The lines are numbered as in that Commit.
pub fn changed_within(change: &FileChange, side: Side, lines: LineRange) -> Vec<LineRange> {
    let ranges = change.hunks().iter().filter_map(|hunk| match side {
        Side::Base => hunk.old_range(),
        Side::Head => hunk.new_range(),
    });
    let within = ranges.filter_map(|range| {
        let first = range.first().max(lines.first());
        let last = range.last().min(lines.last());
        // It ends before it begins if the two have no line together.
        LineRange::new(first.get(), last.get()).ok()
    });
    within.collect()
}
