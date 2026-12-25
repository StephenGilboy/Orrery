//! The two panes beside the map: the Steps with what is said about them, and the diff.
//!
//! They show what they are given and ask for what you want. Neither they nor the window wait for
//! an answer (D-95).

mod draw;
mod letters;
mod scroll;
mod steps;
mod words;

use egui::{Event, EventFilter, Id, Key, Ui};
use service::api::commands::CommandError;
use service::api::{Command, PullRequestId, PullRequestState};
use service::steps::StepNumber;

use crate::look;
use letters::Letters;
use scroll::Scroll;

/// What the panes ask for. It returns at once: the answer comes to the [`Panes`] later.
pub trait Ask {
    /// Runs a command on the Pull request with this id. [`Panes::answered`] has to be called
    /// once for it.
    fn walk(&mut self, of: &PullRequestId, command: Command);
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
}

/// What each font can draw.
struct Fonts {
    small: Letters,
    title: Letters,
}

/// What the steps pane keeps from one frame to the next.
#[derive(Default)]
struct StepsPane {
    scroll: Scroll,
    /// The Step that was the current one when it was last drawn.
    drawn: Option<StepNumber>,
    /// All of it that can have the focus.
    stops: Vec<Id>,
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
                title: Letters::new(look::title(23.0)),
            },
            steps: StepsPane::default(),
        }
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

    /// Draws the steps pane in all the room there is, and takes its keys and clicks.
    pub fn show_steps(&mut self, ui: &mut Ui, ask: &mut dyn Ask) {
        let mut commands = Vec::new();
        for key in keys(ui, &self.steps.stops) {
            match key {
                Key::ArrowLeft => commands.extend(self.back()),
                Key::ArrowRight => commands.extend(self.next()),
                _ => self.steps.scroll.press(key),
            }
        }
        commands.extend(steps::show(self, ui));
        for command in commands {
            self.send(ask, command);
        }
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

/// The keys that were pressed while one of these has the focus, which then doesn't move with the
/// arrows. One with Ctrl, Alt, Shift or Command isn't among them.
fn keys(ui: &Ui, stops: &[Id]) -> Vec<Key> {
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
