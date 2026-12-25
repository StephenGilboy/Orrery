//! The member patterns of a workspace (D-46, D-87).

use super::problems::Reason;

/// What marks a pattern that is more than a path and `dir/*`, to Cargo or to pnpm.
const MARKS: [char; 11] = ['*', '?', '[', ']', '{', '}', '(', ')', '!', '|', '\\'];

/// The folders that a member pattern names, by their path from the workspace file's folder. That
/// folder itself is the empty path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Pattern {
    /// This one.
    One(String),
    /// Every folder directly in this one.
    EachIn(String),
}

impl Pattern {
    /// Reads a pattern. What it names is the workspace's own folder or below it.
    pub(super) fn read(text: &str) -> Result<Self, Reason> {
        if is_absolute(text) {
            return Err(Reason::AbsolutePattern);
        }
        if text.split('/').any(|segment| segment == "..") {
            return Err(Reason::ClimbingPattern);
        }
        if text.is_empty() || text.contains('\0') {
            return Err(Reason::OtherPattern);
        }
        let segments = text.split('/').filter(|s| !matches!(*s, "" | "."));
        let mut segments: Vec<_> = segments.collect();
        let each = segments.pop_if(|last| *last == "*").is_some();
        if segments.iter().any(|segment| segment.contains(MARKS)) {
            return Err(Reason::OtherPattern);
        }
        let folder = segments.join("/");
        Ok(if each {
            Self::EachIn(folder)
        } else {
            Self::One(folder)
        })
    }
}

/// Whether it starts at the root of a disk, also as Windows writes it.
fn is_absolute(text: &str) -> bool {
    let drive = matches!(text.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic());
    text.starts_with(['/', '\\']) || drive
}
