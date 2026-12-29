//! What the Narrator writes about the steps of a Function (D-185, D-201).

mod entry;
mod error;
mod explained;
mod stored;

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::NarratorName;
use crate::model::{FunctionId, Side};
use explained::Version;
use stored::StoredExplanation;

pub use entry::{InputDraft, InputExplanation, StepDraft, StepExplanation};
pub use error::{EntryError, ExplanationError, ExplanationText};
pub use explained::{Explained, name_to_repeat};

/// The explanation of a Function's steps in plain language: a line for each of some steps, and
/// what some values are. It was always generated, and says so.
///
/// Its texts can hold anything, and are shown as typed. They are never logged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "StoredExplanation", into = "StoredExplanation")]
pub struct FunctionExplanation {
    function: FunctionId,
    side: Side,
    steps: Vec<StepExplanation>,
    inputs: Vec<InputExplanation>,
    by: Option<NarratorName>,
}

/// An explanation as somebody hands it in, with nothing checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExplanationDraft {
    /// What it says of steps, in any order.
    pub steps: Vec<StepDraft>,
    /// What it says of inputs, in any order.
    pub inputs: Vec<InputDraft>,
}

impl FunctionExplanation {
    /// The most steps it can have a line for.
    pub const MOST_STEPS: usize = 40;

    /// The most inputs it can be about.
    pub const MOST_INPUTS: usize = 20;

    /// Keeps the texts and their order as they are. `by` is what the writer calls itself; see
    /// [`NarratorName::new`].
    ///
    /// Refuses the first thing that is wrong and takes nothing then, so a line never stands at
    /// another step than the one it was written for. The order is that of D-201.
    pub fn new(
        draft: ExplanationDraft,
        by: &str,
        of: &Explained<'_>,
    ) -> Result<Self, ExplanationError> {
        let version = Version::of(of);
        let (function, by) = (of.id().clone(), NarratorName::new(by));
        Self::written(draft, function, of.side(), by, |entry| match entry {
            Entry::Step(step) => version.step(step),
            Entry::Input(input) => version.input(input),
        })
    }

    /// Whether all that it says still has its place in this Function: a later Orrery can count the
    /// steps in another way.
    pub fn fits(&self, of: &Explained<'_>) -> bool {
        let version = Version::of(of);
        self.function == *of.id()
            && self.side == of.side()
            && self.steps.iter().all(|step| version.step(step).is_ok())
            && self.inputs.iter().all(|input| version.input(input).is_ok())
    }

    /// Looks at the form of each line and input, and has it looked at right after that, before
    /// the next one.
    fn written(
        draft: ExplanationDraft,
        function: FunctionId,
        side: Side,
        by: Option<NarratorName>,
        look: impl Fn(Entry<'_>) -> Result<(), EntryError>,
    ) -> Result<Self, ExplanationError> {
        let ExplanationDraft { steps, inputs } = draft;
        if steps.is_empty() && inputs.is_empty() {
            return Err(ExplanationError::Nothing);
        }
        if steps.len() > Self::MOST_STEPS {
            let steps = steps.len();
            return Err(ExplanationError::TooManySteps { steps });
        }
        if inputs.len() > Self::MOST_INPUTS {
            let inputs = inputs.len();
            return Err(ExplanationError::TooManyInputs { inputs });
        }
        let mut seen = BTreeSet::new();
        let steps = steps.into_iter().map(|draft| {
            let number = draft.number;
            let step = once(&mut seen, number).and_then(|()| StepExplanation::new(draft));
            let step = step.and_then(|step| look(Entry::Step(&step)).map(|()| step));
            step.map_err(|why| ExplanationError::Step { number, why })
        });
        let steps = steps.collect::<Result<_, _>>()?;
        let mut seen = BTreeSet::new();
        let inputs = inputs.into_iter().map(|draft| {
            let number = draft.number;
            let input = once(&mut seen, number).and_then(|()| InputExplanation::new(draft));
            let input = input.and_then(|input| look(Entry::Input(&input)).map(|()| input));
            input.map_err(|why| ExplanationError::Input { number, why })
        });
        Ok(Self {
            function,
            side,
            steps,
            inputs: inputs.collect::<Result<_, _>>()?,
            by,
        })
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

    /// Who wrote it. None if they gave no name that can be seen.
    pub fn by(&self) -> Option<&NarratorName> {
        self.by.as_ref()
    }

    /// The flag to show beside it. There is no explanation without it.
    pub const fn is_generated(&self) -> bool {
        true
    }
}

/// A part of an explanation whose form is right.
enum Entry<'a> {
    Step(&'a StepExplanation),
    Input(&'a InputExplanation),
}

fn once(seen: &mut BTreeSet<u32>, number: u32) -> Result<(), EntryError> {
    let is_new = seen.insert(number);
    is_new.then_some(()).ok_or(EntryError::Twice)
}
