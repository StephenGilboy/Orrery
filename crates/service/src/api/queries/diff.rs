//! The diff of a Step.

use std::collections::BTreeSet;

use core_rules::change::lines::{
    ChangeInFile, DiffLine, Extent, LineRun, NoHunks, changes_in, diff_lines, diff_lines_by_change,
    why_no_hunks,
};
use core_rules::map::BlockId;
use core_rules::model::{FileStatus, PullRequestId, RepoPath};
use core_rules::steps::{ChangedFile, StepNumber};
use git::repo::{ByteCount, Repository};

use super::ReadError;
use super::source::bytes_of;
use crate::api::Service;
use crate::open::OpenedPullRequest;

/// What changed in the Files of a Step, line by line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepDiff {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// Which of its Steps.
    pub step: StepNumber,
    /// The Files, in the order of the Step.
    pub files: Vec<FileDiff>,
}

impl StepDiff {
    /// What the lines of one answer may take (D-94).
    pub const USUAL: ByteCount = ByteCount::new(500_000_000);
}

/// What changed in a File.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    /// Its path in the head, or in the base if it is deleted.
    pub path: RepoPath,
    /// What happened to it as a whole, with its old path if it was renamed.
    pub status: FileStatus,
    /// Its changes, each with the id to hide it by. Those that are hidden are here too.
    pub changes: Vec<ChangeInFile>,
    /// Whether all of its code could be read, in both Commits. If not, a Function of it may be
    /// missing among the changes and on the map (D-143).
    pub is_read_in_full: bool,
    /// Its lines, or why they aren't here.
    pub lines: FileLines,
}

/// The lines of a File, or why they aren't here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileLines {
    /// Its changed lines with those around them. There is no run if every change is hidden. By
    /// change, the runs of one change come after those of another.
    Runs(Vec<LineRun>),
    /// It has no Hunks, and so no lines.
    NoHunks(NoHunks),
    /// It has Hunks, but the Files before it and this one have more lines than one answer may
    /// hold (D-94).
    TooMuch,
}

impl Service {
    /// The diff of a Step of the open Pull request, without the changes with these ids. A
    /// hidden change is one of this answer only: nothing is kept of it (D-73).
    pub fn diff(
        &self,
        step: StepNumber,
        hidden: &BTreeSet<BlockId>,
        extent: Extent,
    ) -> Result<StepDiff, ReadError> {
        self.diff_within(step, hidden, extent, StepDiff::USUAL)
    }

    /// The same with another limit than the usual one, as the Narrator has it (D-96).
    pub fn diff_within(
        &self,
        step: StepNumber,
        hidden: &BTreeSet<BlockId>,
        extent: Extent,
        limit: ByteCount,
    ) -> Result<StepDiff, ReadError> {
        self.read_diff(step, hidden, By::File(extent), limit)
    }

    /// The diff of a Step with the lines of each File by its changes: under each its own lines,
    /// and none of another ([`diff_lines_by_change`]). The window folds them by itself (D-130).
    pub fn diff_by_change(&self, step: StepNumber) -> Result<StepDiff, ReadError> {
        self.diff_by_change_within(step, StepDiff::USUAL)
    }

    /// The same with another limit than the usual one. A line under two changes counts twice.
    pub fn diff_by_change_within(
        &self,
        step: StepNumber,
        limit: ByteCount,
    ) -> Result<StepDiff, ReadError> {
        self.read_diff(step, &BTreeSet::new(), By::Change, limit)
    }

    fn read_diff(
        &self,
        step: StepNumber,
        hidden: &BTreeSet<BlockId>,
        by: By,
        limit: ByteCount,
    ) -> Result<StepDiff, ReadError> {
        let (checkout, state) = self.open_now()?;
        let mut steps = state.opened.steps.as_slice().iter();
        let found = steps.find(|other| other.number() == step);
        let files = found.ok_or(ReadError::UnknownStep(step))?.files();
        let files: Vec<_> = files.iter().map(|file| (file, changes_in(file))).collect();
        let changes = files.iter().flat_map(|(_, changes)| changes);
        let known: BTreeSet<_> = changes.map(|change| &change.id).collect();
        if let Some(unknown) = hidden.iter().find(|id| !known.contains(id)) {
            return Err(ReadError::UnknownChange(unknown.clone()));
        }
        let mut reading = Reading {
            repository: Repository::open(&checkout)?,
            opened: &state.opened,
            by,
            left: Some(limit.get()),
        };
        let files = files.into_iter().map(|(file, changes)| {
            let ids = changes.iter().map(|change| &change.id);
            let hidden = ids.filter(|id| hidden.contains(id)).cloned().collect();
            Ok(FileDiff {
                path: file.change().path().clone(),
                status: file.change().status().clone(),
                is_read_in_full: !state.opened.read_in_part.contains(file.change().path()),
                lines: reading.lines_of(file, changes.len(), &hidden)?,
                changes,
            })
        });
        Ok(StepDiff {
            pull_request: state.id().clone(),
            step,
            files: files.collect::<Result<_, ReadError>>()?,
        })
    }
}

/// In which order lines are given.
#[derive(Clone, Copy)]
enum By {
    /// From the top of a File down, and how much of it.
    File(Extent),
    /// Change after change.
    Change,
}

/// One answer in the making.
struct Reading<'a> {
    repository: Repository,
    opened: &'a OpenedPullRequest,
    by: By,
    /// How many bytes its lines may still take. None once a File didn't fit.
    left: Option<u64>,
}

impl Reading<'_> {
    /// The lines of a File that has so many changes, without the hidden ones.
    fn lines_of(
        &mut self,
        file: &ChangedFile,
        changes: usize,
        hidden: &BTreeSet<BlockId>,
    ) -> Result<FileLines, ReadError> {
        let change = file.change();
        if let Some(reason) = why_no_hunks(change) {
            return Ok(FileLines::NoHunks(reason));
        }
        // It would give no line, so it isn't read for it.
        if hidden.len() == changes {
            return Ok(FileLines::Runs(Vec::new()));
        }
        let Some(left) = self.left else {
            return Ok(FileLines::TooMuch);
        };
        // A side that the File isn't on is an empty text.
        let read = |snapshot, path: Option<&RepoPath>| {
            let bytes = path.map(|path| bytes_of(&self.repository, snapshot, path));
            bytes.transpose().map(Option::unwrap_or_default)
        };
        let base = read(&self.opened.base, change.base_path())?;
        let head = read(&self.opened.head, Some(change.path()))?;
        let runs = match self.by {
            By::File(extent) => diff_lines(file, &base, &head, hidden, extent)?,
            By::Change => diff_lines_by_change(file, &base, &head, &[])?.runs,
        };
        self.left = left.checked_sub(cost(&runs));
        Ok(match self.left {
            Some(_) => FileLines::Runs(runs),
            None => FileLines::TooMuch,
        })
    }
}

/// What the lines take in memory, without what the allocator adds.
fn cost(runs: &[LineRun]) -> u64 {
    let lines = runs.iter().flat_map(|run| &run.lines);
    let bytes = lines.map(|line| size_of::<DiffLine>() + line.text.len());
    bytes.map(|bytes| bytes as u64).sum()
}
