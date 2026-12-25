//! Opening a Pull request: one call that turns a Commit into all that is shown of it.
//!
//! It puts the answers of git, the Indexers, the store and the Core in order, and decides nothing.

mod error;
mod run;
mod summary;

use std::path::Path;
use std::time::{Duration, Instant};

use core_rules::change::kinds::KindRules;
use core_rules::model::{CommitId, Snapshot};
use core_rules::steps::{Steps, StepsError, steps_of};
use git::repo::Repository;
use store::cache::Cache;

use crate::snapshot::{FileCount, read_snapshot};
use run::ms;

pub use error::OpenError;
pub use run::{CoreRun, GitRun, IndexRun, OpenRun};
pub use summary::{Summary, Totals};

/// A Pull request with everything that is shown of it.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenedPullRequest {
    /// What it is, and how much changed.
    pub summary: Summary,
    /// Its Steps, in Reading order.
    pub steps: Steps,
    /// The Commit it starts from.
    pub base: Snapshot,
    /// The Commit it ends with.
    pub head: Snapshot,
    /// What it took.
    pub run: OpenRun,
}

/// Opens the Pull request that was merged as this Commit.
///
/// Takes the folder of the checkout, and the one that holds the files that are kept of this
/// Repository, which has to be there. Nothing is written into the checkout.
///
/// Each stage writes one line to the log when it is done, or one warning if it fails.
pub fn open_pull_request(
    checkout: &Path,
    head: &CommitId,
    data: &Path,
) -> Result<OpenedPullRequest, OpenError> {
    let ((repository, pull_request, diff), duration) = stage("git", head, || {
        let repository = Repository::open(checkout)?;
        let pull_request = repository.pull_request(head)?;
        let diff = repository.diff(&pull_request.id.base, head)?;
        Ok((repository, pull_request, diff))
    })?;
    let git = GitRun {
        duration,
        files: FileCount::new(diff.files().len() as u64),
        hunks: diff.files().iter().map(|file| file.hunks().len()).sum(),
    };
    git.log(head);

    let ((base, new), duration) = stage("index", head, || {
        let mut cache = Cache::open(data);
        let base = read_snapshot(&repository, &pull_request.id.base, &mut cache)?;
        let new = read_snapshot(&repository, head, &mut cache)?;
        Ok((base, new))
    })?;
    let index = IndexRun {
        duration,
        base: base.run,
        head: new.run,
    };
    index.log(head);
    let (base, new) = (base.snapshot, new.snapshot);

    let ((summary, steps), duration) = stage("core", head, || {
        let rules = KindRules::default();
        let summary = Summary::of(pull_request, &diff, [&base, &new], &rules);
        match steps_of(&base, &new, &diff, &rules) {
            Ok(steps) => Ok((summary, steps)),
            Err(StepsError::EmptyChange) => Err(OpenError::EmptyChange {
                problems: summary.problems,
            }),
            Err(other) => Err(OpenError::Steps(other)),
        }
    })?;
    let files = steps.as_slice().iter().flat_map(|step| step.files());
    let core = CoreRun {
        duration,
        steps: steps.as_slice().len(),
        functions: files.map(|file| file.functions().changes().len()).sum(),
    };
    core.log(head);

    Ok(OpenedPullRequest {
        summary,
        steps,
        base,
        head: new,
        run: OpenRun { git, index, core },
    })
}

/// Does the work of a stage and says how long it took. If it fails, that is logged.
fn stage<T>(
    stage: &str,
    commit: &CommitId,
    work: impl FnOnce() -> Result<T, OpenError>,
) -> Result<(T, Duration), OpenError> {
    let start = Instant::now();
    let done = work();
    let duration = start.elapsed();
    match done {
        Ok(done) => Ok((done, duration)),
        Err(error) => {
            // It is quoted, so that a path with a line break in it stays on the one line.
            let reason = error.to_string();
            log::warn!(
                commit:% = commit, stage, ms = ms(duration), reason:?;
                "a Pull request can't be opened"
            );
            Err(error)
        }
    }
}
