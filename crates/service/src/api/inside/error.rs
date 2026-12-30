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

/// Why there are no steps for whoever asked over the socket.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StepsError {
    /// Neither Commit has it under this path, or the head has it under another. The words don't
    /// repeat what was sent (D-210).
    #[error("neither Commit has a Function with this name in a File at this path")]
    UnknownFunction,
    /// No map is open in the window, or it is of another Pull request than the open one.
    #[error("the map of no Function is open in the window")]
    NoOpenMap,
    /// Somebody else's was read for all the time that one waits.
    #[error("another Function is still being read")]
    StillReading,
    /// It can't be opened this time.
    #[error(transparent)]
    Open(#[from] OpenFunctionError),
}
