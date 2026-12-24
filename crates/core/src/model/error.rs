use thiserror::Error;

use super::RepoPath;

/// Why the model refuses a value.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ModelError {
    /// An id of a Commit or a blob has to be 40 or 64 lowercase hex digits.
    #[error("{0:?} is not an object id of 40 or 64 lowercase hex digits")]
    NotAnObjectId(String),
    /// A File's path has at least one segment.
    #[error("a path is empty")]
    EmptyPath,
    /// A path starts at the root of the Repository, not of the disk.
    #[error("the path {0:?} is absolute")]
    AbsolutePath(String),
    /// A path has a segment that is empty, `.` or `..`, or it holds a zero byte.
    #[error("{0:?} is not one path inside the Repository")]
    PathSegment(String),
    /// Lines are counted from 1.
    #[error("there is no line 0")]
    LineZero,
    /// A range ends before it starts.
    #[error("the range {first} to {last} ends before it starts")]
    RangeBackwards {
        /// The first line it was given.
        first: u32,
        /// The last line it was given.
        last: u32,
    },
    /// A Hunk removes lines, adds lines or does both.
    #[error("a Hunk has neither an old range nor a new one")]
    EmptyHunk,
    /// Only text has lines to count.
    #[error("{0} is not text and has a line count")]
    LinesWithoutText(RepoPath),
    /// Only text has lines that differ.
    #[error("{0} is not text and has Hunks")]
    HunksWithoutText(RepoPath),
    /// A Hunk overlaps or touches the one before it, comes before it, or leaves a different
    /// number of unchanged lines on its two sides.
    #[error("Hunk {hunk} of {path} does not fit the ones before it")]
    HunksDoNotFit {
        /// The File.
        path: RepoPath,
        /// The number of the Hunk, counted from 1.
        hunk: usize,
    },
    /// The change of an added or a deleted File is all of its lines, in one Hunk with one side.
    #[error("{0} is added or deleted, and its Hunks are not the whole File")]
    NotTheWholeFile(RepoPath),
    /// A renamed File has another path than before.
    #[error("{0} is renamed to itself")]
    RenamedToItself(RepoPath),
    /// Two of a kind stand at one path.
    #[error("{0} is there twice")]
    PathTwice(RepoPath),
    /// Two changes start from the same File of the base.
    #[error("{0} of the base is used twice")]
    BaseFileTwice(RepoPath),
}
