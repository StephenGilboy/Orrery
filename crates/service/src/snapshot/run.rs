use std::time::Duration;

/// How many Files, or how many contents.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileCount(u64);

impl FileCount {
    /// Any number is a count.
    pub const fn new(files: u64) -> Self {
        Self(files)
    }

    /// The number itself.
    pub fn get(self) -> u64 {
        self.0
    }

    pub(super) fn one_more(&mut self) {
        self.0 = self.0.saturating_add(1);
    }
}

/// What reading a Snapshot took.
///
/// All but the first number count contents: a blob and the Indexer that knows it, once for all the
/// paths it stands at (D-88).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SnapshotRun {
    /// From the start to the finished Snapshot.
    pub duration: Duration,
    /// The Files of the Commit, links and submodules included.
    pub files: FileCount,
    /// How often a blob was asked of the Repository: for each content that the cache lacks, and
    /// once more for each manifest.
    pub read: FileCount,
    /// The contents that were given to an Indexer, whether or not it had an answer.
    pub parsed: FileCount,
    /// The contents that came from the cache.
    pub cached: FileCount,
}
