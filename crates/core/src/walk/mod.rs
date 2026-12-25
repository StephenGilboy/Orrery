//! Where you are in a Pull request, and what you have marked Understood.
//!
//! What happens is a list of [`Event`]s, and a [`Walkthrough`] is what they add up to. A
//! [`Command`] is checked against a Walkthrough and gives the next event (D-49, D-82).

mod command;
mod error;
mod event;
mod state;

pub use command::Command;
pub use error::WalkError;
pub use event::{Event, EventKind, EventTime, OpenedStep, OpenedSteps};
pub use state::{Progress, WalkStep, Walkthrough};
