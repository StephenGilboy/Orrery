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
