use core_rules::change::lines::LinesError;
use core_rules::map::BlockId;
use core_rules::model::FunctionId;
use core_rules::steps::StepNumber;
use git::commits::CommitError;
use git::repo::RepoError;
use thiserror::Error;

use super::Side;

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

/// Why something of the open Pull request can't be read.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReadError {
    /// No Pull request is open.
    #[error("no Pull request is open")]
    NotOpen,
    /// The Pull request has no Step with this number.
    #[error("there is no Step {0}")]
    UnknownStep(StepNumber),
    /// The Step has no change that was to be hidden.
    #[error("{0} is no change of the Step")]
    UnknownChange(BlockId),
    /// This Commit has no such Function, or its Functions weren't read. The words don't repeat what
    /// was sent (D-210).
    #[error("the {side} has no Function with this name in a File at this path")]
    UnknownFunction {
        /// Where it was looked for.
        side: Side,
        /// What was asked for.
        function: FunctionId,
    },
    /// The Repository can't be read any more, or something in it is gone.
    #[error(transparent)]
    Repo(#[from] RepoError),
    /// The Core refuses the texts of a File. No Repository is known that brings it.
    #[error(transparent)]
    Lines(#[from] LinesError),
}
