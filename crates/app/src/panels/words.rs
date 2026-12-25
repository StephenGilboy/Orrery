//! What the panes say in words. The design page, `development/design/pull-request-view.md`, has
//! the list.

use service::api::LineCount;

/// How many there are of something, such as `1 file` or `4 files`.
pub(super) fn count(number: u64, of: &str) -> String {
    let more = if number == 1 { "" } else { "s" };
    format!("{number} {of}{more}")
}

/// How many lines are new and how many are gone, such as `+10 −14`.
pub(super) fn lines(added: LineCount, removed: LineCount) -> String {
    format!("+{} −{}", added.get(), removed.get())
}

/// Under a line that is the last of its File and doesn't end.
pub(super) const NO_NEWLINE: &str = "No newline at the end of the file";

/// In place of the lines of a File that there is no room for.
pub(super) fn missing(added: LineCount, removed: LineCount) -> String {
    let lines = lines(added, removed);
    format!("Lines are missing here: {lines}. This step has more than can be shown at once.")
}
