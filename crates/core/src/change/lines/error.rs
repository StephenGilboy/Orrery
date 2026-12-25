use thiserror::Error;

use crate::map::BlockId;
use crate::model::{ModelError, RepoPath};

/// Why the lines of a File can't be given.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LinesError {
    /// The File doesn't have a change that was to be hidden.
    #[error("{0} is no change of the File")]
    UnknownChange(BlockId),
    /// A Hunk ends past the last line of its text.
    #[error("Hunk {hunk} of {path} ends past the last line of its text")]
    RangeOutsideFile {
        /// The File.
        path: RepoPath,
        /// The number of the Hunk, counted from 1.
        hunk: usize,
    },
    /// The lines between the Hunks are not the same in both texts.
    #[error("the Hunks of {0} came from other texts")]
    OtherText(RepoPath),
    /// The model refused the number of a line, which would be a mistake in this module.
    #[error(transparent)]
    Refused(#[from] ModelError),
}
