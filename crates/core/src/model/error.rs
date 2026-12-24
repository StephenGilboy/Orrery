use thiserror::Error;

use super::{QualifiedName, RepoPath};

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
    /// A Function, an Indexer and a Package each have a name.
    #[error("it has no name")]
    EmptyName,
    /// A Function has a signature, a body or both.
    #[error("a Function has neither a signature nor a body")]
    NoCode,
    /// A Function's doc stands above its signature, and that above its body.
    #[error("the doc, signature and body of a Function are not in that order")]
    PartsOutOfOrder,
    /// An added Function has no removed lines, a removed one no added lines, and any other edit
    /// has at least one line.
    #[error("the lines added and removed do not fit what happened to {0}")]
    LinesDoNotFitEdit(QualifiedName),
    /// Only text has Functions, and errors in parsing them.
    #[error("a parsed File is not text and has lines, errors or Functions")]
    ParsedWithoutText,
    /// An Indexer is given the bytes of Files only.
    #[error("a link or a submodule is never parsed")]
    NeverParsed,
    /// A Function lies past the last line of its File.
    #[error("{0} lies outside its File")]
    FunctionOutsideFile(QualifiedName),
    /// Two Functions of one File have one name.
    #[error("the Function {0} is there twice")]
    FunctionTwice(QualifiedName),
    /// A Function is in a File that the Snapshot does not have.
    #[error("a Function is in {0}, which is not there")]
    FunctionWithoutFile(RepoPath),
    /// Only the root of the Repository is the root Package.
    #[error("the Package at {0} is no crate or npm package but is the root")]
    RootInFolder(RepoPath),
    /// The root Package has one name and one kind.
    #[error("the Package {0:?} at the root of the Repository is not the root Package")]
    NotTheRoot(String),
    /// The Packages of a Commit hold its root Package once.
    #[error("a list of Packages does not have one root")]
    NotOneRoot,
    /// A Step's key is `tests`, `paper-trail`, or `code:` and the path of a Package.
    #[error("{0:?} is not a Step's key")]
    NotAStepKey(String),
    /// A Step holds at least one File.
    #[error("a Step holds nothing")]
    EmptyStep,
    /// Two Hunks of one File are equal, or share a line on one side.
    #[error("a line of {0} is in a Step twice")]
    HunkTwice(RepoPath),
}
