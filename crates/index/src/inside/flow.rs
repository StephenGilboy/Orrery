//! What a value was read from (D-172).
//!
//! A flow is a list of what was read in one place. It can have other flows in it, and these can be
//! long and deep, so they are gone through only once a step asks.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use core_rules::inside::{InnerNumber, InputNumber, Inside, NotOpened, Source};

use super::steps::StepAt;

/// How often it is looked at what something was read from, for all steps together (D-173).
pub(super) const MOST_MOVES: usize = 20_000_000;

/// A flow, by its place in [`Flows::flows`].
pub(super) type FlowAt = usize;

/// A step that something is read for, by its place in [`Flows::later`]. It may not be made yet.
pub(super) type LaterAt = usize;

/// One thing that was read.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Origin {
    /// What goes in.
    Input(InputNumber),
    /// What a step gives.
    Step(StepAt),
    /// The same, for a step that may not be made yet.
    Later(LaterAt),
    /// All that is in another flow.
    Flow(FlowAt),
    /// A value that a part of this step gave to a name, such as its condition. For all that is read
    /// for the step it is what is in the flow. The step itself has that from the part.
    Held(StepAt, FlowAt),
    /// What a closure named, and the step that it is given to.
    InClosure(LaterAt, FlowAt),
}

/// What a search looks for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Search {
    All,
    /// Only what the step names itself, and not what its closures do.
    Itself,
}

struct Later {
    /// None for good if it turns out to be no step.
    step: Option<StepAt>,
    /// What that one is read for itself.
    around: Option<LaterAt>,
}

/// All flows of a Function.
#[derive(Default)]
pub(super) struct Flows {
    flows: Vec<Vec<Origin>>,
    later: Vec<Later>,
}

impl Flows {
    /// A new one with nothing in it.
    pub(super) fn flow(&mut self) -> FlowAt {
        self.flows.push(vec![]);
        self.flows.len() - 1
    }

    /// A new one with this in it.
    pub(super) fn flow_of(&mut self, origin: Origin) -> FlowAt {
        self.flows.push(vec![origin]);
        self.flows.len() - 1
    }

    pub(super) fn add(&mut self, to: FlowAt, origin: Origin) {
        if self.flows[to].last() != Some(&origin) {
            self.flows[to].push(origin);
        }
    }

    pub(super) fn later(&mut self, step: Option<StepAt>, around: Option<LaterAt>) -> LaterAt {
        self.later.push(Later { step, around });
        self.later.len() - 1
    }

    /// Now it is known which step that is.
    pub(super) fn is_step(&mut self, later: LaterAt, step: StepAt) {
        self.later[later].step = Some(step);
    }

    /// What the step at `later` is read for itself.
    pub(super) fn around(&self, later: LaterAt) -> Option<LaterAt> {
        self.later[later].around
    }
}

/// Finds for one step after the other what it uses.
pub(super) struct Finder<'a> {
    flows: &'a Flows,
    /// The numbers of each step and of all in it.
    numbers: &'a [RangeInclusive<InnerNumber>],
    /// For each flow the last search that came through it.
    seen: Vec<usize>,
    searches: usize,
    moves: usize,
    found: usize,
}

impl<'a> Finder<'a> {
    /// So many moves were made already.
    pub(super) fn new(
        flows: &'a Flows,
        numbers: &'a [RangeInclusive<InnerNumber>],
        moves: usize,
    ) -> Self {
        Self {
            flows,
            numbers,
            seen: vec![0; flows.flows.len()],
            searches: 0,
            moves,
            found: 0,
        }
    }

    /// All that the step at this place uses, which has this flow and is read for that step.
    pub(super) fn sources(
        &mut self,
        step: StepAt,
        uses: FlowAt,
        read_for: Option<LaterAt>,
    ) -> Result<BTreeSet<Source>, NotOpened> {
        let sources = self.search(Search::All, step, uses, read_for)?;
        self.found += sources.len();
        Ok(sources)
    }

    /// What of that only the closures of the step name (D-180).
    pub(super) fn only_in_closures(
        &mut self,
        all: &BTreeSet<Source>,
        step: StepAt,
        uses: FlowAt,
        read_for: Option<LaterAt>,
    ) -> Result<BTreeSet<Source>, NotOpened> {
        let itself = self.search(Search::Itself, step, uses, read_for)?;
        Ok(all.difference(&itself).copied().collect())
    }

    fn search(
        &mut self,
        search: Search,
        step: StepAt,
        uses: FlowAt,
        read_for: Option<LaterAt>,
    ) -> Result<BTreeSet<Source>, NotOpened> {
        self.searches += 1;
        let mut sources = BTreeSet::new();
        let mut waiting = vec![uses];
        while let Some(flow) = waiting.pop() {
            for origin in &self.flows.flows[flow] {
                self.moves += 1;
                if self.moves > MOST_MOVES {
                    return Err(NotOpened::TooMuchUsed);
                }
                let other = match *origin {
                    Origin::Flow(flow) => {
                        self.go_to(flow, &mut waiting);
                        continue;
                    }
                    Origin::InClosure(taker, flow) => {
                        let is_own = self.flows.later[taker].step == Some(step);
                        if search == Search::All || !is_own {
                            self.go_to(flow, &mut waiting);
                        }
                        continue;
                    }
                    Origin::Held(holder, flow) if self.is_read_for(read_for, holder) => {
                        self.go_to(flow, &mut waiting);
                        continue;
                    }
                    Origin::Input(input) => {
                        sources.insert(Source::Input(input));
                        continue;
                    }
                    Origin::Step(other) | Origin::Held(other, _) => Some(other),
                    Origin::Later(later) => self.flows.later[later].step,
                };
                if let Some(other) = other
                    && !self.stands_below(step, read_for, other)
                {
                    sources.insert(Source::Step(*self.numbers[other].start()));
                }
            }
            if search == Search::All && self.found + sources.len() > Inside::MOST_USES {
                return Err(NotOpened::TooMuchUsed);
            }
        }
        Ok(sources)
    }

    /// This flow comes next, unless the search came through it.
    fn go_to(&mut self, flow: FlowAt, waiting: &mut Vec<FlowAt>) {
        if self.seen[flow] != self.searches {
            self.seen[flow] = self.searches;
            waiting.push(flow);
        }
    }

    /// Whether a step that is read for this one is read for that other one.
    fn is_read_for(&mut self, mut read_for: Option<LaterAt>, other: StepAt) -> bool {
        while let Some(later) = read_for {
            self.moves += 1;
            let later = &self.flows.later[later];
            if later.step == Some(other) {
                return true;
            }
            read_for = later.around;
        }
        false
    }

    /// Whether the other one was read before this one and still has a higher number: it is this
    /// one or in it, or it is what this one was read for or in that. Any other with a higher
    /// number is a mistake, which the Core refuses.
    fn stands_below(&mut self, step: StepAt, mut read_for: Option<LaterAt>, other: StepAt) -> bool {
        let own = &self.numbers[step];
        let other = self.numbers[other].start();
        if other < own.start() {
            return false;
        }
        if own.contains(other) {
            return true;
        }
        while let Some(later) = read_for {
            self.moves += 1;
            let later = &self.flows.later[later];
            if later
                .step
                .is_some_and(|it| self.numbers[it].contains(other))
            {
                return true;
            }
            read_for = later.around;
        }
        false
    }
}
