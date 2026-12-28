//! The insides of one Function in two Commits as one list (D-121, D-160).

mod left_out;
mod matching;
mod sides;
mod steps;
mod uses;

use std::mem;

use super::{Call, CodeText, Input, Inside};
use crate::world::Presence;
use uses::Listed;

pub use sides::{Change, Compared, Sides};
pub use steps::{ComparedStep, ComparedWay, StepInCommit};
pub use uses::{Giver, Use};

/// A Function before and after: one list, with what each Commit has of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparedInside {
    /// What goes in, matched by name and in the order of the head. One with another Type has
    /// changed.
    pub takes: Vec<Compared<Input>>,
    /// The Type of what comes out, if one of the two has it written.
    pub gives: Option<Compared<CodeText>>,
    /// The steps of the first level, in the order of the head. One that only the base has stands
    /// behind the one that it stood behind there. The same goes for all levels.
    pub steps: Vec<ComparedStep>,
    /// The lines of what is used, by the step that uses something, then by what gives it.
    pub uses: Vec<Use>,
    /// The calls that belong to no step, in the order of the head. One that is in both can stand
    /// somewhere else in each (D-160).
    pub left_out: Vec<Sides<Call>>,
    /// Whether the two differ in something that nothing else here shows, such as a constant that
    /// is given back, or the order of what goes in.
    pub something_else: bool,
}

/// Matches a Function in the base with the same one in the head: its steps level by level, what
/// goes in and out, the lines of what is used, and the calls that were left out (D-121).
/// A Function that only one Commit has is all in that one.
pub fn compare(function: Sides<Inside>) -> ComparedInside {
    let mut parts = function.map(|inside| inside.0);
    let other_text = matches!(&parts, Sides::Both { base, head } if base.text != head.text);

    let mut listed = Listed::new();
    let (base, head) = parts.take(|parts| mem::take(&mut parts.takes));
    let takes = listed.inputs(base, head);
    let (base, head) = parts.take(|parts| parts.gives.take());
    let gives = Sides::of(base, head).map(|gives| Compared::new(gives, CodeText::eq));
    let (base, head) = parts.take(|parts| mem::take(&mut parts.steps));
    let steps = steps::compare(base, head, &mut listed);
    let (base, head) = parts.take(|parts| mem::take(&mut parts.left_out));

    let mut compared = ComparedInside {
        takes,
        gives,
        steps,
        uses: listed.uses(),
        left_out: left_out::compare(base, head),
        something_else: false,
    };
    let differs = other_text || listed.inputs_moved;
    compared.something_else = differs && !compared.shows_a_difference();
    compared
}

impl ComparedInside {
    /// Whether a sheet, a step, a way, a line or a left-out call differs.
    fn shows_a_difference(&self) -> bool {
        let inputs = self.takes.iter().map(Compared::change);
        let sheets = inputs.chain(self.gives.iter().map(Compared::change));
        let mut left_out = self.left_out.iter();
        sheets.into_iter().any(|change| change != Change::Same)
            || self.steps.iter().any(ComparedStep::differs)
            || self.uses.iter().any(|it| it.presence != Presence::InBoth)
            || left_out.any(|call| !matches!(call, Sides::Both { .. }))
    }
}
