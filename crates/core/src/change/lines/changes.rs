use std::collections::BTreeSet;

use crate::map::BlockId;
use crate::model::{FunctionChange, LineCount, LineNumber, LineRange};
use crate::steps::ChangedFile;

/// One change of a File, which can be shown or hidden by itself (D-73).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeInFile {
    /// The id its Block on the map has: that of the Function, or of the File for the lines
    /// outside every Function.
    pub id: BlockId,
    /// What changed.
    pub part: ChangedPart,
}

/// The part of a File that a change is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangedPart {
    /// A Function.
    Function(FunctionChange),
    /// The lines outside every Function.
    Outside {
        /// How many of them are new.
        added: LineCount,
        /// How many of them are gone.
        removed: LineCount,
    },
}

impl ChangeInFile {
    /// How many lines it adds.
    pub fn added(&self) -> LineCount {
        match &self.part {
            ChangedPart::Function(function) => function.added(),
            ChangedPart::Outside { added, .. } => *added,
        }
    }

    /// How many lines it removes.
    pub fn removed(&self) -> LineCount {
        match &self.part {
            ChangedPart::Function(function) => function.removed(),
            ChangedPart::Outside { removed, .. } => *removed,
        }
    }
}

/// The changes of a File, in the order of their first line in the diff. The Function changes
/// without a line come last. A File with no Hunks has none.
pub fn changes_in(file: &ChangedFile) -> Vec<ChangeInFile> {
    let functions = file.functions();
    let with_lines = file.change().hunks().iter().flat_map(|hunk| {
        let removed = lines(hunk.old_range()).map(|line| functions.of_removed_line(line));
        let added = lines(hunk.new_range()).map(|line| functions.of_added_line(line));
        removed.chain(added)
    });
    let mut seen = BTreeSet::new();
    let changes = with_lines
        .chain(functions.changes().iter().map(Some))
        .filter(|function| seen.insert(function.map(|function| &function.id().name)));
    let changes = changes.map(|function| ChangeInFile {
        id: id_of(file, function),
        part: match function {
            Some(function) => ChangedPart::Function(function.clone()),
            None => ChangedPart::Outside {
                added: functions.added_outside(),
                removed: functions.removed_outside(),
            },
        },
    });
    changes.collect()
}

fn lines(range: Option<LineRange>) -> impl Iterator<Item = LineNumber> {
    let numbers = range.map(|range| range.first().get()..=range.last().get());
    // No line of a range is line 0, the only one that is refused.
    let lines = numbers.into_iter().flatten().map(LineNumber::new);
    lines.filter_map(Result::ok)
}

/// The id of the change of a Function, or of the lines outside every Function.
pub(super) fn id_of(file: &ChangedFile, function: Option<&FunctionChange>) -> BlockId {
    // Not the path in the Function's own id: that is the old one if it was removed from a
    // renamed File (D-68).
    let path = file.change().path();
    match function {
        Some(function) => BlockId::function(path, &function.id().name),
        None => BlockId::file(path),
    }
}
