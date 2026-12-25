//! The local socket for the Narrator (D-20, D-96).
//!
//! A [`Message`] is one line of JSON, and so is the [`Reply`] to it. There are six messages, and
//! no way to anything else: any program that runs as you can send them.

mod answer;
mod error;
mod message;
mod place;
mod reply;
mod wire;

pub use answer::{
    Answer, Change, ChangedAnswer, FileInStep, FileLines, FileOfStep, FunctionSourceAnswer, Line,
    Mark, PullRequestAnswer, Section, StepAnswer, StepState, StepWithFiles, StepsAnswer, Totals,
};
pub use error::SocketError;
pub use message::Message;
pub use place::{Socket, path_in};
pub use reply::{LINES_LIMIT, Reason, Refusal, Reply, reply_to};
