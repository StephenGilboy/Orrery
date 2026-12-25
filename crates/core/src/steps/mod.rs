//! Steps, in Reading order.
//!
//! [`steps_of`] sorts the Files of a Diff into them: the code of each Package, then the tests, then
//! the paper trail.
//!
//! Whoever has read every Step has read the whole Diff: a list that leaves something out, or has
//! it twice, is refused (D-15, D-81).

mod check;
mod error;
mod list;
mod number;

pub use check::refuse_unless_whole;
pub use error::StepsError;
pub use list::{ChangedFile, Step, Steps, steps_of};
pub use number::StepNumber;
