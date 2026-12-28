use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::narration::characters_of;
use crate::change::lines::{ChangedPart, changes_in, line_text};
use crate::map::BlockId;
use crate::model::{FileChange, LineCount, LineNumber, LineRange, RepoPath, Side};
use crate::steps::ChangedFile;

/// Lines of a File that follow each other, in one of the two Commits. Whether the File has them
/// isn't known here.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lines {
    /// In which Commit.
    pub side: Side,
    /// The path of the File there. For a renamed File the base has the old one.
    pub path: RepoPath,
    /// Which lines.
    pub range: LineRange,
}

impl Lines {
    /// Whether this is the File that they are in, by its path on their side. A deleted File is
    /// found in the head too, where it has no lines.
    pub fn is_of(&self, file: &FileChange) -> bool {
        let path = match self.side {
            Side::Base => file.base_path(),
            Side::Head => Some(file.path()),
        };
        path == Some(&self.path)
    }

    /// The place of their File among those of a Step. None if the Step doesn't have it, or if no
    /// line of it changed (D-159).
    pub fn file_in(&self, files: &[ChangedFile]) -> Option<usize> {
        let mut changes = files.iter().map(ChangedFile::change);
        changes.position(|change| !change.hunks().is_empty() && self.is_of(change))
    }

    /// The changes of this File that have a changed line of this side among these. An explanation
    /// of the lines is one of each of them (D-153).
    pub fn changed_in(&self, file: &ChangedFile) -> BTreeSet<BlockId> {
        if !self.is_of(file.change()) {
            return BTreeSet::new();
        }
        let functions = file.functions();
        let own = self.range.first().get()..=self.range.last().get();
        // No more than the lines themselves are looked at, however many a Hunk has.
        let own = own.filter_map(|line| LineNumber::new(line).ok());
        let changed = own.filter(|line| {
            let mut ranges = file
                .change()
                .hunks()
                .iter()
                .filter_map(|hunk| match self.side {
                    Side::Base => hunk.old_range(),
                    Side::Head => hunk.new_range(),
                });
            ranges.any(|range| (range.first()..=range.last()).contains(line))
        });
        let counts_for = changed.map(|line| match self.side {
            Side::Base => functions.of_removed_line(line),
            Side::Head => functions.of_added_line(line),
        });
        let counts_for: Vec<_> = counts_for.collect();
        let has = |part: &ChangedPart| match part {
            ChangedPart::Function(its) => counts_for.iter().flatten().any(|one| *one == its),
            ChangedPart::Outside { .. } => counts_for.contains(&None),
        };
        let changes = changes_in(file).into_iter();
        let changes = changes.filter(|change| has(&change.part));
        changes.map(|change| change.id).collect()
    }
}

/// Which characters of a line are meant, both counted from 1. A character is one Unicode scalar
/// value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Characters {
    /// The first of them.
    pub first: usize,
    /// The last, which can be the first.
    pub last: usize,
}

/// A few lines of a File with a sentence or two on what they do, as part of a
/// [`Narration`](super::Narration) (D-153).
///
/// Its texts can hold anything, and are shown as typed. They are never logged. Whether the part
/// is in the line isn't known here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annotation {
    lines: Lines,
    part: Option<String>,
    words: String,
}

impl Annotation {
    /// The most characters its words can have, a character being one Unicode scalar value.
    pub const LIMIT: usize = 300;

    /// The most characters that the part of a line can have.
    pub const PART_LIMIT: usize = 200;

    /// The most lines it can be about.
    pub const MOST_LINES: LineCount = LineCount::new(20);

    /// Keeps the words and the part as they are. Looks at the words first, then at the lines, the
    /// path and the part (D-157).
    pub fn new(draft: AnnotationDraft) -> Result<Self, AnnotationError> {
        let characters = characters_of(&draft.words).ok_or(AnnotationError::EmptyWords)?;
        if characters > Self::LIMIT {
            return Err(AnnotationError::WordsTooLong { characters });
        }
        let range =
            LineRange::new(draft.first, draft.last).map_err(|_| AnnotationError::NoLines)?;
        if range.count() > Self::MOST_LINES {
            let lines = range.count().get();
            return Err(AnnotationError::TooManyLines { lines });
        }
        let path = RepoPath::new(&draft.path).map_err(|_| AnnotationError::NotAPath)?;
        if let Some(part) = &draft.part {
            if range.first() != range.last() {
                return Err(AnnotationError::PartOfSeveralLines);
            }
            let characters = characters_of(part).ok_or(AnnotationError::EmptyPart)?;
            if characters > Self::PART_LIMIT {
                return Err(AnnotationError::PartTooLong { characters });
            }
        }
        let side = draft.side;
        Ok(Self {
            lines: Lines { side, path, range },
            part: draft.part,
            words: draft.words,
        })
    }

    /// The lines it is about.
    pub fn lines(&self) -> &Lines {
        &self.lines
    }

    /// The text of the part of its line that is meant. None if all of its lines are.
    pub fn part(&self) -> Option<&str> {
        self.part.as_deref()
    }

    /// What it says.
    pub fn words(&self) -> &str {
        &self.words
    }

    /// Where its part is in its line. None if it has no part. Takes the bytes that its File has
    /// on its side.
    ///
    /// Refuses lines that aren't all there, and a part that isn't in the line or is there more
    /// than once, also if the two share characters. The line is compared as a diff has it: without
    /// its newline, and with replacement characters for bytes that are not UTF-8 (D-159).
    pub fn stands_in(&self, file: &[u8]) -> Result<Option<Characters>, AnnotationError> {
        let range = self.lines.range;
        let own = file.split_inclusive(|byte| *byte == b'\n');
        let mut own = own.skip(range.first().get() as usize - 1);
        let line = own.next().ok_or(AnnotationError::NotInStep)?;
        let more = (range.last().get() - range.first().get()) as usize;
        if own.take(more).count() < more {
            return Err(AnnotationError::NotInStep);
        }
        let Some(part) = &self.part else {
            return Ok(None);
        };
        let line = line_text(line);
        let (before, from) = line
            .find(part)
            .and_then(|at| line.split_at_checked(at))
            .ok_or(AnnotationError::PartNotOnce)?;
        let mut after = from.chars();
        after.next();
        if after.as_str().contains(part) {
            return Err(AnnotationError::PartNotOnce);
        }
        let before = before.chars().count();
        Ok(Some(Characters {
            first: before + 1,
            last: before + part.chars().count(),
        }))
    }
}

/// An Annotation as somebody hands it in, with nothing checked. It is the JSON of an
/// [`Annotation`] in the state file too, which is stored and never rebuilt (D-157).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationDraft {
    /// In which Commit the lines are.
    pub side: Side,
    /// The path of their File there.
    pub path: String,
    /// The number of the first line.
    pub first: u32,
    /// The number of the last line, which can be the first.
    pub last: u32,
    /// The text of a part of the line, if only that is meant.
    // Named, so that serde refuses a part that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub part: Option<String>,
    /// What to say.
    pub words: String,
}

impl From<Annotation> for AnnotationDraft {
    fn from(annotation: Annotation) -> Self {
        let Lines { side, path, range } = annotation.lines;
        Self {
            side,
            path: path.to_string(),
            first: range.first().get(),
            last: range.last().get(),
            part: annotation.part,
            words: annotation.words,
        }
    }
}

/// What is wrong with an Annotation. It never holds text that was handed in, because it is
/// logged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AnnotationError {
    /// The words have a character that can be seen.
    #[error("its words are empty")]
    EmptyWords,
    /// The words have at most [`Annotation::LIMIT`] characters.
    #[error("its words have {characters} characters, and {max} is the most", max = Annotation::LIMIT)]
    WordsTooLong {
        /// How many they have.
        characters: usize,
    },
    /// Lines are counted from 1, and the last doesn't come before the first.
    #[error("it has no lines")]
    NoLines,
    /// It has at most [`Annotation::MOST_LINES`] lines.
    #[error("it has {lines} lines, and {max} is the most", max = Annotation::MOST_LINES.get())]
    TooManyLines {
        /// How many it has.
        lines: u64,
    },
    /// No File of a Repository can have the path.
    #[error("no File can have its path")]
    NotAPath,
    /// Only a single line can have a part.
    #[error("it has a part of a line, and more than one line")]
    PartOfSeveralLines,
    /// The part, if there is one, has a character that can be seen.
    #[error("its part of a line is empty")]
    EmptyPart,
    /// The part has at most [`Annotation::PART_LIMIT`] characters.
    #[error("its part of a line has {characters} characters, and {max} is the most", max = Annotation::PART_LIMIT)]
    PartTooLong {
        /// How many it has.
        characters: usize,
    },
    /// Its lines are all there, in a File of the Step that has changed lines.
    #[error("its lines are not all in a File that this Step changes")]
    NotInStep,
    /// The part, if there is one, is in its line once.
    #[error("its part of a line is not there, or more than once")]
    PartNotOnce,
}
