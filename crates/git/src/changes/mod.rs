//! The Diff between two Commits.
//!
//! It is git's own answer about the stored bytes, whatever the Repository's config and
//! attributes ask for. What one Diff may take is limited (D-74).

mod error;
mod likeness;
mod lines;
mod pairs;
mod renames;

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use core_rules::model::{
    CommitId, Content, Diff, DiffGaps, FileChange, FileStatus, Hunk, Problem, PullRequestId,
};

use crate::repo::{Blob, ByteCount, FileMode, Repository, Tree, TreeFile};
pub use error::DiffError;
use pairs::Pair;

/// What it costs to find and unpack a File, in bytes read.
const LOOK: u64 = 2_000;

/// Said when the search for renames is cut short.
const NOT_ALL_RENAMES: &str =
    "too much has changed to look for every renamed File: some may be listed as deleted and added";

/// What one Diff may take (D-74).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffLimits {
    /// The bytes of the Files that changed, each time one is read, and 2,000 more for each.
    pub bytes: ByteCount,
    /// The lines of each pair of texts, times the rounds in which they may be searched, and an
    /// eighth of all its lines for each Hunk that is placed.
    pub work: u64,
    /// The bytes of the Files that are compared to find renames, and 2,000 more for each whose
    /// size is looked up. Over it, or the next one, no more renames are looked for.
    pub rename_bytes: ByteCount,
    /// The lines that are stepped through to compare them.
    pub rename_steps: u64,
}

impl DiffLimits {
    /// What [`Repository::diff`] uses.
    pub const USUAL: Self = Self {
        bytes: ByteCount::new(512_000_000),
        work: 10_000_000_000,
        rename_bytes: ByteCount::new(64_000_000),
        rename_steps: 500_000_000,
    };
}

impl Repository {
    /// The Files and Hunks that differ between any two Commits.
    pub fn diff(&self, base: &CommitId, head: &CommitId) -> Result<Diff, DiffError> {
        self.diff_within(base, head, DiffLimits::USUAL)
    }

    /// The same with other limits than the usual ones, for tests. Callers use
    /// [`Repository::diff`].
    pub fn diff_within(
        &self,
        base: &CommitId,
        head: &CommitId,
        limits: DiffLimits,
    ) -> Result<Diff, DiffError> {
        let (old, new) = (self.tree(base)?, self.tree(head)?);
        let mut problems = problems_of(&old, &new);
        let refused_changed = old.left_out != new.left_out;
        let pairs = pairs::changed(old.files, new.files);
        let (pairs, complete) = renames::join(self, pairs, limits)?;
        if !complete {
            problems.push(Problem {
                what: NOT_ALL_RENAMES.to_owned(),
                // It is about no one File, so its place is the root of the Repository.
                place: ".".to_owned(),
                count: NonZeroU32::MIN,
            });
        }
        let mut comparison = Comparison {
            repository: self,
            bytes: limits.bytes.get(),
            work: limits.work,
        };
        let files = pairs.into_iter();
        let files = files.map(|pair| comparison.change_of(pair));
        let files = files.collect::<Result<_, _>>()?;
        let pull_request = PullRequestId {
            base: base.clone(),
            head: head.clone(),
        };
        let gaps = DiffGaps {
            refused_changed,
            renames_cut_short: !complete,
        };
        Ok(Diff::new(pull_request, files, problems)?.with_gaps(gaps))
    }
}

/// Why either Commit leaves out an entry, once if both do, also if what is in it changed.
fn problems_of(old: &Tree, new: &Tree) -> Vec<Problem> {
    let [old, new] = [old, new].map(|tree| tree.left_out.iter().map(|entry| &entry.problem));
    let in_new: BTreeSet<_> = new.clone().collect();
    let only_old = old.filter(|problem| !in_new.contains(problem));
    new.chain(only_old).cloned().collect()
}

/// One Diff in the making, and what it may still take.
struct Comparison<'a> {
    repository: &'a Repository,
    bytes: u64,
    work: u64,
}

impl Comparison<'_> {
    fn change_of(&mut self, pair: Pair) -> Result<FileChange, DiffError> {
        let (path, status, content, hunks) = match pair {
            Pair::Added(new) => {
                let (content, hunks) = self.compare(None, Some(&new))?;
                (new.path, FileStatus::Added, content, hunks)
            }
            Pair::Deleted(old) => {
                let (content, hunks) = self.compare(Some(&old), None)?;
                (old.path, FileStatus::Deleted, content, hunks)
            }
            Pair::Both { old, new } => {
                let (content, hunks) = self.compare(Some(&old), Some(&new))?;
                let status = if old.path == new.path {
                    FileStatus::Modified
                } else {
                    FileStatus::Renamed { from: old.path }
                };
                (new.path, status, content, hunks)
            }
        };
        Ok(FileChange::new(path, status, content, hunks)?)
    }

    /// Text only if both sides are, and only text has Hunks. A side that isn't there is an
    /// empty text.
    fn compare(
        &mut self,
        old: Option<&TreeFile>,
        new: Option<&TreeFile>,
    ) -> Result<(Content, Vec<Hunk>), DiffError> {
        let (old_content, old) = self.read(old)?;
        let (new_content, new) = self.read(new)?;
        // Of two reasons to be no text, the first of these is given.
        let reasons = [
            Content::Submodule,
            Content::Link,
            Content::TooLarge,
            Content::Binary,
        ];
        let mut reasons = reasons.into_iter();
        match reasons.find(|reason| [old_content, new_content].contains(reason)) {
            Some(reason) => Ok((reason, Vec::new())),
            None => Ok((Content::Text, lines::hunks(&old, &new, &mut self.work)?)),
        }
    }

    /// What stands on one side, and its bytes if it is a File that isn't too large.
    fn read(&mut self, file: Option<&TreeFile>) -> Result<(Content, Vec<u8>), DiffError> {
        let Some(file) = file else {
            return Ok((Content::Text, Vec::new()));
        };
        match file.mode {
            FileMode::Link => return Ok((Content::Link, Vec::new())),
            FileMode::Submodule => return Ok((Content::Submodule, Vec::new())),
            FileMode::Regular | FileMode::Executable => {}
        }
        self.spend(LOOK)?;
        match self.repository.blob(&file.blob)? {
            Blob::TooLarge(_) => Ok((Content::TooLarge, Vec::new())),
            Blob::Bytes(bytes) => {
                self.spend(bytes.len() as u64)?;
                Ok((Content::of(&bytes), bytes))
            }
        }
    }

    fn spend(&mut self, bytes: u64) -> Result<(), DiffError> {
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or(DiffError::TooManyBytes)?;
        Ok(())
    }
}
