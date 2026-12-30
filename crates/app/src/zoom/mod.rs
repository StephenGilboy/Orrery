//! The map as one continuous zoom: the System, its Applications, their Files and their Functions
//! (D-80, D-136).
//!
//! It draws the World it is given and works out nothing about the change (D-11).

mod arrows;
mod below;
mod camera;
mod following;
mod hand;
mod here;
mod input;
mod journey;
mod looks;
mod motion;
mod names;
mod outline;
mod paint;
mod parts;
mod pins;
mod reader;
mod row;
mod scene;
mod things;
mod words;

use std::collections::BTreeSet;
use std::sync::Arc;

use egui::accesskit::NodeId;
use egui::{Id, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use service::api::StepNumber;
use service::api::inside::{OpenFunctionError, SaidOfFunction};
use service::api::queries::Side;
use service::open::Origins;
use service::world::{BlockId, Function, Place, Presence, World};

use crate::look;
use crate::panels::letters::Letters;
use below::Does;
use camera::Pane;
use here::{Here, Way};
use input::{Clicks, Held};
use journey::Journey;
use names::Names;
use parts::{Insides, Spot, Steps};
use pins::Pins;
use reader::Told;
use row::{Chosen, Part};
use scene::Hit;
use things::{Holds, Map, On, Stands};

pub use camera::Camera;
pub use following::{Following, Move};
pub use motion::wants_less_motion;
pub use parts::{Opened, ReadInside};

/// How far inside the edge of the pane the line around the map with the focus is.
const FOCUS_IN: f32 = 2.0;

/// Where the reader's own hand went.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pressed {
    /// What the map goes to since a click or a key: a thing, or the System.
    pub gone_into: Option<BlockId>,
    /// Whether that is going out: to the System, to the thing you were in or were going to, or to
    /// one around it.
    pub is_out: bool,
    /// The thing that a key selected.
    pub selected: Option<BlockId>,
    /// The Function that Space was pressed on, once for each press (D-158): the selected one, or
    /// the one you are in or are going to. Whether its change can be folded is for the caller to
    /// say.
    pub switched: Vec<BlockId>,
    /// Whether Escape was pressed on the own floor of the Function that the map is of. Nothing
    /// happens on the map then (D-199).
    pub is_left: bool,
    /// What was done for the walk, while a value is followed.
    pub moves: Vec<Move>,
}

/// A move, and when it began, once that is known.
struct Moving {
    journey: Journey,
    began: Option<f64>,
}

/// The map of one Pull request.
pub struct Zoom {
    world: Arc<World>,
    /// The System's name.
    system: String,
    /// The Function that it is a map of, if it isn't of the System.
    only: Option<BlockId>,
    /// Where it was last drawn from.
    camera: Camera,
    moving: Option<Moving>,
    is_motion_reduced: bool,
    side: Side,
    step: StepNumber,
    selected: Option<Spot>,
    /// The steps of the Functions it was given.
    insides: Insides,
    names: Names,
    /// What was to be clicked when it was last drawn.
    hits: Vec<Hit>,
    clicks: Clicks,
    held: Option<Held>,
    /// Whether what a trackpad goes on to send began before the last move did.
    is_momentum_old: bool,
    /// How large the pane was, once it is known.
    size: Option<Vec2>,
    /// What a reader can press, as it was last told.
    items: Vec<(NodeId, Spot)>,
    /// Whether the map takes the focus once it is drawn, such as after a part of the way was pressed.
    takes_focus: bool,
    /// The button below the map, if it was there in the last frame.
    button: Option<Id>,
    /// For the row above the map.
    letters: Letters,
    following: Option<Following>,
    /// Where the new Functions came from.
    origins: Arc<Origins>,
    /// Whether the selected part is to be brought into the pane.
    shows_selected: bool,
}

impl Zoom {
    /// The map of this World with all of the System in the pane, as it is after the change, and in
    /// the first Step. The World doesn't have the System's name.
    pub fn new(world: Arc<World>, system: &str) -> Self {
        Self {
            system: system.to_owned(),
            only: None,
            names: Names::new(&world),
            world,
            camera: Camera::in_front_of(BlockId::system()),
            moving: None,
            is_motion_reduced: false,
            side: Side::Head,
            step: StepNumber::FIRST,
            selected: None,
            insides: Insides::default(),
            hits: vec![],
            clicks: Clicks::default(),
            held: None,
            is_momentum_old: false,
            size: None,
            items: vec![],
            takes_focus: false,
            button: None,
            letters: Letters::new(look::code(row::SIZE)),
            following: None,
            origins: Arc::default(),
            shows_selected: false,
        }
    }

    /// From now on this is the map of this Function alone, seen from in front of it, with nothing
    /// selected or followed (D-199). It shows After, or Before if only the base has the Function.
    /// Gives whether the World has it. If not, nothing changes.
    ///
    /// Nothing around the Function is drawn, named or gone to, and nothing that you do on this map
    /// is told in [`Pressed::gone_into`] or [`Pressed::switched`].
    pub fn open_only(&mut self, function: &BlockId) -> bool {
        let Some(presence) = self.function(function).map(|it| it.thing.presence) else {
            return false;
        };
        self.only = Some(function.clone());
        self.side = match presence {
            Presence::OnlyBase => Side::Base,
            Presence::InBoth | Presence::OnlyHead => Side::Head,
        };
        self.camera = Camera::in_front_of(function.clone());
        self.moving = None;
        self.selected = None;
        self.following = None;
        // What was drawn last is gone, and so is a press on it.
        self.hits.clear();
        self.items.clear();
        self.held = None;
        self.is_momentum_old = true;
        true
    }

    /// Calls the System this from now on.
    pub fn name_system(&mut self, name: &str) {
        name.clone_into(&mut self.system);
    }

    /// Says from now on where these new Functions came from.
    pub fn name_origins(&mut self, origins: Arc<Origins>) {
        self.origins = origins;
    }

    /// Where the map is seen from. During a move that is somewhere on the way.
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// Whether it is on its way to a thing.
    pub fn is_moving(&self) -> bool {
        self.moving.is_some()
    }

    /// The selected thing. None also while a part of a Function is selected.
    pub fn selected(&self) -> Option<&BlockId> {
        match &self.selected {
            Some(Spot::Thing(id)) => Some(id),
            Some(Spot::Part(..)) | None => None,
        }
    }

    /// Moves the map until this thing or the System fills the pane, and selects nothing. Nothing
    /// happens if the World lacks it.
    pub fn go_into(&mut self, id: &BlockId) {
        if self.sets_off(&id.clone().into()) {
            self.selected = None;
        }
    }

    /// Whether every move is to be over in one frame, for someone who asked their computer for
    /// less motion.
    pub fn reduce_motion(&mut self, is_reduced: bool) {
        self.is_motion_reduced = is_reduced;
    }

    /// Goes to this place at once. Nothing happens if the World lacks what it is on, or nothing can
    /// be seen from there. For a step whose floor can't be shown it is in front of its Function.
    pub fn look_from(&mut self, camera: Camera) {
        if camera.is_possible() && self.seen().way_to(&camera.on()).is_some() {
            self.camera = camera;
            self.moving = None;
            self.keeps_in(None);
            self.stays_on_a_floor();
        }
    }

    /// Makes this Step the one you are in. One that the World lacks changes nothing.
    pub fn go_to(&mut self, step: StepNumber) {
        if self.world.steps.contains(&step) {
            self.step = step;
        }
    }

    /// Shows this Commit. Everything stays where it is, unless you are in a step of a Function
    /// whose steps in this Commit can't be shown: then you are in front of the Function (D-177).
    /// A part of such a one isn't selected any more.
    pub fn show_side(&mut self, side: Side) {
        self.side = side;
        self.lets_go_of_a_part(None);
        self.stays_on_a_floor();
    }

    /// Shows what came of opening this Function on its floor, in place of what was there. It keeps
    /// the last two Functions that it was given, and a selected part isn't selected any more if it
    /// was in this one or in one that isn't kept. One that the World lacks changes nothing.
    pub fn show_inside(&mut self, read: ReadInside) {
        let (id, said) = (read.function.clone(), read.said.clone());
        let steps = self.function(&id).map(|function| read.steps_of(function));
        if let Some(steps) = steps {
            self.keeps(&id, steps, said);
        }
    }

    /// What is said of this Function, if its steps came with that and are kept. What is drawn of it
    /// is asked for here each time, since a newer one can take its place (D-211).
    pub fn said(&self, function: &BlockId) -> Option<&Arc<SaidOfFunction>> {
        self.insides.said(function)
    }

    /// Puts what is said of a Function now in the place of what it came with. Nothing else changes:
    /// neither where you are nor what is selected or followed. One that isn't kept any more, or
    /// whose steps are read anew, stays as it is.
    pub fn say(&mut self, function: &BlockId, said: Arc<SaidOfFunction>) {
        self.insides.say(function, said);
    }

    /// Says on the floor of this Function why its steps can't be read this time. Where that can
    /// help, a button below the map has [`Self::wants_inside`] give it again.
    pub fn say_why_not(&mut self, function: &BlockId, error: OpenFunctionError) {
        if self.function(function).is_some() {
            self.keeps(function, Steps::Failed(error), None);
        }
    }

    /// The Function whose steps are to be read now: the one that you go into or come near, if
    /// nothing is known of it. It is given once, and [`Self::show_inside`] or
    /// [`Self::say_why_not`] is to be called with what comes of it if [`Self::is_awaited`] says so
    /// then.
    pub fn wants_inside(&mut self) -> Option<BlockId> {
        let near = self.coming().filter(|id| self.function(id).is_some())?;
        self.insides.lacks(&near).then(|| {
            self.keeps(&near, Steps::Awaited, None);
            near
        })
    }

    /// Whether the steps of this Function are waited for. Not any more once you went into another
    /// one.
    pub fn is_awaited(&self, function: &BlockId) -> bool {
        self.insides.steps(function) == Some(&Steps::Awaited)
    }

    fn keeps(&mut self, function: &BlockId, steps: Steps, said: Option<Arc<SaidOfFunction>>) {
        let seen = &self.camera.on;
        self.insides.keep(function.clone(), steps, said, seen);
        self.lets_go_of_a_part(Some(function));
        self.stays_on_a_floor();
    }

    /// If you are in a step or on the way to one whose floor can't be shown, or not any more, you
    /// are in front of its Function at once (D-177).
    fn stays_on_a_floor(&mut self) {
        let map = self.seen();
        let is_there = |camera: &Camera| {
            let inside = map.insides.get(&camera.on);
            let floor = inside.and_then(|it| it.floor(map.side, camera.step.as_ref()));
            camera.step.is_none() || floor.is_some()
        };
        let end = self.moving.as_ref().map(|it| it.journey.end().clone());
        if let Some(end) = end.as_ref().filter(|end| !is_there(end)) {
            self.camera = Camera::in_front_of(end.on.clone());
            self.moving = None;
        } else if !is_there(&self.camera) {
            self.camera = Camera::in_front_of(self.camera.on.clone());
            // From there on to where it was going.
            if let Some(end) = end {
                self.sets_off(&end.on());
            }
        }
    }

    fn seen(&self) -> Map<'_> {
        Map {
            world: &self.world,
            insides: &self.insides,
            origins: &self.origins,
            side: self.side,
            only: self.only.as_ref(),
        }
    }

    fn function(&self, id: &BlockId) -> Option<&Function> {
        match things::way_to(&self.world, id)?.pop()? {
            Stands::Function(function) => Some(function),
            Stands::Group(_) | Stands::File(_) => None,
        }
    }

    /// What the map is on its way to, or else the innermost thing under the middle of the pane that
    /// has begun to open.
    fn coming(&self) -> Option<BlockId> {
        if let Some(moving) = &self.moving {
            return Some(moving.journey.end().on.clone());
        }
        // How open a thing is doesn't depend on the pane.
        let pane = Pane::without_room(Rect::ZERO);
        let way = Way::to(self.seen(), &self.camera, &pane)?;
        Some(way.coming(&pane).on().thing)
    }

    /// Selects this thing in place of what was, or nothing. What the map lacks changes nothing.
    pub fn select(&mut self, id: Option<BlockId>) {
        let is_there = |id: &BlockId| self.seen().way_to(&id.clone().into()).is_some();
        if id.as_ref().is_none_or(is_there) {
            self.selected = id.map(Spot::Thing);
        }
    }

    /// Draws the map in all the room there is and takes its clicks and keys. `left_out` are the
    /// things in which every change of the current Step is left out: Functions, Files, groups and
    /// the System (FU-0119).
    pub fn show(&mut self, ui: &mut Ui, left_out: &BTreeSet<BlockId>) -> Pressed {
        let (rect, map) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let pane = Pane::new(rect);
        if self
            .size
            .replace(rect.size())
            .is_some_and(|size| size != rect.size())
        {
            self.keeps_in(pane.as_ref());
        }
        let pressed = self.take_input(ui, &map, pane.as_ref());
        self.moves_on(ui, pane.as_ref());
        self.shows_what_is_selected(pane.as_ref());
        let hovered = self.hovered(ui, &map);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0, look::MAP);
        let selected = self.selected.as_ref();
        let pins = Pins::new(self.step, left_out, self.only.as_ref());
        let told = Told {
            map: Map {
                world: &self.world,
                insides: &self.insides,
                origins: &self.origins,
                side: self.side,
                only: self.only.as_ref(),
            },
            system: &self.system,
            names: &self.names,
            selected,
            pins,
        };
        // Of the floors on the way nobody has to hear.
        let moving = self.moving.as_ref();
        let to = moving.map_or(&self.camera, |moving| moving.journey.end());
        self.items = reader::tell(ui, &map, &told, to, pane);
        self.hits.clear();
        if let Some(pane) = pane {
            self.draw(ui, rect, &pane, pins, hovered.as_ref());
        }
        if let Some(name) = hovered.and_then(|spot| self.whole_name(&spot)) {
            let name = words::start(&name);
            map.clone().on_hover_text_at_pointer(name);
        }
        // Not before, or the key that pressed a button would be one of the map's as well.
        if std::mem::take(&mut self.takes_focus) {
            map.request_focus();
        }
        if map.has_focus() {
            // Not on the edge itself, since the panes beside it are white too.
            let line = Stroke::new(1.0, look::SELECTED);
            let around = rect.shrink(FOCUS_IN);
            painter.rect_stroke(around, 0, line, StrokeKind::Inside);
        }
        pressed
    }

    /// The map takes the focus once it is drawn.
    pub fn take_the_focus(&mut self) {
        self.takes_focus = true;
    }

    /// Draws the row for above the map, as wide as there is room: the way to where you are with a
    /// button for each part, and one for each Commit. The window calls it before `show`.
    pub fn show_way(&mut self, ui: &mut Ui) -> Pressed {
        let mut pressed = Pressed::default();
        // Where the map is and how open a thing is doesn't depend on the pane.
        let pane = Pane::without_room(Rect::ZERO);
        let map = Map {
            world: &self.world,
            insides: &self.insides,
            origins: &self.origins,
            side: self.side,
            only: self.only.as_ref(),
        };
        let Some(way) = Way::to(map, &self.camera, &pane) else {
            return pressed;
        };
        let here = way.here(&pane);
        let is_lacking = here.last().is_some_and(|it| map.is_lacking(it));
        let part = |on, name: &str, whole: &str| Part {
            on,
            name: words::start(name),
            whole: words::start(whole),
        };
        let system = || part(BlockId::system().into(), &self.system, &self.system);
        let mut parts: Vec<_> = self.only.is_none().then(system).into_iter().collect();
        parts.extend(here.on_the_map().iter().map(|it| {
            let whole = match it {
                Holds::Thing(stands) => names::whole(map, *stands),
                Holds::Step(part, _) => part.whole(self.side, names::LETTERS),
            };
            part(it.on(), &self.names.on_the_way(map, *it), &whole)
        }));
        // In a place of its own, or the map after it would be another one to egui with each part.
        let row = |ui: &mut Ui| row::show(ui, &mut self.letters, &parts, is_lacking, self.side);
        match ui.scope(row).inner {
            Some(Chosen::Part(on)) => {
                self.chosen(&on, &mut pressed);
                self.takes_focus = true;
            }
            Some(Chosen::Side(side)) => self.show_side(side),
            None => {}
        }
        pressed
    }

    /// Draws what goes below the map, in all the room there is: the words for the selected thing or
    /// part, or else for the one you are in or are going to, and what the keys do. `left_out` is as for
    /// [`Self::show`], and the window calls this after it.
    ///
    /// Beside a File or a Function that changed in another Step stands a button for going to that
    /// Step. It gives the thing when it is pressed. The map takes the focus then, and when the
    /// button goes while it has it.
    pub fn show_below(&mut self, ui: &mut Ui, left_out: &BTreeSet<BlockId>) -> Option<BlockId> {
        let named = self.named()?;
        let stands = things::way_to(&self.world, &named)?.pop();
        let pins = Pins::new(self.step, left_out, self.only.as_ref());
        let line = stands.map_or_else(
            || words::system(&self.system),
            |stands| words::line(self.seen(), stands, &pins),
        );
        let of_part = self.part_named().and_then(|(on, number)| {
            let inside = self.insides.get(&on.thing)?;
            let floor = inside.floor(self.side, on.step.as_ref())?;
            words::part(floor, number, self.side)
        });
        let line = of_part.unwrap_or(line);
        let elsewhere = stands
            .filter(|stands| !matches!(stands, Stands::Group(_)))
            .and_then(|stands| {
                let steps = &stands.thing().steps;
                let is_here = steps.contains(&self.step);
                steps.first().filter(|_| !is_here)
            });
        let elsewhere = elsewhere.map(|step| Does::GoesTo(*step));
        // Only where the floor says why, since only there it would be asked for again.
        let failed = self.coming().filter(|near| {
            let steps = self.insides.steps(near);
            let can_help = |error: &_| {
                matches!(
                    error,
                    OpenFunctionError::NoThread | OpenFunctionError::Repo(_)
                )
            };
            matches!(steps, Some(Steps::Failed(error)) if can_help(error))
        });
        let does = failed
            .as_ref()
            .map_or(elsewhere, |_| Some(Does::TriesAgain));
        let inside = self.going_or_here().map(|on| on.thing);
        let inside = inside.and_then(|function| self.insides.get(&function));
        let signs = inside.map_or(&[][..], |inside| inside.signs(self.side));
        let button = below::show(ui, &line, signs, self.only.is_some(), does);
        let is_pressed = button.as_ref().is_some_and(|button| button.is_pressed);
        if let Some(failed) = failed.filter(|_| is_pressed) {
            self.insides.forget(&failed);
        }
        let before = std::mem::replace(&mut self.button, button.map(|button| button.id));
        // When the Marker comes to its Step by itself, the button goes with the focus on it.
        let is_gone = self.button.is_none()
            && before.is_some_and(|id| ui.memory(|memory| memory.has_focus(id)));
        if is_gone {
            // Nobody pressed anything, so egui wouldn't draw another frame, in which it gets it.
            ui.ctx().request_repaint();
        }
        self.takes_focus |= is_pressed || is_gone;
        (is_pressed && does == elsewhere).then_some(named)
    }

    /// The thing that the words below the map are about: the selected one or the Function of the
    /// selected part, or else the one you are in or are going to.
    fn named(&self) -> Option<BlockId> {
        let selected = self.selected.as_ref().map(|spot| match spot {
            Spot::Thing(id) => id.clone(),
            Spot::Part(on, _) => on.thing.clone(),
        });
        selected.or_else(|| Some(self.going_or_here()?.thing))
    }

    /// The part that they are about: the selected one, or else the step you are in or are going to.
    fn part_named(&self) -> Option<(On, usize)> {
        let spot = match &self.selected {
            Some(spot) => spot.clone(),
            None => self.spot_of(&self.going_or_here()?)?,
        };
        match spot {
            Spot::Thing(_) => None,
            Spot::Part(on, number) => Some((on, number)),
        }
    }

    /// What this looks like from outside. None for a step in a Function whose steps aren't known.
    fn spot_of(&self, on: &On) -> Option<Spot> {
        match &on.step {
            None => Some(Spot::Thing(on.thing.clone())),
            Some(step) => self.insides.get(&on.thing)?.spot_of(step),
        }
    }

    /// Selects nothing if a part is selected that isn't to be seen: in the Function that was given
    /// anew, in one that isn't kept, or in a Commit that can't be shown.
    /// Such a part can't be clicked either, nor pressed by a reader, before the map is drawn again.
    fn lets_go_of_a_part(&mut self, anew: Option<&BlockId>) {
        let (insides, side) = (&self.insides, self.side);
        let is_seen = |spot: &Spot| match spot {
            Spot::Thing(_) => true,
            Spot::Part(On { thing, .. }, _) => {
                let inside = insides.get(thing);
                anew != Some(thing) && inside.is_some_and(|inside| !inside.is_missing(side))
            }
        };
        self.hits.retain(|hit| is_seen(&hit.of));
        self.items.retain(|(_, spot)| is_seen(spot));
        self.selected.take_if(|spot| !is_seen(spot));
    }

    /// Where everything on this floor stands, in the order of the World or of the code.
    fn places_on(&self, here: &Here<'_>) -> Vec<Place> {
        match here.floor() {
            Some(floor) => floor.parts.iter().map(|part| part.place).collect(),
            None => {
                let on = here.things();
                on.iter().map(|it| it.thing().place).collect()
            }
        }
    }

    /// What it says at the pointer. The System has no name there.
    fn whole_name(&self, spot: &Spot) -> Option<String> {
        match spot {
            Spot::Thing(id) => {
                let stands = things::way_to(&self.world, id)?.pop()?;
                Some(names::whole(self.seen(), stands))
            }
            Spot::Part(on, number) => {
                let inside = self.insides.get(&on.thing)?;
                let floor = inside.floor(self.side, on.step.as_ref())?;
                let part = floor.parts.get(*number)?;
                Some(part.whole(self.side, names::LETTERS))
            }
        }
    }

    /// What is under the pointer. None while anything moves.
    fn hovered(&self, ui: &Ui, map: &Response) -> Option<Spot> {
        if self.is_moving() || self.is_dragged() || !map.hovered() {
            return None;
        }
        let at = ui.input(|input| input.pointer.hover_pos())?;
        self.seen_at(at).cloned()
    }

    fn keeps_in(&mut self, pane: Option<&Pane>) {
        // How far you can go from one Function is the same in every pane, also in one with no room.
        let no_room = self.only.is_some().then(|| Pane::without_room(Rect::ZERO));
        if let Some(pane) = pane.or(no_room.as_ref()) {
            self.camera = hand::kept_in(self.seen(), self.camera.clone(), pane);
        }
    }

    fn draw(&mut self, ui: &Ui, rect: Rect, pane: &Pane, pins: Pins<'_>, hovered: Option<&Spot>) {
        let map = Map {
            world: &self.world,
            insides: &self.insides,
            origins: &self.origins,
            side: self.side,
            only: self.only.as_ref(),
        };
        let Some(way) = Way::to(map, &self.camera, pane) else {
            return;
        };
        let painter = ui.painter_at(rect);
        let spots = [self.selected.as_ref(), hovered];
        let mut scene = scene::scene(map, &way, spots, pins, self.following.as_ref(), pane);
        paint::paint(&painter, std::mem::take(&mut scene.pieces));
        let names = self.names.write(ui, rect, &mut scene, hovered);
        paint::paint(&painter, names);
        self.hits = scene.hits;
    }

    /// Starts a move until this fills the pane. Gives whether there is a way to it.
    fn sets_off(&mut self, on: &On) -> bool {
        let to = Camera::in_front(on.clone());
        let journey = Journey::new(self.seen(), self.camera.clone(), to);
        let Some(journey) = journey else {
            return false;
        };
        let began = None;
        self.moving = Some(Moving { journey, began });
        self.is_momentum_old = true;
        true
    }

    /// Goes on with a move, if there is one.
    fn moves_on(&mut self, ui: &Ui, pane: Option<&Pane>) {
        let Some(moving) = &mut self.moving else {
            return;
        };
        let now = ui.input(|input| input.time);
        let gone = now - *moving.began.get_or_insert(now);
        if self.is_motion_reduced || gone >= moving.journey.time() {
            self.camera = moving.journey.end().clone();
            self.moving = None;
        } else {
            self.camera = moving.journey.at(gone);
            self.keeps_in(pane);
        }
        ui.ctx().request_repaint();
    }
}
