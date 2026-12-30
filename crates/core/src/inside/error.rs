use thiserror::Error;

use super::{InnerNumber, Inside, Place, Source};
use crate::model::LineNumber;

/// Why an inside of a Function can't be right. It names lines and numbers, and holds no text from
/// the File, so it can be logged.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InsideError {
    /// A name, an answer or a Type is there and has no text.
    #[error("a name, an answer or a Type on line {} is empty", line.get())]
    EmptyText {
        /// The line of the step or the call, or the Function's first for what goes in or comes
        /// out.
        line: LineNumber,
    },
    /// Only a diamond has ways.
    #[error("the step on line {} has ways and is no diamond", line.get())]
    WaysWithoutDiamond {
        /// The step's first line.
        line: LineNumber,
    },
    /// A diamond has at least one way.
    #[error("the diamond on line {} has no way", line.get())]
    DiamondWithoutWays {
        /// The step's first line.
        line: LineNumber,
    },
    /// The numbers go from 1 through all levels.
    #[error("the step on line {} has the number {number} and not {expected}", line.get())]
    NumberOutOfOrder {
        /// The step's first line.
        line: LineNumber,
        /// The number it was given.
        number: InnerNumber,
        /// The number of its place in the order.
        expected: u32,
    },
    /// A step uses what goes in and what the steps above it gave.
    #[error("the step on line {} uses {used}, which is not above it", line.get())]
    UsesWhatIsNotAbove {
        /// The step's first line.
        line: LineNumber,
        /// What it uses.
        used: Source,
    },
    /// What only the closures of a step use is a part of what it uses.
    #[error("the step on line {} has {used} in a closure and doesn't use it", line.get())]
    NotUsedInAClosure {
        /// The step's first line.
        line: LineNumber,
        /// What a closure of it uses.
        used: Source,
    },
    /// Only a cube with a call says where that leads, and with several calls that nobody knows
    /// (D-198). With one it can't say something else than the call itself (D-213).
    #[error("the step on line {} can't say that of where its calls lead", line.get())]
    WrongAboutCalls {
        /// The step's first line.
        line: LineNumber,
    },
    /// A step or a call has a line that is not one of the Function's.
    #[error("the step or call on line {} lies outside the Function", line.get())]
    OutsideFunction {
        /// The line of the call, or the first of the step.
        line: LineNumber,
    },
    /// Each call belongs to one step or is left out.
    #[error("the call on line {} after {} bytes is there twice", place.line.get(), place.column.get())]
    CallTwice {
        /// Where the call stands.
        place: Place,
    },
    /// There are more than [`Inside::MOST_STEPS`].
    #[error("there are more than {} steps", Inside::MOST_STEPS)]
    TooManySteps,
    /// There are more than [`Inside::MOST_USES`].
    #[error(
        "the steps have more than {} lines of what they use",
        Inside::MOST_USES
    )]
    TooMuchUsed,
    /// There are steps deeper than [`Inside::DEEPEST`].
    #[error("the step on line {} is more than {} deep", line.get(), Inside::DEEPEST)]
    TooDeep {
        /// The first line of the first step that is too deep.
        line: LineNumber,
    },
}
