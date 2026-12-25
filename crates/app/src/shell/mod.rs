//! The window's frame: how you get to a Pull request, and what is shown when there is none (D-97).
//!
//! It shows what it is told and asks for what you want. It never waits for an answer.

mod bar;
mod chooser;
mod first;
mod list;
mod words;

use std::path::{Path, PathBuf};

use egui::accesskit::Live;
use egui::{Rect, Response, Sense, Ui, UiBuilder};
use service::api::HistoryEntry;
use service::api::commands::OpenRepositoryError;
use service::api::queries::CommitsError;

use crate::look;
use crate::panels::draw::{self, fit, write};
use crate::panels::letters::{Letters, told};

pub use chooser::{NoChooser, choose_folder};

/// What stays free at the sides of what is below the bar.
const SIDE: f32 = 24.0;
/// How many rows what goes on or went wrong takes at the most. The accessibility tree has all.
const STATUS_ROWS: usize = 4;

/// What the window asks for. It returns at once: every answer comes later, by a call on the
/// [`Shell`].
///
/// The openings have to start in the service in the order they are asked for here, because the
/// Shell goes by that order when an answer comes late.
pub trait AskShell {
    /// Lets you choose a folder. [`Shell::chosen`] has to be called once for it.
    fn choose_folder(&mut self);

    /// Opens the Repository in this folder. [`Shell::repository_opened`] has the answer.
    fn open_repository(&mut self, asked: Asked, checkout: &Path);

    /// Reads the newest 30 Commits of the open Repository. [`Shell::listed`] has the answer.
    fn history(&mut self, asked: Asked);
}

/// Tells one ask from another. A later one is greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Asked(u64);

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
    /// Whether what a screen is there for takes the focus when it is drawn next.
    is_focus_due: bool,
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
    /// What is said of it.
    words: String,
}

/// The Repository that the service has open.
struct OpenRepository {
    asked: Asked,
    /// The last part of its path.
    name: String,
    /// The list that was asked for last.
    list_asked: Asked,
    list: List,
}

/// The newest Commits, as far as they are there.
enum List {
    Reading,
    Read {
        commits: Vec<HistoryEntry>,
        /// Which of them is selected. There is none without a Commit.
        selected: usize,
        /// How high the rows' place was when the selected one was last brought into view.
        in_view_at: f32,
    },
    /// Why they can't be listed.
    Failed(String),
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
            is_focus_due: true,
            fonts: Fonts {
                small: Letters::new(look::code(12.0)),
                text: Letters::new(look::text(14.0)),
                name: Letters::new(look::title(17.0)),
            },
        }
    }

    /// Takes the folder that you chose, or none if you closed the chooser.
    pub fn chosen(&mut self, folder: Result<Option<PathBuf>, NoChooser>, ask: &mut dyn AskShell) {
        self.is_choosing = false;
        match folder {
            Ok(None) => {}
            Ok(Some(folder)) => {
                let asked = self.wait(words::opening(&words::path(&folder)));
                ask.open_repository(asked, &folder);
            }
            Err(error) => self.refusal = Some(error.to_string()),
        }
    }

    /// Takes the answer to [`AskShell::open_repository`]. One that opened is what the service has
    /// open now, so it is shown unless a newer one opened, whatever is waited for.
    pub fn repository_opened(
        &mut self,
        asked: Asked,
        checkout: &Path,
        answer: Result<(), OpenRepositoryError>,
        ask: &mut dyn AskShell,
    ) {
        let is_waited_for = self.waiting.as_ref().is_some_and(|it| it.asked == asked);
        if let Err(error) = answer {
            if is_waited_for {
                self.waiting = None;
                self.refusal = Some(words::repository_not_opened(checkout, &error));
            }
            return;
        }
        if self
            .repository
            .as_ref()
            .is_some_and(|open| open.asked > asked)
        {
            return;
        }
        if is_waited_for {
            self.waiting = None;
        }
        self.refusal = None;
        self.is_focus_due = true;
        let list_asked = self.next();
        self.repository = Some(OpenRepository {
            asked,
            name: words::name_of(checkout),
            list_asked,
            list: List::Reading,
        });
        ask.history(list_asked);
    }

    /// Takes the answer to [`AskShell::history`]. Only the list that was asked for last counts.
    pub fn listed(&mut self, asked: Asked, answer: Result<Vec<HistoryEntry>, CommitsError>) {
        let Some(open) = &mut self.repository else {
            return;
        };
        if open.list_asked == asked {
            open.list = match answer {
                Ok(commits) => List::Read {
                    commits,
                    selected: 0,
                    in_view_at: 0.0,
                },
                Err(error) => List::Failed(words::not_listed(&error)),
            };
        }
    }

    /// Draws the window in all the room there is, and takes its keys and clicks.
    pub fn show(&mut self, ui: &mut Ui, ask: &mut dyn AskShell) {
        let (room, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let mut ui = ui.new_child(UiBuilder::new().max_rect(room));
        draw::set_up(&mut ui);
        ui.painter().rect_filled(room, 0, look::PANE);
        let is_pressed = if self.repository.is_some() {
            list::show(self, &mut ui, room)
        } else {
            first::show(self, &mut ui, room)
        };
        if is_pressed && !self.is_choosing {
            self.is_choosing = true;
            self.refusal = None;
            ask.choose_folder();
        }
    }

    /// Writes what goes on, or else what went wrong, if anything does or did.
    fn write_status(&mut self, ui: &mut Ui) {
        let (text, color) = match (&self.waiting, &self.refusal) {
            (Some(waiting), _) => (&waiting.words, look::SECONDARY_TEXT),
            (None, Some(refusal)) => (refusal, look::REMOVED_TEXT),
            (None, None) => return,
        };
        write_aloud(ui, &mut self.fonts.text, text, color);
    }

    /// Gives the focus to what a screen is there for, once.
    fn focus(&mut self, main: &Response) {
        if std::mem::take(&mut self.is_focus_due) {
            main.request_focus();
            // The line around it is drawn in the next frame, which nothing else may ask for.
            main.ctx.request_repaint();
        }
    }

    /// From now on this is what is waited for, in place of what was.
    fn wait(&mut self, words: String) -> Asked {
        let asked = self.next();
        self.waiting = Some(Waiting { asked, words });
        asked
    }

    fn next(&mut self) -> Asked {
        self.last.0 += 1;
        self.last
    }
}

/// Writes a text that a screen reader says by itself when it appears.
fn write_aloud(ui: &mut Ui, letters: &mut Letters, text: &str, color: egui::Color32) {
    let job = letters.drawn(ui, text, color);
    let width = ui.available_width();
    let line = write(ui, fit(job, width, STATUS_ROWS), &told(text));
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
