use std::collections::BTreeMap;

use super::{EntryError, InputExplanation, StepExplanation};
use crate::inside::{
    Called, CodeText, Compared, ComparedInside, ComparedStep, Giver, InnerNumber, Input,
    InputNumber, Leaves, ListedInput, ListedStep, Sides, Source, StepInCommit, Symbol,
};
use crate::model::{FunctionId, Side};
use crate::world::Presence;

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

/// A step as the explained version has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainedStep<'a> {
    /// The step itself. Its number is the one that an explanation has to give.
    pub own: &'a StepInCommit,
    /// What it does to the data.
    pub symbol: Symbol,
    /// Where it stands. None on the first level.
    pub within: Option<Within>,
    /// The answer and the end of each of its ways, in the order of the code.
    pub ways: Vec<(&'a CodeText, Option<Leaves>)>,
    /// What it uses, inputs first, each by its number in that version.
    pub uses: Vec<Source>,
}

/// Which step another one is inside of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Within {
    /// The number of that step.
    pub step: InnerNumber,
    /// Which of its ways it stands in, counted from 1. None if it is in a closure given to it, or
    /// in its condition or value.
    pub way: Option<usize>,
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

    /// The number that an input of the list of both Commits has there. None if that version lacks
    /// it.
    pub fn number_of(&self, input: ListedInput) -> Option<InputNumber> {
        let mut numbers = self.numbers();
        numbers.find_map(|(listed, own)| (listed == input).then_some(own))
    }

    /// The place in the list of both Commits of each input that is there, and its own number.
    fn numbers(&self) -> impl Iterator<Item = (ListedInput, InputNumber)> + use<'a> {
        let side = self.side();
        let listed = (1..).filter_map(ListedInput::new).zip(&self.inside.takes);
        let there = listed.filter(move |(_, input)| input.sides().on(side).is_some());
        let own = (1..).filter_map(InputNumber::new);
        there.map(|(listed, _)| listed).zip(own)
    }

    /// The steps there, in the order of their numbers.
    pub fn steps(&self) -> Vec<ExplainedStep<'a>> {
        let side = self.side();
        let mut steps = vec![];
        let mut became = BTreeMap::new();
        self.each_step(&mut |listed, step| {
            became.insert(listed, (step.own.number, steps.len()));
            steps.push(step);
        });
        let inputs: BTreeMap<_, _> = self.numbers().collect();
        let elsewhere = match side {
            Side::Base => Presence::OnlyHead,
            Side::Head => Presence::OnlyBase,
        };
        for used in &self.inside.uses {
            if used.presence == elsewhere {
                continue;
            }
            let source = match used.giver {
                Giver::Input(input) => inputs.get(&input).map(|own| Source::Input(*own)),
                Giver::Step(step) => became.get(&step).map(|(own, _)| Source::Step(*own)),
            };
            let user = became
                .get(&used.user)
                .and_then(|(_, at)| steps.get_mut(*at));
            if let (Some(user), Some(source)) = (user, source) {
                user.uses.push(source);
            }
        }
        for step in &mut steps {
            step.uses.sort_unstable();
        }
        steps
    }

    /// Whether there is any. A step of the other version alone is none.
    pub fn has_steps(&self) -> bool {
        let mut steps = self.inside.steps.iter();
        steps.any(|step| step.step.sides().on(self.side()).is_some())
    }

    /// Shows each step without what it uses, with its number in the list of both Commits.
    fn each_step(&self, see: &mut impl FnMut(ListedStep, ExplainedStep<'a>)) {
        each_on(self.side(), &self.inside.steps, None, see);
    }
}

/// These and all in them. It calls itself, and an [`Inside`](crate::inside::Inside) is never too
/// deep for that. Nothing in a step that the version lacks is in that version.
fn each_on<'a>(
    side: Side,
    steps: &'a [ComparedStep],
    within: Option<Within>,
    see: &mut impl FnMut(ListedStep, ExplainedStep<'a>),
) {
    for step in steps {
        let Some(own) = step.step.sides().on(side) else {
            continue;
        };
        let ways = step.ways.iter();
        let ways = ways.filter_map(|way| Some((way, *way.leaves.sides().on(side)?)));
        let shown = ExplainedStep {
            own,
            symbol: step.symbol,
            within,
            ways: ways
                .clone()
                .map(|(way, leaves)| (&way.answer, leaves))
                .collect(),
            uses: vec![],
        };
        see(step.number, shown);
        let step_at = |way| {
            Some(Within {
                step: own.number,
                way,
            })
        };
        each_on(side, &step.inside, step_at(None), see);
        for (number, (way, _)) in (1..).zip(ways) {
            each_on(side, &way.steps, step_at(Some(number)), see);
        }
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
    steps: BTreeMap<InnerNumber, ExplainedStep<'a>>,
    inputs: BTreeMap<InputNumber, &'a Input>,
}

impl<'a> Version<'a> {
    pub fn of(explained: &Explained<'a>) -> Self {
        let mut steps = BTreeMap::new();
        explained.each_step(&mut |_, step| {
            steps.insert(step.own.number, step);
        });
        Self {
            steps,
            inputs: explained.inputs().collect(),
        }
    }

    /// Whether all that is said of this step has its place there. It doesn't ask for the Function
    /// that is called.
    pub fn step(&self, said: &StepExplanation) -> Result<(), EntryError> {
        let step = self.steps.get(&said.number());
        let step = step.ok_or(EntryError::NoSuchNumber)?;
        let own = step.own;
        if name_to_repeat(&own.name) != said.name() {
            return Err(EntryError::AnotherName);
        }
        let mut ends = step.ways.iter().map(|(_, leaves)| *leaves);
        if said.ends().is_some() && !ends.any(|leaves| leaves == Some(Leaves::Call)) {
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
        let called = step.and_then(|step| step.own.called.as_ref());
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
