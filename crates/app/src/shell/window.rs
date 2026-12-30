//! The window with a Pull request open: the bar, the steps, the map and the diff.

use std::collections::BTreeSet;
use std::sync::Arc;

use egui::accesskit::Role;
use egui::{Id, Rect, Sense, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use service::api::inside::{OpenFunctionError, SaidOfFunction};
use service::api::queries::StepDiff;
use service::api::{Command, PullRequestId, PullRequestState};
use service::open::OpenWarning;
use service::world::BlockId;

use super::bar::{self, Facts};
use super::beside::Beside;
use super::following::{Around, BEGIN};
use super::{AskShell, Focus, Press, SaidNumber, Shell, diagnostics, take_focus, warnings, words};
use crate::follow::route::{self, Called, Route};
use crate::look;
use crate::panels::draw::{self, Look};
use crate::panels::{Ask, CommandNumber, DiffAsk, Led, Panes};
use crate::touched::{LedTo, List};
use crate::zoom::{ReadInside, Zoom};

/// How wide the steps are at the most, and how much of a narrow window they take.
const STEPS: f32 = 420.0;
const OF_ALL: f32 = 0.4;
/// How the map and the diff share the rest.
const MAP: f32 = 580.0;
const DIFF: f32 = 440.0;
/// How high what is written below the map is. Without room for the map it goes.
const BELOW: f32 = 97.0;
/// How high the row above the list is, and what is free around what stands in it.
const TITLE: f32 = 40.0;
const IN_TITLE: f32 = 8.0;

/// What is shown of the Pull request that is open.
pub(super) struct Window {
    pub(super) id: PullRequestId,
    /// The newest state, a copy of which is cheap.
    now: PullRequestState,
    /// What went wrong beside it, in the order in which it is told.
    pub(super) warnings: Vec<OpenWarning>,
    facts: Facts,
    pub(super) panes: Panes,
    pub(super) list: List,
    pub(super) map: Zoom,
    around: Around,
    route: Route,
    /// The code of a Function of the route.
    pub(super) beside: Beside,
    /// The Function whose map has the room of the list, with its File.
    on_map: Option<LedTo>,
    /// What the diff was led to when the list was last told.
    told: Option<LedTo>,
    /// The ask for what is said now of the Function on the open map, until its answer is there
    /// or a map is opened.
    awaits_said: Option<SaidNumber>,
}

impl Window {
    pub(super) fn new(state: PullRequestState, is_whole_file: bool) -> Self {
        let summary = &state.opened.summary;
        let number = summary.message.number;
        // It has a Function on it once it is seen, so the System needs no name.
        let mut map = Zoom::new(state.opened.world.clone(), "");
        map.go_to(state.walkthrough.marker());
        map.name_origins(state.opened.origins.clone());
        let mut list = List::new(state.opened.touched.clone(), state.walkthrough.marker());
        list.name_origins(state.opened.origins.clone());
        Self {
            id: summary.id.clone(),
            warnings: warnings::sorted(&state.opened.warnings),
            facts: Facts {
                number: number.map(|number| format!("PR #{number}")),
                commits: words::commits(&summary.id),
            },
            list,
            map,
            around: Around::default(),
            route: Route::default(),
            beside: Beside::default(),
            on_map: None,
            told: None,
            awaits_said: None,
            now: state.clone(),
            panes: Panes::new(state).with_whole_file(is_whole_file),
        }
    }

    /// Shows the state as it is now, if it is of this Pull request. Where the map is and what you
    /// selected on it stays (D-158).
    pub(super) fn update(&mut self, state: PullRequestState) {
        if state.id() != &self.id {
            return;
        }
        let marker = state.walkthrough.marker();
        self.map.go_to(marker);
        self.list.go_to(marker);
        self.now = state.clone();
        self.panes.update(state);
        if self.tell_led_to()
            && let Some(led_to) = &self.told
        {
            // The one that you chose last is selected again, whatever was since (D-117).
            self.list.reveal(led_to);
        }
    }

    /// Tells the list what the diff was led to, and gives whether that is another one.
    fn tell_led_to(&mut self) -> bool {
        let led_to = self.panes.led_to();
        if led_to == self.told.as_ref().map(|told| &told.change) {
            return false;
        }
        self.told = led_to.and_then(|change| {
            Some(LedTo {
                file: self.panes.file_of(change)?,
                change: change.clone(),
            })
        });
        self.list.mark(self.told.as_ref());
        true
    }

    /// Puts the map of this Function in the room of the list, or in that of the one that is open
    /// (D-199). The diff stays where it is. While a value is followed there is no button for it.
    fn put_map(&mut self, function: BlockId) {
        let Some(file) = self.panes.file_of(&function) else {
            return;
        };
        if !self.map.open_only(&function) {
            return;
        }
        self.map.take_the_focus();
        self.route = Route::default();
        self.awaits_said = None;
        self.on_map = Some(LedTo {
            change: function,
            file,
        });
    }

    /// The Function whose map is there, and of which Pull request.
    pub(super) fn open_map(&self) -> Option<(&PullRequestId, &BlockId)> {
        let map = self.on_map.as_ref()?;
        Some((&self.id, &map.change))
    }

    /// Puts the list back, at the Function whose map was there, which ends following.
    fn back_to_list(&mut self) {
        if let Some(was) = self.on_map.take() {
            self.around.ends(&mut self.map);
            self.beside.close();
            self.list.come_back_to(&was);
        }
    }

    /// Takes what came of reading the steps of a Function. One is dropped if you went into another since, and
    /// so are the steps in another Pull request.
    pub(super) fn inside(
        &mut self,
        function: &BlockId,
        answer: Result<(PullRequestId, ReadInside), OpenFunctionError>,
    ) {
        if !self.map.is_awaited(function) {
            return;
        }
        match answer {
            Ok((of, read)) if of == self.id => self.map.show_inside(read),
            // The window is about to have the other one.
            Ok(_) | Err(OpenFunctionError::NotOpen) => {}
            Err(error) => self.map.say_why_not(function, error),
        }
    }

    /// Asks for the steps of the Function that you go into, unless they are known or on their way.
    fn ask_inside(&mut self, ask: &mut dyn AskShell) {
        if let Some(function) = self.map.wants_inside() {
            ask.inside(&self.id, &function);
        }
    }

    pub(super) fn said_on_map(&self) -> Option<&Arc<SaidOfFunction>> {
        self.map.said(&self.on_map.as_ref()?.change)
    }

    /// Asks for what is said of the Function on the map if the newest state has something else than
    /// is shown. One ask is on its way at a time, however often Claude says something.
    fn ask_said(&mut self, ask: &mut dyn AskShell) {
        let Some(map) = self.on_map.as_ref().filter(|_| self.awaits_said.is_none()) else {
            return;
        };
        if let Some(old) = self.said_on_map().filter(|old| !old.is_as_in(&self.now)) {
            self.awaits_said = Some(ask.said(&map.change, old, &self.now));
        }
    }

    /// Takes what is said of a Function now. The answer for one that you left is there when you come
    /// back to it.
    pub(super) fn said(
        &mut self,
        number: SaidNumber,
        function: &BlockId,
        said: Option<SaidOfFunction>,
    ) {
        self.awaits_said.take_if(|awaited| *awaited == number);
        if let Some(said) = said {
            self.map.say(function, Arc::new(said));
        }
    }
}

/// Draws all of it, and gives whether you want another one.
pub(super) fn show(
    shell: &mut Shell,
    ui: &mut Ui,
    room: Rect,
    ask: &mut dyn AskShell,
) -> Option<Press> {
    let repository = shell.repository.as_ref()?;
    let open = shell.pull_request.as_mut()?;
    let window = &mut open.window;
    let top = room.with_max_y(room.min.y + bar::HEIGHT);
    let buttons = [diagnostics::NAME, "Pick another pull request"];
    let facts = Some(&window.facts);
    let [diagnostics, another] =
        bar::show(ui, top, &mut shell.fonts, &repository.name, facts, buttons);

    if shell
        .focus_due
        .take_if(|due| *due == Focus::Diagnostics)
        .is_some()
    {
        take_focus(&diagnostics);
    }
    let mut below = room.with_min_y(top.max.y.min(room.max.y));
    let checkout = &repository.checkout;
    let is_dismissed = |it: &&OpenWarning| shell.dismissed.has(checkout, &window.id, it);
    let mut left = window.warnings.iter().filter(|it| !is_dismissed(it));
    let first = left.next();
    // What is about Claude comes last.
    let more = left.count() + usize::from(first.is_some() && shell.claude.is_some());
    let sentence = match (first, &shell.claude) {
        (Some(warning), _) => Some(words::warning(&open.name, warning)),
        (None, claude) => claude.clone(),
    };
    if let Some(sentence) = sentence {
        let letters = &mut shell.fonts.text;
        let (end, is_pressed) = warnings::show(ui, below, letters, &sentence, more);
        below.min.y = end;
        if is_pressed {
            if let Some(warning) = first.cloned() {
                shell
                    .dismissed
                    .add(checkout, open.asked, &window.id, warning);
            } else {
                shell.claude = None;
            }
            if more == 0 {
                window.panes.take_the_focus();
            }
            ui.ctx().request_repaint();
        }
    }
    let [steps, map, diff] = places(below);
    let was_about = window.panes.is_about();
    let mut watched = Watched {
        ask,
        is_marker_moved: false,
    };
    let is_for_the_diff = window
        .panes
        .show_steps(&mut pane(ui, steps, "steps"), &mut watched);
    if is_for_the_diff || watched.is_marker_moved || (was_about && !window.panes.is_about()) {
        window.around.ends(&mut window.map);
        window.beside.close();
    }
    if window.panes.is_about() {
        let mut place = pane(ui, map.union(diff), "about");
        window.panes.show_about(&mut place, ask);
    } else {
        show_things_and_diff(window, ui, map, diff, ask);
    }
    shell.is_whole_file = window.panes.is_whole_file();
    if draw::is_pressed(ui, &diagnostics) {
        Some(Press::ToDiagnostics)
    } else {
        // `Close` was in its place, and the key can still be down.
        draw::is_pressed(ui, &another).then_some(Press::ToList)
    }
}

/// Draws the diff and beside it the list, or the map of a Function of one of the two.
fn show_things_and_diff(
    window: &mut Window,
    ui: &mut Ui,
    things: Rect,
    diff: Rect,
    ask: &mut dyn AskShell,
) {
    let (map_of, is_left) = if window.on_map.is_some() {
        (None, show_map(window, ui, things, ask))
    } else {
        (show_list(window, ui, things, ask), false)
    };
    let led = if window.beside.function().is_some() {
        let mut place = pane(ui, diff, "beside");
        if window.beside.show(&mut place, &window.id, ask) {
            close_beside(window, ui);
        }
        Led::default()
    } else if window.around.is_followed() {
        window.around.show_code(&mut pane(ui, diff, "code"));
        Led::default()
    } else {
        window.panes.show_diff(&mut pane(ui, diff, "diff"), ask)
    };
    window.tell_led_to();
    if led.went_to.is_some()
        && window.on_map.is_none()
        && let Some(led_to) = &window.told
    {
        // The next frame goes there. It is no press on the list, so the diff stays.
        window.list.reveal(led_to);
    }
    if is_left {
        window.back_to_list();
    }
    if let Some(function) = map_of.or(led.map_of) {
        window.put_map(function);
    }
    if window.on_map.is_some() {
        window.ask_inside(ask);
        window.ask_said(ask);
    }
}

/// Draws the list below its title (D-181), and gives the Function whose map is wanted.
fn show_list(
    window: &mut Window,
    ui: &mut Ui,
    room: Rect,
    ask: &mut dyn AskShell,
) -> Option<BlockId> {
    let edge = (room.min.y + TITLE).min(room.max.y);
    let title = room.with_max_y(edge);
    let place = pane(ui, title, "title");
    let line = title.shrink(IN_TITLE);
    let words = draw::plain(words::TOUCHED, look::semibold(14.0), look::TEXT);
    let words = draw::fit(words, (line.width() - IN_TITLE).max(0.0), 1);
    let galley = place.painter().layout_job(words);
    let at = pos2(
        line.min.x + IN_TITLE / 2.0,
        line.center().y - galley.size().y / 2.0,
    );
    place.painter().galley(at, galley, look::TEXT);
    let line = place.interact(line, Id::unique("title of the list"), Sense::hover());
    line.widget_info(|| WidgetInfo::labeled(Role::Label, true, words::TOUCHED));

    let pressed = window
        .list
        .show(&mut pane(ui, room.with_min_y(edge), "list"));
    if let Some(id) = pressed.opened {
        window.panes.open(&id);
    }
    if let Some(id) = pressed.selected {
        window.panes.go_there_instead(&id);
    }
    if let Some(id) = pressed.goes_to {
        window.panes.go_to(&id, ask);
    }
    pressed.map_of
}

/// Draws the map with the way there and its words (D-158), and gives whether the list is wanted.
fn show_map(window: &mut Window, ui: &mut Ui, room: Rect, ask: &mut dyn AskShell) -> bool {
    // No pin of one Function is grey (D-199).
    let folded = BTreeSet::new();
    let clip = room.intersect(ui.clip_rect());
    let wide = draw::small_width(ui, words::LIST);
    let beside = room.with_max_x(room.min.x + IN_TITLE + wide);
    let mut place = pane(ui, beside, "to the list");
    let corner = beside.min + vec2(IN_TITLE, IN_TITLE);
    let button = Rect::from_min_size(corner, vec2(wide, draw::SMALL));
    let is_pressed = is_pressed_at(&mut place, button, words::LIST);
    let mut way = pane(ui, room.with_min_x(beside.max.x), "way");
    way.set_clip_rect(clip);
    let by_way = window.map.show_way(&mut way);
    let edge = way.min_rect().max.y.min(room.max.y);
    let mut left = room.with_min_y(edge);
    let subject = window.around.subject(&window.map);
    if let Some(of) = &subject {
        let side = window.map.side();
        let high = window.around.height(ui, of, side, left.width());
        let [above, rest] = left.split_top_bottom_at_y(left.min.y + high).into();
        let mut place = pane(ui, above, "what goes in");
        window.around.show_inputs(&mut place, of, &mut window.map);
        left = rest;
    }
    if subject.is_some() {
        left = show_route(window, ui, left, ask);
    }
    let is_followed = window.around.is_followed();
    if let Some(of) = subject.as_ref().filter(|_| !is_followed) {
        let [rest, begin] = left.split_top_bottom_at_y(left.max.y - BEGIN).into();
        let mut place = pane(ui, begin, "begin");
        window.around.show_begin(&mut place, of, &mut window.map);
        left = rest;
    }
    let below = if is_followed {
        Around::height_below(left.height())
    } else if left.height() > BELOW {
        BELOW
    } else {
        0.0
    };
    let [on_it, below] = left.split_top_bottom_at_y(left.max.y - below).into();
    let by_hand = window.map.show(&mut pane(ui, on_it, "map"), &folded);
    let is_left = is_pressed || by_hand.is_left;
    let moves = [by_way.moves, by_hand.moves].concat();
    window.around.moved(moves, &mut window.map);
    if is_followed {
        let mut place = pane(ui, below, "card");
        window.around.show_below(&mut place, &mut window.map);
    } else if below.is_positive() {
        let mut place = pane(ui, below, "below the map");
        if let Some(id) = window.map.show_below(&mut place, &folded) {
            window.panes.go_to(&id, ask);
        }
    }
    let is_there = window.beside.side() == Some(window.map.side());
    if window.around.take_led() || !is_there {
        window.beside.close();
    }
    is_left
}

/// Draws the row with how a call gets here, if Claude could say that of this Function (D-218). Gives
/// what is left below it, which is the same with a route and without one.
fn show_route(window: &mut Window, ui: &mut Ui, room: Rect, ask: &mut dyn AskShell) -> Rect {
    let on_map = window.on_map.as_ref();
    let said = on_map.and_then(|on_map| window.map.said(&on_map.change));
    let Some(said) = said.filter(|said| said.can_be_explained()) else {
        return room;
    };
    let side = window.map.side();
    let route = said.route(side);
    let called = (!route.is_empty()).then(|| Called {
        route,
        by: said.by(),
        open: window.beside.function(),
    });
    let [row, rest] = room
        .split_top_bottom_at_y((room.min.y + route::HEIGHT).min(room.max.y))
        .into();
    let done = window.route.show(&mut pane(ui, row, "called by"), called);
    if done.has_lost_the_focus {
        window.map.take_the_focus();
    }
    if done.is_escaped
        || (done.pressed.is_some() && done.pressed.as_ref() == window.beside.function())
    {
        close_beside(window, ui);
    } else if let Some(name) = done.pressed {
        window.beside.open(&window.id, side, name, ask);
    }
    rest
}

/// Closes the code of a Function of the route, and the name in the row has the focus again.
fn close_beside(window: &mut Window, ui: &Ui) {
    if let Some(name) = window.beside.close() {
        window.route.take_the_focus(&name);
        ui.ctx().request_repaint();
    }
}

/// Draws a small button in this place, and gives whether it was pressed.
fn is_pressed_at(ui: &mut Ui, place: Rect, name: &str) -> bool {
    let mut ui = ui.new_child(UiBuilder::new().max_rect(place));
    let button = draw::small_button(&mut ui, name, Look::Other);
    draw::is_pressed(&ui, &button)
}

/// Passes on what the panes ask for, and sees whether that moves the Marker.
struct Watched<'a> {
    ask: &'a mut dyn AskShell,
    is_marker_moved: bool,
}

impl Ask for Watched<'_> {
    fn walk(&mut self, of: &PullRequestId, command: Command) -> CommandNumber {
        self.is_marker_moved |= matches!(command, Command::MoveMarker(_));
        self.ask.walk(of, command)
    }

    fn diff(&mut self, wanted: &DiffAsk) {
        self.ask.diff(wanted);
    }

    fn free(&mut self, diff: StepDiff) {
        self.ask.free(diff);
    }
}

/// The places of the steps, the map and the diff, from left to right.
fn places(room: Rect) -> [Rect; 3] {
    let steps = (room.width() * OF_ALL).min(STEPS).round();
    let map = ((room.width() - steps) * MAP / (MAP + DIFF)).round();
    let [first, second] = [room.min.x + steps, room.min.x + steps + map];
    [
        room.with_max_x(first),
        room.with_min_x(first).with_max_x(second),
        room.with_min_x(second),
    ]
}

/// A part of the window. What is drawn in it keeps to it by itself. Its id is its own, so that it
/// keeps the focus when the bar tells more or less.
fn pane(ui: &mut Ui, room: Rect, name: &str) -> Ui {
    ui.new_child(
        UiBuilder::new()
            .scope_id(Id::unique(("pane", name)))
            .max_rect(room),
    )
}
