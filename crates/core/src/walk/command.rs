use super::{Event, EventKind, EventTime, Narration, Tour, View, WalkError, Walkthrough};
use crate::steps::StepNumber;

/// What you, or the Narrator, ask for. A Step is named by the number you see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Put the Marker on a Step.
    MoveMarker(StepNumber),
    /// Mark a Step Understood.
    SetUnderstood(StepNumber),
    /// Take that mark away.
    ClearUnderstood(StepNumber),
    /// Explain a Step.
    SetNarration {
        /// The Step.
        step: StepNumber,
        /// What to say.
        text: String,
        /// What the writer calls itself.
        by: String,
    },
    /// Put a Tour in place of the one that is there.
    SetTour {
        /// What it shows, in order.
        views: Vec<View>,
        /// What the writer calls itself.
        by: String,
    },
}

impl Walkthrough {
    /// The event that a command comes to at this time. The state after it is
    /// [`Walkthrough::with`].
    ///
    /// Refuses a Step that doesn't exist, and then a text that [`Narration::new`] refuses,
    /// and Views that [`Tour::new`] refuses.
    pub fn command(&self, command: Command, at: EventTime) -> Result<Event, WalkError> {
        let key = |number| {
            let step = self.step(number).ok_or(WalkError::UnknownStep(number))?;
            Ok(step.key().clone())
        };
        let kind = match command {
            Command::MoveMarker(number) => EventKind::MarkerMoved(key(number)?),
            Command::SetUnderstood(number) => EventKind::UnderstoodSet(key(number)?),
            Command::ClearUnderstood(number) => EventKind::UnderstoodCleared(key(number)?),
            Command::SetNarration { step, text, by } => EventKind::NarrationSet {
                key: key(step)?,
                narration: Narration::new(text, &by)?,
            },
            Command::SetTour { views, by } => EventKind::TourSet(Tour::new(views, &by)?),
        };
        Ok(Event { at, kind })
    }
}
