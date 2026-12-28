//! What stands on the floor in a Function: what goes in, its steps, and what comes out (D-122,
//! D-174). It is read once from the answer of the service, which has said already where all of it
//! stands and what became of it.

use std::borrow::Cow;

use service::api::inside::{
    Change, CodeText, Compared, ComparedStep, Each, End, InsideInPlace, ListedStep, NotOpened,
    OpenFunctionError, OpenedFunction, PlacedStep, Sheet, Sides, StepInCommit, Symbol,
};
use service::api::queries::Side;
use service::world::{BlockId, Function, Place, Presence};

use super::words::up_to;

/// How many Functions are kept: the one you come from and the one you go to.
const KEPT: usize = 2;
/// So many lines are drawn at once.
pub(super) const MOST_LINES: usize = 500;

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
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Part {
    pub(super) kind: Kind,
    pub(super) place: Place,
    /// What became of it, whatever became of what is inside it.
    pub(super) change: Change,
    /// Whether something changed inside it.
    pub(super) is_changed_within: bool,
    /// Whether it is as it was and uses something that only one Commit has it use.
    pub(super) is_changed_in_use: bool,
    /// What it is called in the base and in the head.
    called: [Option<Called>; 2],
}

/// How many lines a part has in one Commit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Lines {
    on_floor: usize,
    /// From inputs without a place.
    from_hidden: usize,
}

/// What a part is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    GoesIn,
    ComesOut,
    Step,
    Decision,
    Filter,
    Map,
    Loop,
    Reduce,
}

/// What a part is called in one Commit.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Called {
    name: CodeText,
    /// What the value of a step is bound to, or the Type of what goes in.
    with: Option<CodeText>,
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
        is_in(self.presence, side)
    }
}

fn is_in(presence: Presence, side: Side) -> bool {
    match side {
        Side::Base => presence != Presence::OnlyHead,
        Side::Head => presence != Presence::OnlyBase,
    }
}

impl Kind {
    pub(super) fn shape(self) -> Shape {
        match self {
            Self::GoesIn | Self::ComesOut => Shape::Sheet,
            Self::Step => Shape::Cube,
            Self::Decision => Shape::Diamond,
            Self::Filter => Shape::Funnel,
            Self::Map | Self::Loop => Shape::Hexagon,
            Self::Reduce => Shape::Wedge,
        }
    }
}

impl Part {
    /// Whether it has a pin (D-174).
    pub(super) fn has_pin(&self) -> bool {
        self.is_changed_within || self.is_changed_in_use
    }

    /// Whether it has any sign of a change.
    pub(super) fn is_marked(&self) -> bool {
        self.change != Change::Same || self.has_pin()
    }

    /// What it is called in the Commit on this side, or in the other if this one lacks it.
    fn called(&self, side: Side) -> Option<&Called> {
        let [base, head] = self.called.each_ref().map(Option::as_ref);
        match side {
            Side::Base => base.or(head),
            Side::Head => head.or(base),
        }
    }

    /// What stands under it on the map, cut to 200 characters (D-120).
    pub(super) fn name(&self, side: Side) -> Cow<'_, str> {
        let called = self.called(side);
        called.map(|it| it.name.shown()).unwrap_or_default()
    }

    /// And what stands below that: what its value is bound to, or its Type.
    pub(super) fn with(&self, side: Side) -> Option<Cow<'_, str>> {
        Some(self.called(side)?.with.as_ref()?.shown())
    }

    /// Both in one as code has them. If either is longer than so many characters, this is too.
    pub(super) fn whole(&self, side: Side, most: usize) -> String {
        let Some(Called { name, with }) = self.called(side) else {
            return String::new();
        };
        let start = |text| up_to(CodeText::as_str(text), most + 1);
        match with {
            None => start(name).to_owned(),
            Some(with) if self.kind == Kind::GoesIn => {
                format!("{}: {}", start(name), start(with))
            }
            Some(with) => format!("{} = {}", start(with), start(name)),
        }
    }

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
    /// How many lines each of them has in the base and in the head.
    lines: Vec<[Lines; 2]>,
    /// How many inputs there are with those, and whether one of those came, went or changed.
    pub(super) inputs: usize,
    pub(super) hides_a_changed_input: bool,
    /// Whether the Function changed and nothing that is drawn says so.
    pub(super) hides_a_change: bool,
    /// The Commit that couldn't be taken apart, if the other could, and why.
    missing: Option<(Side, NotOpened)>,
}

impl Steps {
    pub(super) fn of(function: &Function, opened: &OpenedFunction) -> Self {
        match opened {
            OpenedFunction::Whole(inside) => Self::Known(Inside::of(function, inside, None)),
            OpenedFunction::InPart {
                inside,
                missing,
                reason,
            } => Self::Known(Inside::of(function, inside, Some((*missing, *reason)))),
            OpenedFunction::Refused(reasons) => Self::Refused(reasons.clone()),
        }
    }
}

impl Inside {
    /// `missing` is the Commit that couldn't be taken apart, and why.
    fn of(function: &Function, inside: &InsideInPlace, missing: Option<(Side, NotOpened)>) -> Self {
        let InsideInPlace { list, placed } = inside;
        let takes = placed.takes.iter().zip(&list.takes);
        let takes = takes.map(|(placed, input)| {
            let called = both(input, |input| Called {
                name: input.name.clone(),
                with: input.written_type.clone(),
            });
            sheet(Kind::GoesIn, placed, called)
        });
        let mut parts: Vec<_> = takes.collect();
        let first_step = parts.len();
        let within = placed.changed_within(list);
        let in_use = placed.changed_in_use(list);
        let steps = placed.steps.iter().zip(&list.steps);
        parts.extend(steps.map(|(placed, listed)| Part {
            is_changed_within: within.contains(&placed.number),
            is_changed_in_use: in_use.contains(&placed.number),
            ..step(placed, listed)
        }));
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
        let from_hidden = placed.lines_from_hidden_inputs(list).into_iter();
        let from_hidden = from_hidden.filter_map(|line| Some((end(line.to)?, line.presence)));
        let from_hidden: Vec<_> = from_hidden.collect();
        let gives = placed.gives.iter().zip(&list.gives);
        parts.extend(gives.map(|(placed, gives)| {
            let called = both(gives, |gives| Called {
                name: gives.clone(),
                with: None,
            });
            sheet(Kind::ComesOut, placed, called)
        }));
        if missing.is_some() {
            // That only one Commit has them says nothing about what became of them.
            for part in &mut parts {
                part.change = Change::Same;
            }
            for used in &mut uses {
                used.presence = Presence::InBoth;
            }
        }
        let mut lines = vec![[Lines::default(); 2]; parts.len()];
        for (at, side) in [Side::Base, Side::Head].into_iter().enumerate() {
            for used in uses.iter().filter(|used| used.is_in(side)) {
                for part in [used.from, used.to] {
                    lines[part][at].on_floor += 1;
                }
            }
            for (part, presence) in &from_hidden {
                lines[*part][at].from_hidden += usize::from(is_in(*presence, side));
            }
        }
        Self {
            parts,
            first_step,
            uses,
            lines,
            inputs: list.takes.len(),
            hides_a_change: missing.is_none() && list.hides_a_change(function),
            hides_a_changed_input: missing.is_none() && placed.hides_a_changed_input(list),
            missing,
        }
    }

    /// Whether this Commit can't be shown while the other can.
    pub(super) fn is_missing(&self, side: Side) -> bool {
        self.why_missing(side).is_some()
    }

    /// And why.
    pub(super) fn why_missing(&self, side: Side) -> Option<NotOpened> {
        let (missing, reason) = self.missing?;
        (missing == side).then_some(reason)
    }

    /// Whether only one of the two Commits can be shown.
    pub(super) fn is_read_in_part(&self) -> bool {
        self.missing.is_some()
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

    /// How many of those are drawn if this part is selected, and how many there are with those from
    /// inputs without a place.
    pub(super) fn lines(&self, side: Side, part: usize) -> [usize; 2] {
        let [base, head] = self.lines.get(part).copied().unwrap_or_default();
        let Lines {
            on_floor,
            from_hidden,
        } = match side {
            Side::Base => base,
            Side::Head => head,
        };
        [on_floor.min(MOST_LINES), on_floor + from_hidden]
    }

    /// How many of the inputs have a place.
    pub(super) fn inputs_in_place(&self) -> usize {
        self.first_step
    }

    /// The steps that this Commit has, one after the other, and then what comes out.
    pub(super) fn flow(&self, side: Side) -> impl Iterator<Item = &Part> {
        let from_first_step = self.parts(side).iter().skip(self.first_step);
        from_first_step.filter(move |part| !part.is_lacking(side))
    }
}

fn sheet(kind: Kind, sheet: &Sheet, called: [Option<Called>; 2]) -> Part {
    Part {
        kind,
        place: sheet.place,
        change: sheet.change,
        is_changed_within: false,
        is_changed_in_use: false,
        called,
    }
}

fn step(placed: &PlacedStep, listed: &ComparedStep) -> Part {
    let called = |step: &StepInCommit| Called {
        name: step.name.clone(),
        with: step.bound_to.clone(),
    };
    Part {
        kind: match placed.symbol {
            Symbol::Cube => Kind::Step,
            Symbol::Diamond => Kind::Decision,
            Symbol::Funnel => Kind::Filter,
            Symbol::Hexagon(Each::ListCall) => Kind::Map,
            Symbol::Hexagon(Each::Loop) => Kind::Loop,
            Symbol::Wedge => Kind::Reduce,
        },
        place: placed.place,
        change: placed.change,
        is_changed_within: false,
        is_changed_in_use: false,
        called: both(&listed.step, called),
    }
}

fn both<T>(it: &Compared<T>, called: impl Fn(&T) -> Called) -> [Option<Called>; 2] {
    let sides = it.sides();
    [sides.base(), sides.head()].map(|side| side.map(&called))
}

/// What is known of the steps of a Function that was gone into.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Steps {
    /// They were asked for.
    Awaited,
    Known(Inside),
    /// Why there are none, for each Commit that has the Function.
    Refused(Sides<NotOpened>),
    /// Why they can't be read this time.
    Failed(OpenFunctionError),
}

/// What is known of the Functions that were gone into last, the last one at the end.
#[derive(Debug, Default)]
pub(super) struct Insides(Vec<(BlockId, Steps)>);

impl Insides {
    /// Its steps, if they are known.
    pub(super) fn get(&self, function: &BlockId) -> Option<&Inside> {
        match self.steps(function)? {
            Steps::Known(inside) => Some(inside),
            Steps::Awaited | Steps::Refused(_) | Steps::Failed(_) => None,
        }
    }

    pub(super) fn steps(&self, function: &BlockId) -> Option<&Steps> {
        let mut kept = self.0.iter();
        kept.find_map(|(id, steps)| (id == function).then_some(steps))
    }

    /// Takes the place of what was there of this Function, or else of the one that was gone into
    /// before all others.
    pub(super) fn keep(&mut self, function: BlockId, steps: Steps) {
        self.0.retain(|(id, _)| *id != function);
        self.0.push((function, steps));
        let too_many = self.0.len().saturating_sub(KEPT);
        self.0.drain(..too_many);
    }

    /// Makes this Function the last one that was gone into, and waits for the steps of no other.
    /// Gives whether nothing is known of it.
    pub(super) fn lacks(&mut self, function: &BlockId) -> bool {
        self.0
            .retain(|(id, steps)| id == function || *steps != Steps::Awaited);
        let at = self.0.iter().position(|(id, _)| id == function);
        if let Some(at) = at {
            let last = self.0.remove(at);
            self.0.push(last);
        }
        at.is_none()
    }

    pub(super) fn forget(&mut self, function: &BlockId) {
        self.0.retain(|(id, _)| id != function);
    }
}
