use std::collections::{BTreeMap, BTreeSet};

use super::grid::{Unplaced, fill, place, plates, rows};
use super::label;
use super::{
    Block, BlockId, BlockState, Kinds, Label, MapError, PackageState, PlateName, Scene, SlotTable,
};
use crate::model::{
    Diff, FileChange, FileEntry, FileStatus, Function, FunctionChange, FunctionEdit, FunctionId,
    Kind, Package, PackageRoot, QualifiedName, RepoPath, Snapshot,
};

/// The Files whose lines count for their Package.
const COUNTED: [&str; 5] = [".rs", ".ts", ".tsx", ".mts", ".cts"];

/// What a Scene is drawn from: one Pull request.
#[derive(Clone, Copy)]
pub struct Change<'a> {
    /// The Snapshot of the Commit it starts from.
    pub base: &'a Snapshot,
    /// The Snapshot of the Commit it ends with.
    pub head: &'a Snapshot,
    /// What differs between the two.
    pub diff: &'a Diff,
    /// What happened to each Function, in any order.
    pub functions: &'a [FunctionChange],
    /// Gives the Kind of a File from its path in the head, or in the base if it is deleted.
    pub kind_of: &'a dyn Fn(&RepoPath) -> Kind,
}

impl<'a> Change<'a> {
    /// The Snapshot a File of the Diff is drawn from: the base's if only the base has it.
    fn side_of(&self, file: &FileChange) -> &'a Snapshot {
        match file.status() {
            FileStatus::Deleted => self.base,
            _ => self.head,
        }
    }

    /// The Package a File of the Diff is in (D-46).
    fn package_of(&self, file: &FileChange) -> &'a Package {
        self.side_of(file).packages().of(file.path())
    }
}

/// Lays out the Scene of a Pull request, and gives back the slot table with the Packages it did
/// not have yet.
///
/// A Package that is drawn and has a slot in the table is drawn there.
///
/// Refuses a Snapshot of another Commit than the Diff's, a File of the Diff that its Snapshot
/// lacks, a Function change whose Function or File is not there, and two for one Function.
pub fn lay_out(change: &Change<'_>, slots: &SlotTable) -> Result<(Scene, SlotTable), MapError> {
    refuse_other_commits(change)?;

    let drawn = drawn_packages(change);
    let ids = drawn.keys().map(|root| BlockId::package(root));
    let slots = slots.with(None, ids);
    let (mut blocks, package_rows) = packages_plate(change, &drawn, &slots);

    let files = files_in_order(change, &slots)?;
    let functions = functions_in_order(change, &files)?;
    let files = files
        .into_iter()
        .map(|(file, lines)| draw_file(change, file, lines));
    let (files, file_rows) = fill(PlateName::Files, files.collect());
    let (functions, function_rows) = fill(PlateName::Functions, functions);
    blocks.extend(files);
    blocks.extend(functions);

    let plates = plates(package_rows, file_rows, function_rows);
    Ok((Scene { plates, blocks }, slots))
}

fn refuse_other_commits(change: &Change<'_>) -> Result<(), MapError> {
    let ends = change.diff.pull_request();
    for (expected, snapshot) in [(&ends.base, change.base), (&ends.head, change.head)] {
        if expected != snapshot.commit() {
            return Err(MapError::OtherCommit {
                expected: expected.clone(),
                found: snapshot.commit().clone(),
            });
        }
    }
    Ok(())
}

type Drawn<'a> = BTreeMap<&'a PackageRoot, (&'a Package, PackageState)>;

/// Every Package of the head, and those only the base has in which the Diff changes a File.
fn drawn_packages<'a>(change: &Change<'a>) -> Drawn<'a> {
    // A File has one Kind, also in a Package it was renamed out of (D-76).
    let (mut now, mut before) = (BTreeMap::new(), BTreeMap::new());
    for file in change.diff.files() {
        let kind = (change.kind_of)(file.path());
        add(&mut now, change.package_of(file), kind);
        if let Some(path) = file.base_path() {
            add(&mut before, change.base.packages().of(path), kind);
        }
    }

    let removed = before
        .into_iter()
        .map(|(root, (package, kinds))| (root, (package, PackageState::Removed(kinds))));
    let mut drawn: Drawn<'a> = removed.collect();
    // One that the head has too is not removed, and this takes its place.
    drawn.extend(change.head.packages().iter().map(|package| {
        let state = match now.get(package.root()) {
            Some((_, kinds)) => PackageState::Changed(*kinds),
            None => PackageState::Untouched,
        };
        (package.root(), (package, state))
    }));
    drawn
}

/// Adds the Kind of a File to those of the Package it is in.
fn add<'a>(
    to: &mut BTreeMap<&'a PackageRoot, (&'a Package, Kinds)>,
    package: &'a Package,
    kind: Kind,
) {
    let its = to.entry(package.root());
    let (_, kinds) = its.or_insert_with(|| (package, Kinds::of(kind)));
    *kinds = kinds.with(kind);
}

/// The Blocks of the Packages, by slot, and how many rows they fill.
fn packages_plate(change: &Change<'_>, drawn: &Drawn<'_>, slots: &SlotTable) -> (Vec<Block>, u32) {
    let (in_base, in_head) = (lines_by_package(change.base), lines_by_package(change.head));
    let labels = label::of_packages(drawn.values().map(|(package, _)| *package));
    let mut placed = BTreeMap::new();
    for ((root, (_, state)), label) in drawn.iter().zip(labels) {
        let id = BlockId::package(root);
        // The table was given a slot for each of them.
        let Some(slot) = slots.slot(None, &id) else {
            continue;
        };
        let lines = match state {
            PackageState::Removed(_) => &in_base,
            PackageState::Changed(_) | PackageState::Untouched => &in_head,
        };
        let package = Unplaced {
            id,
            parent: None,
            lines: lines.get(root).copied().unwrap_or(0),
            label,
            state: BlockState::Package(*state),
        };
        placed.insert(slot, place(PlateName::Packages, slot, package));
    }
    let rows = rows(PlateName::Packages, placed.keys().last());
    (placed.into_values().collect(), rows)
}

/// The Rust and TypeScript lines of each Package that has a File.
pub(crate) fn lines_by_package(snapshot: &Snapshot) -> BTreeMap<&PackageRoot, u64> {
    let mut lines = BTreeMap::new();
    for file in snapshot.files() {
        let counts = |ending: &&str| file.path().as_str().ends_with(ending);
        if COUNTED.iter().any(counts) {
            let package = snapshot.packages().of(file.path());
            let sum: &mut u64 = lines.entry(package.root()).or_default();
            *sum = sum.saturating_add(file.lines().get());
        }
    }
    lines
}

/// The Files of the Diff with their line counts, by the slot of their Package and then by path.
fn files_in_order<'a>(
    change: &Change<'a>,
    slots: &SlotTable,
) -> Result<Vec<(&'a FileChange, u64)>, MapError> {
    let mut files = Vec::new();
    for file in change.diff.files() {
        if let Some(path) = file.base_path() {
            entry(change.base, path)?;
        }
        let lines = entry(change.side_of(file), file.path())?.lines();
        files.push((file, lines.get()));
    }
    // The Diff has them by path, and this keeps that order within a Package.
    files.sort_by_key(|(file, _)| {
        let package = BlockId::package(change.package_of(file).root());
        slots.slot(None, &package)
    });
    Ok(files)
}

fn entry<'a>(snapshot: &'a Snapshot, path: &RepoPath) -> Result<&'a FileEntry, MapError> {
    let missing = || MapError::FileMissing(path.clone());
    snapshot.file(path).ok_or_else(missing)
}

fn draw_file(change: &Change<'_>, file: &FileChange, lines: u64) -> Unplaced {
    let path = file.path().as_str();
    Unplaced {
        id: BlockId::file(file.path()),
        parent: Some(BlockId::package(change.package_of(file).root())),
        lines,
        label: Label::new(
            PlateName::Files,
            path.rsplit('/').next().unwrap_or(path),
            path,
        ),
        state: BlockState::File {
            kind: (change.kind_of)(file.path()),
            is_removed: *file.status() == FileStatus::Deleted,
        },
    }
}

/// The Functions that changed, by the place of their File, then by first line, then by name.
fn functions_in_order(
    change: &Change<'_>,
    files: &[(&FileChange, u64)],
) -> Result<Vec<Unplaced>, MapError> {
    // A Function has the path its File has in its own Commit.
    let (mut in_base, mut in_head) = (BTreeMap::new(), BTreeMap::new());
    for (place, (file, _)) in files.iter().enumerate() {
        in_base.extend(file.base_path().map(|path| (path, (place, *file))));
        in_head.insert(file.path(), (place, *file));
    }

    let mut ids = BTreeSet::new();
    let mut functions = Vec::new();
    for edited in change.functions {
        let id = edited.id();
        let (snapshot, by_path) = match edited.edit() {
            FunctionEdit::Removed => (change.base, &in_base),
            _ => (change.head, &in_head),
        };
        let Some((place, file)) = by_path.get(&id.path) else {
            return Err(MapError::FunctionOutsideDiff(id.clone()));
        };
        let lines = find(snapshot, id)?.lines;
        let (first, last) = (lines.first(), lines.last());
        let block = BlockId::function(file.path(), &id.name);
        if !ids.insert(block.clone()) {
            return Err(MapError::FunctionTwice(id.clone()));
        }
        let is_in_tests = (change.kind_of)(file.path()) == Kind::Tests;
        let function = Unplaced {
            id: block,
            parent: Some(BlockId::file(file.path())),
            lines: u64::from(last.get() - first.get()) + 1,
            label: Label::new(PlateName::Functions, last_part(&id.name), id.name.as_str()),
            state: BlockState::Function {
                edit: edited.edit(),
                is_test: edited.is_test() || is_in_tests,
            },
        };
        functions.push(((*place, first, &id.name), function));
    }
    functions.sort_by_key(|(place, _)| *place);
    Ok(functions
        .into_iter()
        .map(|(_, function)| function)
        .collect())
}

fn find<'a>(snapshot: &'a Snapshot, id: &FunctionId) -> Result<&'a Function, MapError> {
    let mut in_file = snapshot.functions_in(&id.path).iter();
    in_file
        .find(|function| function.id == *id)
        .ok_or_else(|| MapError::FunctionMissing(id.clone()))
}

/// What follows the last `::` of a Rust name or the last `.` of a TypeScript one, or the whole
/// name if nothing does.
fn last_part(name: &QualifiedName) -> &str {
    let whole = name.as_str();
    let rest = whole.rsplit("::").next().unwrap_or(whole);
    match rest.rsplit('.').next() {
        Some(part) if !part.is_empty() => part,
        _ => whole,
    }
}
