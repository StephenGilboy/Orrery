use serde::{Deserialize, Serialize};

use super::{Content, LineCount, LineRange, ModelError, RepoPath};

/// One run of removed and added lines in one File.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawHunk")]
pub struct Hunk {
    old: Option<LineRange>,
    new: Option<LineRange>,
}

impl Hunk {
    /// Refuses a Hunk with neither range.
    pub fn new(old: Option<LineRange>, new: Option<LineRange>) -> Result<Self, ModelError> {
        if old.is_none() && new.is_none() {
            return Err(ModelError::EmptyHunk);
        }
        Ok(Self { old, new })
    }

    /// The removed lines, numbered as in the base. None if it only adds.
    pub fn old_range(self) -> Option<LineRange> {
        self.old
    }

    /// The added lines, numbered as in the head. None if it only removes.
    pub fn new_range(self) -> Option<LineRange> {
        self.new
    }

    /// How many lines it removes.
    pub fn removed(self) -> LineCount {
        self.old.map_or(LineCount::ZERO, LineRange::count)
    }

    /// How many lines it adds.
    pub fn added(self) -> LineCount {
        self.new.map_or(LineCount::ZERO, LineRange::count)
    }
}

#[derive(Deserialize)]
struct RawHunk {
    // Named, so that serde refuses a side that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    old: Option<LineRange>,
    #[serde(deserialize_with = "Option::deserialize")]
    new: Option<LineRange>,
}

impl TryFrom<RawHunk> for Hunk {
    type Error = ModelError;

    fn try_from(raw: RawHunk) -> Result<Self, ModelError> {
        Self::new(raw.old, raw.new)
    }
}

/// What happened to a File as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileStatus {
    /// Only the head has it.
    Added,
    /// Only the base has it.
    Deleted,
    /// Both have it at the same path.
    Modified,
    /// The base has it at another path.
    Renamed {
        /// Its path in the base.
        from: RepoPath,
    },
}

/// What differs in one File between base and head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawFileChange")]
pub struct FileChange {
    path: RepoPath,
    status: FileStatus,
    content: Content,
    hunks: Vec<Hunk>,
}

impl FileChange {
    /// The path is the one in the head, or in the base for a deleted File. The content is text
    /// only if both sides are.
    ///
    /// Refuses Hunks on anything but text, Hunks that could not come from one pair of texts, an
    /// added or deleted File whose Hunks are not all of it, and a rename to the same path. A
    /// File may have no Hunks: a change of mode, a rename with no edit, an empty File.
    pub fn new(
        path: RepoPath,
        status: FileStatus,
        content: Content,
        hunks: Vec<Hunk>,
    ) -> Result<Self, ModelError> {
        if content != Content::Text && !hunks.is_empty() {
            return Err(ModelError::HunksWithoutText(path));
        }
        let fits = match &status {
            FileStatus::Added => is_whole_file(&hunks, |hunk| (hunk.new, hunk.old)),
            FileStatus::Deleted => is_whole_file(&hunks, |hunk| (hunk.old, hunk.new)),
            FileStatus::Renamed { from } if *from == path => {
                return Err(ModelError::RenamedToItself(path));
            }
            FileStatus::Modified | FileStatus::Renamed { .. } => true,
        };
        if !fits {
            return Err(ModelError::NotTheWholeFile(path));
        }
        if let Some(hunk) = first_misfit(&hunks) {
            return Err(ModelError::HunksDoNotFit { path, hunk });
        }
        Ok(Self {
            path,
            status,
            content,
            hunks,
        })
    }

    /// Its path in the head, or in the base if it is deleted.
    pub fn path(&self) -> &RepoPath {
        &self.path
    }

    /// What happened to the File as a whole.
    pub fn status(&self) -> &FileStatus {
        &self.status
    }

    /// The path a renamed File had in the base. None for any other.
    pub fn old_path(&self) -> Option<&RepoPath> {
        match &self.status {
            FileStatus::Renamed { from } => Some(from),
            _ => None,
        }
    }

    /// The path of its File in the base. None if it is added.
    pub fn base_path(&self) -> Option<&RepoPath> {
        match &self.status {
            FileStatus::Added => None,
            FileStatus::Deleted | FileStatus::Modified => Some(&self.path),
            FileStatus::Renamed { from } => Some(from),
        }
    }

    /// Text, or why there are no Hunks to show.
    pub fn content(&self) -> Content {
        self.content
    }

    /// Its Hunks, from the top of the File down.
    pub fn hunks(&self) -> &[Hunk] {
        &self.hunks
    }

    /// How many lines all its Hunks add.
    pub fn added(&self) -> LineCount {
        self.hunks.iter().map(|hunk| hunk.added()).sum()
    }

    /// How many lines all its Hunks remove.
    pub fn removed(&self) -> LineCount {
        self.hunks.iter().map(|hunk| hunk.removed()).sum()
    }
}

/// The two ranges of a Hunk, the side the File is on first.
type Sides = (Option<LineRange>, Option<LineRange>);

/// No Hunk, or one from line 1 on the File's own side with nothing on the other.
fn is_whole_file(hunks: &[Hunk], sides: impl Fn(&Hunk) -> Sides) -> bool {
    match hunks {
        [] => true,
        [hunk] => {
            matches!(sides(hunk), (Some(own), None) if own.first().get() == 1)
        }
        _ => false,
    }
}

/// The number of the first Hunk that can't follow the ones before it, counted from 1.
///
/// Between two Hunks lie unchanged lines, at least one, and as many in the base as in the head.
fn first_misfit(hunks: &[Hunk]) -> Option<usize> {
    // How many lines of each side lie behind.
    let (mut old_done, mut new_done) = (0_u64, 0_u64);
    for (index, hunk) in hunks.iter().enumerate() {
        let unchanged = |range: Option<LineRange>, done: u64| {
            range.map(|range| u64::from(range.first().get()).checked_sub(done + 1))
        };
        let kept = match (unchanged(hunk.old, old_done), unchanged(hunk.new, new_done)) {
            (Some(old), Some(new)) if old != new => None,
            (Some(kept), _) | (None, Some(kept)) => kept,
            (None, None) => None,
        };
        match kept {
            Some(kept) if kept > 0 || index == 0 => {
                old_done += kept + hunk.removed().get();
                new_done += kept + hunk.added().get();
            }
            _ => return Some(index + 1),
        }
    }
    None
}

#[derive(Deserialize)]
struct RawFileChange {
    path: RepoPath,
    status: FileStatus,
    content: Content,
    hunks: Vec<Hunk>,
}

impl TryFrom<RawFileChange> for FileChange {
    type Error = ModelError;

    fn try_from(raw: RawFileChange) -> Result<Self, ModelError> {
        Self::new(raw.path, raw.status, raw.content, raw.hunks)
    }
}
