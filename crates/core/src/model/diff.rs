use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::ids::refuse_path_twice;
use super::{FileChange, FileStatus, ModelError, Problem, PullRequestId, RepoPath};

/// The Files and Hunks that differ between base and head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawDiff")]
pub struct Diff {
    pull_request: PullRequestId,
    files: Vec<FileChange>,
    problems: Vec<Problem>,
    gaps: DiffGaps,
}

/// What a Diff may lack or say in another way. It goes with its problems, whose words are for
/// people alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffGaps {
    /// An entry whose name is refused isn't the same in both Commits, so what changed there is
    /// missing.
    pub refused_changed: bool,
    /// The search for renames was cut short, so a File that was moved may be there as one that was
    /// deleted and one that was added.
    pub renames_cut_short: bool,
}

impl Diff {
    /// Sorts the Files by path, and the problems. Refuses two Files at one path, and a File of
    /// the base that two of them start from.
    pub fn new(
        pull_request: PullRequestId,
        mut files: Vec<FileChange>,
        mut problems: Vec<Problem>,
    ) -> Result<Self, ModelError> {
        problems.sort();
        files.sort_by(|one, other| one.path().cmp(other.path()));
        refuse_path_twice(&files, FileChange::path)?;
        let mut used = BTreeSet::new();
        for path in files.iter().filter_map(FileChange::base_path) {
            if !used.insert(path) {
                return Err(ModelError::BaseFileTwice(path.clone()));
            }
        }
        Ok(Self {
            pull_request,
            files,
            problems,
            gaps: DiffGaps::default(),
        })
    }

    /// The same with these gaps. A new one has none.
    #[must_use]
    pub fn with_gaps(self, gaps: DiffGaps) -> Self {
        Self { gaps, ..self }
    }

    /// The two Commits it lies between.
    pub fn pull_request(&self) -> &PullRequestId {
        &self.pull_request
    }

    /// The Files that differ, by path.
    pub fn files(&self) -> &[FileChange] {
        &self.files
    }

    /// The Files of which the base has its side among the first paths, or the head its side among
    /// the second. A File that was moved has another path on each side.
    pub fn files_in(
        &self,
        base: &BTreeSet<RepoPath>,
        head: &BTreeSet<RepoPath>,
    ) -> BTreeSet<RepoPath> {
        let files = self.files.iter().filter(|file| {
            let is_in_base = file.base_path().is_some_and(|path| base.contains(path));
            let is_in_head = file.status() != &FileStatus::Deleted && head.contains(file.path());
            is_in_base || is_in_head
        });
        files.map(|file| file.path().clone()).collect()
    }

    /// What was left out.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// What it may lack.
    pub fn gaps(&self) -> DiffGaps {
        self.gaps
    }
}

#[derive(Deserialize)]
struct RawDiff {
    pull_request: PullRequestId,
    files: Vec<FileChange>,
    problems: Vec<Problem>,
    gaps: DiffGaps,
}

impl TryFrom<RawDiff> for Diff {
    type Error = ModelError;

    fn try_from(raw: RawDiff) -> Result<Self, ModelError> {
        let diff = Self::new(raw.pull_request, raw.files, raw.problems)?;
        Ok(diff.with_gaps(raw.gaps))
    }
}
