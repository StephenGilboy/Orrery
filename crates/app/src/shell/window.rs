//! The window with a Pull request open: the bar, the steps, the map and the diff.

use egui::{Id, Rect, Ui, UiBuilder};
use service::api::{PullRequestId, PullRequestState};
use service::map::BlockId;
use service::steps::StepNumber;

use super::bar::{self, Facts};
use super::{AskShell, Press, Shell, words};
use crate::panels::Panes;
use crate::strata::{CurrentStep, Strata};

/// How wide the steps are at the most, and how much of a narrow window they take.
const STEPS: f32 = 420.0;
const OF_ALL: f32 = 0.4;
/// How the map and the diff share the rest.
const MAP: f32 = 580.0;
const DIFF: f32 = 440.0;

/// What is shown of the Pull request that is open.
pub(super) struct Window {
    id: PullRequestId,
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
        self.panes.update(state);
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
    let name = &shell.repository.as_ref()?.name;
    let window = &mut shell.pull_request.as_mut()?.window;
    let top = room.with_max_y(room.min.y + bar::HEIGHT);
    let buttons = ["Pick another pull request"];
    let facts = Some(&window.facts);
    let [another] = bar::show(ui, top, &mut shell.fonts, name, facts, buttons);

    let [steps, map, diff] = places(room.with_min_y(top.max.y.min(room.max.y)));
    window.panes.show_steps(&mut pane(ui, steps, "steps"), ask);
    // What Return on a Block does is for APP-0005.
    let pressed = window
        .map
        .show(&mut pane(ui, map, "map"), window.panes.hidden());
    if !pressed.switched.is_empty() {
        for change in &pressed.switched {
            window.panes.switch(change);
        }
        // The map is drawn already.
        ui.ctx().request_repaint();
    }
    window.panes.show_diff(&mut pane(ui, diff, "diff"), ask);
    shell.is_whole_file = window.panes.is_whole_file();
    another.clicked().then_some(Press::ToList)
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
