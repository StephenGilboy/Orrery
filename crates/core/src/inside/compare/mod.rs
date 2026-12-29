//! The insides of one Function in two Commits as one list (D-121, D-160).

mod left_out;
mod matching;
mod moved;
mod sides;
mod steps;
mod uses;

use std::mem;

use super::{Call, CodeText, Input, Inside};
use crate::world::{Changed, Function, Presence};
use uses::Listed;

pub use moved::Written;
pub use sides::{Change, Compared, Sides};
pub use steps::{CanEnd, ComparedStep, ComparedWay, StepInCommit};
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
    let mut steps = steps::compare(base, head, &mut listed);
    listed.complete(&mut steps);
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
    /// Whether this Function changed and nothing that is drawn of it says so (D-176): no sheet, step,
    /// way or line differs, but a left-out call or something else in its text does, or the World
    /// says that its code changed. The World doesn't say it of a test, so there any change counts.
    /// One that only one Commit has hides nothing.
    pub fn hides_a_change(&self, function: &Function) -> bool {
        let is_changed = match function.thing.changed {
            Changed::Nothing => false,
            Changed::NotCode => function.is_test,
            Changed::Code => true,
        };
        function.thing.presence == Presence::InBoth
            && !self.draws_a_difference()
            && (is_changed || self.something_else || self.leaves_out_a_difference())
    }

    /// Whether a sheet, a step, a way, a line or a left-out call differs.
    fn shows_a_difference(&self) -> bool {
        self.draws_a_difference() || self.leaves_out_a_difference()
    }

    /// Whether only one Commit has some left-out call.
    fn leaves_out_a_difference(&self) -> bool {
        let mut left_out = self.left_out.iter();
        left_out.any(|call| !matches!(call, Sides::Both { .. }))
    }

    /// Whether a sheet, a step, a way or a line differs.
    fn draws_a_difference(&self) -> bool {
        let inputs = self.takes.iter().map(Compared::change);
        let sheets = inputs.chain(self.gives.iter().map(Compared::change));
        sheets.into_iter().any(|change| change != Change::Same)
            || self.steps.iter().any(ComparedStep::differs)
            || self.uses.iter().any(|it| it.presence != Presence::InBoth)
    }
}
