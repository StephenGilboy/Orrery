use core_rules::model::ModelError;
use thiserror::Error;

use crate::repo::RepoError;

/// Why there is no Diff between two Commits.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DiffError {
    /// A Commit, or something in it, can't be read.
    #[error(transparent)]
    Repo(#[from] RepoError),
    /// To read every File that changed is more than one Diff may do.
    #[error("the Files that changed are too many or too large to compare")]
    TooManyBytes,
    /// To compare the lines is more than one Diff may do.
    #[error("the lines that changed are too many to compare")]
    TooMuchWork,
    /// The model refuses what was found. No Repository is known to get here.
    #[error(transparent)]
    Model(#[from] ModelError),
}
