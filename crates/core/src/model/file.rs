use serde::{Deserialize, Serialize};

use super::{BlobId, LineCount, ModelError, RepoPath};

/// A File with more bytes is too large (D-44, D-66).
const LARGEST: u64 = 2_000_000;

/// A zero byte among the first ones makes a File binary, which is git's rule (D-44).
const LOOKED_AT: usize = 8_000;

/// What stands at a path. Only text has lines, Hunks and Functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Content {
    /// A File that is read line by line.
    Text,
    /// A File with a zero byte in its first 8,000 bytes.
    Binary,
    /// A File over 2,000,000 bytes, binary or not.
    TooLarge,
    /// A symbolic link, which is never followed.
    Link,
    /// A commit of another repository, which is never read.
    Submodule,
}

impl Content {
    /// Whether a File is text, binary or too large, from its bytes.
    pub fn of(bytes: &[u8]) -> Self {
        if Self::is_too_large(bytes.len() as u64) {
            Self::TooLarge
        } else if bytes.iter().take(LOOKED_AT).any(|byte| *byte == 0) {
            Self::Binary
        } else {
            Self::Text
        }
    }

    /// Whether a File of this many bytes is too large, so that it need not be read to know.
    pub fn is_too_large(bytes: u64) -> bool {
        bytes > LARGEST
    }
}

impl LineCount {
    /// The lines of a File: its newlines, and one more if its last line has none. A File that is
    /// not text has none.
    pub fn of(bytes: &[u8]) -> Self {
        if Content::of(bytes) != Content::Text {
            return Self::ZERO;
        }
        let newlines = bytes.iter().filter(|byte| **byte == b'\n').count() as u64;
        let unended = bytes.last().is_some_and(|byte| *byte != b'\n');
        Self::new(newlines + u64::from(unended))
    }
}

/// One File of a Commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawFileEntry")]
pub struct FileEntry {
    path: RepoPath,
    blob: BlobId,
    content: Content,
    lines: LineCount,
}

impl FileEntry {
    /// Refuses a line count above 0 for anything but text.
    pub fn new(
        path: RepoPath,
        blob: BlobId,
        content: Content,
        lines: LineCount,
    ) -> Result<Self, ModelError> {
        if content != Content::Text && lines != LineCount::ZERO {
            return Err(ModelError::LinesWithoutText(path));
        }
        Ok(Self {
            path,
            blob,
            content,
            lines,
        })
    }

    /// Where it stands.
    pub fn path(&self) -> &RepoPath {
        &self.path
    }

    /// The id of its bytes.
    pub fn blob(&self) -> &BlobId {
        &self.blob
    }

    /// Whether it is text, or why it has no lines.
    pub fn content(&self) -> Content {
        self.content
    }

    /// How many lines it has, 0 for anything but text.
    pub fn lines(&self) -> LineCount {
        self.lines
    }
}

#[derive(Deserialize)]
struct RawFileEntry {
    path: RepoPath,
    blob: BlobId,
    content: Content,
    lines: LineCount,
}

impl TryFrom<RawFileEntry> for FileEntry {
    type Error = ModelError;

    fn try_from(raw: RawFileEntry) -> Result<Self, ModelError> {
        Self::new(raw.path, raw.blob, raw.content, raw.lines)
    }
}
