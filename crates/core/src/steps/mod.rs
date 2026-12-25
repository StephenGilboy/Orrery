//! Steps, in Reading order.
//!
//! Whoever has read every Step has read the whole Diff: a list that leaves something out, or has
//! it twice, is refused (D-15, D-81).

mod check;
mod error;
mod number;

pub use check::refuse_unless_whole;
pub use error::StepsError;
pub use number::StepNumber;
