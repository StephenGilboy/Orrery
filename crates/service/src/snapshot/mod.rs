//! The Snapshot of a Commit, from git, the Indexers and the cache.
//!
//! Each content is parsed the first time it is seen, and comes from the cache from then on (D-13).

mod error;
mod run;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::time::Instant;

use core_rules::model::{
    BlobId, CommitId, Content, FileEntry, Function, Indexer, IndexerTag, LineCount, ModelError,
    ParsedFile, Problem, RepoPath, Snapshot,
};
use git::repo::{Blob, FileMode, RepoError, Repository, TreeFile};
use index::functions::rust::RustIndexer;
use index::functions::typescript::TypeScriptIndexer;
use index::packages::{find_packages, is_manifest};
use store::cache::{Cache, CacheError, CacheKey};

pub use error::SnapshotError;
pub use run::{FileCount, SnapshotRun};

/// The Snapshot of a Commit, with what belongs beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadSnapshot {
    /// What is known of the Commit.
    pub snapshot: Snapshot,
    /// The Files whose Functions are not in the Snapshot though there may be some. To the Core
    /// they look like Files without Functions, so their Function changes would be wrong (FU-0051).
    pub without_functions: BTreeSet<RepoPath>,
    /// What it took.
    pub run: SnapshotRun,
}

/// Puts together everything that is known of a Commit. The cache is what [`Cache::open`] gave.
///
/// What was left out or could not be parsed is a problem in the Snapshot. An object that isn't
/// there is an error.
pub fn read_snapshot(
    repository: &Repository,
    commit: &CommitId,
    cache: &mut Result<Cache, CacheError>,
) -> Result<ReadSnapshot, SnapshotError> {
    let indexers: [&(dyn Indexer + Sync); 2] = [&RustIndexer, &TypeScriptIndexer];
    read_snapshot_with(repository, commit, cache, &indexers)
}

/// The same with other Indexers than the usual ones, for tests. The first one that knows a path
/// gets the File.
pub fn read_snapshot_with(
    repository: &Repository,
    commit: &CommitId,
    cache: &mut Result<Cache, CacheError>,
    indexers: &[&(dyn Indexer + Sync)],
) -> Result<ReadSnapshot, SnapshotError> {
    let start = Instant::now();
    let tree = repository.tree(commit)?;
    let mut run = SnapshotRun {
        files: FileCount::new(tree.files.len() as u64),
        ..SnapshotRun::default()
    };
    let mut gathered = Gathered {
        problems: tree.problems,
        ..Gathered::default()
    };

    let cache = cache.as_mut().map_err(|error| error.clone())?;
    for (key, content) in contents(&tree.files, indexers, &mut gathered)? {
        let cached = cache.get([&key])?.remove(&key);
        let read = match cached {
            Some(file) => {
                run.cached.one_more();
                Read::Known(file)
            }
            None => {
                run.read.one_more();
                let read = content.read(repository.blob(&key.blob)?, &mut run);
                if let Read::Known(file) = &read {
                    cache.put([(&key, file)])?;
                }
                read
            }
        };
        for path in content.paths {
            gathered.add(path, &key.blob, &read)?;
        }
    }

    let found = find_packages(&manifests(repository, &tree.files, &mut run)?)?;
    gathered.problems.extend(found.problems);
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
        run,
    })
}

/// The Files with the same bytes that the same Indexer knows, or that none does.
struct SameContent<'a> {
    indexer: Option<&'a (dyn Indexer + Sync)>,
    paths: Vec<&'a RepoPath>,
}

/// What is known of a content.
enum Read {
    /// What the cache holds from now on.
    Known(ParsedFile),
    /// Its Indexer had no answer, so this is only its lines and is not to be stored.
    NoAnswer(ParsedFile),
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

impl SameContent<'_> {
    /// Makes sense of the bytes. The tag is the same at each path, so any of them will do.
    fn read(&self, blob: Blob, run: &mut SnapshotRun) -> Read {
        let bytes = match blob {
            Blob::Bytes(bytes) => bytes,
            Blob::TooLarge(_) => return Read::Known(ParsedFile::too_large()),
        };
        let (Some(indexer), Some(path)) = (self.indexer, self.paths.first()) else {
            return Read::Known(ParsedFile::plain(&bytes));
        };
        run.parsed.one_more();
        match indexer.parse(path, &bytes) {
            Some(file) => Read::Known(file),
            None => Read::NoAnswer(ParsedFile::plain(&bytes)),
        }
    }
}

/// What the Snapshot is put together from.
#[derive(Default)]
struct Gathered {
    files: Vec<FileEntry>,
    functions: Vec<Function>,
    problems: Vec<Problem>,
    without_functions: BTreeSet<RepoPath>,
}

impl Gathered {
    /// Adds the File at this path.
    fn add(&mut self, path: &RepoPath, blob: &BlobId, read: &Read) -> Result<(), ModelError> {
        let (Read::Known(file) | Read::NoAnswer(file)) = read;
        self.files.push(FileEntry::new(
            path.clone(),
            blob.clone(),
            file.content(),
            file.lines(),
        )?);
        self.functions.extend(file.functions_at(path));
        if let Some(count) = NonZeroU32::new(file.parse_errors().get()) {
            self.tell("places in it could not be parsed", path, count);
        }
        if matches!(read, Read::NoAnswer(_)) {
            self.without_functions.insert(path.clone());
            let what = "its Functions are missing: there was no thread to parse it on";
            self.tell(what, path, NonZeroU32::MIN);
        }
        Ok(())
    }

    fn tell(&mut self, what: &str, path: &RepoPath, count: NonZeroU32) {
        self.problems.push(Problem {
            what: what.to_owned(),
            place: path.to_string(),
            count,
        });
    }
}

/// The bytes of every manifest, or none for one that is no File or is too large.
fn manifests(
    repository: &Repository,
    files: &[TreeFile],
    run: &mut SnapshotRun,
) -> Result<BTreeMap<RepoPath, Option<Vec<u8>>>, RepoError> {
    let mut manifests = BTreeMap::new();
    for TreeFile { path, blob, mode } in files {
        if !is_manifest(path) {
            continue;
        }
        let bytes = if matches!(mode, FileMode::Regular | FileMode::Executable) {
            run.read.one_more();
            match repository.blob(blob)? {
                Blob::Bytes(bytes) => Some(bytes),
                Blob::TooLarge(_) => None,
            }
        } else {
            None
        };
        manifests.insert(path.clone(), bytes);
    }
    Ok(manifests)
}
