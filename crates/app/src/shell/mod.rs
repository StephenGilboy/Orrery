//! The window's frame: how you get to a Pull request, and what is shown when there is none (D-97).
//!
//! It shows what it is told and asks for what you want. It never waits for an answer.

mod answers;
mod bar;
mod beside;
mod chooser;
mod diagnostics;
mod first;
mod following;
mod list;
mod opening;
mod presses;
mod warnings;
mod window;
mod words;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::accesskit::Live;
use egui::text::LayoutJob;
use egui::{Event, Rect, Response, Sense, Ui, UiBuilder};
use service::api::inside::SaidOfFunction;
use service::api::queries::Side;
use service::api::{CommitId, FunctionId, HistoryEntry, PullRequestId, PullRequestState};
use service::world::BlockId;

use crate::look;
use crate::panels::Ask;
use crate::panels::draw::{self, fit, write};
use crate::panels::letters::{Letters, told};

pub use chooser::{NoChooser, choose_folder};

/// What stays free at the sides of what is below the bar.
const SIDE: f32 = 24.0;
/// How many rows what goes on or went wrong takes at the most. The accessibility tree has all.
const STATUS_ROWS: usize = 4;

/// What the window asks for, beside what its panes do. It returns at once: every answer comes later, by a call on the
/// [`Shell`].
///
/// The openings and what calls them off have to start in the service in the order they are asked
/// for here, because the Shell goes by that order when an answer comes late.
pub trait AskShell: Ask {
    /// Lets you choose a folder. [`Shell::chosen`] has to be called once for it.
    fn choose_folder(&mut self);

    /// Opens the Repository in this folder. [`Shell::repository_opened`] has the answer.
    fn open_repository(&mut self, asked: Asked, checkout: &Path);

    /// Reads the newest 30 Commits of the open Repository. [`Shell::listed`] has the answer.
    fn history(&mut self, asked: Asked);

    /// Finds the Commit that this text names. [`Shell::found`] has the answer.
    fn find(&mut self, asked: Asked, text: &str);

    /// Opens the Pull request that was merged as this Commit. [`Shell::pull_request_opened`] has
    /// the answer.
    fn open_pull_request(&mut self, asked: Asked, head: &CommitId);

    /// Reads what the last opening took and what it left out. [`Shell::last_run`] has the answer.
    fn last_run(&mut self, asked: Asked);

    /// Gives up whatever is being opened.
    fn call_off(&mut self);

    /// Reads what is inside a Function of this Pull request. [`Shell::inside`] has the answer. It can
    /// take ten seconds.
    fn inside(&mut self, of: &PullRequestId, function: &BlockId);

    /// Says whose map is open now, or that none is, for whoever asks for the open one. It is done
    /// when this returns, and waits for nothing (D-211).
    fn show_map(&mut self, map: Option<(&PullRequestId, &BlockId)>);

    /// Makes anew what is said of this Function, which is on the open map, from this state of its
    /// Pull request. [`Shell::said`] has the answer to this number, also if there is none. It waits
    /// for nothing that is opened or read, and for no command (D-211).
    fn said(
        &mut self,
        function: &BlockId,
        old: &Arc<SaidOfFunction>,
        now: &PullRequestState,
    ) -> SaidNumber;

    /// Reads the code of this Function in one Commit of this Pull request. [`Shell::source`] has the
    /// answer to this number, unless another one is asked for before.
    fn source(&mut self, of: &PullRequestId, side: Side, function: &FunctionId) -> SourceNumber;

    /// Whether someone asked their computer for less motion, which is known at once.
    fn wants_less_motion(&self) -> bool;
}

/// Tells one ask for the code of a Function from another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceNumber(pub u64);

/// Tells one ask from another. A later one is greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Asked(pub(crate) u64);

/// Tells one ask for what is said of a Function from another, in all Pull requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaidNumber(pub u64);

/// All that the window shows.
pub struct Shell {
    /// The newest ask.
    last: Asked,
    /// Whether the folder chooser is open.
    is_choosing: bool,
    waiting: Option<Waiting>,
    /// Why what you asked for last didn't work.
    refusal: Option<String>,
    repository: Option<OpenRepository>,
    pull_request: Option<OpenPullRequest>,
    /// The map that was told last as the open one.
    told_map: Option<(PullRequestId, BlockId)>,
    /// Whether you are on the list although a Pull request is open.
    is_on_list: bool,
    /// What is typed in the field for an id or a number.
    typed: String,
    /// What takes the focus when the screen is drawn next.
    focus_due: Option<Focus>,
    /// Whether the diff has the whole of each File, in this Pull request and the next.
    is_whole_file: bool,
    dismissed: warnings::Dismissed,
    /// Why Claude can't connect, until you dismiss it.
    claude: Option<String>,
    /// What is shown in place of the screen below, if you want to see it.
    diagnostics: Option<diagnostics::Diagnostics>,
    fonts: Fonts,
}

/// What each font can draw.
struct Fonts {
    small: Letters,
    text: Letters,
    name: Letters,
}

/// The one thing that is waited for, beside the list.
struct Waiting {
    asked: Asked,
    wanted: Wanted,
}

enum Wanted {
    Repository {
        /// What is said of it.
        name: String,
        /// The Pull request to open in it then.
        then: Option<CommitId>,
    },
    /// The Commit that this text names.
    Commit(String),
    PullRequest(Picked),
}

/// A Pull request that you chose to open.
struct Picked {
    head: CommitId,
    /// Its number, such as `#565`, or the start of its id.
    name: String,
    /// Its title, if it is on the list.
    title: Option<String>,
    /// What gets the focus if it can't be opened.
    from: Focus,
}

/// What takes the focus on a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    /// What the screen is there for.
    Main,
    /// The Commits, on the list.
    Rows,
    /// The button for the diagnostics, once they are closed.
    Diagnostics,
}

/// The Repository that the service has open.
struct OpenRepository {
    asked: Asked,
    checkout: PathBuf,
    /// The last part of its path.
    name: String,
    /// The list that was asked for last.
    list_asked: Asked,
    list: List,
}

/// The Pull request that the service has open.
struct OpenPullRequest {
    asked: Asked,
    name: String,
    window: window::Window,
}

/// The newest Commits, as far as they are there.
enum List {
    Reading,
    Read {
        commits: Vec<HistoryEntry>,
        place: Place,
    },
    /// Why they can't be listed.
    Failed(String),
}

/// Where you are in the list.
struct Place {
    /// Which Commit is selected. There is none without a Commit.
    selected: usize,
    /// How high the rows' place was when it was drawn last.
    height: f32,
    /// Whether the selected row was in view then.
    is_in_view: bool,
}

/// What you want when you press something.
enum Press {
    ChooseFolder,
    Open(Picked),
    Find,
    ToList,
    ToPullRequest,
    ToDiagnostics,
    CloseDiagnostics,
}

impl Default for Shell {
    fn default() -> Self {
        Self::new()
    }
}

impl Shell {
    /// The first screen, with no Repository open.
    pub fn new() -> Self {
        Self {
            last: Asked(0),
            is_choosing: false,
            waiting: None,
            refusal: None,
            repository: None,
            pull_request: None,
            told_map: None,
            is_on_list: false,
            typed: String::new(),
            focus_due: Some(Focus::Main),
            is_whole_file: false,
            dismissed: warnings::Dismissed::default(),
            claude: None,
            diagnostics: None,
            fonts: Fonts {
                small: Letters::new(look::code(12.0)),
                text: Letters::new(look::text(14.0)),
                name: Letters::new(look::title(17.0)),
            },
        }
    }

    /// What is said of the Function on the open map, as far as the window has it. None without a map,
    /// and until its steps are there.
    pub fn said_on_map(&self) -> Option<&Arc<SaidOfFunction>> {
        self.pull_request.as_ref()?.window.said_on_map()
    }

    /// Draws the window in all the room there is, and takes its keys and clicks.
    pub fn show(&mut self, ui: &mut Ui, ask: &mut dyn AskShell) {
        let (room, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let mut ui = ui.new_child(UiBuilder::new().max_rect(room));
        draw::set_up(&mut ui);
        self.follow_the_setting(&ui, ask);
        ui.painter().rect_filled(room, 0, look::PANE);
        let press = if self.repository.is_none() {
            first::show(self, &mut ui, room)
        } else if self.is_opening() {
            opening::show(self, &mut ui, room)
        } else if self.diagnostics.is_some() {
            diagnostics::show(self, &mut ui, room)
        } else if self.pull_request.is_some() && !self.is_on_list {
            window::show(self, &mut ui, room, ask)
        } else {
            list::show(self, &mut ui, room)
        };
        if let Some(press) = press {
            self.press(press, ask);
        }
        self.tell_map(ask);
    }

    /// Tells whose map is open if that is another one than was told last. One that something
    /// stands in front of is open, since you come back to it.
    fn tell_map(&mut self, ask: &mut dyn AskShell) {
        let map = self.pull_request.as_ref();
        let map = map.and_then(|open| open.window.open_map());
        if map != self.told_map.as_ref().map(|(of, function)| (of, function)) {
            ask.show_map(map);
            self.told_map = map.map(|(of, function)| (of.clone(), function.clone()));
        }
    }

    /// Asks again whether to show less motion when you come back to the window, since that is
    /// changed in another program.
    fn follow_the_setting(&mut self, ui: &Ui, ask: &dyn AskShell) {
        let is_back = |event: &Event| matches!(event, Event::WindowFocused(true));
        if let Some(open) = &mut self.pull_request
            && ui.input(|input| input.events.iter().any(is_back))
        {
            open.window.map.reduce_motion(ask.wants_less_motion());
        }
    }

    /// Whether the screen is the one that says which Pull request is opening.
    fn is_opening(&self) -> bool {
        let wanted = self.waiting.as_ref().map(|waiting| &waiting.wanted);
        matches!(wanted, Some(Wanted::PullRequest(_)))
    }

    /// Writes what goes on, or else what went wrong, if anything does or did.
    fn write_status(&mut self, ui: &mut Ui) {
        let (text, color) = match (&self.waiting, &self.refusal) {
            (Some(waiting), _) => (&waiting.wanted.told(), look::SECONDARY_TEXT),
            (None, Some(refusal)) => (refusal, look::REMOVED_TEXT),
            (None, None) => return,
        };
        write_aloud(ui, &mut self.fonts.text, text, color);
    }

    /// Gives the focus to what a screen is there for, once, or to the Commits if they are there
    /// and it is due to them.
    fn focus(&mut self, main: &Response, rows: Option<&Response>) {
        match self.focus_due.take() {
            Some(Focus::Rows) => take_focus(rows.unwrap_or(main)),
            Some(_) => take_focus(main),
            None => {}
        }
    }

    /// Gives the focus to the button for the diagnostics if they were just closed.
    fn focus_after_diagnostics(&mut self, button: &Response) {
        if self
            .focus_due
            .take_if(|due| *due == Focus::Diagnostics)
            .is_some()
        {
            take_focus(button);
        }
    }

    fn next(&mut self) -> Asked {
        self.last.0 += 1;
        self.last
    }
}

impl Wanted {
    /// What is said while it is waited for.
    fn told(&self) -> String {
        match self {
            Self::Repository { name, .. } => words::opening(name),
            Self::Commit(text) => words::looking_for(text),
            Self::PullRequest(picked) => words::opening(&picked.name),
        }
    }
}

fn take_focus(to: &Response) {
    to.request_focus();
    // The line around it is drawn in the next frame, which nothing else may ask for.
    to.ctx.request_repaint();
}

/// Writes a text that a screen reader says by itself when it appears.
fn write_aloud(ui: &mut Ui, letters: &mut Letters, text: &str, color: egui::Color32) {
    let job = letters.drawn(ui, text, color);
    let width = ui.available_width();
    write_aloud_as(ui, fit(job, width, STATUS_ROWS), &told(text));
}

/// The same with a look of its own.
fn write_aloud_as(ui: &mut Ui, job: LayoutJob, told: &str) {
    let line = write(ui, job, told);
    ui.ctx().accesskit_node_builder(line.id, |node| {
        node.set_live(Live::Polite);
    });
}

/// The middle of the room, no wider than this.
fn column(room: Rect, width: f32) -> Rect {
    let width = width.min(room.width() - 2.0 * SIDE).max(0.0);
    let left = room.center().x - width / 2.0;
    Rect::from_x_y_ranges(left..=left + width, room.y_range())
}
