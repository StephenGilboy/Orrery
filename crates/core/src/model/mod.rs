//! The checked types that every crate exchanges.
//!
//! A type with a rule has one constructor that checks it, and JSON is read through the same
//! check, so a value that can't be right can't be made (D-66). A type with no rule has public
//! fields. A list with no order of its own is sorted, so that equal contents are equal values.

mod application;
mod change;
mod diff;
mod error;
mod file;
mod function;
mod ids;
mod indexer;
mod lines;
mod package;
mod parsed;
mod problem;
mod snapshot;
mod step;

pub use application::{GroupId, GroupKind, PackageGroup, ShortName, group_packages};
pub use change::{FileChange, FileStatus, Hunk};
pub use diff::{Diff, DiffGaps};
pub use error::ModelError;
pub use file::{Content, FileEntry};
pub use function::{
    Function, FunctionChange, FunctionEdit, FunctionId, FunctionLines, QualifiedName,
};
pub use ids::{BlobId, CommitId, PullRequestId, RepoPath, Side};
pub use indexer::{Indexer, IndexerTag};
pub use lines::{LineCount, LineNumber, LineRange};
pub use package::{Package, PackageKind, PackageRoot, Packages};
pub use parsed::{ErrorCount, ParsedFile, ParsedFunction};
pub use problem::Problem;
pub use snapshot::Snapshot;
pub use step::{Kind, StepContents, StepFile, StepKey};
