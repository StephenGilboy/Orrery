use std::collections::{BTreeMap, BTreeSet};

use super::files::Contents;
use super::floor::{cube, times};
use super::pairs::pair_files;
use super::thing::together;
use super::{Group, Opened, Presence, Thing, World, WorldError};
use crate::map::{BlockId, SlotTable};
use crate::model::{Package, PackageGroup, PackageRoot, Snapshot, StepContents, group_packages};
use crate::steps::{Step, refuse_unless_whole};

/// The Files whose lines count for their Package.
const COUNTED: [&str; 5] = [".rs", ".ts", ".tsx", ".mts", ".cts"];

/// Puts the whole System of a Pull request in place, and gives back the slot table with the
/// groups that it did not have yet.
///
/// A group that has a slot under the System in the table stands there.
///
/// Refuses a Snapshot of another Commit than the Diff's, Steps that are not the whole Diff, a File
/// of the Diff that its Snapshot lacks, and a Diff that says that a File came or went which by the
/// Snapshots was there all along.
pub fn place_world(
    opened: &Opened<'_>,
    slots: &SlotTable,
) -> Result<(World, SlotTable), WorldError> {
    let Opened { base, head, .. } = *opened;
    refuse_other_commits(opened)?;
    let contents = opened.steps.as_slice().iter().map(Step::contents).cloned();
    refuse_unless_whole(opened.diff, &contents.collect::<Vec<StepContents>>())?;
    let mut contents = Contents::of(pair_files(opened)?);

    let groups = group_packages(base.packages(), head.packages());
    let system = BlockId::system();
    let ids = groups.iter().map(|group| BlockId::group(group.id()));
    let slots = slots.with(Some(system.clone()), ids);

    let (in_base, in_head) = (Side::of(base), Side::of(head));
    let mut drawn = Vec::new();
    for group in &groups {
        let id = BlockId::group(group.id());
        // The table was given a slot for each of them.
        let Some(slot) = slots.slot(Some(&system), &id) else {
            continue;
        };
        let presence = Presence::of(in_base.has(group), in_head.has(group));
        let lines = match presence {
            Presence::OnlyBase => in_base.lines(group),
            Presence::InBoth | Presence::OnlyHead => in_head.lines(group),
        };
        drawn.push((group, id, slot, presence, lines));
    }

    let times = drawn.iter().map(|(_, _, slot, ..)| times(*slot)).max();
    let most = drawn.iter().map(|(.., lines)| *lines).max();
    // At least one, so that a System without code has groups of no height but the lowest.
    let (times, most) = (times.unwrap_or(1), most.unwrap_or(0).max(1));
    let place = |(group, id, slot, presence, lines): (&PackageGroup, _, _, _, u64)| {
        let inside = contents.take(group);
        let (changed, steps) = together(inside.files.iter().map(|file| &file.thing));
        Group {
            thing: Thing {
                id,
                place: cube(slot, times, lines as f64 / most as f64),
                presence,
                changed,
                steps,
            },
            kind: group.kind(),
            name: group.name().to_owned(),
            left_out: inside.left_out,
            areas: inside.areas,
            files: inside.files,
        }
    };
    let groups: Vec<Group> = drawn.into_iter().map(place).collect();
    let (changed, steps) = together(groups.iter().map(|group| &group.thing));
    let world = World {
        changed,
        steps,
        groups,
    };
    Ok((world, slots))
}

fn refuse_other_commits(opened: &Opened<'_>) -> Result<(), WorldError> {
    let ends = opened.diff.pull_request();
    for (expected, snapshot) in [(&ends.base, opened.base), (&ends.head, opened.head)] {
        if expected != snapshot.commit() {
            return Err(WorldError::OtherCommit {
                expected: expected.clone(),
                found: snapshot.commit().clone(),
            });
        }
    }
    Ok(())
}

/// What one Commit has of the groups.
struct Side<'a> {
    packages: BTreeSet<&'a PackageRoot>,
    lines: BTreeMap<&'a PackageRoot, u64>,
}

impl<'a> Side<'a> {
    fn of(snapshot: &'a Snapshot) -> Self {
        Self {
            packages: snapshot.packages().iter().map(Package::root).collect(),
            lines: lines_by_package(snapshot),
        }
    }

    /// Whether it has a Package of the group.
    fn has(&self, group: &PackageGroup) -> bool {
        let mut packages = group.packages().iter();
        packages.any(|package| self.packages.contains(package.root()))
    }

    /// The Rust and TypeScript lines of the group.
    fn lines(&self, group: &PackageGroup) -> u64 {
        let packages = group.packages().iter();
        let lines = packages.filter_map(|package| self.lines.get(package.root()));
        lines.fold(0, |sum, lines| sum.saturating_add(*lines))
    }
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
