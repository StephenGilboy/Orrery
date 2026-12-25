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
