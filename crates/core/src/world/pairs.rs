use std::collections::{BTreeMap, BTreeSet};

use super::{Opened, Presence, WorldError};
use crate::model::{FileChange, FileStatus, Function, Kind, PackageRoot, RepoPath};
use crate::steps::{ChangedFile, StepNumber};

/// One File of the two Commits together.
pub(super) struct PairedFile<'a> {
    /// Its path in the head, or in the base if only that has it.
    pub(super) path: &'a RepoPath,
    pub(super) presence: Presence,
    pub(super) kind: Kind,
    /// The folder of the Package it is in, in the same Commit as the path.
    pub(super) package: &'a PackageRoot,
    /// Its Step, and what is in there of it. None if the Diff doesn't have it.
    pub(super) step: Option<(StepNumber, &'a ChangedFile)>,
    /// Its Functions in the base and in the head.
    pub(super) functions: [&'a [Function]; 2],
}

/// Why a File isn't drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LeftOutAs {
    Tests,
    WithoutFunctions,
}

impl PairedFile<'_> {
    /// None if it is drawn: it changed, or it has a Function that isn't a test. A File is counted
    /// as one of tests first (D-140).
    pub(super) fn left_out(&self) -> Option<LeftOutAs> {
        let mut functions = self.functions.into_iter().flatten().peekable();
        if self.step.is_some() {
            None
        } else if self.kind == Kind::Tests {
            Some(LeftOutAs::Tests)
        } else if functions.peek().is_none() {
            Some(LeftOutAs::WithoutFunctions)
        } else if functions.all(|function| function.is_test) {
            Some(LeftOutAs::Tests)
        } else {
            None
        }
    }
}

/// Every File of the two Commits once, by path.
///
/// A File of the head goes with the one of the base that the Diff names, or with the one at its
/// path if the Diff doesn't have it. The Steps have to be the whole Diff. `sides` has the same rule
/// for one File.
pub(super) fn pair_files<'a>(opened: &Opened<'a>) -> Result<Vec<PairedFile<'a>>, WorldError> {
    let Opened {
        base,
        head,
        diff,
        steps,
        rules,
    } = *opened;
    let changes = || diff.files().iter();
    let by_path: BTreeMap<_, _> = changes().map(|change| (change.path(), change)).collect();
    let used: BTreeSet<_> = changes().filter_map(FileChange::base_path).collect();
    for change in changes() {
        refuse_unless_it_fits(opened, change, &by_path, &used)?;
    }

    let mut of_steps = BTreeMap::new();
    for step in steps.as_slice() {
        let files = step.files().iter();
        of_steps.extend(files.map(|file| (file.change().path(), (step.number(), file))));
    }

    let file = |old: Option<&'a RepoPath>, new: Option<&'a RepoPath>| {
        let (path, side) = match (old, new) {
            (_, Some(path)) => (path, head),
            (Some(path), None) => (path, base),
            (None, None) => return None,
        };
        let in_base = old.map_or(&[][..], |path| base.functions_in(path));
        let in_head = new.map_or(&[][..], |path| head.functions_in(path));
        Some(PairedFile {
            path,
            presence: Presence::of(old.is_some(), new.is_some()),
            kind: rules.kind_of(path),
            package: side.packages().of(path).root(),
            step: of_steps.get(path).copied(),
            functions: [in_base, in_head],
        })
    };
    let of_head = head.files().iter().filter_map(|entry| {
        let path = entry.path();
        match by_path.get(path) {
            Some(change) => file(change.base_path(), Some(path)),
            None => file(base.file(path).map(|entry| entry.path()), Some(path)),
        }
    });
    let only_in_base = base.files().iter().filter_map(|entry| {
        let path = entry.path();
        let change = by_path.get(path);
        let is_deleted = change.is_some_and(|change| *change.status() == FileStatus::Deleted);
        let is_elsewhere = used.contains(path) || head.file(path).is_some();
        (is_deleted || !is_elsewhere)
            .then(|| file(Some(path), None))
            .flatten()
    });
    let mut files: Vec<_> = of_head.chain(only_in_base).collect();
    files.sort_by_key(|file| file.path);
    Ok(files)
}

/// Refuses a File that a Snapshot lacks, and one that would have to be two things: one that is
/// new at a path that the base has and nothing took away, or gone from one that the head has and
/// nothing came to.
fn refuse_unless_it_fits(
    opened: &Opened<'_>,
    change: &FileChange,
    by_path: &BTreeMap<&RepoPath, &FileChange>,
    used: &BTreeSet<&RepoPath>,
) -> Result<(), WorldError> {
    let path = change.path();
    let missing = |path: &RepoPath| WorldError::FileMissing(path.clone());
    let contradiction = |path: &RepoPath| WorldError::Contradiction(path.clone());
    let is_in_head = |path| opened.head.file(path).is_some();

    let old = change.base_path();
    if let Some(old) = old.filter(|old| opened.base.file(old).is_none()) {
        return Err(missing(old));
    }
    if *change.status() == FileStatus::Deleted {
        return match is_in_head(path) {
            true => Err(contradiction(path)),
            false => Ok(()),
        };
    }
    if !is_in_head(path) {
        return Err(missing(path));
    }
    if opened.base.file(path).is_some() && !used.contains(path) {
        return Err(contradiction(path));
    }
    match change.old_path() {
        Some(from) if is_in_head(from) && !by_path.contains_key(from) => Err(contradiction(from)),
        _ => Ok(()),
    }
}
