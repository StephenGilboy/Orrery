//! The window with a Pull request open: the bar, the steps, the map and the diff.

use egui::{Id, Rect, Ui, UiBuilder};
use service::api::{PullRequestId, PullRequestState};
use service::map::BlockId;
use service::open::OpenWarning;
use service::steps::StepNumber;

use super::bar::{self, Facts};
use super::{AskShell, Focus, Press, Shell, diagnostics, take_focus, warnings, words};
use crate::panels::{Panes, draw};
use crate::strata::{CurrentStep, Pressed, Strata};

/// How wide the steps are at the most, and how much of a narrow window they take.
const STEPS: f32 = 420.0;
const OF_ALL: f32 = 0.4;
/// How the map and the diff share the rest.
const MAP: f32 = 580.0;
const DIFF: f32 = 440.0;

/// What is shown of the Pull request that is open.
pub(super) struct Window {
    pub(super) id: PullRequestId,
    /// What went wrong beside it, in the order in which it is told.
    pub(super) warnings: Vec<OpenWarning>,
    facts: Facts,
    pub(super) panes: Panes,
    map: Strata,
    /// The Step that the map is on.
    step: StepNumber,
}

impl Window {
    pub(super) fn new(state: PullRequestState, is_whole_file: bool) -> Self {
        let summary = &state.opened.summary;
        let number = summary.message.number;
        let map = Strata::new(state.opened.scene.clone(), current_step(&state));
        Self {
            id: summary.id.clone(),
            warnings: warnings::sorted(&state.opened.warnings),
            facts: Facts {
                number: number.map(|number| format!("PR #{number}")),
                commits: words::commits(&summary.id),
            },
            map,
            step: state.walkthrough.marker(),
            panes: Panes::new(state).with_whole_file(is_whole_file),
        }
    }

    /// Shows the state as it is now, if it is of this Pull request. The map goes along only when
    /// the Marker is on another Step, so that what you selected on it stays when a Narration comes.
    pub(super) fn update(&mut self, state: PullRequestState) {
        if state.id() != &self.id {
            return;
        }
        let step = state.walkthrough.marker();
        if std::mem::replace(&mut self.step, step) != step {
            self.map.go_to(current_step(&state));
        }
        if let Some(block) = self.panes.update(state) {
            self.map.select(&block);
        }
    }
}

fn current_step(state: &PullRequestState) -> CurrentStep {
    let number = state.walkthrough.marker();
    let mut steps = state.opened.steps.as_slice().iter();
    let step = steps.find(|step| step.number() == number);
    let files = step.map_or(&[][..], |step| step.files());
    let files = files.iter().map(|file| BlockId::file(file.change().path()));
    CurrentStep {
        number,
        files: files.collect(),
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
    window.panes.show_steps(&mut pane(ui, steps, "steps"), ask);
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

/// Draws the two, each of which leads to the other (D-111).
fn show_map_and_diff(
    window: &mut Window,
    ui: &mut Ui,
    map: Rect,
    diff: Rect,
    ask: &mut dyn AskShell,
) {
    let pressed = window
        .map
        .show(&mut pane(ui, map, "map"), window.panes.folded());
    // The map takes a click before the keys of the same frame.
    if let Some(block) = &pressed.clicked {
        window.panes.open(block);
    }
    for change in &pressed.switched {
        window.panes.switch(change);
    }
    if let Some(block) = &pressed.selected {
        window.panes.select(block);
    }
    if let Some(block) = &pressed.activated {
        window.panes.go_to(block, ask);
    }
    if pressed != Pressed::default() {
        // The map is drawn already, and a press can have opened or folded something on it.
        ui.ctx().request_repaint();
    }
    let selected = window.map.selected();
    let mut place = pane(ui, diff, "diff");
    if let Some(change) = window.panes.show_diff(&mut place, selected, ask) {
        // The next frame draws it on the map. It is no press there, so the diff stays.
        window.map.select(&change);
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
