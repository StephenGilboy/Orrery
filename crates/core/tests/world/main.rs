//! The whole System in place: its groups of Packages, each at the slot it keeps.
#![cfg(test)]

mod ids;
mod system;

use core_rules::map::{BlockId, Slot, SlotEntry, SlotTable};
use core_rules::model::{
    BlobId, CommitId, Content, FileEntry, GroupId, LineCount, Package, PackageKind, PackageRoot,
    Packages, RepoPath, ShortName, Snapshot,
};

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

/// The id of the Application or Library with this short name.
fn named(short: &str) -> BlockId {
    BlockId::group(&GroupId::Named(ShortName::new(short).unwrap()))
}

fn package_id(folder: &str) -> BlockId {
    BlockId::package(&PackageRoot::try_from(folder.to_owned()).unwrap())
}

/// A Commit of npm Packages, by folder and name, and of Files, by path and line count.
fn snapshot(digit: char, packages: &[(&str, &str)], files: &[(&str, u64)]) -> Snapshot {
    let member =
        |(folder, name): &(&str, &str)| Package::new(path(folder), name, PackageKind::Npm).unwrap();
    let entry = |(at, lines): &(&str, u64)| {
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        FileEntry::new(path(at), blob, Content::Text, LineCount::new(*lines)).unwrap()
    };
    Snapshot::new(
        CommitId::new(&digit.to_string().repeat(40)).unwrap(),
        Packages::new(packages.iter().map(member).collect()).unwrap(),
        files.iter().map(entry).collect(),
        vec![],
        vec![],
    )
    .unwrap()
}

/// A table with these under one parent.
fn table(parent: Option<BlockId>, children: impl IntoIterator<Item = (BlockId, u32)>) -> SlotTable {
    let entry = |(child, slot)| SlotEntry {
        parent: parent.clone(),
        child,
        slot: Slot::new(slot),
    };
    SlotTable::new(children.into_iter().map(entry).collect()).unwrap()
}

/// Whether two lengths are the same but for what rounding does to them.
fn is_near(one: f64, other: f64) -> bool {
    (one - other).abs() <= 1e-9 * one.abs().max(1.0)
}
