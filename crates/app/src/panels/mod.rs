//! The two panes beside the map: the Steps with what is said about them, and the diff.
//!
//! They show what they are given and ask for what you want. Neither they nor the window wait for
//! an answer (D-95).

mod about;
mod bar;
mod choice;
mod diff;
pub(crate) mod draw;
mod explanation;
mod held;
pub(crate) mod letters;
mod marks;
mod notes;
mod place;
pub(crate) mod rows;
pub(crate) mod scroll;
mod steps;
pub(crate) mod words;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use egui::{Event, EventFilter, Id, Key, Ui};
use service::api::commands::CommandError;
use service::api::queries::{ReadError, StepDiff};
use service::api::{
    Command, Lines, Narration, PullRequestId, PullRequestState, WalkStep, Walkthrough, changes_in,
};
use service::map::BlockId;
use service::open::Origins;
use service::steps::StepNumber;

use crate::look;
use about::About;
use choice::Choice;
use diff::Pressed;
use explanation::Explanation;
use held::Held;
use letters::Letters;
use notes::{LeftNotes, Notes, To};
use place::Kept;
use scroll::Scroll;

/// What the panes ask for. It returns at once: the answer comes to the [`Panes`] later.
pub trait Ask {
    /// Runs a command on the Pull request with this id. [`Panes::answered`] has to be called
    /// with the number that this gives, which no other command has.
    fn walk(&mut self, of: &PullRequestId, command: Command) -> CommandNumber;

    /// Reads the diff of a Step. [`Panes::read`] has to be called with this and with it.
    fn diff(&mut self, wanted: &DiffAsk);

    /// Takes a diff that isn't needed any more. To free it can take longer than a frame, so that is
    /// for another thread.
    fn free(&mut self, diff: StepDiff);
}

/// Which command an answer is to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandNumber(pub u64);

/// What a press in the diff wants of what is beside it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Led {
    /// The change that `Next change` or `Previous change` went to.
    pub went_to: Option<BlockId>,
    /// The Function whose map is wanted.
    pub map_of: Option<BlockId>,
}

/// Which diff the panes ask for. The answer comes back with it, so that one to an earlier choice
/// can be told from the one that is waited for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffAsk {
    /// Of which Pull request.
    pub of: PullRequestId,
    /// Which of its Steps.
    pub step: StepNumber,
    /// Which lines of its Files.
    pub lines: AskedLines,
}

/// Which lines of a Step the panes ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskedLines {
    /// Those of each change by itself, all changes. The panes leave out the folded ones, so
    /// nothing is read anew when one is folded or opened (D-130).
    ByChange {
        /// The lines of the Step's Annotations, in their order. They come with them (D-153).
        annotated: Vec<Lines>,
    },
    /// Every line of each File.
    WholeFile {
        /// The changes of the Step that are not marked in it (D-73).
        folded: BTreeSet<BlockId>,
        /// The lines of the Step's Annotations, in their order. They are there anyway: this asks
        /// for where they stand (D-167).
        annotated: Vec<Lines>,
    },
}

impl AskedLines {
    fn is_by_change(&self) -> bool {
        matches!(self, Self::ByChange { .. })
    }

    fn annotated(&self) -> &[Lines] {
        match self {
            Self::ByChange { annotated } | Self::WholeFile { annotated, .. } => annotated,
        }
    }
}

impl DiffAsk {
    /// Whether this is the same but for the lines of the Annotations, which are others. Both are
    /// of the Pull request that the panes are for.
    fn differs_in_annotated(&self, other: &Self) -> bool {
        let are_alike = match (&self.lines, &other.lines) {
            (AskedLines::ByChange { .. }, AskedLines::ByChange { .. }) => true,
            (
                AskedLines::WholeFile { folded, .. },
                AskedLines::WholeFile { folded: others, .. },
            ) => folded == others,
            _ => false,
        };
        self.step == other.step && are_alike && self.lines != other.lines
    }
}

/// The two panes of one Pull request.
pub struct Panes {
    state: PullRequestState,
    /// The last command, until it is answered.
    sent: Option<Sent>,
    /// Whether that is a move from the map.
    going: Option<Going>,
    /// Why the last command was refused.
    refusal: Option<String>,
    fonts: Fonts,
    steps: StepsPane,
    diff: DiffPane,
    about: About,
}

/// What each font can draw.
struct Fonts {
    small: Letters,
    /// That of the names in the list of the Steps.
    name: Letters,
    text: Letters,
    title: Letters,
    code: Letters,
    /// Those of a Narration, and what was last made of one.
    explanation: Explanation,
}

/// A command that isn't answered yet.
struct Sent {
    number: CommandNumber,
    command: Command,
    /// Whether the state showed what it does. The answer can come a moment later, and what you
    /// press then is worked out from that state (D-200).
    is_seen: bool,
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
    /// What a press on `Understood` does, as it was drawn last. None if the Marker went to
    /// another Step since then: nobody has seen what it does now.
    seen: Option<Command>,
    /// The same as it was when the mouse button went down on it, until it is let go.
    held: Option<Option<Command>>,
    /// The same for `Go through the code`.
    through: Option<Held<To>>,
    /// All of it that can have the focus.
    stops: Vec<Id>,
    view: View,
}

/// Whether the view of the description was there. What depends on it goes by what you saw when
/// you pressed (D-141).
#[derive(Default)]
struct View {
    /// When the pane was drawn last. None before that.
    seen: Option<bool>,
    /// The same as it was when the mouse button went down, until it is let go.
    held: Option<Option<bool>>,
    /// Whether Right put it away and is still down.
    is_right_spent: bool,
    /// The same for Escape.
    is_escape_spent: bool,
}

/// What the diff pane keeps from one frame to the next.
struct DiffPane {
    /// Where the new Functions came from.
    origins: Arc<Origins>,
    scroll: Scroll,
    /// Which changes of the current Step you want to see.
    choice: Choice,
    /// Whether that may be another diff than the one that was asked for last.
    is_due: bool,
    /// What was asked for last.
    asked: Option<DiffAsk>,
    /// Whether that isn't answered yet.
    is_reading: bool,
    /// Whether the lines of the Annotations became others meanwhile. They are asked for once that
    /// is answered: if each new ask made the one before worthless, no answer would ever count while
    /// somebody sends one Narration after the other (D-159).
    is_put_off: bool,
    /// Where to go when the lines are there.
    target: Option<Target>,
    /// The File or the change of the current Step that the diff was last led to, from the map or
    /// with `Next change` (D-158).
    led_to: Option<BlockId>,
    /// The diff of the last answer. It stays until there is another one for the same Step.
    diff: Read,
    rows: Option<diff::Fitted>,
    /// What was at the top before the rows were others.
    kept: Option<Kept>,
    /// The Steps that you have been to but for the current one, as you left them.
    left: BTreeMap<StepNumber, Left>,
    /// Those that scroll the diff when it is drawn next.
    keys: Vec<Key>,
    is_whole_file: bool,
    notes: Notes,
    /// Where the button of a note leads that the mouse is held down on.
    held: Option<Held<Option<To>>>,
    stops: Vec<Id>,
}

/// How you left a Step, for when you come back (D-182).
struct Left {
    /// What was at the top.
    kept: Kept,
    notes: LeftNotes,
}

/// A place in the diff to go to.
enum Target {
    /// Where a Step opens that you haven't been to: at its first note, if it has any, or else at
    /// the top. You aren't at the note then (D-182).
    Start,
    /// The first line of a change, as with `Next change`.
    Change(BlockId),
    /// What stands for a thing that you went into on the map (D-111).
    Block(BlockId),
    /// A note, once the notes that it was pressed at stand beside their lines, or newer ones.
    Note {
        to: To,
        /// What had the focus. If it still has it, the button of the note gets it.
        focus: Option<Id>,
    },
}

/// A move of the Marker that you asked for on the map, until it is seen or refused.
struct Going {
    to: StepNumber,
    /// The Block of that Step to go to.
    block: BlockId,
    /// Whether it was carried out, so that the next state is the one after it.
    is_done: bool,
}

/// A diff of the current Step, as far as it is there.
#[derive(Default)]
enum Read {
    #[default]
    Waiting,
    /// The diff.
    Done {
        diff: StepDiff,
        /// What was asked for.
        wanted: DiffAsk,
    },
    /// Why it can't be read.
    Failed(String),
}

impl DiffPane {
    /// Makes the rows anew, and maybe reads others, for another choice of what is shown.
    fn follow_choice(&mut self) {
        self.keep_place();
        self.rows = None;
        self.is_due = true;
    }

    /// Whether you wait for an answer. Not if what you see is there, and is only read again for the
    /// lines of other Annotations.
    fn is_awaited(&self) -> bool {
        self.is_reading && self.read_again_for().is_none()
    }

    /// What was asked for to get the diff that is there, if the one asked for last differs from
    /// that only in the lines of the Annotations.
    fn read_again_for(&self) -> Option<&DiffAsk> {
        let Read::Done { wanted, .. } = &self.diff else {
            return None;
        };
        let asked = self.asked.as_ref()?;
        asked.differs_in_annotated(wanted).then_some(wanted)
    }

    /// Whether the diff that is there was read for this Step and the lines of this Narration.
    fn is_read_for(&self, step: StepNumber, narration: Option<&Narration>) -> bool {
        let Read::Done { wanted, .. } = &self.diff else {
            return false;
        };
        wanted.step == step && *wanted.lines.annotated() == *notes::lines_of(narration)
    }

    /// The notes are others, or stand elsewhere. The other rows stay.
    fn put_notes_anew(&mut self) {
        self.keep_place();
        if let Some(fitted) = &mut self.rows {
            fitted.has_its_notes = false;
        }
    }

    /// The focus goes from this to that by itself, which doesn't keep a note from getting it.
    fn focus_goes_to(&mut self, from: Option<Id>, to: Id) {
        if let Some(Target::Note { focus, .. }) = &mut self.target
            && *focus == from
        {
            *focus = Some(to);
        }
    }

    /// The Marker went from this Step to that one. It opens where you left it, or anew.
    fn go_from_step(&mut self, from: StepNumber, to: StepNumber) {
        self.keep_place();
        let is_opened = !matches!(self.target, Some(Target::Start));
        let kept = self.kept.take().filter(|_| is_opened);
        let back = self.left.remove(&to);
        let (its_kept, its_notes) = back.map(|left| (left.kept, left.notes)).unzip();
        let notes = self.notes.go_from_step(its_notes);
        if let Some(kept) = kept {
            self.left.insert(from, Left { kept, notes });
        }
        self.target = its_kept.is_none().then_some(Target::Start);
        self.kept = its_kept;
        self.led_to = None;
        // The Step can be the one that was drawn, if you left it and came back since then.
        self.rows = None;
        self.scroll.back_to_top();
        held::forget(&mut self.held);
    }

    /// Takes note of what is at the top, before the rows are others.
    fn keep_place(&mut self) {
        let (Read::Done { diff, .. }, Some(fitted)) = (&self.diff, &self.rows) else {
            return;
        };
        if self.kept.is_none() {
            self.kept = Kept::at(&fitted.rows, diff, self.scroll.at());
        }
    }
}

impl Panes {
    /// The panes of a Pull request that was just opened. They take the focus.
    pub fn new(state: PullRequestState) -> Self {
        let diff = DiffPane {
            origins: state.opened.origins.clone(),
            scroll: Scroll::default(),
            choice: Choice::all_of(&state),
            is_due: true,
            asked: None,
            is_reading: false,
            is_put_off: false,
            target: Some(Target::Start),
            led_to: None,
            diff: Read::Waiting,
            rows: None,
            kept: None,
            left: BTreeMap::new(),
            keys: Vec::new(),
            is_whole_file: false,
            notes: Notes::default(),
            held: None,
            stops: Vec::new(),
        };
        Self {
            about: About::new(&state),
            state,
            sent: None,
            going: None,
            refusal: None,
            fonts: Fonts {
                small: Letters::new(look::text(12.0)),
                name: Letters::new(look::text(steps::NAME)),
                text: Letters::new(look::text(14.0)),
                title: Letters::new(look::title(23.0)),
                code: Letters::new(look::code(diff::SIZE)),
                explanation: Explanation::new(),
            },
            steps: StepsPane {
                is_focus_due: true,
                ..StepsPane::default()
            },
            diff,
        }
    }

    /// The same with the whole of each File from the start, or without.
    pub fn with_whole_file(mut self, is_whole_file: bool) -> Self {
        self.diff.is_whole_file = is_whole_file;
        self
    }

    /// Takes the focus when they are drawn next, as after they were away.
    pub(crate) fn take_the_focus(&mut self) {
        self.steps.is_focus_due = true;
    }

    /// Shows the state as it is now, whoever changed it. One of another Pull request is dropped.
    /// On another Step everything is open (D-130), and the diff opens at its first note or where
    /// you left it (D-182), unless [`Self::go_to`] moved the Marker there: then it goes on to the
    /// lines (D-117).
    pub fn update(&mut self, state: PullRequestState) {
        if state.id() != self.state.id() {
            return;
        }
        let before = self.state.walkthrough.marker();
        // The Annotations can be others then. The same state comes again after each answer, also
        // after one that says that they can't be read, and must not ask for them anew.
        self.diff.is_due |= state.walkthrough != self.state.walkthrough;
        self.state = state;
        if let Some(sent) = &mut self.sent {
            sent.is_seen |= is_done(&sent.command, &self.state.walkthrough);
        }
        let marker = self.state.walkthrough.marker();
        let is_moved = marker != before;
        let going = self.going.take_if(|going| going.is_done || is_moved);
        if is_moved {
            self.about.is_there = false;
            self.forget_understood();
            self.diff.choice = Choice::all_of(&self.state);
            self.diff.go_from_step(before, marker);
            held::forget(&mut self.steps.through);
        }
        let newest = narration_of(&self.state);
        if self.diff.notes.follow(newest) {
            self.diff.put_notes_anew();
        } else if self.diff.notes.are_elsewhere(newest) && self.diff.is_read_for(marker, newest) {
            // The lines of those between failed, or you left the Step and came back.
            self.come_without_lines();
        }
        if let Some(going) = going.filter(|going| going.to == marker) {
            self.select(&going.block);
        }
    }

    /// What was drawn on `Understood` doesn't count any more.
    fn forget_understood(&mut self) {
        self.steps.seen = None;
        self.steps.held = self.steps.held.take().map(|_| None);
    }

    /// Whether the description of the Pull request is shown, which has the room of the map and the
    /// diff then (D-127).
    pub fn is_about(&self) -> bool {
        self.about.is_there
    }

    /// Whether the whole of each File is shown, and not only the lines near a change.
    pub fn is_whole_file(&self) -> bool {
        self.diff.is_whole_file
    }

    /// The changes of the current Step that are folded, also those of a folded File.
    pub fn folded(&self) -> &BTreeSet<BlockId> {
        self.diff.choice.folded()
    }

    /// Folds this change of the current Step, or opens it and its File. The diff goes on to where
    /// it was going (D-117). Nothing happens if it is none of the Step.
    pub fn switch(&mut self, change: &BlockId) {
        if self.diff.choice.switch_with_its_file(change) {
            self.diff.follow_choice();
        }
    }

    /// Goes to the lines of the thing that you went out to on the map, if it is a File or a changed
    /// Function of the current Step (D-111), or of the one that the Marker is on its way to. It
    /// opens nothing. What stands for it in the diff is marked, and with anything else nothing is.
    pub fn select(&mut self, block: &BlockId) {
        let step = self.step_of(block);
        let is_here = step == Some(self.state.walkthrough.marker());
        self.diff.led_to = is_here.then(|| block.clone());
        if is_here {
            self.diff.target = Some(Target::Block(block.clone()));
        }
        self.goes_on_to(step, block);
    }

    /// Goes to this File or Function instead, if the Marker is on its way to its Step (D-117).
    pub fn go_there_instead(&mut self, block: &BlockId) {
        self.goes_on_to(self.step_of(block), block);
    }

    /// The File or the change that the diff was last led to, which has the mark in it.
    pub fn led_to(&self) -> Option<&BlockId> {
        self.diff.led_to.as_ref()
    }

    /// The File of a change, or the File itself. None if the Pull request has none of the two.
    pub fn file_of(&self, block: &BlockId) -> Option<BlockId> {
        let steps = self.state.opened.steps.as_slice().iter();
        let mut files = steps.flat_map(|step| step.files());
        files.find_map(|file| {
            let id = BlockId::file(file.change().path());
            let is_it = id == *block || changes_in(file).iter().any(|change| change.id == *block);
            is_it.then_some(id)
        })
    }

    /// Goes to this one instead, if the Marker is on its way to this Step.
    fn goes_on_to(&mut self, step: Option<StepNumber>, block: &BlockId) {
        if let Some(going) = self.going.as_mut().filter(|going| step == Some(going.to)) {
            going.block = block.clone();
        }
    }

    /// Opens the File or the Function of the current Step that you went into on the map, if it is
    /// folded, and goes to its lines (D-152). A Function opens with its File. A File has the same
    /// changes folded as before.
    pub fn open(&mut self, block: &BlockId) {
        if self.diff.choice.open_from_the_map(block) {
            self.diff.follow_choice();
        }
        self.select(block);
    }

    /// Moves the Marker to the Step of this File or changed Function, where everything is open, and
    /// then goes to its lines. Nothing happens with one of the current Step or with anything else.
    pub fn go_to(&mut self, block: &BlockId, ask: &mut dyn Ask) {
        let marker = self.state.walkthrough.marker();
        let step = self.step_of(block).filter(|step| *step != marker);
        self.goes_on_to(step, block);
        if let Some(to) = step
            && self.send(ask, Command::MoveMarker(to))
        {
            self.going = Some(Going {
                to,
                block: block.clone(),
                is_done: false,
            });
        }
    }

    /// The Step that has the File or the Function of this Block.
    fn step_of(&self, block: &BlockId) -> Option<StepNumber> {
        let mut steps = self.state.opened.steps.as_slice().iter();
        let step = steps.find(|step| {
            let mut files = step.files().iter();
            files.any(|file| {
                let mut changes = changes_in(file).into_iter();
                BlockId::file(file.change().path()) == *block
                    || changes.any(|change| change.id == *block)
            })
        });
        step.map(|step| step.number())
    }

    /// Takes the answer to the command with this number. [`Self::update`] has to be called with the
    /// state that it led to before anything is drawn. One to any but the last command of these
    /// panes changes nothing (D-200).
    pub fn answered(&mut self, number: CommandNumber, answer: Result<(), CommandError>) {
        if self.sent.take_if(|sent| sent.number == number).is_some() {
            self.going.take_if(|_| answer.is_err());
            if let Some(going) = &mut self.going {
                going.is_done = true;
            }
            self.refusal = answer.err().map(|error| words::refused(&error));
        }
    }

    /// Takes the answer to [`Ask::diff`], with what was asked for. One to anything but what was
    /// asked for last is dropped, and so is a second one to that (D-102). If the lines can't be read
    /// again for other Annotations, those that are there stay, and the next state asks again
    /// (D-159).
    ///
    /// Gives the diff that isn't needed any more. To free one takes as long as a few frames if it
    /// has hundreds of megabytes, so that is for another thread.
    pub fn read(
        &mut self,
        wanted: &DiffAsk,
        answer: Result<StepDiff, ReadError>,
    ) -> Option<StepDiff> {
        let pane = &mut self.diff;
        if !pane.is_reading || pane.asked.as_ref() != Some(wanted) {
            return answer.ok();
        }
        pane.is_reading = false;
        // The explanation went back to lines that are there. Those that come now would put notes
        // in the place of its own that nobody explains with any more.
        if let Some(shown) = pane.read_again_for()
            && pane.is_read_for(wanted.step, narration_of(&self.state))
        {
            pane.asked = Some(shown.clone());
            pane.is_put_off = false;
            return answer.ok();
        }
        pane.is_due |= std::mem::take(&mut pane.is_put_off);
        if answer.is_err()
            && let Some(shown) = pane.read_again_for()
        {
            pane.asked = Some(shown.clone());
            self.come_without_lines();
            return None;
        }
        pane.keep_place();
        let note = pane.kept.as_ref().and_then(Kept::note);
        if !pane.notes.arrive(note)
            && let Some(kept) = &mut pane.kept
        {
            kept.forget_note();
        }
        let answer = match (answer, &mut pane.diff) {
            // With the whole of each File the lines are the same, wherever the notes stand.
            (
                Ok(mut new),
                Read::Done {
                    diff,
                    wanted: shown,
                },
            ) if !wanted.lines.is_by_change() && wanted.differs_in_annotated(shown) => {
                diff.annotated = std::mem::take(&mut new.annotated);
                *shown = wanted.clone();
                pane.put_notes_anew();
                return Some(new);
            }
            (answer, _) => answer,
        };
        pane.rows = None;
        let read = match answer {
            Ok(diff) => Read::Done {
                diff,
                wanted: wanted.clone(),
            },
            Err(error) => Read::Failed(error.to_string()),
        };
        match std::mem::replace(&mut pane.diff, read) {
            Read::Done { diff, .. } => Some(diff),
            Read::Waiting | Read::Failed(_) => None,
        }
    }

    /// The notes of the explanation come though their lines can't be read.
    fn come_without_lines(&mut self) {
        let walk = &self.state.walkthrough;
        let pane = &mut self.diff;
        let mut steps = self.state.opened.steps.as_slice().iter();
        let step = steps.find(|step| step.number() == walk.marker());
        let files = step.map_or(&[][..], |step| step.files());
        pane.put_notes_anew();
        let Read::Done { diff, wanted } = &pane.diff else {
            return;
        };
        let note = pane.kept.as_ref().and_then(Kept::note);
        let is_same = pane.notes.come_without_lines(
            narration_of(&self.state),
            |lines| lines.file_in(files),
            (wanted.lines.annotated(), &diff.annotated),
            note,
        );
        if !is_same && let Some(kept) = &mut pane.kept {
            kept.forget_note();
        }
    }

    /// Draws the steps pane in all the room there is, and takes its keys and clicks.
    /// Gives whether a press leads the diff somewhere, if it is there.
    pub fn show_steps(&mut self, ui: &mut Ui, ask: &mut dyn Ask) -> bool {
        self.take_escape(ui);
        let view = &mut self.steps.view;
        view.is_right_spent &= ui.input(|input| input.key_down(Key::ArrowRight));
        for key in keys(ui, &self.steps.stops) {
            if !self.walks(key, ask) {
                self.steps.scroll.press(key);
            }
        }
        self.hold_escape(ui, &self.steps.stops);
        let pressed = steps::show(self, ui);
        let is_for_the_diff = pressed.is_step || pressed.through.is_some();
        if let Some(is_there) = pressed.about {
            self.about.is_there = is_there;
            if is_there {
                self.forget_understood();
            }
        }
        for command in pressed.commands {
            self.send(ask, command);
        }
        if let Some(first) = pressed.through {
            // The description has the room of the diff.
            if std::mem::take(&mut self.about.is_there) {
                self.forget_understood();
            }
            self.go_to_note(first, ui);
        }
        if let Some((from, to)) = pressed.focus_went {
            self.diff.focus_goes_to(Some(from), to);
        }
        is_for_the_diff
    }

    fn go_to_note(&mut self, to: To, ui: &Ui) {
        let focus = ui.memory(|memory| memory.focused());
        self.diff.target = Some(Target::Note { to, focus });
        ui.ctx().request_repaint();
    }

    /// Counts for the last note, if the notes are others.
    fn count_changes(&mut self) {
        let pane = &mut self.diff;
        let Read::Done { diff, wanted } = &pane.diff else {
            return;
        };
        if pane.rows.as_ref().is_none_or(|rows| !rows.has_its_notes) {
            let is_by_change = wanted.lines.is_by_change();
            pane.notes
                .count(diff, is_by_change, changed_in(&self.state));
        }
    }

    /// If the notes are there that you want to go to, you are at the one that you pressed for, and
    /// what it is about is open. If there is none with its number, nothing happens.
    fn come_to_note(&mut self) {
        let pane = &mut self.diff;
        let Some(Target::Note { to, .. }) = pane.target else {
            return;
        };
        let Read::Done { diff, wanted } = &pane.diff else {
            return;
        };
        if pane.is_awaited() || pane.notes.is_there(to) != Some(true) {
            return;
        }
        let changed_in = changed_in(&self.state);
        let is_by_change = wanted.lines.is_by_change();
        let its = pane
            .notes
            .changes_of(to.note, diff, is_by_change, changed_in);
        // The name above the diff would be of something else.
        pane.led_to = None;
        if pane.notes.go_to(to.note) {
            pane.put_notes_anew();
        }
        if let Some((file, changes)) = its
            && pane.choice.open_all(&file, &changes)
        {
            pane.follow_choice();
        }
    }

    /// Draws the title and the description of the Pull request in all the room there is, and takes
    /// its keys. Only while [`Self::is_about`] is so. It asks for the diff of the current Step, so
    /// that it is there when the view goes.
    pub fn show_about(&mut self, ui: &mut Ui, ask: &mut dyn Ask) {
        self.ask_if_due(ask);
        for key in keys(ui, &self.about.stops) {
            if !self.walks(key, ask) {
                self.about.press(key);
            }
        }
        let focused = ui.memory(|memory| memory.focused());
        if focused.is_some_and(|id| self.about.stops.contains(&id)) {
            self.hold_escape(ui, &self.about.stops);
        }
        if about::show(self, ui) {
            self.about.is_there = false;
        }
    }

    /// Puts the view of the description away at the first press of Escape, wherever the focus is.
    fn take_escape(&mut self, ui: &Ui) {
        let is_press = |event: &Event| {
            matches!(event, Event::Key { key: Key::Escape, pressed: true, repeat: false, modifiers, .. }
                if !modifiers.any())
        };
        let (is_pressed, is_down) = ui.input(|input| {
            let is_pressed = input.events.iter().any(is_press);
            (is_pressed, input.key_down(Key::Escape))
        });
        let is_away = self.about.is_there && is_pressed;
        if is_away {
            self.about.is_there = false;
        }
        let view = &mut self.steps.view;
        view.is_escape_spent = is_down && (view.is_escape_spent || is_away);
    }

    /// egui takes the focus away with Escape. Not while that is for the view.
    fn hold_escape(&self, ui: &Ui, stops: &[Id]) {
        if !self.about.is_there && !self.steps.view.is_escape_spent {
            return;
        }
        let Some(focused) = ui.memory(|memory| memory.focused()) else {
            return;
        };
        // As `keys` has it for what is in the pane.
        let is_in_pane = stops.contains(&focused);
        let filter = EventFilter {
            horizontal_arrows: is_in_pane,
            vertical_arrows: is_in_pane,
            escape: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(focused, filter));
    }

    /// Draws the diff of the current Step in all the room there is, and takes its keys. It asks
    /// for the diff when the Step is another one, and with the whole File also when another choice
    /// of its changes is shown.
    ///
    /// Gives what is wanted of the rest of the window.
    #[must_use]
    pub fn show_diff(&mut self, ui: &mut Ui, ask: &mut dyn Ask) -> Led {
        self.count_changes();
        self.come_to_note();
        self.ask_if_due(ask);
        for key in keys(ui, &self.diff.stops) {
            // Before the diff is there, a key would scroll it when it comes.
            if !self.walks(key, ask) && matches!(self.diff.diff, Read::Done { .. }) {
                self.diff.keys.push(key);
            }
        }
        let pressed = diff::show(self, ui);
        let mut led = Led::default();
        if pressed.is_empty() {
            return led;
        }
        for press in pressed {
            let pane = &mut self.diff;
            match press {
                Pressed::Again => pane.asked = None,
                Pressed::Switch(part) => {
                    if pane.choice.switch(&part) {
                        // Where Next change was about to go doesn't count any more.
                        pane.target = None;
                        pane.follow_choice();
                    }
                }
                Pressed::FoldAll => {
                    pane.choice.fold_all();
                    pane.target = None;
                    pane.follow_choice();
                }
                Pressed::UnfoldAll => {
                    pane.choice.unfold_all();
                    pane.target = None;
                    pane.follow_choice();
                }
                Pressed::Only(id) => {
                    pane.choice.open_only(&id);
                    pane.target = Some(Target::Change(id.clone()));
                    pane.led_to = Some(id.clone());
                    pane.follow_choice();
                    led.went_to = Some(id);
                }
                Pressed::WholeFile => pane.is_whole_file = !pane.is_whole_file,
                Pressed::Go(to) => {
                    self.go_to_note(to, ui);
                    continue;
                }
                Pressed::Map(id) => {
                    led.map_of = Some(id);
                    continue;
                }
                Pressed::Notes => {
                    pane.notes.is_off = !pane.notes.is_off;
                    pane.put_notes_anew();
                }
            }
            pane.is_due = true;
        }
        // The next frame asks for it. The other parts of the window may have been drawn with what
        // was shown before.
        ui.ctx().request_repaint();
        led
    }

    /// Asks for the diff of the current Step as you want to see it, unless that is what was asked
    /// for last.
    fn ask_if_due(&mut self, ask: &mut dyn Ask) {
        if !std::mem::take(&mut self.diff.is_due) {
            return;
        }
        let wanted = DiffAsk {
            of: self.state.id().clone(),
            step: self.state.walkthrough.marker(),
            lines: self.lines_to_ask_for(),
        };
        let asked = self.diff.asked.as_ref();
        self.diff.is_put_off = false;
        if asked == Some(&wanted) {
            return;
        }
        if self.diff.is_reading && asked.is_some_and(|asked| asked.differs_in_annotated(&wanted)) {
            self.diff.is_put_off = true;
            return;
        }
        // The lines of another choice stay until there are others, those of another Step don't.
        let is_of_the_step = asked.is_some_and(|asked| asked.step == wanted.step);
        if !is_of_the_step || !matches!(self.diff.diff, Read::Done { .. }) {
            if let Read::Done { diff, .. } = std::mem::replace(&mut self.diff.diff, Read::Waiting) {
                ask.free(diff);
            }
            self.diff.rows = None;
        }
        self.diff.is_reading = true;
        self.diff.notes.ask_for(narration_of(&self.state));
        ask.diff(&wanted);
        self.diff.asked = Some(wanted);
    }

    fn lines_to_ask_for(&self) -> AskedLines {
        let annotated = notes::lines_of(narration_of(&self.state));
        if self.diff.is_whole_file {
            let folded = self.diff.choice.folded().clone();
            return AskedLines::WholeFile { folded, annotated };
        }
        AskedLines::ByChange { annotated }
    }

    /// Goes to another Step if it is a key for that.
    fn walks(&mut self, key: Key, ask: &mut dyn Ask) -> bool {
        if !matches!(key, Key::ArrowLeft | Key::ArrowRight) {
            return false;
        }
        let view = &mut self.steps.view;
        if view.seen == Some(true) || self.about.is_there {
            // If it came or went since then, the key was meant for what was there.
            if view.seen == Some(true) && key == Key::ArrowRight {
                self.about.is_there = false;
                view.is_right_spent = true;
            }
            return true;
        }
        let to = match key {
            Key::ArrowRight if view.is_right_spent => None,
            Key::ArrowRight => self.next(),
            _ => self.back(),
        };
        if let Some(command) = to {
            self.send(ask, command);
        }
        true
    }

    /// Gives whether it was sent. It isn't while another one has neither an answer nor its effect
    /// in the state (D-200).
    fn send(&mut self, ask: &mut dyn Ask, command: Command) -> bool {
        let is_free = self.sent.as_ref().is_none_or(|sent| sent.is_seen);
        if is_free {
            self.sent = Some(Sent {
                number: ask.walk(self.state.id(), command.clone()),
                command,
                is_seen: false,
            });
        }
        is_free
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

/// Whether this is what a command of the panes does. They give no others than these three.
fn is_done(command: &Command, walk: &Walkthrough) -> bool {
    let is_understood = |step| walk.step(step).is_some_and(WalkStep::understood);
    match command {
        Command::MoveMarker(step) => walk.marker() == *step,
        Command::SetUnderstood(step) => is_understood(*step),
        Command::ClearUnderstood(step) => !is_understood(*step),
        Command::SetNarration { .. } | Command::SetTour { .. } => false,
    }
}

/// What is said about the current Step.
fn narration_of(state: &PullRequestState) -> Option<&Narration> {
    let walk = &state.walkthrough;
    walk.step(walk.marker()).and_then(|step| step.narration())
}

/// Gives the changes of a File of the current Step, by its place there, that have a changed line
/// among some lines.
fn changed_in(state: &PullRequestState) -> impl Fn(&Lines, usize) -> BTreeSet<BlockId> {
    let mut steps = state.opened.steps.as_slice().iter();
    let step = steps.find(|step| step.number() == state.walkthrough.marker());
    let files = step.map_or(&[][..], |step| step.files());
    move |lines, file| {
        let file = files.get(file);
        file.map_or_else(BTreeSet::new, |file| lines.changed_in(file))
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
