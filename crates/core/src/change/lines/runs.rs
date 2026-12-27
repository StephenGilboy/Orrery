use std::collections::BTreeMap;
use std::ops::Range;
use std::ptr;
use std::sync::Arc;

use super::hide::Marked;
use crate::map::BlockId;
use crate::model::LineNumber;

/// How many unchanged lines are shown before and after a change.
pub const CONTEXT_LINES: usize = 3;

/// How much of a File is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extent {
    /// The changed lines, with [`CONTEXT_LINES`] lines before and after.
    Context,
    /// Every line of the head, and the removed lines.
    WholeFile,
}

/// What a line is in a diff, with its number on each side that has it. All lines of
/// one change share its id, because it can be long and the lines many.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineMark {
    /// Only the head has it.
    Added {
        /// Its number in the head.
        new: LineNumber,
        /// The id of the change that adds it.
        change: Arc<BlockId>,
    },
    /// Only the base has it.
    Removed {
        /// Its number in the base.
        old: LineNumber,
        /// The id of the change that removes it.
        change: Arc<BlockId>,
    },
    /// It is not marked: both have it, or a hidden change added it.
    Context {
        /// Its number in the base. None if a hidden change added it.
        old: Option<LineNumber>,
        /// Its number in the head.
        new: LineNumber,
    },
}

impl LineMark {
    /// Its number in the base. None for an added line, hidden or not.
    pub fn old_line(&self) -> Option<LineNumber> {
        match self {
            Self::Added { .. } => None,
            Self::Removed { old, .. } => Some(*old),
            Self::Context { old, .. } => *old,
        }
    }

    /// Its number in the head. None for a removed line.
    pub fn new_line(&self) -> Option<LineNumber> {
        match self {
            Self::Removed { .. } => None,
            Self::Added { new, .. } | Self::Context { new, .. } => Some(*new),
        }
    }

    /// The change that adds or removes it. None if it is context.
    pub fn change(&self) -> Option<&BlockId> {
        match self {
            Self::Added { change, .. } | Self::Removed { change, .. } => Some(change),
            Self::Context { .. } => None,
        }
    }

    fn is_change(&self) -> bool {
        self.change().is_some()
    }
}

/// One line of a File as the diff shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    /// Added, removed or context, and its numbers.
    pub mark: LineMark,
    /// Its text without the newline. A carriage return before that stays, and bytes that are not
    /// UTF-8 are replacement characters.
    pub text: String,
    /// Whether it ends in a newline. Only the last line of a text may not.
    pub has_newline: bool,
}

/// Diff lines that follow each other, with none left out but the removed lines of a hidden change.
/// It has at least one changed line. Between two runs of a File at least one line is left out,
/// unless they are of two changes ([`diff_lines_by_change`](super::diff_lines_by_change)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineRun {
    /// Its lines, from the top down.
    pub lines: Vec<DiffLine>,
}

impl LineRun {
    /// The change of its first changed line. In the lines by change it is that of all of them.
    pub fn change(&self) -> Option<&BlockId> {
        self.lines.iter().find_map(|line| line.mark.change())
    }
}

/// The changed lines with those around them. Stretches that touch or overlap are one run.
pub(super) fn pick(lines: &[Marked<'_>], extent: Extent) -> Vec<LineRun> {
    // In a whole File every changed line reaches from the first line to the last.
    let reach = match extent {
        Extent::Context => CONTEXT_LINES,
        Extent::WholeFile => lines.len(),
    };
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for (at, _) in lines.iter().enumerate().filter(|(_, l)| l.mark.is_change()) {
        let start = at.saturating_sub(reach);
        let end = lines.len().min(at + reach + 1);
        match ranges.last_mut() {
            Some(last) if start <= last.end => last.end = end,
            _ => ranges.push(start..end),
        }
    }
    let picked = ranges.into_iter().filter_map(|range| lines.get(range));
    picked.map(run).collect()
}

/// The same for each change by itself, one change after the other in the order of their first line.
/// No run goes past a line of another change.
pub(super) fn pick_by_change(lines: &[Marked<'_>]) -> Vec<LineRun> {
    let mut changes: Vec<Vec<Range<usize>>> = Vec::new();
    // By where the id is, which all lines of a change share. To compare two ids can take as long
    // as a path is.
    let mut places: BTreeMap<*const BlockId, usize> = BTreeMap::new();
    for (at, line) in lines.iter().enumerate() {
        let Some(change) = line.mark.change() else {
            continue;
        };
        let (above, below) = lines.split_at(at);
        let around = |line: &&Marked<'_>| !line.mark.is_change();
        let above = above.iter().rev().take(CONTEXT_LINES);
        let start = at - above.take_while(around).count();
        let below = below.iter().skip(1).take(CONTEXT_LINES);
        let end = at + 1 + below.take_while(around).count();
        let place = *places.entry(ptr::from_ref(change)).or_insert(changes.len());
        if place == changes.len() {
            changes.push(Vec::new());
        }
        let Some(ranges) = changes.get_mut(place) else {
            continue;
        };
        match ranges.last_mut() {
            Some(last) if start <= last.end => last.end = end,
            _ => ranges.push(start..end),
        }
    }
    let ranges = changes.into_iter().flatten();
    let picked = ranges.filter_map(|range| lines.get(range));
    picked.map(run).collect()
}

fn run(lines: &[Marked<'_>]) -> LineRun {
    let lines = lines.iter().map(|line| {
        let ended = line.bytes.strip_suffix(b"\n");
        DiffLine {
            mark: line.mark.clone(),
            text: String::from_utf8_lossy(ended.unwrap_or(line.bytes)).into_owned(),
            has_newline: ended.is_some(),
        }
    });
    LineRun {
        lines: lines.collect(),
    }
}
