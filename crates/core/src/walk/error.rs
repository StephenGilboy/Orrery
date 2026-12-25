use thiserror::Error;

use super::Narration;
use crate::model::StepKey;
use crate::steps::StepNumber;

/// Why a command or an event is refused. It never holds the text of a Narration, because it is
/// logged.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WalkError {
    /// The Pull request has no Step with this number.
    #[error("there is no Step {0}")]
    UnknownStep(StepNumber),
    /// Narration has a character that can be seen.
    #[error("the Narration is empty")]
    EmptyNarration,
    /// Narration has at most [`Narration::LIMIT`] characters.
    #[error("the Narration has {characters} characters, and {max} is the most", max = Narration::LIMIT)]
    NarrationTooLong {
        /// How many it has.
        characters: usize,
    },
    /// Every Narration was generated, and its JSON has to say so.
    #[error("a Narration does not say that it was generated")]
    NotGenerated,
    /// A stored name is one that [`NarratorName::new`](super::NarratorName::new) leaves as it is.
    #[error("it is not the name of a Narrator")]
    NotANarratorName,
    /// A Pull request that is opened has at least one Step.
    #[error("a Pull request is opened with no Steps")]
    NoSteps,
    /// A key names one Step.
    #[error("the Step {0} is there twice")]
    StepTwice(StepKey),
}
