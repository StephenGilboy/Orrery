//! Where you are on the way of a value through a Function (D-184, D-190). What belongs to the value
//! is said by the Core.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use service::api::LineRange;
use service::api::inside::{
    CodeText, ComparedInside, ComparedStep, Followed, InnerPath, InsideInPlace, ListedInput,
    OpenedFunction, StepFloor,
};
use service::api::queries::Side;
use service::world::Presence;

/// A floor of a Function: its own, or that in the step with this way.
type Floor = Option<InnerPath>;

/// A walk through a Function with one thing that goes in, or with every step.
#[derive(Debug, Clone)]
pub struct Walk {
    inside: Arc<InsideInPlace>,
    /// The version that couldn't be taken apart.
    missing: Option<Side>,
    /// Which Commits have the Function.
    presence: Presence,
    value: Option<ListedInput>,
    here: Here,
    /// Where you were in the other version, until you move by yourself.
    before: Option<Here>,
    /// The stops of each floor that was asked for, in each version.
    stops: HashMap<(Side, Floor), Stops>,
}

/// The stops of one floor in one version, in the order of its code.
#[derive(Debug, Clone)]
struct Stops {
    all: Vec<Followed>,
    /// Where each stands in them. A floor can have 2,000, and the map asks for each step.
    places: HashMap<InnerPath, usize>,
}

/// Where you are in one version.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Here {
    side: Side,
    floor: Floor,
    /// The stop you are at on this floor and on those around it. None on one without a stop.
    at: BTreeMap<Floor, InnerPath>,
    /// A step of the floor that isn't a stop and that you clicked.
    selected: Option<InnerPath>,
}

/// All that the card of a walk depends on.
#[derive(Debug, Clone)]
pub(super) struct Place {
    inside: Arc<InsideInPlace>,
    value: Option<ListedInput>,
    here: Here,
}

/// What the main button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Main {
    /// Goes to the next stop. There is none on a floor without stops, and then it is dim.
    Next,
    /// Goes back to the first stop. It is dim if there is no other.
    FromTheStart,
    /// Goes to the floor around.
    BackOut,
}

/// Why there is no stop on a floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoStop {
    /// This version lacks the Function.
    NoFunction,
    /// This version can't be taken apart, and the floor says why.
    NotOpened,
    /// It lacks the step that you are in.
    NoStep,
    /// The value doesn't go in here in it.
    NoValue,
    /// No step in it uses the value.
    NotUsed,
    /// None on this floor does.
    NotUsedInHere {
        /// Whether one does in the other version.
        is_used_in_other: bool,
    },
}

impl Walk {
    /// At the first stop on the Function's own floor. Without a value every step is one. None for a
    /// Function that neither version could be taken apart in, and if there is no such value.
    pub fn new(
        function: &OpenedFunction,
        presence: Presence,
        value: Option<ListedInput>,
        side: Side,
    ) -> Option<Self> {
        let (inside, missing) = match function {
            OpenedFunction::Whole(inside) => (inside, None),
            OpenedFunction::InPart {
                inside, missing, ..
            } => (inside, Some(*missing)),
            OpenedFunction::Refused(_) => return None,
        };
        let is_there = |value: ListedInput| inside.list.takes.len() >= value.get() as usize;
        if !value.is_none_or(is_there) {
            return None;
        }
        let mut walk = Self {
            inside: Arc::new(inside.clone()),
            missing,
            presence,
            value,
            here: Here {
                side,
                floor: None,
                at: BTreeMap::new(),
                selected: None,
            },
            before: None,
            stops: HashMap::new(),
        };
        walk.comes_in(None);
        Some(walk)
    }

    /// What goes through the Function. None for every step.
    pub fn value(&self) -> Option<ListedInput> {
        self.value
    }

    /// The version that is shown.
    pub fn side(&self) -> Side {
        self.here.side
    }

    pub(super) fn place(&self) -> Place {
        Place {
            inside: Arc::clone(&self.inside),
            value: self.value,
            here: self.here.clone(),
        }
    }

    /// Whether it is there. Another walk never is.
    pub(super) fn is_at(&self, place: &Place) -> bool {
        // Each walk has its own copy of the steps, which the place keeps alive.
        Arc::ptr_eq(&self.inside, &place.inside)
            && (self.value, &self.here) == (place.value, &place.here)
    }

    /// The step whose floor you are on. None on the Function's own.
    pub fn floor(&self) -> Option<&InnerPath> {
        self.here.floor.as_ref()
    }

    /// The step that the card is about: the one you clicked that isn't a stop, or else the stop.
    pub fn step(&self) -> Option<&InnerPath> {
        self.here.selected.as_ref().or_else(|| self.stop_id())
    }

    /// The stop that you are at. None on a floor without one.
    pub fn stop(&self) -> Option<&Followed> {
        self.stops_here()?.all.get(self.position()?)
    }

    /// Whether the card is about a step that isn't a stop.
    pub fn is_beside(&self) -> bool {
        self.here.selected.is_some()
    }

    /// Which stop it is, from 1, and of how many. None on a floor without one.
    pub fn number(&self) -> Option<(usize, usize)> {
        Some((self.position()? + 1, self.stops_here()?.all.len()))
    }

    /// Whether this step is one of those that the value goes through, or has one inside. Of a floor
    /// without any stop each is, so that nothing there is faint.
    pub fn belongs(&mut self, step: &InnerPath) -> bool {
        let stops = self.stops_on(&around(step));
        stops.all.is_empty() || stops.places.contains_key(step)
    }

    /// The steps of a floor, and of those around it, that don't belong.
    pub fn beside_from(&mut self, floor: Option<&InnerPath>) -> Vec<InnerPath> {
        let mut floors = vec![floor.cloned()];
        while let Some(Some(step)) = floors.last() {
            floors.push(around(step));
        }
        let floors = floors.iter();
        floors.flat_map(|it| self.beside_on(it.as_ref())).collect()
    }

    /// The steps of a floor that don't belong.
    fn beside_on(&mut self, floor: Option<&InnerPath>) -> Vec<InnerPath> {
        let steps = match floor {
            None => self
                .inside
                .placed
                .steps
                .iter()
                .map(|it| it.id.clone())
                .collect(),
            Some(floor) => self
                .inside
                .placed
                .step_at(floor)
                .and_then(|step| step.floor.as_ref())
                .map(ids_on)
                .unwrap_or_default(),
        };
        steps
            .into_iter()
            .filter(|step| !self.belongs(step))
            .collect()
    }

    /// Whether there is a stop before this one.
    pub fn can_go_back(&self) -> bool {
        self.position().is_some_and(|at| at > 0)
    }

    /// What the main button does, and whether it does anything.
    pub fn main(&self) -> (Main, bool) {
        let is_in_a_step = self.here.floor.is_some();
        match self.number() {
            None if is_in_a_step => (Main::BackOut, true),
            None => (Main::Next, false),
            Some((number, all)) if number < all => (Main::Next, true),
            Some(_) if is_in_a_step => (Main::BackOut, true),
            Some((_, all)) => (Main::FromTheStart, all > 1),
        }
    }

    /// Why there is no stop here. None if there is one.
    pub fn no_stop(&self) -> Option<NoStop> {
        if self.position().is_some() {
            return None;
        }
        if let Some(why) = self.no_steps() {
            return Some(why);
        }
        let side = self.here.side;
        let list = self.list();
        let has_value = |value: ListedInput| {
            let input = list.takes.get(value.get() as usize - 1);
            input.is_some_and(|input| input.sides().on(side).is_some())
        };
        let step = self.here.floor.as_ref().map(|floor| list.step_at(floor));
        Some(if !self.value.is_none_or(has_value) {
            NoStop::NoValue
        } else if list.follow(self.value, side, None).is_empty() {
            NoStop::NotUsed
        } else if step.is_some_and(|step| step.is_none_or(|step| !is_in(step, side))) {
            NoStop::NoStep
        } else {
            let other = match side {
                Side::Base => Side::Head,
                Side::Head => Side::Base,
            };
            let there = list.follow(self.value, other, self.floor());
            NoStop::NotUsedInHere {
                is_used_in_other: !there.is_empty(),
            }
        })
    }

    /// Why the version that is shown has no steps at all, if that isn't for what they do.
    fn no_steps(&self) -> Option<NoStop> {
        let side = self.here.side;
        let is_there = match side {
            Side::Base => self.presence != Presence::OnlyHead,
            Side::Head => self.presence != Presence::OnlyBase,
        };
        if !is_there {
            return Some(NoStop::NoFunction);
        }
        (self.missing == Some(side)).then_some(NoStop::NotOpened)
    }

    /// Goes to the next stop, or from the last one to the first, and in a step from there to the
    /// floor around. From a step beside the way it is the one after the stop you were at.
    pub fn goes_on(&mut self) {
        match self.main() {
            (Main::Next, true) => self.goes_by(|at| at + 1),
            (Main::FromTheStart, true) => self.goes_by(|_| 0),
            (Main::BackOut, _) => self.goes_out(),
            (Main::Next | Main::FromTheStart, false) => {}
        }
    }

    /// Goes to the stop before this one, if there is one.
    pub fn goes_back(&mut self) {
        if self.can_go_back() {
            self.goes_by(|at| at - 1);
        }
    }

    /// Goes to the floor around this one.
    pub fn goes_out(&mut self) {
        if let Some(floor) = self.here.floor.clone() {
            self.goes_to(around(&floor));
        }
    }

    /// Goes to this floor. Going out you are at the stop you were at there, or else at the step you
    /// come from, the last stop before it, or the first. Going in you are at the first.
    pub fn goes_to(&mut self, floor: Floor) {
        self.moves();
        if floor == self.here.floor {
            return;
        }
        let from = std::mem::replace(&mut self.here.floor, floor.clone());
        let from = from.filter(|from| is_around(floor.as_ref(), from));
        self.here.at.retain(|other, _| match &floor {
            Some(floor) => is_around(other.as_ref(), floor),
            None => other.is_none(),
        });
        match from {
            None => self.comes_in(floor),
            Some(from) if !self.here.at.contains_key(&floor) => {
                let mut step = from;
                while let Some(outer) = around(&step).filter(|_| around(&step) != floor) {
                    step = outer;
                }
                if let Some(stop) = self.nearest(&floor, &step) {
                    self.here.at.insert(floor, stop);
                }
            }
            Some(_) => {}
        }
    }

    /// What a click on this step does. On the way it goes there, and beside it selects the step. A
    /// second one goes in, if the step has a floor.
    pub fn is_clicked(&mut self, step: &InnerPath) {
        if self.step() == Some(step) {
            self.goes_into(step);
            return;
        }
        self.goes_to(around(step));
        if self.is_stop(step) {
            self.here.at.insert(around(step), step.clone());
        } else {
            self.here.selected = Some(step.clone());
        }
    }

    /// Goes to this step if it is a stop, and into it if it has a floor.
    pub fn goes_into(&mut self, step: &InnerPath) {
        if self.is_stop(step) {
            self.goes_to(around(step));
            self.here.at.insert(around(step), step.clone());
        }
        if self.has_floor(step) {
            self.goes_to(Some(step.clone()));
        }
    }

    /// Whether [`Self::goes_into`] leads anywhere from here.
    pub fn leads_into(&mut self, step: &InnerPath) -> bool {
        self.is_stop(step) || self.has_floor(step)
    }

    /// Whether there is anything to go into.
    pub fn has_floor(&self, step: &InnerPath) -> bool {
        let step = self.inside.placed.step_at(step);
        step.is_some_and(|step| step.floor.is_some())
    }

    /// Shows the other version. You stay at your step if it is a stop there too, and else are at the
    /// last one before it that is a stop in both, or at the first. Back in the first version you are
    /// where you were, if you haven't moved.
    pub fn shows(&mut self, side: Side) {
        if side == self.here.side {
            return;
        }
        let other = Here {
            side,
            selected: None,
            ..self.here.clone()
        };
        let old = std::mem::replace(&mut self.here, other);
        if let Some(before) = self.before.take() {
            self.here = before;
            return;
        }
        self.here.at.clear();
        if self.no_steps().is_some() {
            self.here.floor = None;
            self.before = Some(old);
            return;
        }
        let floors = old.at.keys().cloned().chain([old.floor.clone()]);
        for floor in floors.collect::<Vec<_>>() {
            let end = old.at.get(&floor);
            let mut up_to = vec![];
            for stop in self
                .stops
                .get(&(old.side, floor.clone()))
                .iter()
                .flat_map(|it| &it.all)
            {
                up_to.push(stop.id.clone());
                if Some(&stop.id) == end {
                    break;
                }
            }
            let stops = self.stops_on(&floor);
            let mut in_both = up_to
                .into_iter()
                .rev()
                .filter(|it| stops.places.contains_key(it));
            let first = || stops.all.first().map(|stop| stop.id.clone());
            let stop = in_both.next().or_else(first);
            if let Some(stop) = stop {
                self.here.at.insert(floor, stop);
            }
        }
        self.before = Some(old);
    }

    /// The lines of the step that the card is about, in the version that is shown.
    pub fn lines(&self) -> Option<LineRange> {
        let step = self.list().step_at(self.step()?)?;
        Some(step.step.sides().on(self.here.side)?.lines)
    }

    /// The names that count in those lines. None beside the way.
    pub fn names(&self) -> BTreeSet<&str> {
        let stop = self.stop().filter(|_| !self.is_beside());
        stop.map_or_else(BTreeSet::new, |stop| {
            self.list().names_at(stop, self.here.side)
        })
    }

    /// The name of the value, in the other version if this one lacks it. None for every step.
    pub(super) fn name(&self) -> Option<&CodeText> {
        self.name_of(self.value?)
    }

    pub(super) fn name_of(&self, input: ListedInput) -> Option<&CodeText> {
        let sides = self.list().takes.get(input.get() as usize - 1)?.sides();
        let name = |side| sides.on(side).map(|input| &input.name);
        let here = name(self.here.side);
        here.or_else(|| name(Side::Head))
            .or_else(|| name(Side::Base))
    }

    /// Whether nothing is known of what changed.
    pub(super) fn is_read_in_part(&self) -> bool {
        self.missing.is_some()
    }

    /// Whether you are at the last stop of all, and not beside the way.
    pub(super) fn is_at_the_end(&self) -> bool {
        let is_last = self.number().is_some_and(|(number, all)| number == all);
        is_last && self.here.floor.is_none() && !self.is_beside()
    }

    /// The steps and what goes in, of both versions.
    pub(super) fn list(&self) -> &ComparedInside {
        &self.inside.list
    }

    fn stop_id(&self) -> Option<&InnerPath> {
        self.here.at.get(&self.here.floor)
    }

    fn position(&self) -> Option<usize> {
        self.stops_here()?.places.get(self.stop_id()?).copied()
    }

    /// Those of the floor that you are on, which were asked for when you came to it.
    fn stops_here(&self) -> Option<&Stops> {
        self.stops.get(&(self.here.side, self.here.floor.clone()))
    }

    fn stops_on(&mut self, floor: &Floor) -> &Stops {
        let (list, value, side) = (&self.inside.list, self.value, self.here.side);
        let stops = self.stops.entry((side, floor.clone()));
        stops.or_insert_with(|| {
            let all = list.follow(value, side, floor.as_ref());
            let places = all.iter().map(|stop| stop.id.clone()).zip(0..).collect();
            Stops { all, places }
        })
    }

    fn is_stop(&mut self, step: &InnerPath) -> bool {
        self.stops_on(&around(step)).places.contains_key(step)
    }

    /// This step if it is a stop of the floor, or else the last one before it in the code, or the
    /// first.
    fn nearest(&mut self, floor: &Floor, step: &InnerPath) -> Option<InnerPath> {
        let side = self.here.side;
        let number = |list: &ComparedInside, id: &InnerPath| {
            let step = list.step_at(id)?.step.sides().on(side)?;
            Some(step.number)
        };
        let ids: Vec<_> = self
            .stops_on(floor)
            .all
            .iter()
            .map(|it| it.id.clone())
            .collect();
        let list = self.list();
        let from = number(list, step);
        let before = ids.iter().rev().find(|id| number(list, id) <= from);
        before.or(ids.first()).cloned()
    }

    /// You move by yourself.
    fn moves(&mut self) {
        self.before = None;
        self.here.selected = None;
    }

    fn goes_by(&mut self, to: impl Fn(usize) -> usize) {
        self.moves();
        let stop = self
            .position()
            .and_then(|at| self.stops_here()?.all.get(to(at)));
        if let Some(stop) = stop.map(|stop| stop.id.clone()) {
            self.here.at.insert(self.here.floor.clone(), stop);
        }
    }

    fn comes_in(&mut self, floor: Floor) {
        let first = self
            .stops_on(&floor)
            .all
            .first()
            .map(|stop| stop.id.clone());
        if let Some(first) = first {
            self.here.at.insert(floor, first);
        }
    }
}

fn is_in(step: &ComparedStep, side: Side) -> bool {
    step.step.sides().on(side).is_some()
}

fn ids_on(floor: &StepFloor) -> Vec<InnerPath> {
    let steps: Vec<_> = match floor {
        StepFloor::Steps(steps) => steps.iter().collect(),
        StepFloor::Bands(bands) => bands.iter().flat_map(|band| &band.steps).collect(),
    };
    steps.into_iter().map(|it| it.id.clone()).collect()
}

/// The floor that this step stands on.
fn around(step: &InnerPath) -> Floor {
    let numbers = step.numbers();
    InnerPath::new(numbers[..numbers.len() - 1].to_vec()).ok()
}

/// Whether this floor is around the one in that step, or is that one.
fn is_around(floor: Option<&InnerPath>, step: &InnerPath) -> bool {
    let floor = floor.map_or(&[][..], InnerPath::numbers);
    step.numbers().starts_with(floor)
}
