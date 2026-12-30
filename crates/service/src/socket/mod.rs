//! The local socket for the Narrator (D-20, D-96).
//!
//! A [`Message`] is one line of JSON, and so is the [`Reply`] to it. There are eight messages, and
//! no way to anything else: any program that runs as you can send them.

mod answer;
mod error;
mod function_steps;
mod lines;
mod message;
mod place;
mod reply;
mod serve;
mod wire;

pub use answer::{
    AnnotationInStep, Answer, Change, ChangedAnswer, ExplainedAnswer, FileInStep, FileLines,
    FileOfStep, FunctionSourceAnswer, Line, Mark, NarrationInStep, PartOfLine, PullRequestAnswer,
    Section, StepAnswer, StepState, StepWithFiles, StepsAnswer, Totals,
};
pub use error::SocketError;
pub use function_steps::{
    CutText, ExplanationInSteps, ExplanationOrWhy, FunctionSteps, FunctionStepsAnswer,
    InputOfFunction, SaidOfInput, SaidOfStep, StepOfFunction, StepsOrWhy, UsedByStep, WayOfStep,
    WhatItCalls, WhatItDoes, WithinStep,
};
pub use lines::LINE_LIMIT;
pub use message::{AnyFunction, Message, NamedFunction, NewAnnotation, NewInputLine, NewStepLine};
pub use place::{Socket, path_in};
pub use reply::{Entry, LINES_LIMIT, Reason, Refusal, Reply, reply_to};
pub use serve::{CONNECTIONS, Serving};
