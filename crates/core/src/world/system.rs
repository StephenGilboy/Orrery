use std::collections::{BTreeMap, BTreeSet};

use super::floor::{cube, times};
use super::{Group, Presence, Thing, World};
use crate::map::{BlockId, SlotTable, lines_by_package};
use crate::model::{Package, PackageGroup, PackageRoot, Snapshot, group_packages};

/// Puts the whole System of two Commits in place, and gives back the slot table with the groups
/// that it did not have yet.
///
/// A group that has a slot under the System in the table stands there.
pub fn place_world(base: &Snapshot, head: &Snapshot, slots: &SlotTable) -> (World, SlotTable) {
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
    let place = |(group, id, slot, presence, lines): (&PackageGroup, _, _, _, u64)| Group {
        thing: Thing {
            id,
            place: cube(slot, times, lines as f64 / most as f64),
            presence,
        },
        kind: group.kind(),
        name: group.name().to_owned(),
    };
    let world = World {
        groups: drawn.into_iter().map(place).collect(),
    };
    (world, slots)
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
