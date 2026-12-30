//! What the Narrator writes about the steps of a Function (D-185, D-201).

mod called;
mod entry;
mod error;
mod explained;
mod look;
mod stored;
mod word;

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::NarratorName;
use crate::inside::{InnerNumber, InputNumber};
use crate::model::{FunctionId, Side};
use explained::Version;
use look::{InVersion, Look};
use stored::StoredExplanation;

pub use called::{CalledFunction, ToldBy, called_function};
pub use entry::{FunctionDraft, InputDraft, InputExplanation, StepDraft, StepExplanation};
pub use error::{EntryError, ExplanationError, ExplanationText, RouteError};
pub use explained::{Explained, ExplainedStep, Within, name_to_repeat};
pub use look::Functions;

/// The explanation of a Function's steps in plain language: a line for each of some steps, what
/// some values are, which Functions some steps call and how a call gets here. It was always
/// generated, and says so.
///
/// Its texts can hold anything, and are shown as typed. They are never logged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "StoredExplanation", into = "StoredExplanation")]
pub struct FunctionExplanation {
    function: FunctionId,
    side: Side,
    steps: Vec<StepExplanation>,
    inputs: Vec<InputExplanation>,
    route: Vec<FunctionId>,
    by: Option<NarratorName>,
}

/// An explanation as somebody hands it in, with nothing checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExplanationDraft {
    /// What it says of steps, in any order.
    pub steps: Vec<StepDraft>,
    /// What it says of inputs, in any order.
    pub inputs: Vec<InputDraft>,
    /// How a call gets to the Function: from where it enters to the last before this one. Empty if
    /// nothing is said about that.
    pub route: Vec<FunctionDraft>,
}

impl FunctionExplanation {
    /// The most steps it can have a line for.
    pub const MOST_STEPS: usize = 40;

    /// The most inputs it can be about.
    pub const MOST_INPUTS: usize = 20;

    /// The most Functions that its route can have.
    pub const LONGEST_ROUTE: usize = 8;

    /// Keeps the texts and their order as they are. `by` is what the writer calls itself; see
    /// [`NarratorName::new`].
    ///
    /// Refuses the first thing that is wrong and takes nothing then, so a line never stands at
    /// another step than the one it was written for. The order is that of D-201.
    pub fn new<F: Functions>(
        draft: ExplanationDraft,
        by: &str,
        of: &Explained<'_>,
        functions: &F,
    ) -> Result<Self, F::Error> {
        let mut look = InVersion {
            version: Version::of(of),
            functions,
            texts: vec![],
        };
        let (function, by) = (of.id().clone(), NarratorName::new(by));
        Self::written(draft, function, of.side(), by, &mut look)
    }

    /// Whether all that it says still has its place in this Function, and the Functions that it
    /// names are there: a later Orrery can count the steps or name a Function in another way.
    ///
    /// It asks for no text, and not whether Orrery has learned what a step calls (D-201).
    /// `has` says whether the explained version has a Function.
    pub fn fits(&self, of: &Explained<'_>, has: impl Fn(&FunctionId) -> bool) -> bool {
        let version = Version::of(of);
        let called = self.steps.iter().filter_map(StepExplanation::calls);
        let mut named = called.chain(&self.route);
        self.function == *of.id()
            && self.side == of.side()
            && self.steps.iter().all(|step| version.step(step).is_ok())
            && self.inputs.iter().all(|input| version.input(input).is_ok())
            && named.all(has)
    }

    /// Looks at the form of each part, and has it looked at right after that, before the next
    /// one.
    fn written<L: Look>(
        draft: ExplanationDraft,
        function: FunctionId,
        side: Side,
        by: Option<NarratorName>,
        look: &mut L,
    ) -> Result<Self, L::Error> {
        let ExplanationDraft {
            steps,
            inputs,
            route,
        } = draft;
        if steps.is_empty() && inputs.is_empty() && route.is_empty() {
            return Err(ExplanationError::Nothing.into());
        }
        if steps.len() > Self::MOST_STEPS {
            let steps = steps.len();
            return Err(ExplanationError::TooManySteps { steps }.into());
        }
        if inputs.len() > Self::MOST_INPUTS {
            let inputs = inputs.len();
            return Err(ExplanationError::TooManyInputs { inputs }.into());
        }
        if route.len() > Self::LONGEST_ROUTE {
            let functions = route.len();
            return Err(ExplanationError::RouteTooLong { functions }.into());
        }
        let mut seen = BTreeSet::new();
        let steps = steps.into_iter().map(|draft| {
            let number = draft.number;
            let step = once(&mut seen, number).and_then(|()| StepExplanation::new(draft));
            let step = step.and_then(|step| look.step(&step).map(|()| step));
            step.map_err(|why| ExplanationError::Step { number, why })
        });
        let steps = steps.collect::<Result<_, ExplanationError>>()?;
        let mut seen = BTreeSet::new();
        let inputs = inputs.into_iter().map(|draft| {
            let number = draft.number;
            let input = once(&mut seen, number).and_then(|()| InputExplanation::new(draft));
            let input = input.and_then(|input| look.input(&input).map(|()| input));
            input.map_err(|why| ExplanationError::Input { number, why })
        });
        let inputs = inputs.collect::<Result<_, ExplanationError>>()?;
        let route = Self::route_to(&function, route, look)?;
        Ok(Self {
            function,
            side,
            steps,
            inputs,
            route,
            by,
        })
    }

    /// The route to this Function, one after the other, and then whether it leads there.
    fn route_to<L: Look>(
        explained: &FunctionId,
        drafts: Vec<FunctionDraft>,
        look: &mut L,
    ) -> Result<Vec<FunctionId>, L::Error> {
        let mut route: Vec<FunctionId> = vec![];
        for draft in drafts {
            let place = route.len() + 1;
            let refused = |why| ExplanationError::Route { place, why };
            let function = draft.id().ok_or(refused(RouteError::NotAFunction))?;
            if function == *explained {
                return Err(refused(RouteError::IsExplained).into());
            }
            if route.contains(&function) {
                return Err(refused(RouteError::Twice).into());
            }
            look.next(&function)?.map_err(refused)?;
            route.push(function);
        }
        if !route.is_empty() {
            let place = route.len() + 1;
            let refused = |why| ExplanationError::Route { place, why };
            look.end(explained).map_err(refused)?;
        }
        Ok(route)
    }

    /// The Function it is about, as the explained version has it.
    pub fn function(&self) -> &FunctionId {
        &self.function
    }

    /// Which version it is about: the head, or the base for a Function that the head lacks.
    pub fn side(&self) -> Side {
        self.side
    }

    /// What it says of steps, in the order given.
    pub fn steps(&self) -> &[StepExplanation] {
        &self.steps
    }

    /// What it says of inputs, in the order given.
    pub fn inputs(&self) -> &[InputExplanation] {
        &self.inputs
    }

    /// What it says of the step with this number in the explained version.
    pub fn step(&self, number: InnerNumber) -> Option<&StepExplanation> {
        self.steps.iter().find(|step| step.number() == number)
    }

    /// What it says of the input with this number there.
    pub fn input(&self, number: InputNumber) -> Option<&InputExplanation> {
        self.inputs.iter().find(|input| input.number() == number)
    }

    /// How a call gets to the Function, from where it enters to the last before this one. Each is
    /// there, but only the writer says that these are the calls. Empty if it doesn't say.
    pub fn route(&self) -> &[FunctionId] {
        &self.route
    }

    /// Who wrote it. None if they gave no name that can be seen.
    pub fn by(&self) -> Option<&NarratorName> {
        self.by.as_ref()
    }

    /// The flag to show beside it. There is no explanation without it.
    pub const fn is_generated(&self) -> bool {
        true
    }
}

fn once(seen: &mut BTreeSet<u32>, number: u32) -> Result<(), EntryError> {
    let is_new = seen.insert(number);
    is_new.then_some(()).ok_or(EntryError::Twice)
}
