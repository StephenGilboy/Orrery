//! The Snapshot of a Commit, from git, the Indexers and the cache.
//!
//! Each content is parsed the first time it is seen, and comes from the cache from then on (D-13).

mod batch;
mod error;
mod gathered;
mod limits;
mod manifests;
mod run;
mod threads;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::time::Instant;

use core_rules::model::{
    CommitId, Content, FileEntry, Indexer, IndexerTag, LineCount, ModelError, Problem, RepoPath,
    Snapshot,
};
use git::repo::{FileMode, Repository, TreeFile};
use index::functions::rust::RustIndexer;
use index::functions::typescript::TypeScriptIndexer;
use index::packages::find_packages;
use store::cache::{Cache, CacheError, CacheKey};

use batch::{Batch, SameContent, use_cache};
use gathered::Gathered;

pub use error::SnapshotError;
pub use limits::Limits;
pub use run::{FileCount, SnapshotRun};

/// The Snapshot of a Commit, with what belongs beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadSnapshot {
    /// What is known of the Commit.
    pub snapshot: Snapshot,
    /// The Files whose Functions are not in the Snapshot though there may be some. To the Core
    /// they look like Files without Functions, so their Function changes would be wrong (FU-0051).
    pub without_functions: BTreeSet<RepoPath>,
    /// The Files whose code could not be read in full, so that a Function may be missing: those
    /// above, and those with a place that could not be parsed (D-143).
    pub read_in_part: BTreeSet<RepoPath>,
    /// What it took.
    pub run: SnapshotRun,
}

/// Puts together everything that is known of a Commit. The cache is what [`Cache::open`] gave.
///
/// What was left out or could not be parsed is a problem in the Snapshot. An object that isn't
/// there is an error. A cache that can't be used is a problem too, and its error is left in its
/// place. So open it again for the next Pull request.
pub fn read_snapshot(
    repository: &Repository,
    commit: &CommitId,
    cache: &mut Result<Cache, CacheError>,
) -> Result<ReadSnapshot, SnapshotError> {
    let indexers: [&(dyn Indexer + Sync); 2] = [&RustIndexer, &TypeScriptIndexer];
    read_snapshot_with(repository, commit, cache, &indexers, Limits::default())
}

/// The same with other Indexers and limits than the usual ones, for tests. The first Indexer that
/// knows a path gets the File.
pub fn read_snapshot_with(
    repository: &Repository,
    commit: &CommitId,
    cache: &mut Result<Cache, CacheError>,
    indexers: &[&(dyn Indexer + Sync)],
    limits: Limits,
) -> Result<ReadSnapshot, SnapshotError> {
    let start = Instant::now();
    let tree = repository.tree(commit)?;
    let mut run = SnapshotRun {
        files: FileCount::new(tree.files.len() as u64),
        ..SnapshotRun::default()
    };
    let problems = tree.left_out.into_iter().map(|entry| entry.problem);
    let problems = problems.collect();
    let mut gathered = Gathered::new(problems, limits.functions);

    let mut batch = Batch::default();
    for (key, content) in contents(&tree.files, indexers, &mut gathered)? {
        // One at a time, because a stored File can be large and nothing says so before.
        let cached = use_cache(cache, |cache| cache.get([&key]));
        if let Some(file) = cached.and_then(|mut found| found.remove(&key)) {
            run.cached.one_more();
            batch.add_known(key, content, file);
        } else {
            run.read.one_more();
            let blob = repository.blob(&key.blob)?;
            if batch.add_blob(key, content, blob) {
                run.parsed.one_more();
            }
        }
        if batch.is_full(limits.batch) {
            finish(std::mem::take(&mut batch), cache, &mut gathered)?;
        }
    }
    finish(batch, cache, &mut gathered)?;
    gathered.tell_left_out();

    let manifests = manifests::read(repository, &tree.files, limits.manifests, &mut run)?;
    let found = find_packages(&manifests.bytes)?;
    gathered.problems.extend(manifests.left_out);
    gathered.problems.extend(found.problems);
    gathered
        .problems
        .extend(cache.as_ref().err().map(problem_of));
    let snapshot = Snapshot::new(
        commit.clone(),
        found.packages,
        gathered.files,
        gathered.functions,
        gathered.problems,
    )?;
    run.duration = start.elapsed();
    log::info!(
        commit:% = commit,
        ms = u64::try_from(run.duration.as_millis()).unwrap_or(u64::MAX),
        files = run.files.get(),
        read = run.read.get(),
        parsed = run.parsed.get(),
        cached = run.cached.get();
        "read a Snapshot"
    );
    Ok(ReadSnapshot {
        snapshot,
        without_functions: gathered.without_functions,
        read_in_part: gathered.read_in_part,
        run,
    })
}

fn finish(
    batch: Batch,
    cache: &mut Result<Cache, CacheError>,
    gathered: &mut Gathered,
) -> Result<(), ModelError> {
    for (key, known) in batch.finish(cache) {
        gathered.add(&key.blob, &known)?;
    }
    Ok(())
}

/// What to say of a cache that can't be used.
fn problem_of(error: &CacheError) -> Problem {
    let CacheError::CacheUnavailable { folder, reason } = error;
    Problem {
        what: format!("the cache can't be used: {reason}"),
        place: folder.display().to_string(),
        count: NonZeroU32::MIN,
    }
}

/// Sorts the Files by what the cache keeps them under. A link or a submodule is never read, so it
/// is known already.
fn contents<'a>(
    files: &'a [TreeFile],
    indexers: &[&'a (dyn Indexer + Sync)],
    gathered: &mut Gathered,
) -> Result<BTreeMap<CacheKey, SameContent<'a>>, ModelError> {
    let mut contents = BTreeMap::new();
    for TreeFile { path, blob, mode } in files {
        let unread = match mode {
            FileMode::Regular | FileMode::Executable => None,
            FileMode::Link => Some(Content::Link),
            FileMode::Submodule => Some(Content::Submodule),
        };
        if let Some(content) = unread {
            let entry = FileEntry::new(path.clone(), blob.clone(), content, LineCount::ZERO)?;
            gathered.files.push(entry);
            continue;
        }
        let known = indexers
            .iter()
            .find_map(|indexer| Some((*indexer, indexer.tag(path)?)));
        let (indexer, tag) = known.unzip();
        let key = CacheKey {
            blob: blob.clone(),
            tag: tag.unwrap_or_else(IndexerTag::plain),
        };
        let same = contents.entry(key).or_insert(SameContent {
            indexer,
            paths: Vec::new(),
        });
        same.paths.push(path);
    }
    Ok(contents)
}
