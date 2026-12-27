//! What of the current Step is folded, for the map: whole things, and not each change (D-158).

use std::collections::BTreeSet;
use std::sync::Arc;

use service::api::{PullRequestState, StepNumber};
use service::world::{BlockId, folded_things};

/// The things that are grey on the map, and what they were worked out from.
pub(super) struct Folded {
    step: StepNumber,
    changes: BTreeSet<BlockId>,
    things: Arc<BTreeSet<BlockId>>,
}

impl Folded {
    pub(super) fn of(state: &PullRequestState, changes: &BTreeSet<BlockId>) -> Self {
        let marker = state.walkthrough.marker();
        let mut steps = state.opened.steps.as_slice().iter();
        let step = steps.find(|step| step.number() == marker);
        let things = step.map(|step| folded_things(&state.opened.world, step, changes));
        Self {
            step: marker,
            changes: changes.clone(),
            things: Arc::new(things.unwrap_or_default()),
        }
    }

    /// Whether they are the same for this Step and these folded changes, so that a Pull request
    /// with thousands of Functions isn't gone through in each frame.
    pub(super) fn is_of(&self, state: &PullRequestState, changes: &BTreeSet<BlockId>) -> bool {
        self.step == state.walkthrough.marker() && self.changes == *changes
    }

    pub(super) fn things(&self) -> Arc<BTreeSet<BlockId>> {
        self.things.clone()
    }
}
