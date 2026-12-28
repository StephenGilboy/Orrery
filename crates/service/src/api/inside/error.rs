use core_rules::map::BlockId;
use git::repo::RepoError;
use thiserror::Error;

/// Why a Function can't be opened this time.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OpenFunctionError {
    /// No Pull request is open.
    #[error("no Pull request is open")]
    NotOpen,
    /// Neither Commit has such a Function, or its Functions weren't read.
    #[error("neither Commit has a Function {:?}", .0.to_string())]
    UnknownFunction(BlockId),
    /// The system has no thread to parse on right now.
    #[error("there is no thread to parse the File on")]
    NoThread,
    /// The Repository can't be read any more, or something in it is gone.
    #[error(transparent)]
    Repo(#[from] RepoError),
}
