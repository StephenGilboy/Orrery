use std::fmt;

use serde::{Deserialize, Serialize};

use super::ids::refuse_path_twice;
use super::{FileChange, Hunk, LineRange, ModelError, PackageRoot, RepoPath};

/// What a File is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Kind {
    /// What runs.
    Code,
    /// What proves it.
    Tests,
    /// What was written about it.
    PaperTrail,
}

/// What names a Step for as long as marks are stored (D-49): its Kind, and for code its Package.
///
/// It is stored as text and never rebuilt: `code:` and the Package's path, `tests` or
/// `paper-trail`. The root Package's is `code:` alone.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum StepKey {
    /// The code of one Package.
    Code(PackageRoot),
    /// Every test.
    Tests,
    /// The whole paper trail.
    PaperTrail,
}

impl StepKey {
    /// Reads the text of a key again. Refuses any other text.
    pub fn parse(text: &str) -> Result<Self, ModelError> {
        let refused = || ModelError::NotAStepKey(text.to_owned());
        match text {
            "tests" => Ok(Self::Tests),
            "paper-trail" => Ok(Self::PaperTrail),
            _ => {
                let root = text.strip_prefix("code:").ok_or_else(refused)?;
                let root = PackageRoot::try_from(root.to_owned()).map_err(|_| refused())?;
                Ok(Self::Code(root))
            }
        }
    }

    /// The Kind of the Files in the Step.
    pub fn kind(&self) -> Kind {
        match self {
            Self::Code(_) => Kind::Code,
            Self::Tests => Kind::Tests,
            Self::PaperTrail => Kind::PaperTrail,
        }
    }
}

impl fmt::Display for StepKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Code(root) => write!(f, "code:{root}"),
            Self::Tests => f.write_str("tests"),
            Self::PaperTrail => f.write_str("paper-trail"),
        }
    }
}

impl TryFrom<String> for StepKey {
    type Error = ModelError;

    fn try_from(text: String) -> Result<Self, ModelError> {
        Self::parse(&text)
    }
}

impl From<StepKey> for String {
    fn from(key: StepKey) -> Self {
        key.to_string()
    }
}

/// What a Step holds of one File: where it is, where it was, and the ranges of its Hunks.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawStepFile")]
pub struct StepFile {
    path: RepoPath,
    old_path: Option<RepoPath>,
    hunks: Vec<Hunk>,
}

impl StepFile {
    /// Sorts the Hunks by their old range and then the new one. They may be only some of the
    /// File's, so they need not fit together as those of a [`FileChange`] do.
    ///
    /// Refuses an old path that is the same as the path, and two Hunks that are equal or share a
    /// line on one side.
    pub fn new(
        path: RepoPath,
        old_path: Option<RepoPath>,
        mut hunks: Vec<Hunk>,
    ) -> Result<Self, ModelError> {
        if old_path.as_ref() == Some(&path) {
            return Err(ModelError::RenamedToItself(path));
        }
        if share_a_line(&hunks, Hunk::old_range) || share_a_line(&hunks, Hunk::new_range) {
            return Err(ModelError::HunkTwice(path));
        }
        hunks.sort();
        Ok(Self {
            path,
            old_path,
            hunks,
        })
    }

    /// A changed File with all its Hunks.
    pub fn whole(change: &FileChange) -> Self {
        let mut hunks = change.hunks().to_vec();
        hunks.sort();
        Self {
            path: change.path().clone(),
            old_path: change.old_path().cloned(),
            hunks,
        }
    }

    /// Its path in the head, or in the base if it is deleted.
    pub fn path(&self) -> &RepoPath {
        &self.path
    }

    /// The path a renamed File had in the base.
    pub fn old_path(&self) -> Option<&RepoPath> {
        self.old_path.as_ref()
    }

    /// Those of its Hunks that are in the Step, sorted by their ranges.
    pub fn hunks(&self) -> &[Hunk] {
        &self.hunks
    }
}

/// Whether two of the Hunks have a line of this side in common.
fn share_a_line(hunks: &[Hunk], side: impl Fn(Hunk) -> Option<LineRange>) -> bool {
    let mut ranges: Vec<_> = hunks.iter().filter_map(|hunk| side(*hunk)).collect();
    ranges.sort();
    ranges
        .windows(2)
        .any(|pair| matches!(pair, [one, other] if one.overlaps(*other)))
}

#[derive(Deserialize)]
struct RawStepFile {
    path: RepoPath,
    // Named, so that serde refuses a path that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    old_path: Option<RepoPath>,
    hunks: Vec<Hunk>,
}

impl TryFrom<RawStepFile> for StepFile {
    type Error = ModelError;

    fn try_from(raw: RawStepFile) -> Result<Self, ModelError> {
        Self::new(raw.path, raw.old_path, raw.hunks)
    }
}

/// What a Step holds. A mark on the Step counts only while this is equal (D-49), so one Step has
/// one value, whatever order its Files and Hunks came in. Its JSON is stored and never rebuilt.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "Vec<StepFile>", into = "Vec<StepFile>")]
pub struct StepContents(Vec<StepFile>);

impl StepContents {
    /// Sorts the Files by path. Refuses none at all, and two at one path.
    pub fn new(mut files: Vec<StepFile>) -> Result<Self, ModelError> {
        if files.is_empty() {
            return Err(ModelError::EmptyStep);
        }
        files.sort_by(|one, other| one.path.cmp(&other.path));
        refuse_path_twice(&files, StepFile::path)?;
        Ok(Self(files))
    }

    /// Its Files, by path.
    pub fn files(&self) -> &[StepFile] {
        &self.0
    }
}

impl TryFrom<Vec<StepFile>> for StepContents {
    type Error = ModelError;

    fn try_from(files: Vec<StepFile>) -> Result<Self, ModelError> {
        Self::new(files)
    }
}

impl From<StepContents> for Vec<StepFile> {
    fn from(contents: StepContents) -> Self {
        contents.0
    }
}
