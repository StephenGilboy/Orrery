use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{FileChange, ModelError, Problem, PullRequestId};

/// The Files and Hunks that differ between base and head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawDiff")]
pub struct Diff {
    pull_request: PullRequestId,
    files: Vec<FileChange>,
    problems: Vec<Problem>,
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
        let twice = files.windows(2).find_map(|pair| match pair {
            [one, other] if one.path() == other.path() => Some(one.path().clone()),
            _ => None,
        });
        if let Some(path) = twice {
            return Err(ModelError::PathTwice(path));
        }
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
        })
    }

    /// The two Commits it lies between.
    pub fn pull_request(&self) -> &PullRequestId {
        &self.pull_request
    }

    /// The Files that differ, by path.
    pub fn files(&self) -> &[FileChange] {
        &self.files
    }

    /// What was left out.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }
}

#[derive(Deserialize)]
struct RawDiff {
    pull_request: PullRequestId,
    files: Vec<FileChange>,
    problems: Vec<Problem>,
}

impl TryFrom<RawDiff> for Diff {
    type Error = ModelError;

    fn try_from(raw: RawDiff) -> Result<Self, ModelError> {
        Self::new(raw.pull_request, raw.files, raw.problems)
    }
}
