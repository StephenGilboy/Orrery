use git::commits::CommitError;
use thiserror::Error;

/// Why Commits can't be listed, or none is found.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CommitsError {
    /// No Repository is open to look in.
    #[error("no Repository is open")]
    NoRepository,
    /// It starts with `#`, and what follows is not the number of a pull request.
    #[error("{0:?} is not # and the number of a pull request")]
    NotANumber(String),
    /// What git says.
    #[error(transparent)]
    Commit(#[from] CommitError),
}
