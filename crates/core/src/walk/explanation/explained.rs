use std::collections::BTreeMap;

use super::{EntryError, InputExplanation, StepExplanation};
use crate::inside::{
    Called, CodeText, Compared, ComparedInside, ComparedStep, InnerNumber, Input, InputNumber,
    Leaves, Sides, StepInCommit, each_step,
};
use crate::model::{FunctionId, Side};

/// How many characters of a name have to be given again.
const REPEATED: usize = 100;

/// The Function that an explanation is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explained<'a> {
    /// What it is called in each Commit that has it, also in one where it can't be taken apart.
    pub function: Sides<&'a FunctionId>,
    /// Its steps in both Commits.
    pub inside: &'a ComparedInside,
}

impl<'a> Explained<'a> {
    /// The version that is explained: the head, or the base if the head lacks the Function.
    pub fn side(&self) -> Side {
        match self.function {
            Sides::Base(_) => Side::Base,
            Sides::Head(_) | Sides::Both { .. } => Side::Head,
        }
    }

    /// What the Function is called there.
    pub fn id(&self) -> &'a FunctionId {
        match self.function {
            Sides::Base(id) | Sides::Head(id) | Sides::Both { head: id, .. } => id,
        }
    }

    /// What goes in there, in the order of the code, with the numbers that an explanation has to
    /// give.
    pub fn inputs(&self) -> impl Iterator<Item = (InputNumber, &'a Input)> + use<'a> {
        let side = self.side();
        // The list is in the order of the head. The base is explained only if it stands alone.
        let takes = self.inside.takes.iter().map(Compared::sides);
        let takes = takes.filter_map(move |input| input.on(side));
        (1..).filter_map(InputNumber::new).zip(takes)
    }
}

/// What has to be given as the name of a step or an input: its first 100 characters without white
/// space at their end, or all of it if there are no more.
pub fn name_to_repeat(name: &CodeText) -> &str {
    let name = name.as_str();
    match name.char_indices().nth(REPEATED) {
        Some((end, _)) => name[..end].trim_end(),
        None => name,
    }
}

/// The steps and inputs of the version that is explained, by their numbers.
pub(super) struct Version<'a> {
    side: Side,
    steps: BTreeMap<InnerNumber, (&'a ComparedStep, &'a StepInCommit)>,
    inputs: BTreeMap<InputNumber, &'a Input>,
}

impl<'a> Version<'a> {
    pub fn of(explained: &Explained<'a>) -> Self {
        let side = explained.side();
        let mut steps = BTreeMap::new();
        each_step(&explained.inside.steps, &mut |step| {
            if let Some(own) = step.step.sides().on(side) {
                steps.insert(own.number, (step, own));
            }
        });
        Self {
            side,
            steps,
            inputs: explained.inputs().collect(),
        }
    }

    /// Whether all that is said of this step has its place there. It doesn't ask for the Function
    /// that is called.
    pub fn step(&self, said: &StepExplanation) -> Result<(), EntryError> {
        let step = self.steps.get(&said.number());
        let (step, own) = step.ok_or(EntryError::NoSuchNumber)?;
        if name_to_repeat(&own.name) != said.name() {
            return Err(EntryError::AnotherName);
        }
        let mut ways = step.ways.iter().map(|way| way.leaves.sides().on(self.side));
        if said.ends().is_some() && !ways.any(|leaves| leaves == Some(&Some(Leaves::Call))) {
            return Err(EntryError::NothingEnds);
        }
        if said.holds().is_some() && own.bound_to.is_none() {
            return Err(EntryError::NothingNamed);
        }
        if said.calls().is_some() && own.calls.is_empty() {
            return Err(EntryError::CallsNothing);
        }
        Ok(())
    }

    /// Whether Orrery knows itself which code this step calls.
    pub fn knows_call_of(&self, number: InnerNumber) -> bool {
        let step = self.steps.get(&number);
        let called = step.and_then(|(_, own)| own.called.as_ref());
        match called {
            Some(Called::InFunction | Called::InFile(_)) => true,
            Some(Called::Imported | Called::NotKnown) | None => false,
        }
    }

    /// The same for an input.
    pub fn input(&self, said: &InputExplanation) -> Result<(), EntryError> {
        let input = self.inputs.get(&said.number());
        let input = input.ok_or(EntryError::NoSuchNumber)?;
        let is_same = name_to_repeat(&input.name) == said.name();
        is_same.then_some(()).ok_or(EntryError::AnotherName)
    }
}
