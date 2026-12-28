//! What stands on the floor in a Function: what goes in, its steps, and what comes out (D-122,
//! D-174). It is read once from the answer of the service, which has said already where all of it
//! stands and what became of it.

use service::api::inside::{
    Change, End, InsideInPlace, ListedStep, OpenedFunction, PlacedStep, Sheet, Symbol,
};
use service::api::queries::Side;
use service::world::{BlockId, Place, Presence};

/// How many Functions are kept: the one you come from and the one you go to.
const KEPT: usize = 2;

/// What a part looks like. No colour is needed to tell them apart (D-138).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    /// What goes in or comes out.
    Sheet,
    Cube,
    Diamond,
    Funnel,
    Hexagon,
    Wedge,
}

/// One thing on the floor in a Function.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Part {
    pub(super) shape: Shape,
    pub(super) place: Place,
    /// What became of it, whatever became of what is inside it.
    pub(super) change: Change,
    /// Whether something changed inside it, or in what it uses alone (D-174).
    pub(super) has_pin: bool,
}

/// Something to click, to select and to have under the pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Spot {
    /// A thing of the World, or the System.
    Thing(BlockId),
    /// The part with this number on the floor in a Function, counted from 0.
    Part(BlockId, usize),
}

/// A line from the part that gives a value to the one that uses it, by their numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Used {
    pub(super) from: usize,
    pub(super) to: usize,
    /// Which Commit has it.
    pub(super) presence: Presence,
}

impl Used {
    /// Whether it starts or ends at this part.
    pub(super) fn touches(self, part: usize) -> bool {
        self.from == part || self.to == part
    }

    /// Whether the Commit on this side has it.
    pub(super) fn is_in(self, side: Side) -> bool {
        match side {
            Side::Base => self.presence != Presence::OnlyHead,
            Side::Head => self.presence != Presence::OnlyBase,
        }
    }
}

impl Part {
    /// Whether the Commit on this side lacks it.
    pub(super) fn is_lacking(&self, side: Side) -> bool {
        match side {
            Side::Base => self.change == Change::OnlyHead,
            Side::Head => self.change == Change::OnlyBase,
        }
    }
}

/// What is inside a Function that was opened.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Inside {
    /// What goes in, the steps and what comes out, in the order of the code.
    parts: Vec<Part>,
    /// How many of them go in.
    first_step: usize,
    /// The lines between them.
    uses: Vec<Used>,
    /// The Commit that couldn't be taken apart, if the other could.
    missing: Option<Side>,
}

impl Inside {
    /// None if neither Commit could be taken apart.
    pub(super) fn of(opened: &OpenedFunction) -> Option<Self> {
        let (inside, missing) = match opened {
            OpenedFunction::Whole(inside) => (inside, None),
            OpenedFunction::InPart {
                inside, missing, ..
            } => (inside, Some(*missing)),
            OpenedFunction::Refused(_) => return None,
        };
        let InsideInPlace { list, placed } = inside;
        let mut parts: Vec<_> = placed.takes.iter().map(sheet).collect();
        let first_step = parts.len();
        let mut pins = placed.changed_within(list);
        pins.extend(placed.changed_in_use(list));
        let steps = placed.steps.iter();
        parts.extend(steps.map(|it| step(it, pins.contains(&it.number))));
        let on_floor = |step: ListedStep| {
            let steps = &placed.steps;
            let at = steps.binary_search_by_key(&step, |it| it.number);
            Some(first_step + at.ok()?)
        };
        let end = |end| match end {
            End::Input(input) => usize::try_from(input.get()).ok()?.checked_sub(1),
            End::Step(step) | End::More(step) => on_floor(step),
        };
        let uses = placed.lines_on_floor().into_iter().filter_map(|line| {
            Some(Used {
                from: end(line.from)?,
                to: end(line.to)?,
                presence: line.presence,
            })
        });
        let mut uses: Vec<_> = uses.collect();
        parts.extend(placed.gives.iter().map(sheet));
        if missing.is_some() {
            // That only one Commit has them says nothing about what became of them.
            for part in &mut parts {
                part.change = Change::Same;
            }
            for used in &mut uses {
                used.presence = Presence::InBoth;
            }
        }
        Some(Self {
            parts,
            first_step,
            uses,
            missing,
        })
    }

    /// Whether this Commit can't be shown while the other can.
    pub(super) fn is_missing(&self, side: Side) -> bool {
        self.missing == Some(side)
    }

    /// What is on the floor with this Commit shown, also as a dashed outline.
    pub(super) fn parts(&self, side: Side) -> &[Part] {
        if self.is_missing(side) {
            &[]
        } else {
            &self.parts
        }
    }

    /// The lines that this Commit has to and from this part.
    pub(super) fn uses(&self, side: Side, part: usize) -> impl Iterator<Item = Used> {
        let uses = self.uses.iter().copied();
        uses.filter(move |used| used.touches(part) && used.is_in(side))
    }

    /// The steps that this Commit has, one after the other, and then what comes out.
    pub(super) fn flow(&self, side: Side) -> impl Iterator<Item = &Part> {
        let from_first_step = self.parts(side).iter().skip(self.first_step);
        from_first_step.filter(move |part| !part.is_lacking(side))
    }
}

fn sheet(sheet: &Sheet) -> Part {
    Part {
        shape: Shape::Sheet,
        place: sheet.place,
        change: sheet.change,
        has_pin: false,
    }
}

fn step(step: &PlacedStep, has_pin: bool) -> Part {
    Part {
        shape: match step.symbol {
            Symbol::Cube => Shape::Cube,
            Symbol::Diamond => Shape::Diamond,
            Symbol::Funnel => Shape::Funnel,
            Symbol::Hexagon(_) => Shape::Hexagon,
            Symbol::Wedge => Shape::Wedge,
        },
        place: step.place,
        change: step.change,
        has_pin,
    }
}

/// The Functions whose steps are known, the one that was given last at the end.
#[derive(Debug, Default)]
pub(super) struct Insides(Vec<(BlockId, Inside)>);

impl Insides {
    pub(super) fn get(&self, function: &BlockId) -> Option<&Inside> {
        let mut kept = self.0.iter();
        kept.find_map(|(id, inside)| (id == function).then_some(inside))
    }

    /// Takes the place of what was there of this Function, or else of the one that was given
    /// before all others.
    pub(super) fn keep(&mut self, function: BlockId, inside: Inside) {
        self.0.retain(|(id, _)| *id != function);
        self.0.push((function, inside));
        let too_many = self.0.len().saturating_sub(KEPT);
        self.0.drain(..too_many);
    }
}
