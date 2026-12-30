//! Opening a Pull request: one call that turns a Commit into all that is shown of it.
//!
//! It puts the answers of git, the Indexers, the store and the Core in order, and decides nothing.

mod error;
mod origins;
mod run;
mod slots;
mod summary;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use core_rules::change::functions::leave_out_unread;
use core_rules::change::kinds::KindRules;
use core_rules::map::BlockId;
use core_rules::model::{CommitId, Function, FunctionId, Indexer, RepoPath, Snapshot};
use core_rules::steps::{Steps, StepsError, steps_of};
use core_rules::touched::{Touched, touched};
use core_rules::world::{Opened, World, place_world};
use git::repo::Repository;
use store::cache::{Cache, CacheError};

use crate::snapshot::{
    FileCount, Limits, ReadSnapshot, SnapshotError, read_snapshot, read_snapshot_with,
};
use origins::{Unread, origins};
use slots::with_slots;

pub(crate) use run::ms;

pub use error::OpenError;
pub use origins::{CameFrom, OriginKind, Origins};
pub use run::{CoreRun, GitRun, IndexRun, OpenRun};
pub use slots::OpenWarning;
pub use summary::{Summary, Totals};

/// A Pull request with everything that is shown of it.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenedPullRequest {
    /// What it is, and how much changed.
    pub summary: Summary,
    /// Its Steps, in Reading order.
    pub steps: Steps,
    /// The whole System, with each group of Packages at its slot. A copy of this shares it (D-145).
    pub world: Arc<World>,
    /// What it touched, Package by Package. Shared likewise.
    pub touched: Arc<Touched>,
    /// Which Function of the base each new one came from. Shared likewise.
    pub origins: Arc<Origins>,
    /// The Commit it starts from. A changed File whose Functions one of the two Commits lacks has
    /// none in either, because its Steps and the map were made without them.
    pub base: Snapshot,
    /// The Commit it ends with, likewise.
    pub head: Snapshot,
    /// The Files of its Diff whose code could not be read in full in one of the two Commits, by
    /// their paths in the Diff. A Function of theirs may be missing (D-143).
    pub read_in_part: BTreeSet<RepoPath>,
    /// What it took.
    pub run: OpenRun,
    /// What went wrong beside it.
    pub warnings: Vec<OpenWarning>,
}

impl OpenedPullRequest {
    /// The Function of the base that the new one with this id on the map came from.
    pub(crate) fn origin_of(&self, function: &BlockId) -> Option<(&Arc<FunctionId>, &Function)> {
        let from = &self.origins.of(function)?.function;
        let mut in_file = self.base.functions_in(&from.path).iter();
        Some((from, in_file.find(|old| old.id == **from)?))
    }
}

/// Opens the Pull request that was merged as this Commit.
///
/// Takes the folder of the checkout, and the one that holds the files that are kept of this
/// Repository, which has to be there. Nothing is written into the checkout. A slot is given to
/// each Package and each group that had none, but only if all else went well.
///
/// Each stage writes one line to the log when it is done, or one warning if it fails.
pub fn open_pull_request(
    checkout: &Path,
    head: &CommitId,
    data: &Path,
) -> Result<OpenedPullRequest, OpenError> {
    open(checkout, head, data, read_snapshot)
}

/// The same with other Indexers and limits than the usual ones, for tests.
pub fn open_pull_request_with(
    checkout: &Path,
    head: &CommitId,
    data: &Path,
    indexers: &[&(dyn Indexer + Sync)],
    limits: Limits,
) -> Result<OpenedPullRequest, OpenError> {
    open(checkout, head, data, |repository, commit, cache| {
        read_snapshot_with(repository, commit, cache, indexers, limits)
    })
}

fn open(
    checkout: &Path,
    head: &CommitId,
    data: &Path,
    read: impl Fn(
        &Repository,
        &CommitId,
        &mut Result<Cache, CacheError>,
    ) -> Result<ReadSnapshot, SnapshotError>,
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
        let base = read(&repository, &pull_request.id.base, &mut cache)?;
        let new = read(&repository, head, &mut cache)?;
        Ok((base, new))
    })?;
    let index = IndexRun {
        duration,
        base: base.run,
        head: new.run,
    };
    index.log(head);

    let (made, duration) = stage("core", head, || {
        let rules = KindRules::default();
        let summary = Summary::of(pull_request, &diff, [&base.snapshot, &new.snapshot], &rules);
        let read_in_part = diff.files_in(&base.read_in_part, &new.read_in_part);
        let (base, new) = leave_out_unread(
            &diff,
            (base.snapshot, &base.without_functions),
            (new.snapshot, &new.without_functions),
        );
        let steps = match steps_of(&base, &new, &diff, &rules) {
            Ok(steps) => steps,
            Err(StepsError::EmptyChange) => {
                let problems = summary.problems;
                return Err(OpenError::EmptyChange { problems });
            }
            Err(other) => return Err(OpenError::Steps(other)),
        };
        let touched = touched(&base, &new, &diff, &steps)?;
        let (origins, unread) = origins(&base, &new, &steps, |blob| repository.blob(blob));
        for Unread { path, reason } in unread {
            // Both are quoted, so that a path with a line break in it stays on the one line.
            let path = path.as_str();
            log::warn!(
                commit:% = head, path:?, reason:?;
                "where the new Functions of a File came from isn't known"
            );
        }
        let opened = Opened {
            base: &base,
            head: &new,
            diff: &diff,
            steps: &steps,
            rules: &rules,
        };
        let (world, warnings) = with_slots(data, checkout, |slots| place_world(&opened, slots))?;
        Ok((
            summary,
            base,
            new,
            read_in_part,
            steps,
            Arc::new(world),
            Arc::new(touched),
            Arc::new(origins),
            warnings,
        ))
    })?;
    let (summary, base, new, read_in_part, steps, world, touched, origins, warnings) = made;
    let core = CoreRun {
        duration,
        steps: steps.as_slice().len(),
        functions: function_changes(&steps),
        things: things(&world),
    };
    core.log(head);
    for warning in &warnings {
        // The store has logged a file that it set aside.
        if let OpenWarning::StateUnusable(error) = warning {
            let reason = error.to_string();
            log::warn!(commit:% = head, reason:?; "the slots of the Packages and the groups can't be kept");
        }
    }

    Ok(OpenedPullRequest {
        summary,
        steps,
        world,
        touched,
        origins,
        base,
        head: new,
        read_in_part,
        run: OpenRun { git, index, core },
        warnings,
    })
}

/// How many Functions the Steps say something happened to.
fn function_changes(steps: &Steps) -> usize {
    let files = steps.as_slice().iter().flat_map(|step| step.files());
    files.map(|file| file.functions().changes().len()).sum()
}

/// How much is drawn on the map: groups, Files and Functions.
fn things(world: &World) -> usize {
    let files = world.groups.iter().flat_map(|group| &group.files);
    let inside: usize = files.map(|file| 1 + file.functions.len()).sum();
    world.groups.len() + inside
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
