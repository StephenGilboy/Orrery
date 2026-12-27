use std::collections::{BTreeMap, BTreeSet};

use super::floor::{Rectangle, areas, cube, file_places, times};
use super::pairs::{LeftOutAs, PairedFile, pair_files};
use super::{Area, File, Group, LeftOut, Opened, Presence, Thing, World, WorldError};
use crate::map::{BlockId, SlotTable, lines_by_package};
use crate::model::{Package, PackageGroup, PackageRoot, Snapshot, StepContents, group_packages};
use crate::steps::{Step, refuse_unless_whole};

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
        let thing = Thing {
            id,
            place: cube(slot, times, lines as f64 / most as f64),
            presence,
        };
        contents.open(group, thing)
    };
    let world = World {
        groups: drawn.into_iter().map(place).collect(),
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

/// The Files of each Package: those that are drawn, by path, and how many are not.
struct Contents<'a>(BTreeMap<&'a PackageRoot, (Vec<PairedFile<'a>>, LeftOut)>);

impl<'a> Contents<'a> {
    fn of(files: Vec<PairedFile<'a>>) -> Self {
        let mut by_package: BTreeMap<_, (Vec<_>, LeftOut)> = BTreeMap::new();
        for file in files {
            let (drawn, left_out) = by_package.entry(file.package).or_default();
            match file.left_out() {
                None => drawn.push(file),
                Some(LeftOutAs::Tests) => left_out.tests += 1,
                Some(LeftOutAs::WithoutFunctions) => left_out.without_functions += 1,
            }
        }
        Self(by_package)
    }

    /// The group with its Files on its floor, which are taken out of here.
    fn open(&mut self, group: &PackageGroup, thing: Thing) -> Group {
        let packages = group.packages().iter();
        let (mut drawn, mut left_out) = (Vec::new(), LeftOut::default());
        for package in packages {
            let (files, not_drawn) = self.0.remove(package.root()).unwrap_or_default();
            left_out.tests += not_drawn.tests;
            left_out.without_functions += not_drawn.without_functions;
            drawn.push((package, files));
        }

        let counts: Vec<usize> = drawn.iter().map(|(_, files)| files.len()).collect();
        let (mut its_areas, mut its_files) = (Vec::new(), Vec::new());
        for ((package, files), room) in drawn.into_iter().zip(areas(&counts)) {
            its_areas.extend(room.area.map(|rectangle| area(package, rectangle)));
            let places = file_places(files.len(), room.files);
            its_files.extend(files.iter().zip(places).map(|(file, place)| File {
                thing: Thing {
                    id: BlockId::file(file.path),
                    place,
                    presence: file.presence,
                },
                path: file.path.clone(),
                kind: file.kind,
            }));
        }
        Group {
            thing,
            kind: group.kind(),
            name: group.name().to_owned(),
            left_out,
            areas: its_areas,
            files: its_files,
        }
    }
}

fn area(package: &Package, rectangle: Rectangle) -> Area {
    Area {
        package: package.root().clone(),
        name: package.name().to_owned(),
        rectangle,
    }
}
