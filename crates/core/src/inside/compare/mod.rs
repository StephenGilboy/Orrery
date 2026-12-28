//! The insides of one Function in two Commits as one list (D-121, D-160).

mod matching;
mod sides;
mod steps;

use std::mem;

use super::{Inside, ListedStep};

pub use sides::{Change, Compared, Sides};
pub use steps::{ComparedStep, ComparedWay, StepInCommit};

/// A Function before and after: one list, with what each Commit has of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparedInside {
    /// The steps of the first level, in the order of the head. One that only the base has stands
    /// behind the one that it stood behind there. The same goes for all levels.
    pub steps: Vec<ComparedStep>,
}

/// Matches the steps of a Function in the base with those in the head, level by level (D-121).
/// A Function that only one Commit has is all in that one.
pub fn compare(mut function: Sides<Inside>) -> ComparedInside {
    let mut next = ListedStep::FIRST;
    let (base, head) = function.take(|inside| mem::take(&mut inside.0.steps));
    ComparedInside {
        steps: steps::compare(base, head, &mut next),
    }
}
