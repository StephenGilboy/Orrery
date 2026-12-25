use thiserror::Error;

use crate::change::functions::FunctionsError;
use crate::model::{Hunk, ModelError, RepoPath};

/// Why there are no Steps, or why a list of them is not the whole Diff.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StepsError {
    /// The Diff has no File, so there is no Step. It can still have problems, which say what was
    /// left out of it.
    #[error("the Diff has no File to show")]
    EmptyChange,
    /// The Function changes can't be told, because a Snapshot is not the right one.
    #[error(transparent)]
    Functions(#[from] FunctionsError),
    /// The model refused a value that was worked out here, which would be a mistake in this
    /// module.
    #[error(transparent)]
    Refused(#[from] ModelError),
    /// A Hunk of the Diff is left out.
    #[error("a Hunk of {path} is in no Step")]
    HunkNotCovered {
        /// The File.
        path: RepoPath,
        /// The Hunk.
        hunk: Hunk,
    },
    /// A Hunk of the Diff would be read twice.
    #[error("a Hunk of {path} is in two Steps")]
    HunkRepeated {
        /// The File.
        path: RepoPath,
        /// The Hunk.
        hunk: Hunk,
    },
    /// A File that has no Hunks is left out.
    #[error("{0} has no Hunks and is in no Step")]
    FileNotCovered(RepoPath),
    /// A File that has no Hunks would be read twice.
    #[error("{0} has no Hunks and is in two Steps")]
    FileRepeated(RepoPath),
    /// A Step holds a File, an old path or a Hunk that the Diff doesn't have, or a File without
    /// any of the Hunks it has.
    #[error("what a Step holds of {0} is not in the Diff")]
    NotInDiff(RepoPath),
}
