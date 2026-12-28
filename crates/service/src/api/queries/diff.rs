//! The diff of a Step.

use std::collections::BTreeSet;
use std::sync::Arc;

use core_rules::change::lines::{
    ChangeInFile, DiffLine, Extent, LineRun, LinesByChange, NoHunks, changes_in, diff_lines,
    diff_lines_by_change, why_no_hunks,
};
use core_rules::map::BlockId;
use core_rules::model::{FileStatus, PullRequestId, RepoPath, Side};
use core_rules::steps::{ChangedFile, StepNumber};
use core_rules::walk::Lines;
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
    /// Where the annotated lines that were asked for stand, in their order. None are asked for but
    /// in a diff by change.
    pub annotated: Vec<LinesPlace>,
}

/// Where the lines of an Annotation stand in a diff by change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinesPlace {
    /// Their File, as a place among those of the Step. None if it has no changed File with their
    /// path on their side.
    pub file: Option<usize>,
    /// The change that they stand under. None if one of them isn't in this answer: the File
    /// doesn't have it, or it was too much.
    pub change: Option<Arc<BlockId>>,
}

impl StepDiff {
    /// What the lines of one answer may take (D-94).
    pub const USUAL: ByteCount = ByteCount::new(500_000_000);

    /// What the lines that are there only for an Annotation may take besides, in one answer
    /// (D-159).
    pub const ANNOTATED: ByteCount = ByteCount::new(1_000_000);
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
    ///
    /// With them come these annotated lines, as far as [`StepDiff::ANNOTATED`] goes. They never
    /// take the place of a line that is there without them. It takes time for each, so the caller
    /// limits how many there are.
    pub fn diff_by_change(
        &self,
        step: StepNumber,
        annotated: &[Lines],
    ) -> Result<StepDiff, ReadError> {
        self.diff_by_change_within(step, annotated, StepDiff::USUAL)
    }

    /// The same with another limit than the usual one. A line under two changes counts twice, and
    /// one that is there only for an Annotation doesn't count.
    pub fn diff_by_change_within(
        &self,
        step: StepNumber,
        annotated: &[Lines],
        limit: ByteCount,
    ) -> Result<StepDiff, ReadError> {
        self.read_diff(step, &BTreeSet::new(), By::Change(annotated), limit)
    }

    fn read_diff(
        &self,
        step: StepNumber,
        hidden: &BTreeSet<BlockId>,
        by: By<'_>,
        limit: ByteCount,
    ) -> Result<StepDiff, ReadError> {
        let (checkout, state) = self.open_now()?;
        let mut steps = state.opened.steps.as_slice().iter();
        let found = steps.find(|other| other.number() == step);
        let files = found.ok_or(ReadError::UnknownStep(step))?.files();
        let annotated = by.annotated().iter().map(|lines| LinesPlace {
            file: lines.file_in(files),
            change: None,
        });
        let annotated = annotated.collect();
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
            left_for_annotated: Some(StepDiff::ANNOTATED.get()),
            annotated,
        };
        let files = files.into_iter().enumerate();
        let files = files.map(|(at, (file, changes))| {
            let ids = changes.iter().map(|change| &change.id);
            let hidden = ids.filter(|id| hidden.contains(id)).cloned().collect();
            Ok(FileDiff {
                path: file.change().path().clone(),
                status: file.change().status().clone(),
                is_read_in_full: !state.opened.read_in_part.contains(file.change().path()),
                lines: reading.lines_of(at, file, changes.len(), &hidden)?,
                changes,
            })
        });
        let files = files.collect::<Result<_, ReadError>>()?;
        Ok(StepDiff {
            pull_request: state.id().clone(),
            step,
            files,
            annotated: reading.annotated,
        })
    }
}

/// In which order lines are given.
#[derive(Clone, Copy)]
enum By<'a> {
    /// From the top of a File down, and how much of it.
    File(Extent),
    /// Change after change, with these annotated lines.
    Change(&'a [Lines]),
}

impl<'a> By<'a> {
    fn annotated(self) -> &'a [Lines] {
        match self {
            Self::File(_) => &[],
            Self::Change(annotated) => annotated,
        }
    }
}

/// One answer in the making.
struct Reading<'a> {
    repository: Repository,
    opened: &'a OpenedPullRequest,
    by: By<'a>,
    /// How many bytes its lines may still take. None once a File didn't fit.
    left: Option<u64>,
    /// How many those may still take that are there only for an Annotation. None once they were
    /// too much.
    left_for_annotated: Option<u64>,
    /// Where the annotated lines stand, as far as it is known.
    annotated: Vec<LinesPlace>,
}

impl Reading<'_> {
    /// The lines of the File at this place of the Step, which has so many changes, without the
    /// hidden ones.
    fn lines_of(
        &mut self,
        at: usize,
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
        let annotated = match self.by {
            By::File(extent) => {
                let runs = diff_lines(file, &base, &head, hidden, extent)?;
                self.left = left.checked_sub(cost(all_of(&runs)));
                return Ok(self
                    .left
                    .map_or(FileLines::TooMuch, |_| FileLines::Runs(runs)));
            }
            By::Change(annotated) => annotated,
        };
        let LinesByChange { mut runs, under } =
            diff_lines_by_change(file, &base, &head, annotated)?;
        // Those that are there only for an Annotation never decide about any other (D-159).
        let usual = cost(runs.iter().flat_map(LineRun::usual).flatten());
        self.left = left.checked_sub(usual);
        if self.left.is_none() {
            return Ok(FileLines::TooMuch);
        }
        let others = cost(all_of(&runs)) - usual;
        let left = self.left_for_annotated;
        self.left_for_annotated = left.and_then(|left| left.checked_sub(others));
        if self.left_for_annotated.is_none() {
            runs = only_usual(&runs);
        }
        for ((place, lines), change) in self.annotated.iter_mut().zip(annotated).zip(under) {
            if place.file == Some(at) {
                let is_there = self.left_for_annotated.is_some() || has_all(&runs, lines);
                place.change = change.filter(|_| is_there);
            }
        }
        Ok(FileLines::Runs(runs))
    }
}

/// The runs of a diff by change without the lines that are there only for an Annotation.
fn only_usual(runs: &[LineRun]) -> Vec<LineRun> {
    let runs = runs.iter().flat_map(|run| {
        run.usual().map(|lines| LineRun {
            change: Arc::clone(&run.change),
            lines: lines.to_vec(),
        })
    });
    runs.collect()
}

/// Whether each of these lines is in a run, whichever change that is of.
fn has_all(runs: &[LineRun], lines: &Lines) -> bool {
    let numbers = all_of(runs).filter_map(|line| match lines.side {
        Side::Base => line.mark.old_line(),
        Side::Head => line.mark.new_line(),
    });
    let given: BTreeSet<_> = numbers.map(|number| number.get()).collect();
    let mut asked = lines.range.first().get()..=lines.range.last().get();
    asked.all(|number| given.contains(&number))
}

fn all_of(runs: &[LineRun]) -> impl Iterator<Item = &DiffLine> {
    runs.iter().flat_map(|run| &run.lines)
}

/// What the lines take in memory, without what the allocator adds.
fn cost<'a>(lines: impl Iterator<Item = &'a DiffLine>) -> u64 {
    let bytes = lines.map(|line| size_of::<DiffLine>() + line.text.len());
    bytes.map(|bytes| bytes as u64).sum()
}
