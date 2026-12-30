//! What stands on the floor in a Function: what goes in, its steps, and what comes out (D-122,
//! D-174). It is read once from the answer of the service, which has said already where all of it
//! stands and what became of it.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::ops::Range;
use std::sync::Arc;

use service::api::PullRequestId;
use service::api::inside::{
    BandKind, Called as Known, CanEnd, Change, CodeText, Compared, ComparedStep, ComparedWith,
    Each, End, InnerPath, InsideInPlace, Leaves, Line, ListedStep, NotOpened, OpenFunctionError,
    OpenedFunction, PlacedStep, SaidOfFunction, Sheet, Sides, StepFloor, StepInCommit, Symbol,
};
use service::api::queries::{FunctionSource, Side};
use service::world::{BlockId, Function, Place, Presence, Rectangle};

use super::things::On;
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
    /// What you are in on its floor, if it has one.
    pub(super) opens: Option<On>,
    /// Whether it is as it was and uses something that only one Commit has it use.
    pub(super) is_changed_in_use: bool,
    /// What it is called in the base and in the head.
    called: [Option<Called>; 2],
    /// Where the code is that it calls in each of them, if it is a cube that calls something.
    calls: [Option<CallTo>; 2],
    /// Whether the call can end in it, in each of them.
    ends: [Option<CanEnd>; 2],
}

/// Where the code is that a step calls, as far as Orrery knows (D-186, D-198).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CallTo {
    SameFunction,
    SameFile,
    Imported,
    NotKnown,
}

impl CallTo {
    fn of(known: &Known) -> Self {
        match known {
            Known::InFunction => Self::SameFunction,
            Known::InFile(_) => Self::SameFile,
            Known::Imported => Self::Imported,
            Known::NotKnown => Self::NotKnown,
        }
    }

    /// Whether it isn't known to be in the same File, which is what the second blue says.
    pub(super) fn is_elsewhere(self) -> bool {
        matches!(self, Self::Imported | Self::NotKnown)
    }
}

/// What the colour of a cube or the sign on a step stands for. The key below the map has them (D-203).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    CallsThisFile,
    CallsElsewhere,
    CanEnd(CanEnd),
}

impl Sign {
    /// In the order of the key.
    const ALL: [Self; 4] = [
        Self::CallsThisFile,
        Self::CallsElsewhere,
        Self::CanEnd(CanEnd::Here),
        Self::CanEnd(CanEnd::Inside),
    ];

    /// Whether this part has it in the Commit on this side.
    fn is_on(self, part: &Part, side: Side) -> bool {
        let is_elsewhere = || part.calls(side).map(CallTo::is_elsewhere);
        match self {
            Self::CallsThisFile => is_elsewhere() == Some(false),
            Self::CallsElsewhere => is_elsewhere() == Some(true),
            Self::CanEnd(end) => part.ends(side) == Some(end),
        }
    }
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
    /// The part with this number on the floor in a Function or a step, counted from 0.
    Part(On, usize),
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
        is_lacking(self.change, side)
    }

    /// Where the code is that it calls in the Commit on this side. None if that one lacks it.
    pub(super) fn calls(&self, side: Side) -> Option<CallTo> {
        *on(&self.calls, side)
    }

    /// Whether the call can end in it there. None if that Commit lacks it.
    pub(super) fn ends(&self, side: Side) -> Option<CanEnd> {
        *on(&self.ends, side)
    }
}

/// What there is of the Commit on this side.
fn on<T>([base, head]: &[T; 2], side: Side) -> &T {
    match side {
        Side::Base => base,
        Side::Head => head,
    }
}

/// What stands on one floor: that in a Function, or in a step.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Floor {
    /// What it is in.
    pub(super) on: On,
    /// What goes in, the steps and what comes out, in the order of the code.
    pub(super) parts: Vec<Part>,
    /// How many of them go in.
    first_step: usize,
    /// Those of a diamond, from the back to the front.
    pub(super) bands: Vec<Band>,
    /// The lines between the parts.
    uses: Vec<Used>,
    /// How many lines each of them has in the base and in the head.
    lines: Vec<[Lines; 2]>,
}

/// A piece of a diamond's floor.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Band {
    pub(super) of: BandOf,
    pub(super) rectangle: Rectangle,
    /// Which of the parts stand on it.
    pub(super) parts: Range<usize>,
}

/// What a band is for.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum BandOf {
    /// What is done before the diamond decides.
    Asked,
    Way {
        answer: CodeText,
        change: Change,
        /// What it leaves in the base and in the head, if anything.
        leaves: [Option<Leaves>; 2],
    },
    /// The ways without a band, and whether something in them changed.
    More { ways: usize, is_changed: bool },
}

impl Band {
    /// Whether the Commit on this side lacks it.
    pub(super) fn is_lacking(&self, side: Side) -> bool {
        let BandOf::Way { change, .. } = &self.of else {
            return false;
        };
        is_lacking(*change, side)
    }

    /// Whether it says that something changed.
    pub(super) fn is_changed(&self) -> bool {
        match self.of {
            BandOf::Asked => false,
            BandOf::Way { change, .. } => change != Change::Same,
            BandOf::More { is_changed, .. } => is_changed,
        }
    }
}

fn is_lacking(change: Change, side: Side) -> bool {
    match side {
        Side::Base => change == Change::OnlyHead,
        Side::Head => change == Change::OnlyBase,
    }
}

/// What is inside a Function that was opened.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Inside {
    /// Its own floor.
    function: Floor,
    /// Those of the steps that have one.
    steps: BTreeMap<InnerPath, Floor>,
    /// How many inputs there are with those that have no place, and whether one of those came, went
    /// or changed.
    pub(super) inputs: usize,
    pub(super) hides_a_changed_input: bool,
    /// Whether the Function changed and nothing that is drawn says so.
    pub(super) hides_a_change: bool,
    /// The Function whose steps are those before, if this one is new and came from it.
    compared_with: Option<Arc<ComparedWith>>,
    /// The signs that its steps have in the base and in the head, however deep they are.
    signs: [Vec<Sign>; 2],
    /// The Commit that couldn't be taken apart, if the other could, and why.
    missing: Option<(Side, NotOpened)>,
    /// What it was read from.
    pub(super) opened: Option<Opened>,
}

/// A Function as the service gave it, for what isn't drawn on the map.
#[derive(Debug, Clone, PartialEq)]
pub struct Opened {
    /// Its steps.
    pub function: Arc<OpenedFunction>,
    /// Its code in the base and in the head, as far as that is there and can be read.
    pub sources: [Option<Arc<FunctionSource>>; 2],
}

/// What came of opening a Function, read for the map. For as much as a File can have that takes more
/// than a frame, so it isn't done on the window's thread (D-177).
#[derive(Debug, Clone)]
pub struct ReadInside {
    pub(super) function: BlockId,
    opened: Opened,
    compared_with: Option<Arc<ComparedWith>>,
    pub(super) said: Option<Arc<SaidOfFunction>>,
    steps: Steps,
}

impl ReadInside {
    /// Reads what came of opening this Function.
    pub fn of(function: BlockId, opened: Arc<OpenedFunction>) -> Self {
        let steps = match &*opened {
            OpenedFunction::Whole(inside) => {
                Steps::Known(Box::new(Inside::of(&function, inside, None)))
            }
            OpenedFunction::InPart {
                inside,
                missing,
                reason,
            } => Steps::Known(Box::new(Inside::of(
                &function,
                inside,
                Some((*missing, *reason)),
            ))),
            OpenedFunction::Refused(reasons) => Steps::Refused(reasons.clone()),
        };
        Self {
            function,
            opened: Opened {
                function: opened,
                sources: [None, None],
            },
            compared_with: None,
            said: None,
            steps,
        }
    }

    /// The same with what is said of it.
    pub fn with_said(mut self, said: Arc<SaidOfFunction>) -> Self {
        self.said = Some(said);
        self
    }

    /// The same of a new Function whose steps were compared with those of the one it came from, if
    /// they were.
    pub fn with_origin(mut self, compared_with: Option<Arc<ComparedWith>>) -> Self {
        self.compared_with = compared_with;
        self
    }

    /// The same with the code of the Function.
    pub fn with_sources(mut self, of: &PullRequestId, sources: Sides<FunctionSource>) -> Self {
        let (base, head) = match sources {
            Sides::Base(base) => (Some(base), None),
            Sides::Head(head) => (None, Some(head)),
            Sides::Both { base, head } => (Some(base), Some(head)),
        };
        self.opened.sources =
            [base, head].map(|it| it.filter(|it| it.pull_request == *of).map(Arc::new));
        self
    }

    /// The steps, with what the World knows of this Function, which is the one that was opened.
    ///
    /// The service has the code of the old Function also if its steps couldn't be compared. That
    /// isn't kept then, so that the code and the steps are always of the same one (D-206).
    pub(super) fn steps_of(self, function: &Function) -> Steps {
        let Self {
            mut opened,
            compared_with,
            mut steps,
            ..
        } = self;
        if let Steps::Known(inside) = &mut steps {
            if let OpenedFunction::Whole(whole) = &*opened.function {
                inside.hides_a_change = match &compared_with {
                    Some(old) => old.hides_a_change,
                    None => whole.list.hides_a_change(function),
                };
            }
            if compared_with.is_none() && function.thing.presence == Presence::OnlyHead {
                opened.sources[0] = None;
            }
            inside.compared_with = compared_with;
            inside.opened = Some(opened);
        }
        steps
    }
}

impl Floor {
    /// The same for one Commit alone: that only this one has something says nothing about what became
    /// of it.
    fn without_changes(mut self) -> Self {
        for part in &mut self.parts {
            part.change = Change::Same;
        }
        for used in &mut self.uses {
            used.presence = Presence::InBoth;
        }
        for band in &mut self.bands {
            match &mut band.of {
                BandOf::Asked => {}
                BandOf::Way { change, .. } => *change = Change::Same,
                BandOf::More { is_changed, .. } => *is_changed = false,
            }
        }
        self
    }

    fn with_counted_lines(mut self, from_hidden: &[(usize, Presence)]) -> Self {
        let mut lines = vec![[Lines::default(); 2]; self.parts.len()];
        for (at, side) in [Side::Base, Side::Head].into_iter().enumerate() {
            for used in self.uses.iter().filter(|used| used.is_in(side)) {
                for part in [used.from, used.to] {
                    lines[part][at].on_floor += 1;
                }
            }
            for (part, presence) in from_hidden {
                lines[*part][at].from_hidden += usize::from(is_in(*presence, side));
            }
        }
        self.lines = lines;
        self
    }

    /// Whether nothing is said on it.
    pub(super) fn is_empty(&self) -> bool {
        self.parts.is_empty() && self.bands.is_empty()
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

    /// Each two parts that an arrow leads between in this Commit: from each step it has to the next
    /// one, and then to what comes out. In a diamond that is so on each band by itself.
    pub(super) fn arrows(&self, side: Side) -> Vec<[usize; 2]> {
        let on_row = |row: Range<usize>| {
            let is_there = |at: &usize| self.parts.get(*at).is_some_and(|it| !it.is_lacking(side));
            let flow: Vec<_> = row.filter(is_there).collect();
            let pairs = flow.iter().zip(flow.iter().skip(1));
            pairs.map(|(from, to)| [*from, *to]).collect::<Vec<_>>()
        };
        if self.bands.is_empty() {
            return on_row(self.first_step..self.parts.len());
        }
        let bands = self.bands.iter();
        bands.flat_map(|band| on_row(band.parts.clone())).collect()
    }
}

/// Reads every floor of an answer once.
struct Reading<'a> {
    function: &'a BlockId,
    within: BTreeSet<ListedStep>,
    in_use: BTreeSet<ListedStep>,
    lines: BTreeMap<Option<ListedStep>, Vec<Line>>,
    steps: BTreeMap<InnerPath, Floor>,
}

impl Reading<'_> {
    fn part(&mut self, placed: &PlacedStep, listed: &ComparedStep) -> Part {
        let opens = placed.floor.as_ref().map(|floor| {
            self.floor_in(placed, floor, listed);
            On {
                thing: self.function.clone(),
                step: Some(placed.id.clone()),
            }
        });
        Part {
            is_changed_within: self.within.contains(&placed.number),
            is_changed_in_use: self.in_use.contains(&placed.number),
            opens,
            ..step(placed, listed)
        }
    }

    /// Reads the floor in a step and all that are in there. It calls itself, and the steps of a
    /// Function that opens are never too deep for that (D-120).
    fn floor_in(&mut self, of: &PlacedStep, floor: &StepFloor, listed: &ComparedStep) {
        let ways = listed.ways.iter().flat_map(|way| &way.steps);
        let mut listed = listed.inside.iter().chain(ways);
        let mut parts = vec![];
        let mut bands = vec![];
        match floor {
            StepFloor::Steps(steps) => {
                for (placed, listed) in steps.iter().zip(listed) {
                    parts.push(self.part(placed, listed));
                }
            }
            StepFloor::Bands(all) => {
                for band in all {
                    let begins = parts.len();
                    // The steps without a place are the last ones.
                    for (placed, listed) in band.steps.iter().zip(listed.by_ref()) {
                        parts.push(self.part(placed, listed));
                    }
                    bands.push(Band {
                        of: band_of(&band.kind),
                        rectangle: band.rectangle,
                        parts: begins..parts.len(),
                    });
                }
            }
        }
        let numbers: Vec<_> = match floor {
            StepFloor::Steps(steps) => steps.iter().map(|it| it.number).collect(),
            StepFloor::Bands(bands) => {
                let steps = bands.iter().flat_map(|band| &band.steps);
                steps.map(|it| it.number).collect()
            }
        };
        let on_floor = |end| match end {
            End::Step(step) => numbers.binary_search(&step).ok(),
            // A band says by itself that something in there changed.
            End::Input(_) | End::More(_) => None,
        };
        let floor = Floor {
            on: On {
                thing: self.function.clone(),
                step: Some(of.id.clone()),
            },
            parts,
            first_step: 0,
            bands,
            uses: used(self.lines.remove(&Some(of.number)), on_floor),
            lines: vec![],
        };
        self.steps.insert(of.id.clone(), floor);
    }
}

fn band_of(kind: &BandKind) -> BandOf {
    match kind {
        BandKind::Asked => BandOf::Asked,
        BandKind::Way { answer, leaves } => {
            let sides = leaves.sides();
            BandOf::Way {
                answer: answer.clone(),
                change: leaves.change(),
                leaves: [sides.base(), sides.head()].map(|it| it.copied().flatten()),
            }
        }
        BandKind::More { ways, changed } => BandOf::More {
            ways: ways.get() as usize,
            is_changed: *changed,
        },
    }
}

fn used(lines: Option<Vec<Line>>, on_floor: impl Fn(End) -> Option<usize>) -> Vec<Used> {
    let lines = lines.into_iter().flatten();
    let used = lines.filter_map(|line| {
        Some(Used {
            from: on_floor(line.from)?,
            to: on_floor(line.to)?,
            presence: line.presence,
        })
    });
    used.collect()
}

impl Inside {
    /// The Function that it was compared with, if this one came from it.
    pub(super) fn compared_with(&self) -> Option<&ComparedWith> {
        self.compared_with.as_deref()
    }

    /// `missing` is the Commit that couldn't be taken apart, and why.
    fn of(id: &BlockId, inside: &InsideInPlace, missing: Option<(Side, NotOpened)>) -> Self {
        let InsideInPlace { list, placed } = inside;
        let mut reading = Reading {
            function: id,
            within: placed.changed_within(list),
            in_use: placed.changed_in_use(list),
            lines: placed.lines_by_floor(),
            steps: BTreeMap::new(),
        };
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
        let steps = placed.steps.iter().zip(&list.steps);
        parts.extend(steps.map(|(placed, listed)| reading.part(placed, listed)));
        let on_floor = |end| match end {
            End::Input(input) => usize::try_from(input.get()).ok()?.checked_sub(1),
            End::Step(step) | End::More(step) => {
                let steps = &placed.steps;
                let at = steps.binary_search_by_key(&step, |it| it.number);
                Some(first_step + at.ok()?)
            }
        };
        let uses = used(reading.lines.remove(&None), on_floor);
        let from_hidden = placed.lines_from_hidden_inputs(list).into_iter();
        let from_hidden = from_hidden.filter_map(|line| Some((on_floor(line.to)?, line.presence)));
        let from_hidden: Vec<_> = from_hidden.collect();
        let gives = placed.gives.iter().zip(&list.gives);
        parts.extend(gives.map(|(placed, gives)| {
            let called = both(gives, |gives| Called {
                name: gives.clone(),
                with: None,
            });
            sheet(Kind::ComesOut, placed, called)
        }));
        let own = Floor {
            on: id.clone().into(),
            parts,
            first_step,
            bands: vec![],
            uses,
            lines: vec![],
        };
        let finished = |floor: Floor, from_hidden: &[_]| {
            let floor = if missing.is_some() {
                floor.without_changes()
            } else {
                floor
            };
            floor.with_counted_lines(from_hidden)
        };
        let signs = {
            let floors = || reading.steps.values().chain([&own]);
            [Side::Base, Side::Head].map(|side| {
                let is_there = |sign: &Sign| {
                    let mut parts = floors().flat_map(|floor| &floor.parts);
                    parts.any(|part| sign.is_on(part, side))
                };
                Sign::ALL.into_iter().filter(is_there).collect()
            })
        };
        let steps = reading.steps.into_iter();
        Self {
            function: finished(own, &from_hidden),
            steps: steps
                .map(|(id, floor)| (id, finished(floor, &[])))
                .collect(),
            inputs: list.takes.len(),
            // The World knows more of it.
            hides_a_change: false,
            compared_with: None,
            hides_a_changed_input: missing.is_none() && placed.hides_a_changed_input(list),
            signs,
            missing,
            opened: None,
        }
    }

    /// What the key below the map says of this Commit.
    pub(super) fn signs(&self, side: Side) -> &[Sign] {
        on(&self.signs, side)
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

    /// The floor in the Function or in this step, with what is on it with this Commit shown, also as
    /// a dashed outline. None if this Commit can't be shown.
    pub(super) fn floor(&self, side: Side, step: Option<&InnerPath>) -> Option<&Floor> {
        if self.is_missing(side) {
            return None;
        }
        match step {
            None => Some(&self.function),
            Some(step) => self.steps.get(step),
        }
    }

    /// Each step on the way to this one and it, the outermost first, with the floor in it. None if
    /// one of them has no floor. It is the same for both Commits.
    pub(super) fn way_to(&self, step: &InnerPath) -> Option<Vec<(&Part, &Floor)>> {
        let mut around = &self.function;
        let mut way = vec![];
        for count in 1..=step.numbers().len() {
            let start = InnerPath::new(step.numbers().get(..count)?.to_vec()).ok()?;
            let part = around.parts.get(around.number_of(&start)?)?;
            around = self.steps.get(&start)?;
            way.push((part, around));
        }
        Some(way)
    }

    /// How many of the inputs have a place.
    pub(super) fn inputs_in_place(&self) -> usize {
        self.function.first_step
    }

    /// Where a step with a floor is seen from outside.
    pub(super) fn spot_of(&self, step: &InnerPath) -> Option<Spot> {
        let way = self.way_to(step)?;
        let (_, around) = way.split_last()?;
        let around = around.last().map_or(&self.function, |(_, floor)| floor);
        Some(Spot::Part(around.on.clone(), around.number_of(step)?))
    }
}

impl Floor {
    /// Which of the parts this step is, if it stands here.
    pub(super) fn number_of(&self, step: &InnerPath) -> Option<usize> {
        let number = step.numbers().last()?.get() as usize;
        Some(self.first_step + number - 1)
    }

    /// The step that this part is. None for what goes in or comes out.
    pub(super) fn step_at(&self, number: usize) -> Option<InnerPath> {
        let part = self.parts.get(number)?;
        if part.kind.shape() == Shape::Sheet {
            return None;
        }
        let own = u32::try_from(number - self.first_step + 1).ok()?;
        let around = self.on.step.as_ref().map_or(&[][..], InnerPath::numbers);
        let mut way = around.to_vec();
        way.push(NonZeroU32::new(own)?);
        InnerPath::new(way).ok()
    }
}

fn sheet(kind: Kind, sheet: &Sheet, called: [Option<Called>; 2]) -> Part {
    Part {
        kind,
        place: sheet.place,
        change: sheet.change,
        is_changed_within: false,
        opens: None,
        is_changed_in_use: false,
        called,
        calls: [None; 2],
        ends: [None; 2],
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
        opens: None,
        is_changed_in_use: false,
        called: both(&listed.step, called),
        calls: both(&listed.step, |step| step.called.as_ref().map(CallTo::of)).map(Option::flatten),
        ends: [Side::Base, Side::Head].map(|side| listed.can_end(side)),
    }
}

fn both<T, U>(it: &Compared<T>, read: impl Fn(&T) -> U) -> [Option<U>; 2] {
    let sides = it.sides();
    [sides.base(), sides.head()].map(|side| side.map(&read))
}

/// What is known of the steps of a Function that was gone into.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Steps {
    /// They were asked for.
    Awaited,
    Known(Box<Inside>),
    /// Why there are none, for each Commit that has the Function.
    Refused(Sides<NotOpened>),
    /// Why they can't be read this time.
    Failed(OpenFunctionError),
}

/// What is known of the Functions that were gone into last, the last one at the end.
#[derive(Debug, Default)]
pub(super) struct Insides(Vec<Kept>);

#[derive(Debug)]
struct Kept {
    function: BlockId,
    steps: Steps,
    /// What is said of it, if its steps came with that. It stands beside them, since a Function
    /// that can't be taken apart has it too (D-211).
    said: Option<Arc<SaidOfFunction>>,
}

impl Insides {
    /// Its steps, if they are known.
    pub(super) fn get(&self, function: &BlockId) -> Option<&Inside> {
        match self.steps(function)? {
            Steps::Known(inside) => Some(inside),
            Steps::Awaited | Steps::Refused(_) | Steps::Failed(_) => None,
        }
    }

    pub(super) fn steps(&self, function: &BlockId) -> Option<&Steps> {
        self.kept(function).map(|kept| &kept.steps)
    }

    /// What is said of it, if that came with its steps.
    pub(super) fn said(&self, function: &BlockId) -> Option<&Arc<SaidOfFunction>> {
        self.kept(function)?.said.as_ref()
    }

    fn kept(&self, function: &BlockId) -> Option<&Kept> {
        self.0.iter().find(|kept| kept.function == *function)
    }

    /// Puts this in the place of what was said of it before, if anything was there.
    pub(super) fn say(&mut self, function: &BlockId, newer: Arc<SaidOfFunction>) {
        let kept = self.0.iter_mut().find(|kept| kept.function == *function);
        if let Some(said) = kept.and_then(|kept| kept.said.as_mut()) {
            *said = newer;
        }
    }

    /// Takes the place of what was there of this Function, or else of the one that was gone into
    /// before all others. The map is in `seen` still, so that one stays.
    pub(super) fn keep(
        &mut self,
        function: BlockId,
        steps: Steps,
        said: Option<Arc<SaidOfFunction>>,
        seen: &BlockId,
    ) {
        self.forget(&function);
        let mut too_many = (self.0.len() + 1).saturating_sub(KEPT);
        self.0.retain(|kept| {
            let goes = too_many > 0 && kept.function != *seen;
            too_many -= usize::from(goes);
            !goes
        });
        self.0.push(Kept {
            function,
            steps,
            said,
        });
    }

    /// Makes this Function the last one that was gone into, and waits for the steps of no other.
    /// Gives whether nothing is known of it.
    pub(super) fn lacks(&mut self, function: &BlockId) -> bool {
        self.0
            .retain(|kept| kept.function == *function || kept.steps != Steps::Awaited);
        let at = self.0.iter().position(|kept| kept.function == *function);
        if let Some(at) = at {
            let last = self.0.remove(at);
            self.0.push(last);
        }
        at.is_none()
    }

    pub(super) fn forget(&mut self, function: &BlockId) {
        self.0.retain(|kept| kept.function != *function);
    }
}
