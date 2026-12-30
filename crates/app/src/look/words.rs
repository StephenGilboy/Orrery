//! The words for what happened to a File or a Function, which need no knowledge of our code (D-129).
//! The design page, `development/design/pull-request-view.md`, has the list.

use service::api::FileStatus;
use service::api::inside::CanEnd;
use service::map::FunctionEdit;
use service::open::OriginKind;

/// The changed lines of a File outside every Function.
pub(crate) const REST: &str = "Rest of the file";
/// The same for a File of which no Function changed.
pub(crate) const ALL: &str = "All of this file";

/// What happened to a Function.
pub(crate) fn function(edit: FunctionEdit) -> &'static str {
    match edit {
        FunctionEdit::Added => "New function",
        FunctionEdit::Removed => "Function removed",
        FunctionEdit::Signature => "How it is called, or what it gives back, changed",
        FunctionEdit::Body => "Its code changed",
        FunctionEdit::DocOnly => "Only the comment above it changed",
    }
}

/// What stands before the name of the Function that a new one came from (D-183).
pub(crate) fn from(kind: OriginKind) -> &'static str {
    match kind {
        OriginKind::Moved => "moved from",
        OriginKind::Copied => "most of its code is from",
    }
}

/// Whether the call can end in a step, or in one further in (D-184).
pub(crate) fn can_end(end: CanEnd) -> &'static str {
    match end {
        CanEnd::Here => "can end here",
        CanEnd::Inside => "can end inside",
    }
}

/// What happened to a File as a whole. None if it was only changed.
pub(crate) fn file(status: &FileStatus) -> Option<String> {
    match status {
        FileStatus::Added => Some("New file".to_owned()),
        FileStatus::Deleted => Some("File deleted".to_owned()),
        FileStatus::Renamed { from } => Some(format!("Moved from {}", from.as_str())),
        FileStatus::Modified => None,
    }
}

/// Our words as they stand after a name, beginning with a small letter (D-146).
pub(crate) fn after_a_name(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|first| first.to_ascii_lowercase());
    first.into_iter().chain(letters).collect()
}

/// The same words with a capital at the start.
pub(crate) fn as_a_sentence(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|first| first.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}
