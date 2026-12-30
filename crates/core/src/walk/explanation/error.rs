use std::fmt;

use thiserror::Error;

use super::FunctionExplanation;

/// Why an explanation of a Function is refused. It never holds text that was handed in, because
/// it is logged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ExplanationError {
    /// It says something.
    #[error("there is nothing in it")]
    Nothing,
    /// It has at most [`FunctionExplanation::MOST_STEPS`] lines.
    #[error("it has lines for {steps} steps, and {max} is the most", max = FunctionExplanation::MOST_STEPS)]
    TooManySteps {
        /// How many it has.
        steps: usize,
    },
    /// It is about at most [`FunctionExplanation::MOST_INPUTS`] inputs.
    #[error("it is about {inputs} inputs, and {max} is the most", max = FunctionExplanation::MOST_INPUTS)]
    TooManyInputs {
        /// How many there are.
        inputs: usize,
    },
    /// Its route has at most [`FunctionExplanation::LONGEST_ROUTE`] Functions.
    #[error("its route has {functions} Functions, and {max} is the most", max = FunctionExplanation::LONGEST_ROUTE)]
    RouteTooLong {
        /// How many it has.
        functions: usize,
    },
    /// What it says of a step has its place there. This is the first that hasn't.
    #[error("step {number}: {why}")]
    Step {
        /// The number that was given for the step.
        number: u32,
        /// What is wrong.
        why: EntryError,
    },
    /// The same for an input.
    #[error("input {number}: {why}")]
    Input {
        /// The number that was given for the input.
        number: u32,
        /// What is wrong.
        why: EntryError,
    },
    /// Each Function of the route can lead to the next. This is the first that can't.
    #[error("place {place} of the route: {why}")]
    Route {
        /// Where it stands in the route, counted from 1. The explained Function has the place
        /// behind the last.
        place: usize,
        /// What is wrong.
        why: RouteError,
    },
    /// A stored one is about something that can be a Function.
    #[error("what it is about can't be a Function")]
    NotAFunction,
    /// Every explanation was generated, and its JSON has to say so.
    #[error("it does not say that it was generated")]
    NotGenerated,
}

/// What is wrong with what an explanation says of one step or input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EntryError {
    /// Each step and each input is there once.
    #[error("it is there twice")]
    Twice,
    /// A text has a character that can be seen.
    #[error("`{text}` is empty")]
    Empty {
        /// Which one.
        text: ExplanationText,
    },
    /// A text keeps to [`ExplanationText::limit`].
    #[error("`{text}` has {characters} characters, and {max} is the most", max = text.limit())]
    TooLong {
        /// Which one.
        text: ExplanationText,
        /// How many it has.
        characters: usize,
    },
    /// The version has a step or an input of this number.
    #[error("there is no such number")]
    NoSuchNumber,
    /// It is called what was given, as [`name_to_repeat`](super::name_to_repeat) has it.
    #[error("its name is not the one that was given")]
    AnotherName,
    /// Only a decision with a way that ends the call has `ends`.
    #[error("it has `ends`, and no way of it ends the call")]
    NothingEnds,
    /// Only a step whose value has a name in the code has `holds`.
    #[error("it has `holds`, and its value has no name")]
    NothingNamed,
    /// `calls` has a path and a name that a Function can have.
    #[error("what `calls` names can't be a Function")]
    NotAFunction,
    /// Only a step that calls something has `calls`.
    #[error("it has `calls`, and it calls nothing")]
    CallsNothing,
    /// `calls` is only for a call of which Orrery doesn't know where it leads.
    #[error("it has `calls`, and Orrery knows what it calls")]
    CallIsKnown,
    /// The version has the Function that `calls` names.
    #[error("the Function that `calls` names is not there")]
    NoSuchFunction,
}

/// What is wrong with a Function in the route of an explanation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RouteError {
    /// It has a path and a name that a Function can have.
    #[error("it can't be a Function")]
    NotAFunction,
    /// The route leads to the explained Function and doesn't go through it.
    #[error("it is the explained Function")]
    IsExplained,
    /// The route goes through each Function once.
    #[error("it is in the route already")]
    Twice,
    /// The version has it.
    #[error("there is no such Function")]
    NoSuchFunction,
    /// The name of each but the first, and of the explained one, stands in the text of one before
    /// it.
    #[error("no Function before it in the route has its name in its text")]
    NotNamed,
}

/// One of the texts of an explanation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExplanationText {
    /// What a step does, or what a decision asks.
    Line,
    /// What it means that the call ends.
    Ends,
    /// What a value is.
    Holds,
}

impl ExplanationText {
    /// The most characters it can have, a character being one Unicode scalar value.
    pub const fn limit(self) -> usize {
        match self {
            Self::Line => 160,
            Self::Ends => 100,
            Self::Holds => 60,
        }
    }
}

impl fmt::Display for ExplanationText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Line => "line",
            Self::Ends => "ends",
            Self::Holds => "holds",
        })
    }
}
