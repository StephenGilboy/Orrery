//! Where you are in a Pull request, what you have marked Understood, what was explained, and
//! what the Narrator shows on the map.
//!
//! What happens is a list of [`Event`]s, and a [`Walkthrough`] is what they add up to. A
//! [`Command`] is checked against a Walkthrough and gives the next event (D-49, D-82).
//!
//! The JSON of an event and the text of its [`EventSubject`] are stored and never rebuilt.

mod annotation;
mod command;
mod error;
mod event;
mod explanation;
mod narration;
mod place;
mod state;
mod tour;
mod view;

pub use annotation::{Annotation, AnnotationDraft, AnnotationError, Characters, Lines};
pub use command::Command;
pub use error::WalkError;
pub use event::{Event, EventKind, EventSubject, EventTime, OpenedStep, OpenedSteps};
pub use explanation::{
    CalledFunction, EntryError, Explained, ExplainedStep, ExplanationDraft, ExplanationError,
    ExplanationText, FunctionDraft, FunctionExplanation, Functions, InputDraft, InputExplanation,
    RouteError, StepDraft, StepExplanation, ToldBy, Within, called_function, name_to_repeat,
};
pub use narration::{Narration, NarratorName};
pub use place::{InnerPath, MapPlace};
pub use state::{Progress, WalkStep, Walkthrough};
pub use tour::Tour;
pub use view::{LitUp, View};
