use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::{Narration, Tour, WalkError};
use crate::model::{StepContents, StepKey};
use crate::steps::Steps;

/// When something happened, in milliseconds since the start of 1970, UTC. The Core reads no
/// clock, so the caller says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// When. It is kept, and counts for nothing in the state.
    pub at: EventTime,
    /// What.
    pub kind: EventKind,
}

impl Event {
    /// What it is the newest word on. It replaces every earlier event of its Pull request with
    /// the same subject: the state is the same without them (D-50, D-82).
    ///
    /// None for an Opened, which is always kept. It is what clears a mark whose Step changed.
    pub fn subject(&self) -> Option<EventSubject> {
        match &self.kind {
            EventKind::Opened(_) => None,
            EventKind::MarkerMoved(_) => Some(EventSubject::Marker),
            EventKind::UnderstoodSet(key) | EventKind::UnderstoodCleared(key) => {
                Some(EventSubject::Understood(key.clone()))
            }
            EventKind::NarrationSet { key, .. } => Some(EventSubject::Narration(key.clone())),
            EventKind::TourSet(_) => Some(EventSubject::Tour),
        }
    }

    /// Whether it may count though it can't be stored. Only for the Marker, which is a position:
    /// a mark, a Narration or a Tour that is shown has to be there after a restart too (D-92).
    pub fn may_go_unkept(&self) -> bool {
        matches!(self.kind, EventKind::MarkerMoved(_))
    }
}

/// What an event settles. Its text is stored beside the event and never changes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EventSubject {
    /// Where the Marker is.
    Marker,
    /// Whether a Step is Understood.
    Understood(StepKey),
    /// How a Step is explained.
    Narration(StepKey),
    /// Which Tour there is.
    Tour,
}

impl fmt::Display for EventSubject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Marker => f.write_str("marker"),
            Self::Understood(key) => write!(f, "understood:{key}"),
            Self::Narration(key) => write!(f, "narration:{key}"),
            Self::Tour => f.write_str("tour"),
        }
    }
}

/// What happened. A Step is named by its key, because its number can change (D-49).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
    /// A Tour was put in place of the one before it.
    TourSet(Tour),
}

/// A Step as it was when its Pull request was opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenedStep {
    /// What names it.
    pub key: StepKey,
    /// What it held. A mark counts only while the Step holds exactly this.
    pub contents: StepContents,
}

/// The Steps a Pull request was opened with, in Reading order. There is at least one, and no key
/// is there twice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<OpenedStep>", into = "Vec<OpenedStep>")]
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

impl TryFrom<Vec<OpenedStep>> for OpenedSteps {
    type Error = WalkError;

    fn try_from(steps: Vec<OpenedStep>) -> Result<Self, WalkError> {
        Self::new(steps)
    }
}

impl From<OpenedSteps> for Vec<OpenedStep> {
    fn from(steps: OpenedSteps) -> Self {
        steps.0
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
