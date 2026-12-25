//! The member patterns of a workspace (D-46, D-87).

use core_rules::model::PackageRoot;

use super::problems::Reason;

/// What marks a pattern that is more than a path and `dir/*`, to Cargo or to pnpm.
const MARKS: [char; 11] = ['*', '?', '[', ']', '{', '}', '(', ')', '!', '|', '\\'];

/// The folders that a member pattern names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Pattern {
    /// This one.
    One(PackageRoot),
    /// Every folder directly in this one.
    EachIn(PackageRoot),
}

impl Pattern {
    /// Reads a pattern in the file of the workspace at this folder. It never names a folder that is
    /// not the workspace's own or below it.
    pub(super) fn read(text: &str, workspace: &PackageRoot) -> Result<Self, Reason> {
        if is_absolute(text) {
            return Err(Reason::AbsolutePattern);
        }
        if text.split('/').any(|segment| segment == "..") {
            return Err(Reason::ClimbingPattern);
        }
        if text.is_empty() {
            return Err(Reason::OtherPattern);
        }
        let segments = text.split('/').filter(|s| !matches!(*s, "" | "."));
        let mut segments: Vec<_> = segments.collect();
        let each = segments.pop_if(|last| *last == "*").is_some();
        if segments.iter().any(|segment| segment.contains(MARKS)) {
            return Err(Reason::OtherPattern);
        }
        if let PackageRoot::Folder(folder) = workspace {
            segments.insert(0, folder.as_str());
        }
        // The one thing left that no path may hold is a zero byte.
        let folder = PackageRoot::try_from(segments.join("/"));
        let folder = folder.map_err(|_| Reason::OtherPattern)?;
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
