use thiserror::Error;

use super::{Inside, InsideError};
use crate::model::{QualifiedName, RepoPath};

/// Why a Function can't be opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NotOpened {
    /// The File has no Function of this name.
    #[error("there is no such Function in the File")]
    NoSuchFunction,
    /// The Function is only declared.
    #[error("the Function has no body")]
    NoBody,
    /// The body has a syntax error, or the File is in a language that this Opener doesn't know.
    /// An inside that the Core refused for anything but its size is this too.
    #[error("the Function's body can't be understood")]
    NotUnderstood,
    /// It has more than [`Inside::MOST_STEPS`].
    #[error("the Function has more than {} steps", Inside::MOST_STEPS)]
    TooManySteps,
    /// It has steps deeper than [`Inside::DEEPEST`].
    #[error("the Function has steps more than {} deep", Inside::DEEPEST)]
    TooDeep,
    /// Its steps have more lines of what they use than [`Inside::MOST_USES`], or it takes the
    /// Opener too long to find them (D-173).
    #[error("the Function's steps use more than can be followed")]
    TooMuchUsed,
}

/// The three limits stay what they are. Anything else is a mistake of whoever took the Function
/// apart, and says nothing to whoever opens it (D-125). Log the [`InsideError`] first: this drops
/// which rule was broken.
impl From<InsideError> for NotOpened {
    fn from(error: InsideError) -> Self {
        match error {
            InsideError::TooManySteps => Self::TooManySteps,
            InsideError::TooDeep { .. } => Self::TooDeep,
            InsideError::TooMuchUsed => Self::TooMuchUsed,
            InsideError::EmptyText { .. }
            | InsideError::WaysWithoutDiamond { .. }
            | InsideError::DiamondWithoutWays { .. }
            | InsideError::NumberOutOfOrder { .. }
            | InsideError::UsesWhatIsNotAbove { .. }
            | InsideError::NotUsedInAClosure { .. }
            | InsideError::WrongAboutCalls { .. }
            | InsideError::OutsideFunction { .. }
            | InsideError::CallTwice { .. } => Self::NotUnderstood,
        }
    }
}

/// Takes one Function of a File apart. It reads nothing itself and runs nothing it is given.
pub trait Opener {
    /// The inside of the Function with this name in the File, which an
    /// [`Indexer`](crate::model::Indexer) gave it, or why there is none.
    ///
    /// None if there is no answer this time, because the system has no thread to parse on. That
    /// says nothing about the Function, so it is not to be kept (D-88).
    ///
    /// Stop at the three limits while taking it apart. Steps that are far too deep can't be let go
    /// of in the usual way; [`Inside::new`] can do it, but only once it has them.
    fn open(
        &self,
        path: &RepoPath,
        bytes: &[u8],
        name: &QualifiedName,
    ) -> Option<Result<Inside, NotOpened>>;
}
