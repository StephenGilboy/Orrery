use core_rules::walk::WalkError;
use git::repo::RepoError;
use store::state::StateError;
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

/// Why a command on the Walkthrough is refused. Nothing changed. It never holds the text of a
/// Narration, because it is logged.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CommandError {
    /// It names another Pull request than the open one, or none is open.
    #[error("that Pull request is not the open one")]
    NotOpen,
    /// There is no such Step, the Narration is empty or too long, or something is wrong with one
    /// of its Annotations.
    #[error(transparent)]
    Refused(#[from] WalkError),
    /// A File can't be read, so nobody can tell whether an Annotation is about lines of it.
    #[error(transparent)]
    Unread(RepoError),
    /// It can't be stored, so it would be gone after a restart. If the state file can't be used,
    /// that stays so until the Pull request is opened again.
    #[error("it can't be kept: {0}")]
    NotKept(StateError),
    /// A Tour can't be stored before the state file has a version for it (STO-0003). SVC-0011
    /// takes Tours, and this out.
    #[error("a Tour can't be kept yet")]
    NoToursYet,
}
