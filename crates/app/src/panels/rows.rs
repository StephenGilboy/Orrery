//! How the diff of a Step falls into rows of one height. It is worked out for the whole Step at
//! once, so that every place in it is known and only what is in view has to be laid out.
//!
//! Nothing here draws. How wide a letter is comes from whoever does.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;

use service::api::queries::{FileDiff, FileLines, StepDiff};
use service::api::{ChangeInFile, ChangedPart, DiffLine, LineCount, LineRun, NoHunks};
use service::map::BlockId;
use service::open::Origins;

use super::{choice, words};
use crate::look::words as happened;

/// How many letters of a Step are shown at most, each beyond ASCII counted by its bytes (D-95).
pub(super) const LETTERS: usize = 10_000_000;
/// As how many letters a line counts beyond those that it has.
const LINE: usize = 16;
/// What a tab is drawn as.
pub(super) const TAB: &str = "    ";

/// Whatever takes rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    /// Before a File that isn't the first.
    Space,
    /// The path of a File.
    Path(usize),
    /// Says what happened to the File as a whole. It isn't in the row of the path, where a path
    /// could say it too.
    Happened(usize),
    /// Says that the code of the File couldn't be read in full, and that all its changed lines
    /// are here, if they are.
    InPart { file: usize, has_all_lines: bool },
    /// The name of a change of a File, and in rows of their own the words for what happened to it.
    /// Without a name it has the words alone.
    Change { file: usize, change: usize },
    /// A line of a File, in one of its runs.
    Line {
        file: usize,
        run: usize,
        line: usize,
    },
    /// Says that a change has no line.
    Unchanged { file: usize, change: usize },
    /// Says that the line above has no newline at its end.
    NoNewline,
    /// Between two runs, where lines are left out.
    Gap,
    /// Says that so many changed lines of a File are missing.
    Missing {
        file: usize,
        added: LineCount,
        removed: LineCount,
    },
    /// Says why a File has no lines.
    NoLines(usize, NoHunks),
    /// One of the notes, by its place among them, and whether its lines are here, which it stands
    /// above then. It has no text here: whoever draws it says how many rows it takes.
    Note {
        note: usize,
        is_shown: bool,
        /// Whether only its first line is there.
        is_cut: bool,
    },
}

/// One row, and what it has of its item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Row {
    pub item: Item,
    /// Counted from the top of the Step, as the first row of the item is too.
    pub number: usize,
    pub first: usize,
    /// Which bytes of the item's text it has.
    pub bytes: Range<usize>,
}

/// How wide the texts may be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Widths {
    /// That of a line, beside its number and its sign.
    pub line: f32,
    /// That of the name of a Function, beside its picture, its button and its number of lines.
    pub name: f32,
    /// That of the words where they stand in place of a name.
    pub change: f32,
    /// That of the words under a name.
    pub words: f32,
    /// That of a path, beside its picture and the number of lines of its File.
    pub path: f32,
    /// That of what is said of a File under its path.
    pub under_path: f32,
    /// That of all else.
    pub other: f32,
}

/// What is shown of a diff.
#[derive(Clone, Copy)]
pub(super) struct Shown<'a> {
    /// The changes that count as folded, which have no lines.
    pub folded: &'a BTreeSet<BlockId>,
    /// The Files of which only the path is shown, and what is said of them. Each of their changes
    /// counts as folded.
    pub folded_files: &'a BTreeSet<BlockId>,
    /// Whether the diff has its lines by change, so that they stand right under each. Otherwise
    /// those of a File stand once below all its changes.
    pub is_by_change: bool,
    /// Where the new Functions came from, if there is one that came from another.
    pub origins: Option<&'a Arc<Origins>>,
}

/// All rows of a Step.
pub(super) struct Rows {
    /// Each item with its first row.
    items: Vec<(usize, Item)>,
    /// At which byte of its item's text each row starts.
    starts: Vec<usize>,
    /// Which of the items have an arrow.
    arrows: Vec<usize>,
    /// For each File whether the carriage returns at the ends of its lines are left out.
    is_windows: Vec<bool>,
    /// Whether each line stands under its change.
    pub is_by_change: bool,
    /// For each File whether it is folded.
    is_folded: Vec<bool>,
    /// How many of the items are notes.
    notes: usize,
    /// Where the new Functions came from.
    origins: Arc<Origins>,
}

impl Rows {
    /// Takes how wide each character is by itself, and None for one that stands as its number.
    /// The Files beyond so many letters are without their lines, and say how many changed ones
    /// are missing, but for those of the folded changes.
    pub(super) fn new(
        diff: &StepDiff,
        shown: Shown<'_>,
        widths: Widths,
        letters: usize,
        measure: &mut dyn FnMut(char) -> Option<f32>,
    ) -> Self {
        let mut rows = Self {
            items: Vec::new(),
            starts: Vec::new(),
            arrows: Vec::new(),
            is_windows: diff.files.iter().map(is_windows).collect(),
            is_by_change: shown.is_by_change,
            is_folded: Vec::new(),
            notes: 0,
            origins: shown.origins.cloned().unwrap_or_default(),
        };
        let mut sizes = Sizes::new(measure);
        let mut left = Some(letters);
        for (file, its) in diff.files.iter().enumerate() {
            if file > 0 {
                rows.push(diff, Item::Space, widths, &mut sizes);
            }
            let is_folded = shown.folded_files.contains(&BlockId::file(&its.path));
            rows.is_folded.push(is_folded);
            if !its.changes.is_empty() {
                rows.arrows.push(rows.items.len());
            }
            rows.push(diff, Item::Path(file), widths, &mut sizes);
            let happened = happened::file(&its.status);
            let paths = its.path.as_str().len() + happened.as_ref().map_or(0, String::len);
            let names = (0..its.changes.len()).map(|change| rows.change(its, change));
            // Without a name the words are short, and counted with the line.
            let names = names.map(|(name, words)| match name {
                "" => LINE,
                _ => name.len() + words.len() + LINE,
            });
            let names: usize = if is_folded { 0 } else { names.sum() };
            // Both sentences count, also where one is left out: which it is goes by what is left.
            let in_part = if its.is_read_in_full {
                0
            } else {
                words::read_in_part(true).len()
            };
            left = left.map(|left| left.saturating_sub(paths + names + in_part));
            let is_shown = |change: &ChangeInFile| !shown.folded.contains(&change.id);
            // Which runs stand under each change.
            let under = if shown.is_by_change {
                runs_by_change(its)
            } else {
                Vec::new()
            };
            let is_missing = match &its.lines {
                FileLines::NoHunks(_) => false,
                FileLines::TooMuch => true,
                // Folded lines count as being there (D-148).
                FileLines::Runs(_) if is_folded => false,
                FileLines::Runs(runs) => {
                    let given: Vec<&LineRun> = if shown.is_by_change {
                        let own = its.changes.iter().zip(&under);
                        let own = own.filter(|(change, _)| is_shown(change));
                        let own = own.filter_map(|(_, own)| runs.get(own.clone()));
                        own.flatten().collect()
                    } else {
                        runs.iter().collect()
                    };
                    let mut lines = given.iter().flat_map(|run| &run.lines).peekable();
                    // Without a line that is to be shown nothing is missing.
                    if lines.peek().is_none() {
                        false
                    } else {
                        let cost = |line: &DiffLine| line.text.len().saturating_add(LINE);
                        // A line that is there only for an Annotation takes no room from others:
                        // the service limits those (D-159).
                        let cost = if shown.is_by_change {
                            let usual = given.iter().flat_map(|run| run.usual());
                            usual.flatten().map(cost).sum()
                        } else {
                            lines.map(cost).sum()
                        };
                        left = left.and_then(|left| left.checked_sub(cost));
                        left.is_none()
                    }
                }
            };
            if happened.is_some() {
                rows.push(diff, Item::Happened(file), widths, &mut sizes);
            }
            if !its.is_read_in_full {
                let has_all_lines = !is_missing && !is_unshown(&its.lines);
                let item = Item::InPart {
                    file,
                    has_all_lines,
                };
                rows.push(diff, item, widths, &mut sizes);
            }
            if is_folded {
                continue;
            }
            // One arrow is enough for a File and its only change.
            let is_one = choice::is_one(its.changes.iter().map(|change| &change.part));
            for (change, that) in its.changes.iter().enumerate() {
                if !is_one {
                    rows.arrows.push(rows.items.len());
                }
                rows.push(diff, Item::Change { file, change }, widths, &mut sizes);
                if !is_shown(that) {
                    continue;
                }
                if !has_lines(that) {
                    let item = Item::Unchanged { file, change };
                    rows.push(diff, item, widths, &mut sizes);
                } else if let Some(own) = under.get(change).filter(|_| !is_missing) {
                    rows.push_runs(diff, file, own.clone(), widths, &mut sizes);
                }
            }
            if is_missing {
                // A folded change misses nothing.
                if its
                    .changes
                    .iter()
                    .any(|its| is_shown(its) && has_lines(its))
                {
                    let item = missing(file, its, shown.folded);
                    rows.push(diff, item, widths, &mut sizes);
                }
                continue;
            }
            match &its.lines {
                FileLines::NoHunks(reason) => {
                    let item = Item::NoLines(file, *reason);
                    rows.push(diff, item, widths, &mut sizes);
                }
                FileLines::Runs(runs) if !shown.is_by_change => {
                    rows.push_runs(diff, file, 0..runs.len(), widths, &mut sizes);
                }
                FileLines::Runs(_) | FileLines::TooMuch => {}
            }
        }
        rows
    }

    /// Adds the lines of these runs of a File, with a gap between two.
    fn push_runs(
        &mut self,
        diff: &StepDiff,
        file: usize,
        runs: Range<usize>,
        widths: Widths,
        sizes: &mut Sizes<'_>,
    ) {
        let Some(FileLines::Runs(all)) = diff.files.get(file).map(|file| &file.lines) else {
            return;
        };
        let its = all.iter().enumerate().take(runs.end).skip(runs.start);
        for (run, lines) in its {
            if run > runs.start {
                self.push(diff, Item::Gap, widths, sizes);
            }
            for (line, its) in lines.lines.iter().enumerate() {
                self.push(diff, Item::Line { file, run, line }, widths, sizes);
                if !its.has_newline {
                    self.push(diff, Item::NoNewline, widths, sizes);
                }
            }
        }
    }

    fn push(&mut self, diff: &StepDiff, item: Item, widths: Widths, sizes: &mut Sizes<'_>) {
        self.items.push((self.starts.len(), item));
        if let Item::Change { file, change } = item {
            let its = diff.files.get(file).map(|file| self.change(file, change));
            let (name, words) = its.unwrap_or_default();
            if !name.is_empty() {
                sizes.wrap(name, 0, widths.name, &mut self.starts);
                sizes.wrap(&words, name.len(), widths.words, &mut self.starts);
                return;
            }
        }
        let width = match item {
            Item::Line { .. } => widths.line,
            Item::Change { .. } => widths.change,
            Item::Path(_) => widths.path,
            Item::Happened(_) | Item::InPart { .. } => widths.under_path,
            _ => widths.other,
        };
        let text = self.text(diff, item);
        sizes.wrap(&text, 0, width, &mut self.starts);
    }

    /// Puts notes among the items, in place of those that are there. Of each it takes before which
    /// item it stands, counted without the notes, and how many rows it has. The first stand first.
    pub(super) fn put_notes(&mut self, notes: &[(usize, Item, usize)]) {
        if notes.is_empty() && self.notes == 0 {
            return;
        }
        let more = notes.iter().map(|(.., rows)| rows).sum::<usize>();
        // A Step can have hundreds of thousands of rows, and to grow by and by takes longer.
        let room = Vec::with_capacity(self.items.len() + notes.len());
        let items = std::mem::replace(&mut self.items, room);
        let room = Vec::with_capacity(self.starts.len() + more);
        let starts = std::mem::replace(&mut self.starts, room);
        let arrows = std::mem::take(&mut self.arrows);
        self.notes = notes.len();
        let mut notes = notes.iter().peekable();
        let mut arrows = arrows.into_iter().peekable();
        let ends = items.iter().skip(1).map(|(first, _)| *first);
        let ends = ends.chain([starts.len()]);
        let mut others = 0;
        for (at, ((first, item), end)) in items.iter().zip(ends).enumerate() {
            let has_arrow = arrows.next_if_eq(&at).is_some();
            if matches!(item, Item::Note { .. }) {
                continue;
            }
            while let Some((_, note, rows)) = notes.next_if(|(before, ..)| *before <= others) {
                self.push_rows(*note, std::iter::repeat_n(0, *rows));
            }
            others += 1;
            if has_arrow {
                self.arrows.push(self.items.len());
            }
            let its = starts.get(*first..end).unwrap_or_default();
            self.push_rows(*item, its.iter().copied());
        }
        for (_, note, rows) in notes {
            self.push_rows(*note, std::iter::repeat_n(0, *rows));
        }
    }

    fn push_rows(&mut self, item: Item, starts: impl Iterator<Item = usize>) {
        self.items.push((self.starts.len(), item));
        self.starts.extend(starts);
    }

    /// How many there are.
    pub(super) fn len(&self) -> usize {
        self.starts.len()
    }

    /// Each item with its first row.
    pub(super) fn items(&self) -> &[(usize, Item)] {
        &self.items
    }

    /// Which item has this row.
    pub(super) fn item_at(&self, row: usize) -> Option<usize> {
        let after = self.items.partition_point(|(first, _)| *first <= row);
        after.checked_sub(1)
    }

    /// The rows of an item.
    pub(super) fn rows_of(&self, at: usize) -> Option<Range<usize>> {
        let (first, _) = self.items.get(at)?;
        let after = self.items.get(at + 1);
        Some(*first..after.map_or(self.len(), |(first, _)| *first))
    }

    /// Each File and each change that has an arrow, with its rows, in the order of the Step. Those
    /// of a File are its path and what is said of it.
    pub(super) fn arrows(&self) -> impl Iterator<Item = (Item, Range<usize>)> {
        self.arrows.iter().filter_map(|at| {
            let (_, item) = *self.items.get(*at)?;
            let below = self.items.get(at + 1..)?.iter();
            let said = below
                .take_while(|(_, item)| matches!(item, Item::Happened(_) | Item::InPart { .. }));
            let last = self.rows_of(at + said.count())?;
            Some((item, self.rows_of(*at)?.start..last.end))
        })
    }

    /// Whether this is what stands for a Block: the path of its File, or the name of its Function
    /// among the changes. If the File is folded its path stands for its Functions too.
    pub(super) fn is_of(&self, diff: &StepDiff, item: Item, id: &BlockId) -> bool {
        is_of(diff, item, id) || self.is_folded_with(diff, item, id)
    }

    /// Whether this is the path of a folded File with this change.
    fn is_folded_with(&self, diff: &StepDiff, item: Item, id: &BlockId) -> bool {
        let Item::Path(file) = item else {
            return false;
        };
        let its = diff.files.get(file).map_or(&[][..], |file| &file.changes);
        self.is_folded.get(file) == Some(&true) && its.iter().any(|change| change.id == *id)
    }

    /// The first row of the note with this number. None if it isn't there.
    pub(super) fn of_note(&self, number: usize) -> Option<usize> {
        let is_it = |item| matches!(item, Item::Note { note, .. } if note == number);
        let its = self.items.iter().find(|(_, item)| is_it(*item));
        its.map(|(first, _)| *first)
    }

    /// The first row of the first changed line of this change with the notes right above it, or its
    /// own first row if none is shown, or that of the path of its File if it is folded. None if no
    /// File has it.
    pub(super) fn first_of(&self, diff: &StepDiff, id: &BlockId) -> Option<usize> {
        let mut its = self.items.iter();
        let is_own = |item| change_at(diff, item) == Some(id);
        let is_it = |item| is_own(item) || self.is_folded_with(diff, item, id);
        let own = its.find(|(_, item)| is_it(*item));
        let (own, _) = *own?;
        let line =
            its.find(|(_, item)| line(diff, *item).and_then(|line| line.mark.change()) == Some(id));
        Some(line.map_or(own, |(line, _)| self.with_notes(*line)))
    }

    /// The first row of the notes right above the line with this first row, or that row if none
    /// stands there.
    fn with_notes(&self, line: usize) -> usize {
        let above = self.items.partition_point(|(first, _)| *first < line);
        let above = self.items.get(..above).unwrap_or_default().iter().rev();
        let notes = above.take_while(|(_, item)| matches!(item, Item::Note { .. }));
        notes.last().map_or(line, |(first, _)| *first)
    }

    /// The first row of the path of the File with this Block, or for one of a Function that of its
    /// first line, or else of its name among the changes, or else of the path of its folded File.
    /// None if no File has it.
    pub(super) fn of_block(&self, diff: &StepDiff, id: &BlockId) -> Option<usize> {
        let mut its = self.items.iter();
        let own = its.find(|(_, item)| self.is_of(diff, *item, id));
        let (own, item) = *own?;
        let mut its = self.items.iter();
        let line =
            its.find(|(_, item)| line(diff, *item).and_then(|line| line.mark.change()) == Some(id));
        let is_path = matches!(item, Item::Path(_));
        Some(
            line.filter(|_| !is_path)
                .map_or(own, |(line, _)| self.with_notes(*line)),
        )
    }

    /// Those with these numbers, as far as there are any.
    pub(super) fn get<'a>(
        &'a self,
        diff: &'a StepDiff,
        numbers: Range<usize>,
    ) -> impl Iterator<Item = Row> + 'a {
        let at = self
            .items
            .partition_point(|(first, _)| *first <= numbers.start);
        let items = self.items.iter().enumerate().skip(at.saturating_sub(1));
        let items = items.take_while(move |(_, (first, _))| *first < numbers.end);
        items.flat_map(move |(i, (first, item))| {
            let after = self
                .items
                .get(i + 1)
                .map_or(self.len(), |(first, _)| *first);
            let whole = self.text(diff, *item).len();
            let its = numbers.start.max(*first)..numbers.end.min(after);
            its.filter_map(move |number| {
                let end = self.starts.get(number + 1).filter(|_| number + 1 < after);
                Some(Row {
                    item: *item,
                    number,
                    first: *first,
                    bytes: *self.starts.get(number)?..end.copied().unwrap_or(whole),
                })
            })
        })
    }

    /// The name of a change of this File, if it has one, and what is said of it.
    pub(super) fn change<'a>(
        &self,
        file: &'a FileDiff,
        change: usize,
    ) -> (&'a str, Cow<'static, str>) {
        words::change_from(&file.changes, change, &self.origins)
    }

    /// What an item says, before any character of it is replaced.
    pub(super) fn text<'a>(&self, diff: &'a StepDiff, item: Item) -> Cow<'a, str> {
        match item {
            Item::Space | Item::Gap | Item::Note { .. } => "".into(),
            Item::NoNewline => words::NO_NEWLINE.into(),
            Item::Unchanged { .. } => words::NO_LINE.into(),
            Item::Path(file) => {
                let file = diff.files.get(file);
                file.map_or("", |file| file.path.as_str()).into()
            }
            Item::Happened(file) => {
                let file = diff.files.get(file);
                let happened = file.and_then(|file| happened::file(&file.status));
                happened.unwrap_or_default().into()
            }
            Item::InPart { has_all_lines, .. } => words::read_in_part(has_all_lines).into(),
            Item::NoLines(file, reason) => {
                let file = diff.files.get(file);
                file.map_or_else(String::new, |file| words::no_lines(reason, &file.status))
                    .into()
            }
            Item::Change { file, change } => {
                let Some(file) = diff.files.get(file) else {
                    return "".into();
                };
                let (name, words) = self.change(file, change);
                format!("{name}{words}").into()
            }
            Item::Missing { added, removed, .. } => words::missing(added, removed).into(),
            Item::Line { file, .. } => {
                let Some(line) = line(diff, item) else {
                    return "".into();
                };
                // Without a newline after it, it isn't the end of a line.
                let is_end = line.has_newline && self.is_windows.get(file) == Some(&true);
                let shown = line.text.strip_suffix('\r').filter(|_| is_end);
                shown.unwrap_or(&line.text).into()
            }
        }
    }
}

/// Which runs each change of a File has, in a diff by change. They are in the order of the changes.
fn runs_by_change(file: &FileDiff) -> Vec<Range<usize>> {
    let runs = match &file.lines {
        FileLines::Runs(runs) => &runs[..],
        FileLines::NoHunks(_) | FileLines::TooMuch => &[],
    };
    let mut start = 0;
    let own = file.changes.iter().map(|change| {
        let left = runs.get(start..).unwrap_or_default();
        let id = left.first().map(|run| &run.change);
        let id = id.filter(|id| ***id == change.id);
        // All runs of a change share its id. To compare each could take as long as a path is.
        let is_own = |run: &&LineRun| id.is_some_and(|id| Arc::ptr_eq(&run.change, id));
        let end = start + left.iter().take_while(is_own).count();
        std::mem::replace(&mut start, end)..end
    });
    own.collect()
}

/// Whether a change adds or removes a line.
fn has_lines(change: &ChangeInFile) -> bool {
    change.added().get() + change.removed().get() > 0
}

/// The id of the change that these rows are the name of.
fn change_at(diff: &StepDiff, item: Item) -> Option<&BlockId> {
    let Item::Change { file, change } = item else {
        return None;
    };
    let change = diff.files.get(file)?.changes.get(change)?;
    Some(&change.id)
}

/// That the lines of a File are missing which its shown changes have.
fn missing(file: usize, its: &FileDiff, folded: &BTreeSet<BlockId>) -> Item {
    let changes = its.changes.iter();
    let shown = changes.filter(|change| !folded.contains(&change.id));
    Item::Missing {
        file,
        added: shown.clone().map(ChangeInFile::added).sum(),
        removed: shown.map(ChangeInFile::removed).sum(),
    }
}

/// Whether a File has lines that no diff shows, because of what stands on one of its sides.
fn is_unshown(lines: &FileLines) -> bool {
    match lines {
        FileLines::Runs(_) | FileLines::TooMuch => false,
        FileLines::NoHunks(reason) => match reason {
            NoHunks::Binary | NoHunks::TooLarge | NoHunks::Link | NoHunks::Submodule => true,
            NoHunks::Renamed | NoHunks::Mode | NoHunks::Empty => false,
        },
    }
}

/// Whether this is what stands for a Block: the path of its File, or the name of its Function
/// among the changes. The lines outside every Function have the id of the File too.
fn is_of(diff: &StepDiff, item: Item, id: &BlockId) -> bool {
    match item {
        Item::Path(file) => {
            let file = diff.files.get(file);
            file.is_some_and(|file| BlockId::file(&file.path) == *id)
        }
        Item::Change { file, change } => {
            let change = diff.files.get(file).and_then(|its| its.changes.get(change));
            change.is_some_and(|its| matches!(its.part, ChangedPart::Function(_)) && its.id == *id)
        }
        _ => false,
    }
}

/// The line that this item is, if it is one.
pub(super) fn line(diff: &StepDiff, item: Item) -> Option<&DiffLine> {
    let Item::Line { file, run, line } = item else {
        return None;
    };
    let FileLines::Runs(runs) = &diff.files.get(file)?.lines else {
        return None;
    };
    runs.get(run)?.lines.get(line)
}

/// The number that stands beside a line: that in the head, or in the base if it was removed.
pub(super) fn number(line: &DiffLine) -> Option<u32> {
    let number = line.mark.new_line().or(line.mark.old_line());
    number.map(|number| number.get())
}

/// How many digits the largest number of a line has.
pub(super) fn digits(diff: &StepDiff) -> usize {
    let runs = diff.files.iter().filter_map(|file| match &file.lines {
        FileLines::Runs(runs) => Some(runs),
        _ => None,
    });
    let lines = runs.flatten().flat_map(|run| &run.lines);
    let largest = lines.filter_map(number).max();
    largest.map_or(1, |number| number.to_string().len())
}

/// Whether every line that is shown of a File, and that ends, ends with a carriage return too.
fn is_windows(file: &FileDiff) -> bool {
    let FileLines::Runs(runs) = &file.lines else {
        return false;
    };
    let lines = runs.iter().flat_map(|run| &run.lines);
    let mut ends = lines.filter(|line| line.has_newline);
    ends.all(|line| line.text.ends_with('\r'))
}

/// How wide each character is as it is drawn.
pub(crate) struct Sizes<'a> {
    /// Asking for each letter again would take most of the time.
    ascii: [f32; 128],
    /// The width of each letter of a number.
    cell: f32,
    measure: &'a mut dyn FnMut(char) -> Option<f32>,
}

impl<'a> Sizes<'a> {
    pub(crate) fn new(measure: &'a mut dyn FnMut(char) -> Option<f32>) -> Self {
        let cell = measure('0').unwrap_or_default();
        let mut sizes = Self {
            ascii: [0.0; 128],
            cell,
            measure,
        };
        sizes.ascii = std::array::from_fn(|i| {
            let c = char::from_u32(i as u32).unwrap_or_default();
            sizes.ask(c)
        });
        sizes
    }

    fn ask(&mut self, c: char) -> f32 {
        if c == '\t' {
            return TAB.len() as f32 * self.cell;
        }
        // `[U+` and `]`, and four digits at least.
        let digits = (u32::from(c).checked_ilog(16).unwrap_or(0) + 1).max(4);
        (self.measure)(c).unwrap_or((4 + digits) as f32 * self.cell)
    }

    fn of(&mut self, c: char) -> f32 {
        match self.ascii.get(c as usize) {
            Some(width) => *width,
            None => self.ask(c),
        }
    }

    /// Adds the byte at which each row of the text starts, if the text starts at this one of its
    /// item. A row ends after a blank that follows a word, or anywhere if it has none. One letter
    /// that is wider than a row has its own.
    pub(crate) fn wrap(&mut self, text: &str, begins: usize, width: f32, starts: &mut Vec<usize>) {
        starts.push(begins);
        let mut start = 0;
        let mut used = 0.0;
        // After the last blank, and how wide the row is up to there.
        let mut blank: Option<(usize, f32)> = None;
        let mut has_word = false;
        for (at, c) in text.char_indices() {
            let its = self.of(c);
            let is_blank = c == ' ' || c == '\t';
            while used + its > width && at > start {
                let whole = (at, used);
                let (end, before) = blank.take().filter(|_| !is_blank).unwrap_or(whole);
                starts.push(begins + end);
                start = end;
                used -= before;
                has_word = false;
            }
            used += its;
            if !is_blank {
                has_word = true;
            } else if has_word {
                blank = Some((at + c.len_utf8(), used));
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
