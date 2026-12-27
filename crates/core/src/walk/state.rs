use super::{Event, EventKind, EventTime, Narration, OpenedSteps, Tour};
use crate::model::{StepContents, StepKey};
use crate::steps::StepNumber;

/// A Step of a Walkthrough, with what was said about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkStep {
    number: StepNumber,
    key: StepKey,
    contents: StepContents,
    understood: bool,
    narration: Option<Narration>,
}

impl WalkStep {
    /// Its place in Reading order.
    pub fn number(&self) -> StepNumber {
        self.number
    }

    /// What names it for as long as marks are stored.
    pub fn key(&self) -> &StepKey {
        &self.key
    }

    /// What it holds.
    pub fn contents(&self) -> &StepContents {
        &self.contents
    }

    /// Whether you marked it Understood, holding what it holds now.
    pub fn understood(&self) -> bool {
        self.understood
    }

    /// The newest explanation of what it holds now.
    pub fn narration(&self) -> Option<&Narration> {
        self.narration.as_ref()
    }
}

/// How far you are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// How many Steps you marked Understood.
    pub understood: usize,
    /// How many Steps there are.
    pub steps: usize,
}

/// Where you are in a Pull request, what you have marked, what was explained and the Tour: what
/// its events add up to.
///
/// Two are equal if all of that is. The times of the events are no part of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Walkthrough {
    steps: Vec<WalkStep>,
    marker: StepNumber,
    tour: Option<Tour>,
}

impl Walkthrough {
    /// What the events add up to, in the order they were added. None if the Pull request was
    /// never opened; what comes before its first Opened counts for nothing.
    ///
    /// Any list has an answer. An event for a Step that isn't there gives no mark and no
    /// Narration, and a Marker moved to one is on Step 1 (D-82).
    pub fn fold<'a>(events: impl IntoIterator<Item = &'a Event>) -> Option<Self> {
        events.into_iter().fold(None, |walk: Option<Self>, event| {
            match (walk, &event.kind) {
                (Some(walk), _) => Some(walk.after(event)),
                (None, EventKind::Opened(steps)) => Some(Self::opened(steps)),
                (None, _) => None,
            }
        })
    }

    /// The state once the Pull request is opened with these Steps, after these events. With it
    /// comes the event to add, or none if these are the Steps it was open with.
    pub fn open<'a>(
        events: impl IntoIterator<Item = &'a Event>,
        steps: &OpenedSteps,
        at: EventTime,
    ) -> (Self, Option<Event>) {
        let before = Self::fold(events);
        if let Some(walk) = before.as_ref().filter(|walk| walk.has_steps(steps)) {
            return (walk.clone(), None);
        }
        let kind = EventKind::Opened(steps.clone());
        let now = before.map_or_else(|| Self::opened(steps), |walk| walk.reopened(steps));
        (now, Some(Event { at, kind }))
    }

    /// The state after one more event.
    pub fn with(&self, event: &Event) -> Self {
        self.clone().after(event)
    }

    /// The Steps, in order.
    pub fn steps(&self) -> &[WalkStep] {
        &self.steps
    }

    /// The Step with this number, if there is one.
    pub fn step(&self, number: StepNumber) -> Option<&WalkStep> {
        self.steps.iter().find(|step| step.number == number)
    }

    /// The number of the Step you are on.
    pub fn marker(&self) -> StepNumber {
        self.marker
    }

    /// The newest Tour, if one was ever set. It stays when the Pull request is opened with other
    /// Steps.
    pub fn tour(&self) -> Option<&Tour> {
        self.tour.as_ref()
    }

    /// How many of the Steps are Understood.
    pub fn progress(&self) -> Progress {
        Progress {
            understood: self.steps.iter().filter(|step| step.understood).count(),
            steps: self.steps.len(),
        }
    }

    /// Whether these are its Steps: the same keys in the same order, with the same contents. If
    /// they are, opening the Pull request again adds no event.
    pub fn has_steps(&self, steps: &OpenedSteps) -> bool {
        let mine = self.steps.iter().map(|step| (&step.key, &step.contents));
        let theirs = steps.as_slice().iter();
        mine.eq(theirs.map(|step| (&step.key, &step.contents)))
    }

    fn opened(steps: &OpenedSteps) -> Self {
        let numbers = (1..).filter_map(StepNumber::new);
        let steps = numbers
            .zip(steps.as_slice())
            .map(|(number, step)| WalkStep {
                number,
                key: step.key.clone(),
                contents: step.contents.clone(),
                understood: false,
                narration: None,
            });
        Self {
            steps: steps.collect(),
            marker: StepNumber::FIRST,
            tour: None,
        }
    }

    fn after(mut self, event: &Event) -> Self {
        match &event.kind {
            EventKind::Opened(steps) => return self.reopened(steps),
            EventKind::MarkerMoved(key) => self.marker = self.place_of(key),
            EventKind::UnderstoodSet(key) => self.change(key, |step| step.understood = true),
            EventKind::UnderstoodCleared(key) => self.change(key, |step| step.understood = false),
            EventKind::NarrationSet { key, narration } => {
                self.change(key, |step| step.narration = Some(narration.clone()));
            }
            EventKind::TourSet(tour) => self.tour = Some(tour.clone()),
        }
        self
    }

    /// What was said about a Step goes on only if the Step holds the same as before. The Marker
    /// is only a position, so it stays on its Step whatever that holds (D-49). A Tour is about no
    /// Step, so it stays too (D-142).
    fn reopened(&self, steps: &OpenedSteps) -> Self {
        let mut next = Self::opened(steps);
        next.tour = self.tour.clone();
        for step in &mut next.steps {
            let before = self.steps.iter().find(|one| one.key == step.key);
            if let Some(before) = before.filter(|one| one.contents == step.contents) {
                step.understood = before.understood;
                step.narration = before.narration.clone();
            }
        }
        if let Some(on) = self.step(self.marker) {
            next.marker = next.place_of(&on.key);
        }
        next
    }

    /// The number of the Step with this key, or of the first one if it isn't there.
    fn place_of(&self, key: &StepKey) -> StepNumber {
        let step = self.steps.iter().find(|step| step.key == *key);
        step.map_or(StepNumber::FIRST, |step| step.number)
    }

    /// Changes the Step with this key, or nothing if it isn't there.
    fn change(&mut self, key: &StepKey, change: impl FnOnce(&mut WalkStep)) {
        if let Some(step) = self.steps.iter_mut().find(|step| step.key == *key) {
            change(step);
        }
    }
}
