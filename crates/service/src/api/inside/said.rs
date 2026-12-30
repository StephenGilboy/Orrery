//! What the Narrator said about the steps of an opened Function (D-210, D-211).

use std::sync::Arc;

use core_rules::inside::{ComparedStep, ListedInput, NotOpened, Sides};
use core_rules::model::{FunctionId, PullRequestId, Side};
use core_rules::walk::{
    CalledFunction, Explained, FunctionExplanation, InputExplanation, NarratorName,
    StepExplanation, called_function,
};

use super::{ComparedWith, OpenedFunction};
use crate::api::{KeptExplanation, PullRequestState};

/// What the Narrator said about the steps of a Function, if that can still be shown at them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Explaining {
    /// Nothing.
    Missing,
    /// Something that can't be read any more.
    Unreadable,
    /// Something whose place is gone, or whose Function can't be taken apart now.
    DoesNotFit,
    /// This.
    Fits(Arc<FunctionExplanation>),
}

/// What is said of an opened Function beside its steps: its explanation, and which Functions its
/// steps call.
#[derive(Debug, Clone, PartialEq)]
pub struct SaidOfFunction {
    pull_request: PullRequestId,
    /// What it is called in each Commit that has it itself.
    function: Sides<FunctionId>,
    /// Its steps, which it shares with who was given them.
    opened: Arc<OpenedFunction>,
    /// For a moved one the Function that the steps of the base are of.
    compared_with: Option<Arc<ComparedWith>>,
    /// What the state had of it.
    entry: Option<KeptExplanation>,
    explanation: Explaining,
}

impl SaidOfFunction {
    /// What this state has of it. `function` is what it is called in each Commit that has it
    /// itself, and the rest is as it was opened.
    pub fn of(
        function: Sides<FunctionId>,
        opened: Arc<OpenedFunction>,
        compared_with: Option<Arc<ComparedWith>>,
        state: &PullRequestState,
    ) -> Self {
        Self {
            pull_request: state.id().clone(),
            entry: state.explanations.get(version(&function).1).cloned(),
            explanation: state.explaining(&function, &opened),
            function,
            opened,
            compared_with,
        }
    }

    /// Whether nothing was said of it since, up to this state of its Pull request. It compares
    /// addresses, so it can be asked in each frame.
    pub fn is_as_in(&self, state: &PullRequestState) -> bool {
        let newest = state.explanations.get(version(&self.function).1);
        match (&self.entry, newest) {
            (None, None) => true,
            (Some(KeptExplanation::Unreadable), Some(KeptExplanation::Unreadable)) => true,
            (Some(KeptExplanation::Whole(one)), Some(KeptExplanation::Whole(newest))) => {
                Arc::ptr_eq(one, newest)
            }
            _ => false,
        }
    }

    /// The same Function with what is said of it in this state. None if that is of another Pull
    /// request. Nothing is read for it, but for a large File it takes longer than a frame.
    pub fn again(&self, state: &PullRequestState) -> Option<Self> {
        let Self {
            pull_request,
            function,
            opened,
            compared_with,
            ..
        } = self;
        (pull_request == state.id()).then(|| {
            let (opened, compared_with) = (opened.clone(), compared_with.clone());
            Self::of(function.clone(), opened, compared_with, state)
        })
    }

    /// What the Narrator said about its steps. The route is in there too.
    pub fn explanation(&self) -> &Explaining {
        &self.explanation
    }

    /// Which Function one of its steps calls in this Commit, and who says so. None if nobody does,
    /// and if that is in the Function itself.
    pub fn called<'a>(&'a self, step: &'a ComparedStep, side: Side) -> Option<CalledFunction<'a>> {
        let of = match side {
            Side::Base => {
                let old = self.compared_with.as_ref().map(|old| &*old.function);
                old.or(self.function.base())
            }
            Side::Head => self.function.head(),
        };
        called_function(step, side, of?, self.fitting())
    }

    /// The version that an explanation of it is about: the head, or the base if the head lacks it.
    pub fn side(&self) -> Side {
        version(&self.function).0
    }

    /// Whether there is an explanation of it that fits.
    pub fn has_an_explanation(&self) -> bool {
        self.fitting().is_some()
    }

    /// Whether Claude can say anything of it: only of a Function with a step in the version that
    /// an explanation is about, if that could be taken apart.
    pub fn can_be_explained(&self) -> bool {
        explained(&self.function, &self.opened).is_ok_and(|explained| explained.has_steps())
    }

    /// How a call gets to it in this Commit, from where it enters to the last before this one. Empty
    /// if nothing is said of that, and in the other version than the explained one.
    pub fn route(&self, side: Side) -> &[FunctionId] {
        let said = self.fitting().filter(|said| said.side() == side);
        said.map_or(&[], FunctionExplanation::route)
    }

    /// Who wrote what is said. None if that has no name, and if nothing fits.
    pub fn by(&self) -> Option<&NarratorName> {
        self.fitting()?.by()
    }

    /// What is said of one of its steps in this Commit, which is nothing in the other version than
    /// the explained one.
    pub fn of_step(&self, step: &ComparedStep, side: Side) -> Option<&StepExplanation> {
        let said = self.fitting().filter(|said| said.side() == side)?;
        said.step(step.step.sides().on(side)?.number)
    }

    /// The same of what goes in, by its number in the list of both Commits.
    pub fn of_input(&self, input: ListedInput, side: Side) -> Option<&InputExplanation> {
        let said = self.fitting().filter(|said| said.side() == side)?;
        let explained = explained(&self.function, &self.opened).ok()?;
        said.input(explained.number_of(input)?)
    }

    fn fitting(&self) -> Option<&FunctionExplanation> {
        match &self.explanation {
            Explaining::Fits(said) => Some(said),
            Explaining::Missing | Explaining::Unreadable | Explaining::DoesNotFit => None,
        }
    }
}

impl PullRequestState {
    /// What was said about this version of a Function. It looks each step up that has a line, and
    /// reads no File.
    pub fn explanation_of(&self, explained: &Explained<'_>) -> Explaining {
        self.explanation_at(explained.id(), Some(explained))
    }

    /// The same for one that may not be taken apart in the explained version. `function` is what
    /// it is called in each Commit that has it itself.
    pub(super) fn explaining(
        &self,
        function: &Sides<FunctionId>,
        opened: &OpenedFunction,
    ) -> Explaining {
        let explained = explained(function, opened).ok();
        self.explanation_at(version(function).1, explained.as_ref())
    }

    fn explanation_at(&self, id: &FunctionId, explained: Option<&Explained<'_>>) -> Explaining {
        let whole = match self.explanations.get(id) {
            None => return Explaining::Missing,
            Some(KeptExplanation::Unreadable) => return Explaining::Unreadable,
            Some(KeptExplanation::Whole(whole)) => whole,
        };
        let fits = explained.is_some_and(|explained| {
            let snapshot = self.snapshot(explained.side());
            whole.fits(explained, |named| snapshot.function(named).is_some())
        });
        if fits {
            Explaining::Fits(Arc::clone(whole))
        } else {
            Explaining::DoesNotFit
        }
    }
}

/// The version that is explained, or why it can't be taken apart. If the head has the Function and
/// only the base can be, its steps are not those that an explanation would be about.
pub(super) fn explained<'a>(
    function: &'a Sides<FunctionId>,
    opened: &'a OpenedFunction,
) -> Result<Explained<'a>, NotOpened> {
    let function = match function {
        Sides::Base(id) => Sides::Base(id),
        Sides::Head(id) => Sides::Head(id),
        Sides::Both { base, head } => Sides::Both { base, head },
    };
    let explained = |inside| Explained { function, inside };
    match opened {
        OpenedFunction::Whole(inside) => Ok(explained(&inside.list)),
        OpenedFunction::InPart {
            missing: Side::Base,
            inside,
            ..
        } => Ok(explained(&inside.list)),
        OpenedFunction::InPart {
            missing: Side::Head,
            reason,
            ..
        } => Err(*reason),
        OpenedFunction::Refused(Sides::Base(why) | Sides::Head(why)) => Err(*why),
        OpenedFunction::Refused(Sides::Both { head, .. }) => Err(*head),
    }
}

/// The version that an explanation is about, and what the Function is called there.
pub(super) fn version(function: &Sides<FunctionId>) -> (Side, &FunctionId) {
    match function {
        Sides::Base(id) => (Side::Base, id),
        Sides::Head(id) | Sides::Both { head: id, .. } => (Side::Head, id),
    }
}
