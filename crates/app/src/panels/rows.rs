//! How the diff of a Step falls into rows of one height. It is worked out for the whole Step at
//! once, so that every place in it is known and only what is in view has to be laid out.
//!
//! Nothing here draws. How wide a letter is comes from whoever does.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::ops::Range;

use service::api::queries::{FileDiff, FileLines, StepDiff};
use service::api::{ChangeInFile, ChangedPart, DiffLine, LineCount, LineMark, NoHunks};
use service::map::BlockId;

use super::words;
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
    /// That of the name of a change, beside its picture and its number of lines, and of the words
    /// where they stand in place of a name.
    pub change: f32,
    /// That of the words under a name.
    pub words: f32,
    /// That of a path and of what is said of its File, beside its picture.
    pub path: f32,
    /// That of all else.
    pub other: f32,
}

/// All rows of a Step.
pub(super) struct Rows {
    /// Each item with its first row.
    items: Vec<(usize, Item)>,
    /// At which byte of its item's text each row starts.
    starts: Vec<usize>,
    /// Which of the items are changes.
    changes: Vec<usize>,
    /// For each File whether the carriage returns at the ends of its lines are left out.
    is_windows: Vec<bool>,
}

impl Rows {
    /// Takes how wide each character is by itself, and None for one that stands as its number.
    /// The Files beyond so many letters are without their lines, and say how many changed ones
    /// are missing, but for those of the hidden changes.
    pub(super) fn new(
        diff: &StepDiff,
        hidden: &BTreeSet<BlockId>,
        widths: Widths,
        letters: usize,
        measure: &mut dyn FnMut(char) -> Option<f32>,
    ) -> Self {
        let mut rows = Self {
            items: Vec::new(),
            starts: Vec::new(),
            changes: Vec::new(),
            is_windows: diff.files.iter().map(is_windows).collect(),
        };
        let mut sizes = Sizes::new(measure);
        let mut left = Some(letters);
        for (file, its) in diff.files.iter().enumerate() {
            if file > 0 {
                rows.push(diff, Item::Space, widths, &mut sizes);
            }
            rows.push(diff, Item::Path(file), widths, &mut sizes);
            let happened = happened::file(&its.status);
            let paths = its.path.as_str().len() + happened.as_ref().map_or(0, String::len);
            let names = (0..its.changes.len()).map(|change| words::change(&its.changes, change));
            // Without a name the words are short, and counted with the line.
            let names = names.map(|(name, words)| match name {
                "" => LINE,
                _ => name.len() + words.len() + LINE,
            });
            let names: usize = names.sum();
            // Both sentences count, also where one is left out: which it is goes by what is left.
            let in_part = if its.is_read_in_full {
                0
            } else {
                words::read_in_part(true).len()
            };
            left = left.map(|left| left.saturating_sub(paths + names + in_part));
            let is_missing = match &its.lines {
                FileLines::NoHunks(_) => false,
                FileLines::TooMuch => true,
                // Every change of it is hidden.
                FileLines::Runs(runs) if runs.is_empty() => false,
                FileLines::Runs(runs) => {
                    let lines = runs.iter().flat_map(|run| &run.lines);
                    let cost = lines.map(|line| line.text.len().saturating_add(LINE)).sum();
                    left = left.and_then(|left| left.checked_sub(cost));
                    left.is_none()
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
            for change in 0..its.changes.len() {
                rows.changes.push(rows.items.len());
                rows.push(diff, Item::Change { file, change }, widths, &mut sizes);
            }
            if is_missing {
                rows.push(diff, missing(file, its, hidden), widths, &mut sizes);
                continue;
            }
            match &its.lines {
                FileLines::NoHunks(reason) => {
                    let item = Item::NoLines(file, *reason);
                    rows.push(diff, item, widths, &mut sizes);
                }
                FileLines::TooMuch => {}
                FileLines::Runs(runs) => {
                    for (run, lines) in runs.iter().enumerate() {
                        if run > 0 {
                            rows.push(diff, Item::Gap, widths, &mut sizes);
                        }
                        for (line, its) in lines.lines.iter().enumerate() {
                            let item = Item::Line { file, run, line };
                            rows.push(diff, item, widths, &mut sizes);
                            if !its.has_newline {
                                rows.push(diff, Item::NoNewline, widths, &mut sizes);
                            }
                        }
                    }
                }
            }
        }
        rows
    }

    fn push(&mut self, diff: &StepDiff, item: Item, widths: Widths, sizes: &mut Sizes<'_>) {
        self.items.push((self.starts.len(), item));
        if let Item::Change { file, change } = item {
            let changes = diff.files.get(file).map_or(&[][..], |file| &file.changes);
            let (name, words) = words::change(changes, change);
            if !name.is_empty() {
                sizes.wrap(name, 0, widths.change, &mut self.starts);
                sizes.wrap(words, name.len(), widths.words, &mut self.starts);
                return;
            }
        }
        let width = match item {
            Item::Line { .. } => widths.line,
            Item::Change { .. } => widths.change,
            Item::Path(_) | Item::Happened(_) | Item::InPart { .. } => widths.path,
            _ => widths.other,
        };
        let text = self.text(diff, item);
        sizes.wrap(&text, 0, width, &mut self.starts);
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

    /// Each change with its rows, in the order of the Step.
    pub(super) fn changes(&self) -> impl Iterator<Item = (Item, Range<usize>)> {
        self.changes.iter().filter_map(|at| {
            let (_, item) = *self.items.get(*at)?;
            Some((item, self.rows_of(*at)?))
        })
    }

    /// The first row of the first line of this change, or that of the path of its File if it has
    /// no line. None if no File has it.
    pub(super) fn first_of(&self, diff: &StepDiff, id: &BlockId) -> Option<usize> {
        let mut files = diff.files.iter();
        let file = files.position(|file| file.changes.iter().any(|change| change.id == *id))?;
        let its = self.items.iter();
        let mut its = its.skip_while(|(_, item)| *item != Item::Path(file));
        let (path, _) = its.next()?;
        let mut its = its.take_while(|(_, item)| !matches!(item, Item::Path(_)));
        let line = its.find(|(_, item)| line(diff, *item).and_then(change_of) == Some(id));
        Some(line.map_or(*path, |(line, _)| *line))
    }

    /// The first row of the path of the File with this Block, or for one of a Function that of its
    /// first line, or else of its name among the changes. None if no File has it.
    pub(super) fn of_block(&self, diff: &StepDiff, id: &BlockId) -> Option<usize> {
        let mut its = self.items.iter();
        let own = its.find(|(_, item)| is_of(diff, *item, id));
        let (own, item) = *own?;
        let mut its = self.items.iter();
        let line = its.find(|(_, item)| line(diff, *item).and_then(change_of) == Some(id));
        let is_path = matches!(item, Item::Path(_));
        Some(line.filter(|_| !is_path).map_or(own, |(line, _)| *line))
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

    /// What an item says, before any character of it is replaced.
    pub(super) fn text<'a>(&self, diff: &'a StepDiff, item: Item) -> Cow<'a, str> {
        match item {
            Item::Space | Item::Gap => "".into(),
            Item::NoNewline => words::NO_NEWLINE.into(),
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
                let (name, words) = words::change(&file.changes, change);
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

/// That the lines of a File are missing which its shown changes have.
fn missing(file: usize, its: &FileDiff, hidden: &BTreeSet<BlockId>) -> Item {
    let changes = its.changes.iter();
    let shown = changes.filter(|change| !hidden.contains(&change.id));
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
pub(super) fn is_of(diff: &StepDiff, item: Item, id: &BlockId) -> bool {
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

/// Which change marks this line. None if it is context.
fn change_of(line: &DiffLine) -> Option<&BlockId> {
    match &line.mark {
        LineMark::Added { change, .. } | LineMark::Removed { change, .. } => Some(change),
        LineMark::Context { .. } => None,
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
struct Sizes<'a> {
    /// Asking for each letter again would take most of the time.
    ascii: [f32; 128],
    /// The width of each letter of a number.
    cell: f32,
    measure: &'a mut dyn FnMut(char) -> Option<f32>,
}

impl<'a> Sizes<'a> {
    fn new(measure: &'a mut dyn FnMut(char) -> Option<f32>) -> Self {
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
    /// item. A row ends after a blank that follows
    /// a word, or anywhere if it has none. One letter that is wider than a row has its own.
    fn wrap(&mut self, text: &str, begins: usize, width: f32, starts: &mut Vec<usize>) {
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
