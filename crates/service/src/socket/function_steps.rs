//! The answer to `function_steps` (D-210).

use core_rules::inside::{Called, CodeText, Each, Leaves, NotOpened, Source, Symbol};
use core_rules::model::{FunctionId, LineNumber, PullRequestId, QualifiedName};
use core_rules::walk::{
    Explained, ExplainedStep, FunctionExplanation, NarratorName, Within, name_to_repeat,
};
use serde::{Deserialize, Serialize};

use super::message::NamedFunction;
use super::wire;
use crate::api::inside::{Explaining, StepsOfFunction};
use crate::api::queries::Side;

/// The most characters of a text that nobody has to give back.
const LONGEST: usize = 200;

/// The most that is listed of one kind: inputs of a Function, and what a step uses and its ways.
const MOST: usize = 100;

/// The steps of a Function, in the version that an explanation is about.
///
/// Every number is the one that it has in that version. All texts are from the Repository, but for
/// the words of [`StepsOrWhy::NotOpened`] and what `explanation` says of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionStepsAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// Which Function, whole, since it has to be sent back.
    pub function: NamedFunction,
    /// Which version: the head, or the base for a Function that the head lacks.
    #[serde(with = "wire::SideName")]
    pub side: Side,
    /// What is in it.
    pub inside: StepsOrWhy,
    /// What was said about its steps.
    pub explanation: ExplanationOrWhy,
}

/// What was said about the steps of a Function, or why it can't be given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExplanationOrWhy {
    /// Nothing was said.
    #[serde(rename = "none")]
    Missing,
    /// It can't be read any more.
    Unreadable,
    /// Something in it has lost its place, so none of it is given.
    DoesNotFit,
    /// All that it says.
    Whole(Box<ExplanationInSteps>),
}

/// What a program wrote about the steps of a Function. Only the paths and names in `named` are
/// from the Repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExplanationInSteps {
    /// A line for each of some steps, in the order in which they were given.
    pub steps: Vec<SaidOfStep>,
    /// What some inputs are.
    pub inputs: Vec<SaidOfInput>,
    /// How a call gets to the Function: places in `named`, from 1. Empty if it isn't said.
    pub route: Vec<usize>,
    /// The Functions that it names, each once.
    pub named: Vec<NamedFunction>,
    /// What its writer calls itself.
    pub by: Option<NarratorName>,
    /// Whether it was generated, which is always so.
    pub generated: bool,
}

/// What is said of a step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaidOfStep {
    /// The number of the step.
    pub number: u32,
    /// What it does.
    pub line: String,
    /// What it means if the call ends there.
    pub ends: Option<String>,
    /// What its value is.
    pub holds: Option<String>,
    /// The Function that it calls, by its place in `named`, from 1. It is the writer's word: where
    /// Orrery knows one, the step itself says so.
    pub calls: Option<usize>,
}

/// What is said of an input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaidOfInput {
    /// The number of the input.
    pub number: u32,
    /// What it is.
    pub holds: String,
}

/// What is in a Function, or why nobody knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepsOrWhy {
    /// Its steps.
    Opened(FunctionSteps),
    /// Why it can't be taken apart in this version.
    NotOpened(#[serde(with = "wire::NotOpenedName")] NotOpened),
}

/// What goes in, what happens and what comes out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionSteps {
    /// What goes in, in the order of the code. At most 100.
    pub inputs: Vec<InputOfFunction>,
    /// How many more inputs it has.
    pub inputs_left_out: usize,
    /// The Type of what comes out as written, if it is written.
    pub gives: Option<CutText>,
    /// The steps of all levels, in the order of their numbers.
    pub steps: Vec<StepOfFunction>,
}

/// A text from the code, or its first characters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutText {
    /// Without any sign that something is missing.
    pub text: String,
    /// How many characters are missing at its end.
    pub left_out: usize,
}

/// One parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputOfFunction {
    /// Its number, from 1.
    pub number: u32,
    /// Its name or pattern, as an explanation has to give it back (D-201).
    pub name: CutText,
    /// Its Type as written, if it is written.
    pub written_type: Option<CutText>,
}

/// One step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepOfFunction {
    /// Its number, from 1.
    pub number: u32,
    /// Where it stands. None on the first level.
    pub within: Option<WithinStep>,
    /// What it does to the data.
    pub does: WhatItDoes,
    /// What it is called, as an explanation has to give it back (D-201).
    pub name: CutText,
    /// The number of its first line in the File.
    pub first: LineNumber,
    /// The number of its last line.
    pub last: LineNumber,
    /// The name or pattern that its value is bound to, if any.
    pub bound_to: Option<CutText>,
    /// Where a `?` in it may lead, if it has one.
    #[serde(with = "wire::leaves")]
    pub may_leave: Option<Leaves>,
    /// What it uses, inputs first. At most 100.
    pub uses: Vec<UsedByStep>,
    /// How many more things it uses.
    pub uses_left_out: usize,
    /// Where the code is that it calls. None if it calls nothing.
    pub calls: Option<WhatItCalls>,
    /// The ways of a decision, at most 100. Any other step has none.
    pub ways: Vec<WayOfStep>,
    /// How many more ways it has.
    pub ways_left_out: usize,
}

/// What a step does to the data, which is a shape on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhatItDoes {
    /// Goes one of several ways.
    Decision,
    /// Lets some of many through.
    Filter,
    /// Does the same to each, in a call such as `map`.
    ListCall,
    /// Does the same to each, or again and again.
    Loop,
    /// Makes one of many.
    Reduce,
    /// Does something to a value.
    Action,
}

/// Which step another one is inside of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WithinStep {
    /// The number of that step.
    pub step: u32,
    /// Which of its ways, from 1. None if it is in a closure given to it, or in its condition.
    pub way: Option<usize>,
}

/// What gives a step a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsedByStep {
    /// The input with this number.
    Input(u32),
    /// The step with this number.
    Step(u32),
}

/// Where the code is that a step calls, as far as Orrery knows (D-198).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhatItCalls {
    /// In this Function.
    InThisFunction,
    /// In this File: the Function with this name, whole, since it can be asked for by it.
    InThisFile(QualifiedName),
    /// It is brought in from elsewhere.
    Imported,
    /// Nobody knows.
    NotKnown,
}

/// One way that a decision can go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WayOfStep {
    /// The answer that leads here.
    pub answer: CutText,
    /// Where it leads, if it ends by leaving.
    #[serde(with = "wire::leaves")]
    pub leaves: Option<Leaves>,
}

/// The first of these as they are sent, and how many more there are.
fn first<T, S>(all: impl IntoIterator<Item = T>, sent: impl Fn(T) -> S) -> (Vec<S>, usize) {
    let mut all = all.into_iter();
    let listed = all.by_ref().take(MOST).map(sent).collect();
    (listed, all.count())
}

impl FunctionStepsAnswer {
    pub(super) fn of(steps: &StepsOfFunction) -> Self {
        let (side, function) = steps.version();
        Self {
            pull_request: steps.pull_request.clone(),
            function: function.into(),
            side,
            inside: match steps.explained() {
                Ok(explained) => StepsOrWhy::Opened(FunctionSteps::of(&explained)),
                Err(why) => StepsOrWhy::NotOpened(why),
            },
            explanation: match &steps.explanation {
                Explaining::Missing => ExplanationOrWhy::Missing,
                Explaining::Unreadable => ExplanationOrWhy::Unreadable,
                Explaining::DoesNotFit => ExplanationOrWhy::DoesNotFit,
                Explaining::Fits(whole) => {
                    ExplanationOrWhy::Whole(Box::new(ExplanationInSteps::of(whole)))
                }
            },
        }
    }
}

impl ExplanationInSteps {
    fn of(explanation: &FunctionExplanation) -> Self {
        let mut named: Vec<&FunctionId> = vec![];
        let mut place = |function| {
            let known = named.iter().position(|other| *other == function);
            known.unwrap_or_else(|| {
                named.push(function);
                named.len() - 1
            }) + 1
        };
        let steps = explanation.steps().iter().map(|step| SaidOfStep {
            number: step.number().get(),
            line: step.line().to_owned(),
            ends: step.ends().map(str::to_owned),
            holds: step.holds().map(str::to_owned),
            calls: step.calls().map(&mut place),
        });
        let steps = steps.collect();
        let inputs = explanation.inputs().iter().map(|input| SaidOfInput {
            number: input.number().get(),
            holds: input.holds().to_owned(),
        });
        Self {
            steps,
            inputs: inputs.collect(),
            route: explanation.route().iter().map(place).collect(),
            named: named.into_iter().map(Into::into).collect(),
            by: explanation.by().cloned(),
            generated: explanation.is_generated(),
        }
    }
}

impl FunctionSteps {
    fn of(explained: &Explained<'_>) -> Self {
        let (inputs, inputs_left_out) =
            first(explained.inputs(), |(number, input)| InputOfFunction {
                number: number.get(),
                name: CutText::to_repeat(&input.name),
                written_type: input.written_type.as_ref().map(CutText::of),
            });
        let gives = explained.inside.gives.as_ref();
        let gives = gives.and_then(|gives| gives.sides().on(explained.side()));
        Self {
            inputs,
            inputs_left_out,
            gives: gives.map(CutText::of),
            steps: explained.steps().iter().map(StepOfFunction::of).collect(),
        }
    }
}

impl StepOfFunction {
    fn of(step: &ExplainedStep<'_>) -> Self {
        let own = step.own;
        let calls = own.called.as_ref().map(WhatItCalls::of);
        // Of a decision, a loop or a list call Orrery says nothing (D-198).
        let not_known = (!own.calls.is_empty()).then_some(WhatItCalls::NotKnown);
        let (uses, uses_left_out) = first(&step.uses, UsedByStep::of);
        let (ways, ways_left_out) = first(&step.ways, |(answer, leaves)| WayOfStep {
            answer: CutText::of(answer),
            leaves: *leaves,
        });
        Self {
            number: own.number.get(),
            within: step.within.map(WithinStep::of),
            does: WhatItDoes::of(step.symbol),
            name: CutText::to_repeat(&own.name),
            first: own.lines.first(),
            last: own.lines.last(),
            bound_to: own.bound_to.as_ref().map(CutText::of),
            may_leave: own.may_leave,
            uses,
            uses_left_out,
            calls: calls.or(not_known),
            ways,
            ways_left_out,
        }
    }
}

impl WhatItDoes {
    fn of(symbol: Symbol) -> Self {
        match symbol {
            Symbol::Diamond => Self::Decision,
            Symbol::Funnel => Self::Filter,
            Symbol::Hexagon(Each::ListCall) => Self::ListCall,
            Symbol::Hexagon(Each::Loop) => Self::Loop,
            Symbol::Wedge => Self::Reduce,
            Symbol::Cube => Self::Action,
        }
    }
}

impl WithinStep {
    fn of(Within { step, way }: Within) -> Self {
        Self {
            step: step.get(),
            way,
        }
    }
}

impl UsedByStep {
    fn of(source: &Source) -> Self {
        match source {
            Source::Input(number) => Self::Input(number.get()),
            Source::Step(number) => Self::Step(number.get()),
        }
    }
}

impl WhatItCalls {
    fn of(called: &Called) -> Self {
        match called {
            Called::InFunction => Self::InThisFunction,
            Called::InFile(name) => Self::InThisFile(name.clone()),
            Called::Imported => Self::Imported,
            Called::NotKnown => Self::NotKnown,
        }
    }
}

impl CutText {
    fn of(text: &CodeText) -> Self {
        let text = text.as_str();
        let end = text.char_indices().nth(LONGEST);
        Self::first(text, end.map_or(text.len(), |(end, _)| end))
    }

    fn to_repeat(name: &CodeText) -> Self {
        Self::first(name.as_str(), name_to_repeat(name).len())
    }

    /// The text up to this byte, where a character ends.
    fn first(text: &str, end: usize) -> Self {
        let (text, rest) = text.split_at(end);
        Self {
            text: text.to_owned(),
            left_out: rest.chars().count(),
        }
    }
}
