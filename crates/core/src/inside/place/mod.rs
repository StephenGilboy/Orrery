//! Where the steps inside a Function stand (D-122, D-137, D-161, D-174).

mod floor;
mod lines;
mod signs;

use std::iter;
use std::num::NonZeroU32;

use super::{
    Change, CodeText, Compared, ComparedInside, ComparedStep, ComparedWay, Leaves, ListedStep,
};
use crate::inside::Symbol;
use crate::walk::InnerPath;
use crate::world::{Place, Rectangle};
use lines::Hidden;

pub use lines::{End, Line};

/// How many bands a diamond's floor has at most. With more, the last says how many ways it stands
/// for.
const MOST_BANDS: usize = 8;
/// How many of the things that go in have a place at most. With more, none would ever be deep
/// enough to be seen (D-174).
const MOST_INPUTS: usize = 500;

/// An open Function with everything in its place, from both Commits together, so that nothing
/// moves between before and after. Names and texts are in the [`ComparedInside`] it was made from.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedInside {
    /// What goes in, in the order of the list: the first is number 1 there. Only the first 500 of
    /// the list have a place.
    pub takes: Vec<Sheet>,
    /// What comes out, if its Type is written in one of the two.
    pub gives: Option<Sheet>,
    /// The steps on the Function's own floor, in the order of the list.
    pub steps: Vec<PlacedStep>,
    /// The lines of what is used, by their end and then by their start. Those from what goes in
    /// without a place aren't there.
    pub lines: Vec<Line>,
    /// Whether the two Commits differ in something that nothing on the floors shows, such as a
    /// constant that is given back.
    pub something_else: bool,
}

/// What goes in or comes out, on the Function's own floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    /// Where it stands.
    pub place: Place,
    /// What became of it.
    pub change: Change,
}

/// A step in its place.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedStep {
    /// What names it in this Function whenever the same two Commits are opened. Without its last
    /// number it is the id of the step that this one is inside of, or, if there is none left, of
    /// the Function.
    pub id: InnerPath,
    /// Its number in the list.
    pub number: ListedStep,
    /// What it does to the data.
    pub symbol: Symbol,
    /// Where it stands on the floor of what it is in, whichever Commit is shown.
    pub place: Place,
    /// What became of it, whatever became of those inside it.
    pub change: Change,
    /// Whether both Commits have it and something inside it came, went or changed.
    pub changed_inside: bool,
    /// What shows when it is open. None if there is nothing in it to go to.
    pub floor: Option<StepFloor>,
}

/// The floor in a step, 100 by 60 in units of its own like every other.
#[derive(Debug, Clone, PartialEq)]
pub enum StepFloor {
    /// The steps of the closures given to it, or of what a loop does.
    Steps(Vec<PlacedStep>),
    /// What a diamond has, from the back to the front.
    Bands(Vec<Band>),
}

/// A piece of a diamond's floor, as wide as that is.
#[derive(Debug, Clone, PartialEq)]
pub struct Band {
    /// What it is for.
    pub kind: BandKind,
    /// All of it.
    pub rectangle: Rectangle,
    /// Its left end, where it says what it is for.
    pub answer: Rectangle,
    /// Its steps, on the diamond's floor. It can have none.
    pub steps: Vec<PlacedStep>,
}

/// What a band is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BandKind {
    /// The steps of the condition or value, before the diamond decides.
    Asked,
    /// One way.
    Way {
        /// The answer that leads here.
        answer: CodeText,
        /// What it leaves, if it ends by leaving, in each Commit that has it.
        leaves: Compared<Option<Leaves>>,
    },
    /// The ways that have no band. Their steps have no place.
    More {
        /// How many there are, in both Commits together.
        ways: NonZeroU32,
        /// Whether one of them, a step in one, or a line to or from such a step came, went or
        /// changed.
        changed: bool,
    },
}

/// Gives everything inside a Function its place.
pub fn place_inside(list: &ComparedInside) -> PlacedInside {
    let sheet = |(place, change)| Sheet { place, change };
    let inputs = list.takes.len().min(MOST_INPUTS);
    let takes = floor::inputs(inputs).zip(list.takes.iter().map(Compared::change));
    let gives = floor::output().zip(list.gives.as_ref().map(Compared::change));
    let hidden = Hidden::of(list);
    let steps = on_level(
        &list.steps,
        floor::BETWEEN_SHEETS,
        &mut Ids::in_step(None),
        &hidden,
    );
    PlacedInside {
        takes: takes.map(sheet).collect(),
        gives: gives.map(sheet),
        steps,
        lines: hidden.lines(&list.uses, inputs),
        something_else: list.something_else,
    }
}

impl ComparedInside {
    /// The step with this id, also if it has no place. None if there is no such step.
    pub fn step_at(&self, id: &InnerPath) -> Option<&ComparedStep> {
        let mut at = positions(id);
        let first = self.steps.get(at.next()?)?;
        at.try_fold(first, |step, at| {
            let of_ways = step.ways.iter().flat_map(|way| &way.steps);
            step.inside.iter().chain(of_ways).nth(at)
        })
    }
}

impl PlacedInside {
    /// The step with this id. None if there is no such step, or if it is in a way without a band.
    pub fn step_at(&self, id: &InnerPath) -> Option<&PlacedStep> {
        let mut at = positions(id);
        let first = self.steps.get(at.next()?)?;
        at.try_fold(first, |step, at| match step.floor.as_ref()? {
            StepFloor::Steps(steps) => steps.get(at),
            // The steps without a place are the last ones, so the others count as in the list.
            StepFloor::Bands(bands) => bands.iter().flat_map(|band| &band.steps).nth(at),
        })
    }
}

/// How many steps stand before the one that each number names.
fn positions(id: &InnerPath) -> impl Iterator<Item = usize> {
    id.numbers().iter().map(|number| number.get() as usize - 1)
}

/// The ways of a step that have a band of their own, and those that one band stands for.
fn shared_out(step: &ComparedStep) -> (&[ComparedWay], &[ComparedWay]) {
    let for_ways = MOST_BANDS - usize::from(!step.inside.is_empty());
    let shown = match step.ways.len() {
        all if all <= for_ways => all,
        _ => for_ways - 1,
    };
    step.ways.split_at(shown)
}

/// Counts the steps right inside one step, or those of the first level.
struct Ids<'a> {
    outer: Option<&'a InnerPath>,
    next: NonZeroU32,
}

impl<'a> Ids<'a> {
    fn in_step(outer: Option<&'a InnerPath>) -> Self {
        Self {
            outer,
            next: NonZeroU32::MIN,
        }
    }

    fn next(&mut self) -> InnerPath {
        let id = InnerPath::below(self.outer, self.next);
        self.next = self.next.saturating_add(1);
        id
    }
}

/// Places steps in rows, each with all that is inside it. It calls itself, and an
/// [`Inside`](super::Inside) is never too deep for that.
fn on_level(
    steps: &[ComparedStep],
    on: Rectangle,
    ids: &mut Ids<'_>,
    hidden: &Hidden,
) -> Vec<PlacedStep> {
    let places = floor::in_rows(steps.iter().map(|step| step.symbol), on);
    let placed = steps.iter().zip(places).map(|(step, place)| {
        let id = ids.next();
        PlacedStep {
            floor: floor_in(step, &id, hidden),
            id,
            number: step.number,
            symbol: step.symbol,
            place,
            change: step.step.change(),
            changed_inside: step.changed_inside,
        }
    });
    placed.collect()
}

fn floor_in(step: &ComparedStep, id: &InnerPath, hidden: &Hidden) -> Option<StepFloor> {
    let has_steps = !step.inside.is_empty() || step.ways.iter().any(|way| !way.steps.is_empty());
    // Without a step, ways are only worth going to for what became of them (D-161).
    if !has_steps && !step.changed_inside {
        return None;
    }
    let mut ids = Ids::in_step(Some(id));
    if step.symbol != Symbol::Diamond {
        let steps = on_level(&step.inside, floor::WHOLE_FLOOR, &mut ids, hidden);
        return Some(StepFloor::Steps(steps));
    }

    let asked = (!step.inside.is_empty()).then_some((BandKind::Asked, step.inside.as_slice()));
    let (shown, others) = shared_out(step);
    let ways = shown.iter().map(|way| {
        let kind = BandKind::Way {
            answer: way.answer.clone(),
            leaves: way.leaves.clone(),
        };
        (kind, way.steps.as_slice())
    });
    let more = u32::try_from(others.len()).ok().and_then(NonZeroU32::new);
    let more = more.map(|ways| {
        let changed =
            others.iter().any(ComparedWay::differs) || hidden.has_changed_line(step.number);
        (BandKind::More { ways, changed }, [].as_slice())
    });
    let bands: Vec<_> = asked.into_iter().chain(ways).chain(more).collect();
    let rooms = floor::bands(bands.len());
    let bands = iter::zip(bands, rooms).map(|((kind, steps), room)| Band {
        kind,
        rectangle: room.band,
        answer: room.answer,
        steps: on_level(steps, room.steps, &mut ids, hidden),
    });
    Some(StepFloor::Bands(bands.collect()))
}
