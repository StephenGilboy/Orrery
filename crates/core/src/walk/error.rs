use thiserror::Error;

use crate::model::StepKey;
use crate::steps::StepNumber;

/// Why a command or an event is refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WalkError {
    /// The Pull request has no Step with this number.
    #[error("there is no Step {0}")]
    UnknownStep(StepNumber),
    /// A Pull request that is opened has at least one Step.
    #[error("a Pull request is opened with no Steps")]
    NoSteps,
    /// A key names one Step.
    #[error("the Step {0} is there twice")]
    StepTwice(StepKey),
}
