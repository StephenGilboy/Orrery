use std::collections::{BTreeMap, BTreeSet};

use super::{
    Block, BlockId, BlockState, Label, MapError, PackageState, Plate, PlateName, Scene, Sheet,
    Slot, SlotTable,
};
use crate::model::{Diff, FileChange, FileStatus, Package, PackageRoot, RepoPath, Snapshot};

// The grid of D-51.
const COLUMNS: u32 = 8;
const COLUMN: f64 = 160.0;
const ROW: f64 = 100.0;
const WIDTH: f64 = 140.0;
const DEPTH: f64 = 80.0;

/// How far a sheet reaches beyond the Blocks at its edge: half the gap between two (D-68).
const MARGIN: f64 = 10.0;

// How high the sheets lie (D-51).
const PACKAGES_AT: f64 = 400.0;
const FILES_AT: f64 = 200.0;
const FUNCTIONS_AT: f64 = 0.0;

// Weight is lines, on a scale per Plate (D-34).
const LINES_PER_UNIT_OF_PACKAGE: f64 = 250.0;
const LOWEST: f64 = 3.0;
const TALLEST: f64 = 120.0;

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
}

/// Lays out the Scene of a Pull request, and gives back the slot table with the Packages it did
/// not have yet.
///
/// A Package that is drawn and has a slot in the table is drawn there. Refuses a Snapshot of another
/// Commit than the Diff's, and a File of the Diff that its Snapshot lacks.
pub fn lay_out(change: &Change<'_>, slots: &SlotTable) -> Result<(Scene, SlotTable), MapError> {
    refuse_other_commits(change)?;
    refuse_missing_files(change)?;

    let drawn = drawn_packages(change);
    let ids = drawn.keys().map(|root| BlockId::package(root));
    let slots = slots.with(None, ids);
    let (packages, package_rows) = packages_plate(change, &drawn, &slots);

    let plate = |name, elevation| Plate {
        name,
        sheet: sheet(package_rows, elevation),
    };
    let scene = Scene {
        plates: vec![
            plate(PlateName::Packages, PACKAGES_AT),
            plate(PlateName::Files, FILES_AT),
            plate(PlateName::Functions, FUNCTIONS_AT),
        ],
        blocks: packages,
    };
    Ok((scene, slots))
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

fn refuse_missing_files(change: &Change<'_>) -> Result<(), MapError> {
    for file in change.diff.files() {
        let in_head = (*file.status() != FileStatus::Deleted).then_some(file.path());
        for (path, snapshot) in [(file.base_path(), change.base), (in_head, change.head)] {
            if let Some(path) = path
                && snapshot.file(path).is_none()
            {
                return Err(MapError::FileMissing(path.clone()));
            }
        }
    }
    Ok(())
}

/// The Package a File of the Diff is in: read from the head, or from the base if only the base
/// has the File (D-46).
fn package_of<'a>(change: &Change<'a>, file: &FileChange) -> &'a Package {
    let snapshot = match file.status() {
        FileStatus::Deleted => change.base,
        _ => change.head,
    };
    snapshot.packages().of(file.path())
}

type Drawn<'a> = BTreeMap<&'a PackageRoot, (&'a Package, PackageState)>;

/// Every Package of the head, and those only the base has in which the Diff changes a File.
fn drawn_packages<'a>(change: &Change<'a>) -> Drawn<'a> {
    let files = change.diff.files();
    let changed: BTreeSet<_> = files.iter().map(|f| package_of(change, f).root()).collect();
    let was_in = |path: &RepoPath| change.base.packages().of(path);
    let before = files.iter().filter_map(FileChange::base_path).map(was_in);

    let removed = before.map(|package| (package.root(), (package, PackageState::Removed)));
    let mut drawn: Drawn<'a> = removed.collect();
    // One that the head has too is not removed, and this takes its place.
    drawn.extend(change.head.packages().iter().map(|package| {
        let state = if changed.contains(package.root()) {
            PackageState::Changed
        } else {
            PackageState::Untouched
        };
        (package.root(), (package, state))
    }));
    drawn
}

/// The Blocks of the Packages, by slot, and how many rows they fill.
fn packages_plate(change: &Change<'_>, drawn: &Drawn<'_>, slots: &SlotTable) -> (Vec<Block>, u32) {
    let (in_base, in_head) = (lines_by_package(change.base), lines_by_package(change.head));
    let mut placed: Vec<(Slot, Block)> = Vec::new();
    for (root, (package, state)) in drawn {
        let id = BlockId::package(root);
        // The table was given a slot for each of them.
        let Some(slot) = slots.slot(None, &id) else {
            continue;
        };
        let lines = match state {
            PackageState::Removed => &in_base,
            PackageState::Changed | PackageState::Untouched => &in_head,
        };
        let lines = lines.get(root).copied().unwrap_or(0);
        let (x, y) = corner(slot);
        let block = Block {
            id,
            parent: None,
            plate: PlateName::Packages,
            x,
            y,
            width: WIDTH,
            depth: DEPTH,
            height: height(lines, LINES_PER_UNIT_OF_PACKAGE),
            label: Label::new(package.name(), package.name()),
            state: BlockState::Package(*state),
        };
        placed.push((slot, block));
    }
    placed.sort_by_key(|(slot, _)| *slot);
    let rows = placed.last().map_or(0, |(slot, _)| row(*slot) + 1);
    (placed.into_iter().map(|(_, block)| block).collect(), rows)
}

/// The Rust and TypeScript lines of each Package that has a File.
fn lines_by_package(snapshot: &Snapshot) -> BTreeMap<&PackageRoot, u64> {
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

fn height(lines: u64, lines_per_unit: f64) -> f64 {
    (lines as f64 / lines_per_unit).clamp(LOWEST, TALLEST)
}

fn row(slot: Slot) -> u32 {
    slot.get() / COLUMNS
}

/// Where the Block in a slot starts.
fn corner(slot: Slot) -> (f64, f64) {
    let column = slot.get() % COLUMNS;
    (f64::from(column) * COLUMN, f64::from(row(slot)) * ROW)
}

fn sheet(rows: u32, elevation: f64) -> Sheet {
    Sheet {
        x: -MARGIN,
        y: -MARGIN,
        width: f64::from(COLUMNS) * COLUMN,
        depth: f64::from(rows) * ROW,
        elevation,
    }
}
