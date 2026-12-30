//! What the Narrator said about the steps of an opened Function (D-210, D-211).

use std::sync::Arc;

use core_rules::inside::{ComparedStep, NotOpened, Sides};
use core_rules::model::{FunctionId, Side};
use core_rules::walk::{CalledFunction, Explained, FunctionExplanation, called_function};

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaidOfFunction {
    /// The Function that has the steps of each Commit. For a moved one that of the base is the one
    /// that it came from.
    names: Sides<FunctionId>,
    explanation: Explaining,
}

impl SaidOfFunction {
    /// `function` is what it is called in each Commit that has it itself.
    pub(super) fn of(
        function: Sides<FunctionId>,
        opened: &OpenedFunction,
        compared_with: Option<&ComparedWith>,
        state: &PullRequestState,
    ) -> Self {
        let explanation = state.explaining(&function, opened);
        let names = match (function, compared_with) {
            (Sides::Head(head), Some(old)) => Sides::Both {
                base: (*old.function).clone(),
                head,
            },
            (function, _) => function,
        };
        Self { names, explanation }
    }

    /// What the Narrator said about its steps. The route is in there too.
    pub fn explanation(&self) -> &Explaining {
        &self.explanation
    }

    /// Which Function one of its steps calls in this Commit, and who says so. None if nobody does,
    /// and if that is in the Function itself.
    pub fn called<'a>(&'a self, step: &'a ComparedStep, side: Side) -> Option<CalledFunction<'a>> {
        let of = match side {
            Side::Base => self.names.base(),
            Side::Head => self.names.head(),
        };
        let said = match &self.explanation {
            Explaining::Fits(said) => Some(&**said),
            Explaining::Missing | Explaining::Unreadable | Explaining::DoesNotFit => None,
        };
        called_function(step, side, of?, said)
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
