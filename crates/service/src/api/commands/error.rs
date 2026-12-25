use git::repo::RepoError;
use thiserror::Error;

use crate::folder::FolderError;
use crate::open::OpenError;

/// Why a Repository isn't opened. What was open still is.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OpenRepositoryError {
    /// The folder is no checkout, or it can't be read.
    #[error(transparent)]
    Repo(#[from] RepoError),
    /// There is no folder for the files that are kept of it.
    #[error(transparent)]
    Folder(#[from] FolderError),
    /// It was called off, or something newer took its place.
    #[error("it was called off, or something else was opened since")]
    CalledOff,
}

/// Why a Pull request isn't opened. The one that was open still is.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OpenPullRequestError {
    /// No Repository is open to read it from.
    #[error("no Repository is open")]
    NoRepository,
    /// It was called off, or something newer took its place.
    #[error("it was called off, or something else was opened since")]
    CalledOff,
    /// It can't be opened.
    #[error(transparent)]
    Open(#[from] OpenError),
}
