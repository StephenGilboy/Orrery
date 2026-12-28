use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use super::hide::Marked;
use super::noted::{Noted, join};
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
        self.shared_change().map(Arc::as_ref)
    }

    pub(super) fn shared_change(&self) -> Option<&Arc<BlockId>> {
        match self {
            Self::Added { change, .. } | Self::Removed { change, .. } => Some(change),
            Self::Context { .. } => None,
        }
    }

    fn is_change(&self) -> bool {
        self.shared_change().is_some()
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
/// Between two runs of a File at least one line is left out, unless they are of two changes
/// ([`diff_lines_by_change`](super::diff_lines_by_change)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineRun {
    /// The change it stands under. In the lines by change all runs of one share this id, also a
    /// run that has no changed line. In the lines from the top down it is that of the first
    /// changed line, and there is always one.
    pub change: Arc<BlockId>,
    /// Its lines, from the top down.
    pub lines: Vec<DiffLine>,
}

impl LineRun {
    /// The stretches of a run by change that are there whether or not anything was noted: its
    /// changed lines, with up to [`CONTEXT_LINES`] before and after each. Each is a run of the diff
    /// without the lines noted.
    pub fn usual(&self) -> impl Iterator<Item = &[DiffLine]> {
        let changed = self.lines.iter().enumerate();
        let changed = changed.filter(|(_, line)| line.mark.is_change());
        let around = changed.map(|(at, _)| {
            let end = self.lines.len().min(at + CONTEXT_LINES + 1);
            at.saturating_sub(CONTEXT_LINES)..end
        });
        let stretches = join(around).into_iter();
        stretches.filter_map(|stretch| self.lines.get(stretch))
    }
}

/// The changed lines with those around them. Stretches that touch or overlap are one run.
pub(super) fn pick(lines: &[Marked<'_>], extent: Extent) -> Vec<LineRun> {
    // In a whole File every changed line reaches from the first line to the last.
    let reach = match extent {
        Extent::Context => CONTEXT_LINES,
        Extent::WholeFile => lines.len(),
    };
    let mut ranges: Vec<(&Arc<BlockId>, Range<usize>)> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let Some(change) = line.mark.shared_change() else {
            continue;
        };
        let start = at.saturating_sub(reach);
        let end = lines.len().min(at + reach + 1);
        match ranges.last_mut() {
            Some((_, last)) if start <= last.end => last.end = end,
            _ => ranges.push((change, start..end)),
        }
    }
    let picked = ranges.into_iter();
    let picked = picked.filter_map(|(change, range)| Some(run(change, lines.get(range)?)));
    picked.collect()
}

/// The same for each change by itself, one change after the other in the order of their first line.
/// No run goes past a line of another change. The unchanged lines that were noted under a change
/// are among its own.
pub(super) fn pick_by_change<'a>(
    lines: &[Marked<'_>],
    noted: impl Iterator<Item = &'a Noted>,
) -> Vec<LineRun> {
    let mut changes: Vec<(&Arc<BlockId>, Vec<Range<usize>>)> = Vec::new();
    // By where the id is, which all lines of a change share. To compare two ids can take as long
    // as a path is.
    let mut places: BTreeMap<*const BlockId, usize> = BTreeMap::new();
    for (at, line) in lines.iter().enumerate() {
        let Some(change) = line.mark.shared_change() else {
            continue;
        };
        let (above, below) = lines.split_at(at);
        let around = |line: &&Marked<'_>| !line.mark.is_change();
        let above = above.iter().rev().take(CONTEXT_LINES);
        let start = at - above.take_while(around).count();
        let below = below.iter().skip(1).take(CONTEXT_LINES);
        let end = at + 1 + below.take_while(around).count();
        let place = *places.entry(Arc::as_ptr(change)).or_insert(changes.len());
        if place == changes.len() {
            changes.push((change, Vec::new()));
        }
        if let Some((_, ranges)) = changes.get_mut(place) {
            ranges.push(start..end);
        }
    }
    for one in noted {
        let place = places.get(&Arc::as_ptr(&one.change));
        if let Some((_, ranges)) = place.and_then(|place| changes.get_mut(*place)) {
            ranges.extend(one.unchanged.iter().cloned());
        }
    }
    let runs = changes.into_iter().flat_map(|(change, mut ranges)| {
        // None of them has a line of another change, so those that are joined don't go past one.
        ranges.sort_by_key(|range| range.start);
        let ranges = join(ranges.into_iter()).into_iter();
        ranges.filter_map(move |range| Some(run(change, lines.get(range)?)))
    });
    runs.collect()
}

/// The text of a line as it is shown, from its bytes with or without a newline.
pub(crate) fn line_text(line: &[u8]) -> Cow<'_, str> {
    String::from_utf8_lossy(line.strip_suffix(b"\n").unwrap_or(line))
}

fn run(change: &Arc<BlockId>, lines: &[Marked<'_>]) -> LineRun {
    let lines = lines.iter().map(|line| DiffLine {
        mark: line.mark.clone(),
        text: line_text(line.bytes).into_owned(),
        has_newline: line.bytes.ends_with(b"\n"),
    });
    LineRun {
        change: Arc::clone(change),
        lines: lines.collect(),
    }
}
