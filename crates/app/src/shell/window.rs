//! The window with a Pull request open: the bar, the steps, the map and the diff.

use egui::{Id, Rect, Ui, UiBuilder};
use service::api::inside::OpenFunctionError;
use service::api::queries::StepDiff;
use service::api::{Command, PullRequestId, PullRequestState};
use service::open::OpenWarning;
use service::world::BlockId;

use super::bar::{self, Facts};
use super::following::{Around, BEGIN};
use super::{AskShell, Focus, Press, Shell, diagnostics, take_focus, warnings, words};
use crate::panels::{Ask, DiffAsk, Panes, draw};
use crate::zoom::{ReadInside, Zoom};

/// How wide the steps are at the most, and how much of a narrow window they take.
const STEPS: f32 = 420.0;
const OF_ALL: f32 = 0.4;
/// How the map and the diff share the rest.
const MAP: f32 = 580.0;
const DIFF: f32 = 440.0;
/// How high what is written below the map is. Without room for the map it goes.
const BELOW: f32 = 97.0;

/// What is shown of the Pull request that is open.
pub(super) struct Window {
    pub(super) id: PullRequestId,
    /// What went wrong beside it, in the order in which it is told.
    pub(super) warnings: Vec<OpenWarning>,
    facts: Facts,
    pub(super) panes: Panes,
    pub(super) map: Zoom,
    around: Around,
}

impl Window {
    pub(super) fn new(state: PullRequestState, is_whole_file: bool) -> Self {
        let summary = &state.opened.summary;
        let number = summary.message.number;
        // Its Repository, which has the System's name, can still be opening.
        let mut map = Zoom::new(state.opened.world.clone(), "");
        map.go_to(state.walkthrough.marker());
        Self {
            id: summary.id.clone(),
            warnings: warnings::sorted(&state.opened.warnings),
            facts: Facts {
                number: number.map(|number| format!("PR #{number}")),
                commits: words::commits(&summary.id),
            },
            map,
            around: Around::default(),
            panes: Panes::new(state).with_whole_file(is_whole_file),
        }
    }

    /// Shows the state as it is now, if it is of this Pull request. Where the map is and what you
    /// selected on it stays (D-158).
    pub(super) fn update(&mut self, state: PullRequestState) {
        if state.id() != &self.id {
            return;
        }
        self.map.go_to(state.walkthrough.marker());
        self.panes.update(state);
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
    }
    if window.panes.is_about() {
        let mut place = pane(ui, map.union(diff), "about");
        window.panes.show_about(&mut place, ask);
    } else {
        show_map_and_diff(window, ui, map, diff, ask);
    }
    shell.is_whole_file = window.panes.is_whole_file();
    if draw::is_pressed(ui, &diagnostics) {
        Some(Press::ToDiagnostics)
    } else {
        // `Close` was in its place, and the key can still be down.
        draw::is_pressed(ui, &another).then_some(Press::ToList)
    }
}

/// Draws the two, each of which leads to the other (D-158).
fn show_map_and_diff(
    window: &mut Window,
    ui: &mut Ui,
    map: Rect,
    diff: Rect,
    ask: &mut dyn AskShell,
) {
    let folded = window.panes.folded_things();
    let mut place = pane(ui, map, "way");
    place.set_clip_rect(map.intersect(ui.clip_rect()));
    let by_way = window.map.show_way(&mut place);
    let mut left = map.with_min_y(place.min_rect().max.y.min(map.max.y));
    let subject = window.around.subject(&window.map);
    if let Some(of) = &subject {
        let side = window.map.side();
        let high = window.around.height(ui, of, side, left.width());
        let [above, rest] = left.split_top_bottom_at_y(left.min.y + high).into();
        let mut place = pane(ui, above, "what goes in");
        window.around.show_inputs(&mut place, of, &mut window.map);
        left = rest;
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
    let gone_into = by_hand.gone_into.clone().or(by_way.gone_into.clone());
    let moves = [by_way.moves.clone(), by_hand.moves.clone()].concat();
    window
        .around
        .moved(moves, gone_into.as_ref(), &mut window.map);
    for pressed in [by_way, by_hand] {
        match pressed.gone_into {
            Some(id) if pressed.is_out => window.panes.select(&id),
            Some(id) => window.panes.open(&id),
            None => {}
        }
        for change in &pressed.switched {
            window.panes.switch(change);
        }
    }
    if is_followed {
        let mut place = pane(ui, below, "card");
        window.around.show_below(&mut place, &mut window.map);
    } else if below.is_positive() {
        let mut place = pane(ui, below, "below the map");
        if let Some(id) = window.map.show_below(&mut place, &folded) {
            window.panes.go_to(&id, ask);
        }
    }
    if window.around.is_followed() {
        window.around.show_code(&mut pane(ui, diff, "code"));
    } else if let Some(change) = window.panes.show_diff(&mut pane(ui, diff, "diff"), ask) {
        // The next frame goes there. It is no press on the map, so the diff stays.
        window.map.go_into(&change);
    }
    window.ask_inside(ask);
}

/// Passes on what the panes ask for, and sees whether that moves the Marker.
struct Watched<'a> {
    ask: &'a mut dyn AskShell,
    is_marker_moved: bool,
}

impl Ask for Watched<'_> {
    fn walk(&mut self, of: &PullRequestId, command: Command) {
        self.is_marker_moved |= matches!(command, Command::MoveMarker(_));
        self.ask.walk(of, command);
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
