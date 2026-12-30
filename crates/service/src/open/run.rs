use std::time::Duration;

use core_rules::model::CommitId;

use crate::snapshot::{FileCount, SnapshotRun};

/// What opening a Pull request took, stage by stage. Each stage writes the same numbers to the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenRun {
    /// Reading the two Commits and what differs between them.
    pub git: GitRun,
    /// Reading the two Snapshots.
    pub index: IndexRun,
    /// Making the summary, the Steps, the list of what was touched, the origins and the World, and
    /// reading and storing the slots.
    pub core: CoreRun,
}

/// What the stage git took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GitRun {
    /// From its start to its end.
    pub duration: Duration,
    /// The Files of the Diff.
    pub files: FileCount,
    /// Their Hunks.
    pub hunks: usize,
}

/// What the stage index took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexRun {
    /// From its start to its end.
    pub duration: Duration,
    /// The Snapshot of the base.
    pub base: SnapshotRun,
    /// The Snapshot of the head, which finds in the cache what the base has too.
    pub head: SnapshotRun,
}

/// What the stage core took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreRun {
    /// From its start to its end.
    pub duration: Duration,
    /// The Steps.
    pub steps: usize,
    /// The Function changes.
    pub functions: usize,
    /// The groups, Files and Functions on the map.
    pub things: usize,
}

impl GitRun {
    pub(super) fn log(&self, commit: &CommitId) {
        log::info!(
            commit:% = commit, stage = "git", ms = ms(self.duration),
            files = self.files.get(), hunks = self.hunks;
            "opening a Pull request"
        );
    }
}

impl IndexRun {
    /// The contents that were given to an Indexer, for both Commits.
    pub fn parsed(&self) -> FileCount {
        FileCount::new(self.base.parsed.get() + self.head.parsed.get())
    }

    /// The contents that came from the cache, for both Commits.
    pub fn cached(&self) -> FileCount {
        FileCount::new(self.base.cached.get() + self.head.cached.get())
    }

    pub(super) fn log(&self, commit: &CommitId) {
        log::info!(
            commit:% = commit, stage = "index", ms = ms(self.duration),
            parsed = self.parsed().get(), cached = self.cached().get();
            "opening a Pull request"
        );
    }
}

impl CoreRun {
    pub(super) fn log(&self, commit: &CommitId) {
        log::info!(
            commit:% = commit, stage = "core", ms = ms(self.duration),
            steps = self.steps, functions = self.functions, things = self.things;
            "opening a Pull request"
        );
    }
}

pub(crate) fn ms(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}
