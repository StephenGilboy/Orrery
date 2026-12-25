use std::ops::Range;

use super::order::Ordered;
use crate::model::LineNumber;

/// How many unchanged lines are shown before and after a change.
pub const CONTEXT_LINES: usize = 3;

/// What a line is in a diff, with its number on each side that has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineMark {
    /// Only the head has it.
    Added {
        /// Its number in the head.
        new: LineNumber,
    },
    /// Only the base has it.
    Removed {
        /// Its number in the base.
        old: LineNumber,
    },
    /// Both have it, and it is near a change.
    Context {
        /// Its number in the base.
        old: LineNumber,
        /// Its number in the head.
        new: LineNumber,
    },
}

impl LineMark {
    /// Its number in the base. None for an added line.
    pub fn old_line(self) -> Option<LineNumber> {
        match self {
            Self::Added { .. } => None,
            Self::Removed { old } | Self::Context { old, .. } => Some(old),
        }
    }

    /// Its number in the head. None for a removed line.
    pub fn new_line(self) -> Option<LineNumber> {
        match self {
            Self::Removed { .. } => None,
            Self::Added { new } | Self::Context { new, .. } => Some(new),
        }
    }

    fn is_change(self) -> bool {
        !matches!(self, Self::Context { .. })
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

/// Diff lines that follow each other with none left out. It has at least one, and between two
/// runs of a File at least one line is left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineRun {
    /// Its lines, from the top down.
    pub lines: Vec<DiffLine>,
}

/// The changed lines with their context. Stretches that touch or overlap are one run.
pub(super) fn pick(lines: &[Ordered<'_>]) -> Vec<LineRun> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for (at, _) in lines.iter().enumerate().filter(|(_, l)| l.mark.is_change()) {
        let start = at.saturating_sub(CONTEXT_LINES);
        let end = lines.len().min(at + CONTEXT_LINES + 1);
        match ranges.last_mut() {
            Some(last) if start <= last.end => last.end = end,
            _ => ranges.push(start..end),
        }
    }
    let picked = ranges.into_iter().filter_map(|range| lines.get(range));
    picked.map(run).collect()
}

fn run(lines: &[Ordered<'_>]) -> LineRun {
    let lines = lines.iter().map(|line| {
        let ended = line.bytes.strip_suffix(b"\n");
        DiffLine {
            mark: line.mark,
            text: String::from_utf8_lossy(ended.unwrap_or(line.bytes)).into_owned(),
            has_newline: ended.is_some(),
        }
    });
    LineRun {
        lines: lines.collect(),
    }
}
