//! The whole System in place: its groups of Packages, each at the slot it keeps, and their Files and Functions.
#![cfg(test)]

mod any_pull_request;
mod changed;
mod files;
mod folded;
mod functions;
mod ids;
mod refusals;
mod sides;
mod system;

use core_rules::change::kinds::KindRules;
use core_rules::map::{BlockId, Slot, SlotEntry, SlotTable};
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionId,
    FunctionLines, GroupId, Hunk, LineCount, LineRange, Package, PackageKind, PackageRoot,
    Packages, PullRequestId, QualifiedName, RepoPath, ShortName, Snapshot,
};
use core_rules::steps::{Steps, steps_of};
use core_rules::world::{Group, Opened, Place, World, WorldError, place_world};

/// A File of the root that every Commit here has, so that a Diff can have one.
const README: &str = "README.md";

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
    let files = files.iter().chain(&[(README, 1)]);
    let entry = |(at, lines): &(&str, u64)| {
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        FileEntry::new(path(at), blob, Content::Text, LineCount::new(*lines)).unwrap()
    };
    Snapshot::new(
        CommitId::new(&digit.to_string().repeat(40)).unwrap(),
        Packages::new(packages.iter().map(member).collect()).unwrap(),
        files.map(entry).collect(),
        vec![],
        vec![],
    )
    .unwrap()
}

/// The Snapshot with these Functions, by File, name and whether it is a test. They stand on lines
/// of their own, in this order.
fn having(snapshot: &Snapshot, functions: &[(&str, &str, bool)]) -> Snapshot {
    let function = |((at, name, is_test), line): (&(&str, &str, bool), u32)| Function {
        id: FunctionId {
            path: path(at),
            name: QualifiedName::new(name).unwrap(),
        },
        lines: FunctionLines::new(None, None, LineRange::new(line, line).ok()).unwrap(),
        is_test: *is_test,
    };
    Snapshot::new(
        snapshot.commit().clone(),
        snapshot.packages().clone(),
        snapshot.files().to_vec(),
        functions.iter().zip(1..).map(function).collect(),
        vec![],
    )
    .unwrap()
}

/// A Commit with Files of code in these Packages, each with one Function.
fn coded(digit: char, packages: &[(&str, &str)], files: &[&str]) -> Snapshot {
    let functions: Vec<_> = files.iter().map(|at| (*at, "f", false)).collect();
    let files: Vec<_> = files.iter().map(|at| (*at, 10_000)).collect();
    having(&snapshot(digit, packages, &files), &functions)
}

fn renamed(from: &str) -> FileStatus {
    FileStatus::Renamed { from: path(from) }
}

fn diff_of(base: &Snapshot, head: &Snapshot, changes: &[(&str, FileStatus)]) -> Diff {
    let ends = PullRequestId {
        base: base.commit().clone(),
        head: head.commit().clone(),
    };
    let change = |(at, status): &(&str, FileStatus)| {
        FileChange::new(path(at), status.clone(), Content::Text, vec![]).unwrap()
    };
    Diff::new(ends, changes.iter().map(change).collect(), vec![]).unwrap()
}

/// A Diff of this one File.
fn diff_with(base: &Snapshot, head: &Snapshot, change: FileChange) -> Diff {
    let ends = PullRequestId {
        base: base.commit().clone(),
        head: head.commit().clone(),
    };
    Diff::new(ends, vec![change], vec![]).unwrap()
}

/// A Hunk from this line on, with so many lines removed and added.
fn hunk(first: u32, removed: u32, added: u32) -> Hunk {
    let range = |count: u32| LineRange::new(first, first + count - 1);
    let side = |count: u32| (count > 0).then(|| range(count).unwrap());
    Hunk::new(side(removed), side(added)).unwrap()
}

/// A Pull request that changes one File, from its first line on.
fn with_a_hunk(
    base: Snapshot,
    head: Snapshot,
    (at, status): (&str, FileStatus),
    removed: u32,
    added: u32,
) -> PullRequest {
    let hunks = vec![hunk(1, removed, added)];
    let change = FileChange::new(path(at), status, Content::Text, hunks).unwrap();
    let diff = diff_with(&base, &head, change);
    PullRequest::of(base, head, diff)
}

/// A Pull request, with the Steps and the rules that the app makes.
#[derive(Debug)]
struct PullRequest {
    base: Snapshot,
    head: Snapshot,
    diff: Diff,
    steps: Steps,
    rules: KindRules,
}

impl PullRequest {
    /// Files change as a whole here, without Hunks.
    fn new(base: Snapshot, head: Snapshot, changes: &[(&str, FileStatus)]) -> Self {
        let diff = diff_of(&base, &head, changes);
        Self::of(base, head, diff)
    }

    fn of(base: Snapshot, head: Snapshot, diff: Diff) -> Self {
        let rules = KindRules::default();
        let steps = steps_of(&base, &head, &diff, &rules).unwrap();
        Self {
            base,
            head,
            diff,
            steps,
            rules,
        }
    }

    fn opened(&self) -> Opened<'_> {
        Opened {
            base: &self.base,
            head: &self.head,
            diff: &self.diff,
            steps: &self.steps,
            rules: &self.rules,
        }
    }

    fn world(&self) -> Result<World, WorldError> {
        place_world(&self.opened(), &SlotTable::default()).map(|(world, _)| world)
    }
}

/// The two Commits as a Pull request that changes nothing but the README.
fn read_me(base: Snapshot, head: Snapshot) -> PullRequest {
    PullRequest::new(base, head, &[(README, FileStatus::Modified)])
}

fn find<'a>(world: &'a World, id: &BlockId) -> &'a Group {
    let mut groups = world.groups.iter();
    groups.find(|group| group.thing.id == *id).unwrap()
}

/// Whether each of these numbers is near the one it is compared with.
fn assert_near(found: &[f64], expected: &[f64], what: &str) {
    let is_right = found
        .iter()
        .zip(expected)
        .all(|(one, other)| is_near(*one, *other));
    let is_right = is_right && found.len() == expected.len();
    assert!(is_right, "{what}: {found:?} is not {expected:?}");
}

/// Left, back, width and depth.
fn flat(place: Place) -> [f64; 4] {
    [place.x, place.y, place.width, place.depth]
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

/// The left, the back, the width, the depth and the height.
fn assert_place(place: Place, expected: [f64; 5], what: &str) {
    let found = [place.x, place.y, place.width, place.depth, place.height];
    assert_near(&found, &expected, what);
}
