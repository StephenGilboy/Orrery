use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::narration::characters_of;
use crate::model::{LineCount, LineRange, RepoPath, Side};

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
    #[error("its path is none that a File can have")]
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
}
