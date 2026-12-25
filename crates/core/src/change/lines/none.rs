use crate::model::{Content, FileChange, FileStatus};

/// Why a File of a Diff has no Hunks (D-44).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoHunks {
    /// One side is binary.
    Binary,
    /// One side is over 2 MB.
    TooLarge,
    /// One side is a symbolic link.
    Link,
    /// One side is a commit of another repository.
    Submodule,
    /// It was moved, and its text is the same. Its mode may have changed too.
    Renamed,
    /// Only its mode changed.
    Mode,
    /// It was added or deleted, and there is nothing in it.
    Empty,
}

/// Why this File has no Hunks to show. None if it has some.
pub fn why_no_hunks(change: &FileChange) -> Option<NoHunks> {
    if !change.hunks().is_empty() {
        return None;
    }
    Some(match (change.content(), change.status()) {
        (Content::Binary, _) => NoHunks::Binary,
        (Content::TooLarge, _) => NoHunks::TooLarge,
        (Content::Link, _) => NoHunks::Link,
        (Content::Submodule, _) => NoHunks::Submodule,
        (Content::Text, FileStatus::Renamed { .. }) => NoHunks::Renamed,
        (Content::Text, FileStatus::Modified) => NoHunks::Mode,
        (Content::Text, FileStatus::Added | FileStatus::Deleted) => NoHunks::Empty,
    })
}
