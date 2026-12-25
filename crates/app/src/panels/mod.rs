//! The two panes beside the map: the Steps with what is said about them, and the diff.
//!
//! They show what they are given and ask for what you want. Neither they nor the window wait for
//! an answer (D-95).

mod diff;
pub(crate) mod draw;
pub(crate) mod letters;
mod rows;
mod scroll;
mod steps;
mod words;

use std::collections::BTreeSet;

use egui::{Event, EventFilter, Id, Key, Ui};
use service::api::commands::CommandError;
use service::api::queries::{ReadError, StepDiff};
use service::api::{Command, Extent, PullRequestId, PullRequestState};
use service::map::BlockId;
use service::steps::StepNumber;

use crate::look;
use letters::Letters;
use scroll::Scroll;

/// What the panes ask for. It returns at once: the answer comes to the [`Panes`] later.
pub trait Ask {
    /// Runs a command on the Pull request with this id. [`Panes::answered`] has to be called
    /// once for it.
    fn walk(&mut self, of: &PullRequestId, command: Command);

    /// Reads the diff of a Step of it. [`Panes::read`] has to be called with it.
    fn diff(
        &mut self,
        of: &PullRequestId,
        step: StepNumber,
        hidden: &BTreeSet<BlockId>,
        extent: Extent,
    );
}

/// The two panes of one Pull request.
pub struct Panes {
    state: PullRequestState,
    /// Whether a command isn't answered yet. No other is sent until it is.
    is_waiting: bool,
    /// Why the last command was refused.
    refusal: Option<String>,
    fonts: Fonts,
    steps: StepsPane,
    diff: DiffPane,
}

/// What each font can draw.
struct Fonts {
    small: Letters,
    text: Letters,
    title: Letters,
    code: Letters,
}

/// What the steps pane keeps from one frame to the next.
#[derive(Default)]
struct StepsPane {
    scroll: Scroll,
    /// Whether the list of the Steps takes the focus when it is drawn next.
    is_focus_due: bool,
    /// The Step that was the current one when it was last drawn.
    drawn: Option<StepNumber>,
    /// Whether the message for Claude was copied while on this Step.
    is_copied: bool,
    /// All of it that can have the focus.
    stops: Vec<Id>,
}

/// What the diff pane keeps from one frame to the next.
#[derive(Default)]
struct DiffPane {
    scroll: Scroll,
    /// The Step whose diff was asked for last. It is the current one whenever the pane is drawn.
    asked: Option<StepNumber>,
    diff: Read,
    rows: Option<diff::Fitted>,
    stops: Vec<Id>,
}

/// The diff of the current Step, as far as it is there.
#[derive(Default)]
enum Read {
    #[default]
    Waiting,
    Done(StepDiff),
    /// Why it can't be read.
    Failed(String),
}

impl Panes {
    /// The panes of a Pull request that was just opened. They take the focus.
    ///
    /// The same Pull request opened again has the same id. So an answer that the panes before
    /// were waiting for counts for these.
    pub fn new(state: PullRequestState) -> Self {
        Self {
            state,
            is_waiting: false,
            refusal: None,
            fonts: Fonts {
                small: Letters::new(look::text(12.0)),
                text: Letters::new(look::text(14.0)),
                title: Letters::new(look::title(23.0)),
                code: Letters::new(look::code(diff::SIZE)),
            },
            steps: StepsPane {
                is_focus_due: true,
                ..StepsPane::default()
            },
            diff: DiffPane::default(),
        }
    }

    /// Takes the focus when they are drawn next, as after they were away.
    pub(crate) fn take_the_focus(&mut self) {
        self.steps.is_focus_due = true;
    }

    /// Shows the state as it is now, whoever changed it. One of another Pull request is dropped.
    pub fn update(&mut self, state: PullRequestState) {
        if state.id() == self.state.id() {
            self.state = state;
        }
    }

    /// Takes the answer to a command, after [`Self::update`] with the state that it led to. One
    /// about another Pull request is dropped.
    pub fn answered(&mut self, of: &PullRequestId, answer: Result<(), CommandError>) {
        if of == self.state.id() {
            self.is_waiting = false;
            self.refusal = answer.err().map(|error| error.to_string());
        }
    }

    /// Takes the diff of a Step. One of another Pull request or of another Step than was asked for
    /// last is dropped, and so is why it can't be read.
    pub fn read(
        &mut self,
        of: &PullRequestId,
        step: StepNumber,
        answer: Result<StepDiff, ReadError>,
    ) {
        if of == self.state.id() && Some(step) == self.diff.asked {
            self.diff.diff = match answer {
                Ok(diff) => Read::Done(diff),
                Err(error) => Read::Failed(error.to_string()),
            };
            self.diff.rows = None;
        }
    }

    /// Draws the steps pane in all the room there is, and takes its keys and clicks.
    pub fn show_steps(&mut self, ui: &mut Ui, ask: &mut dyn Ask) {
        for key in keys(ui, &self.steps.stops) {
            if !self.walks(key, ask) {
                self.steps.scroll.press(key);
            }
        }
        for command in steps::show(self, ui) {
            self.send(ask, command);
        }
    }

    /// Draws the diff of the current Step in all the room there is, and takes its keys. It asks
    /// for the diff when the Step is another one.
    pub fn show_diff(&mut self, ui: &mut Ui, ask: &mut dyn Ask) {
        let marker = self.state.walkthrough.marker();
        if self.diff.asked.replace(marker) != Some(marker) {
            self.diff.scroll.back_to_top();
            self.ask_for_the_diff(ask);
        }
        for key in keys(ui, &self.diff.stops) {
            // Before the diff is there, a key would scroll it when it comes.
            if !self.walks(key, ask) && self.diff.rows.is_some() {
                self.diff.scroll.press(key);
            }
        }
        if diff::show(self, ui) {
            self.ask_for_the_diff(ask);
        }
    }

    fn ask_for_the_diff(&mut self, ask: &mut dyn Ask) {
        self.diff.diff = Read::Waiting;
        self.diff.rows = None;
        let marker = self.state.walkthrough.marker();
        ask.diff(self.state.id(), marker, &BTreeSet::new(), Extent::Context);
    }

    /// Goes to another Step if it is a key for that.
    fn walks(&mut self, key: Key, ask: &mut dyn Ask) -> bool {
        let to = match key {
            Key::ArrowLeft => self.back(),
            Key::ArrowRight => self.next(),
            _ => return false,
        };
        if let Some(command) = to {
            self.send(ask, command);
        }
        true
    }

    fn send(&mut self, ask: &mut dyn Ask, command: Command) {
        if !self.is_waiting {
            self.is_waiting = true;
            ask.walk(self.state.id(), command);
        }
    }

    /// To the Step before the current one. None at the first.
    fn back(&self) -> Option<Command> {
        self.to(self.state.walkthrough.marker().get().checked_sub(1))
    }

    /// To the Step after the current one. None at the last.
    fn next(&self) -> Option<Command> {
        self.to(self.state.walkthrough.marker().get().checked_add(1))
    }

    fn to(&self, number: Option<u32>) -> Option<Command> {
        let number = number.and_then(StepNumber::new)?;
        self.state.walkthrough.step(number)?;
        Some(Command::MoveMarker(number))
    }
}

/// Whether the focus is on a stop that isn't there any more, so that it has to go elsewhere.
fn is_focus_lost(ui: &Ui, before: &[Id], now: &[Id]) -> bool {
    let focused = ui.memory(|memory| memory.focused());
    focused.is_some_and(|id| before.contains(&id) && !now.contains(&id))
}

/// The keys that were pressed while one of these has the focus, which then doesn't move with the
/// arrows. One with Ctrl, Alt, Shift or Command isn't among them.
pub(crate) fn keys(ui: &Ui, stops: &[Id]) -> Vec<Key> {
    let focused = ui.memory(|memory| memory.focused());
    let Some(focused) = focused.filter(|id| stops.contains(id)) else {
        return Vec::new();
    };
    let filter = EventFilter {
        horizontal_arrows: true,
        vertical_arrows: true,
        ..EventFilter::default()
    };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(focused, filter));
    let pressed = |event: &Event| match event {
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } if !modifiers.any() => Some(*key),
        _ => None,
    };
    ui.input(|input| input.events.iter().filter_map(pressed).collect())
}
