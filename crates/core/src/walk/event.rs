use std::collections::BTreeSet;

use super::{Narration, WalkError};
use crate::model::{StepContents, StepKey};
use crate::steps::Steps;

/// When something happened, in milliseconds since the start of 1970, UTC. The Core reads no
/// clock, so the caller says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventTime(i64);

impl EventTime {
    /// A time before 1970 is negative.
    pub const fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    /// The milliseconds.
    pub const fn millis(self) -> i64 {
        self.0
    }
}

/// One thing that happened in the Walkthrough of a Pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// When. It is kept, and counts for nothing in the state.
    pub at: EventTime,
    /// What.
    pub kind: EventKind,
}

/// What happened. A Step is named by its key, because its number can change (D-49).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    /// The Pull request was opened with these Steps.
    Opened(OpenedSteps),
    /// The Marker was put on a Step.
    MarkerMoved(StepKey),
    /// You marked a Step Understood.
    UnderstoodSet(StepKey),
    /// You took that mark away.
    UnderstoodCleared(StepKey),
    /// A Step was explained.
    NarrationSet {
        /// The Step.
        key: StepKey,
        /// What was said.
        narration: Narration,
    },
}

/// A Step as it was when its Pull request was opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedStep {
    /// What names it.
    pub key: StepKey,
    /// What it held. A mark counts only while the Step holds exactly this.
    pub contents: StepContents,
}

/// The Steps a Pull request was opened with, in Reading order. There is at least one, and no key
/// is there twice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedSteps(Vec<OpenedStep>);

impl OpenedSteps {
    /// Keeps the order. Refuses an empty list, and a key that is there twice.
    pub fn new(steps: Vec<OpenedStep>) -> Result<Self, WalkError> {
        if steps.is_empty() {
            return Err(WalkError::NoSteps);
        }
        let mut seen = BTreeSet::new();
        if let Some(twice) = steps.iter().find(|step| !seen.insert(&step.key)) {
            return Err(WalkError::StepTwice(twice.key.clone()));
        }
        Ok(Self(steps))
    }

    /// The Steps, in order.
    pub fn as_slice(&self) -> &[OpenedStep] {
        &self.0
    }
}

/// [`Steps`] are never empty and have each key once, so there is nothing to refuse.
impl From<&Steps> for OpenedSteps {
    fn from(steps: &Steps) -> Self {
        let steps = steps.as_slice().iter().map(|step| OpenedStep {
            key: step.key().clone(),
            contents: step.contents().clone(),
        });
        Self(steps.collect())
    }
}
