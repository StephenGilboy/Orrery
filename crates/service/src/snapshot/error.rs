use core_rules::model::ModelError;
use git::repo::RepoError;
use thiserror::Error;

/// Why there is no Snapshot of a Commit. A cache that fails is no reason: it is a problem in the
/// Snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SnapshotError {
    /// The Commit, a tree or a blob can't be read.
    #[error(transparent)]
    Repo(#[from] RepoError),
    /// The Core refuses what was put together. No Commit is known that brings it.
    #[error("the Snapshot does not fit together: {0}")]
    Refused(#[from] ModelError),
}
