use std::collections::BTreeMap;

use core_rules::model::{Problem, RepoPath};
use git::repo::{Blob, ByteCount, FileMode, RepoError, Repository, TreeFile};
use index::packages::is_manifest;

use super::gathered::of_the_commit;
use super::run::SnapshotRun;

/// What a manifest takes beside its bytes and its path, such as the thread it is parsed on.
const FOR_EACH: u64 = 1_000;

/// How many problems, each with its path, a manifest can bring (D-88).
const PROBLEMS: u64 = 10;

/// The manifests of a Commit, as `find_packages` wants them.
pub(super) struct Manifests {
    /// The bytes of each, or none for one that is no File or is too large.
    pub(super) bytes: BTreeMap<RepoPath, Option<Vec<u8>>>,
    /// Those that did not fit into the limit, counted.
    pub(super) left_out: Option<Problem>,
}

/// Reads them from the root down, so that the workspaces that hold most of the Repository come
/// first. From the first that doesn't fit into the limit on, all are left out.
///
/// One that isn't read counts too, and one that is left out isn't handed on, because
/// `find_packages` names each that has no bytes.
pub(super) fn read(
    repository: &Repository,
    files: &[TreeFile],
    limit: ByteCount,
    run: &mut SnapshotRun,
) -> Result<Manifests, RepoError> {
    let files = files.iter().filter(|file| is_manifest(&file.path));
    let mut files: Vec<_> = files.collect();
    files.sort_by_cached_key(|file| file.path.as_str().matches('/').count());
    let mut left = limit.get();
    let mut left_out = files.len();
    let mut manifests = BTreeMap::new();
    for TreeFile { path, blob, mode } in files {
        let mut bytes = None;
        if matches!(mode, FileMode::Regular | FileMode::Executable) {
            run.read.one_more();
            if let Blob::Bytes(read) = repository.blob(blob)? {
                bytes = Some(read);
            }
        }
        let cost = FOR_EACH
            + PROBLEMS * path.as_str().len() as u64
            + bytes.as_ref().map_or(0, Vec::len) as u64;
        let Some(rest) = left.checked_sub(cost) else {
            break;
        };
        left = rest;
        left_out -= 1;
        manifests.insert(path.clone(), bytes);
    }
    let what =
        "manifests were left out, so Packages may be missing: all of them take too much memory";
    Ok(Manifests {
        bytes: manifests,
        left_out: of_the_commit(what, left_out),
    })
}
