//! What holds for any two Snapshots and the Diff between them.

use std::collections::BTreeSet;

use super::*;
use core_rules::map::BlockId;
use core_rules::model::{Hunk, Kind, group_packages};
use core_rules::world::{Presence, Rectangle};
use proptest::prelude::*;

/// Where a File can be. Some are in no Package, and one Package is in another.
const FOLDERS: [&str; 9] = [
    "workers/a",
    "workers/b",
    "workers/b/inner",
    "lib/a",
    "lib/b",
    "lib/c",
    "lib/d",
    "tools",
    "lib/a/test",
];
/// The Packages there can be, each in one Commit or both.
const PACKAGES: [(&str, &str); 7] = [
    ("workers/a", "a"),
    ("workers/b", "b"),
    ("workers/b/inner", "b-core"),
    ("lib/a", "a-core"),
    ("lib/b", "b-wasm"),
    ("lib/c", "c"),
    ("lib/d", "d-core"),
];
const LINES: u32 = 40;

#[derive(Debug, Clone)]
struct AFile {
    folder: usize,
    from: usize,
    ending: usize,
    /// What the Diff says of it, or that it doesn't have it.
    status: u8,
    /// The first line of its Hunk, and how many it has on each side.
    hunk: (u32, u32, u32),
    /// Its Functions in each Commit: name, first line, length, and whether it is a test.
    functions: [Vec<(u8, u32, u32, bool)>; 2],
}

fn a_file() -> impl Strategy<Value = AFile> {
    let function = || (0..6_u8, 1..LINES, 0..6_u32, prop::bool::weighted(0.4));
    let functions = || prop::collection::vec(function(), 0..5);
    (
        0..FOLDERS.len(),
        0..FOLDERS.len(),
        0..3_usize,
        0..9_u8,
        (1..20_u32, 0..9_u32, 0..9_u32),
        [functions(), functions()],
    )
        .prop_map(|(folder, from, ending, status, hunk, functions)| AFile {
            folder,
            from,
            ending,
            status,
            hunk,
            functions,
        })
}

fn range(first: u32, count: u32) -> Option<LineRange> {
    LineRange::new(first, (first + count).checked_sub(1)?).ok()
}

/// A Commit made of the Files and Functions of one side.
fn commit(
    digit: char,
    packages: &[u8],
    side: u8,
    files: &[String],
    functions: Vec<Function>,
) -> Snapshot {
    let rows = PACKAGES.iter().zip(packages);
    let rows: Vec<_> = rows
        .filter(|(_, on)| *on & side != 0)
        .map(|(row, _)| *row)
        .collect();
    let files: Vec<_> = files
        .iter()
        .map(|at| (at.as_str(), u64::from(LINES) * 2))
        .collect();
    let empty = snapshot(digit, &rows, &files);
    Snapshot::new(
        empty.commit().clone(),
        empty.packages().clone(),
        empty.files().to_vec(),
        functions,
        vec![],
    )
    .unwrap()
}

pub(super) fn any_pull_request() -> impl Strategy<Value = PullRequest> {
    let packages = prop::collection::vec(1..4_u8, PACKAGES.len());
    (packages, prop::collection::vec(a_file(), 0..60)).prop_map(|(packages, files)| {
        let mut paths = [vec![], vec![]];
        let mut functions = [vec![], vec![]];
        let mut changes = vec![
            FileChange::new(path(README), FileStatus::Modified, Content::Text, vec![]).unwrap(),
        ];
        for (n, file) in files.iter().enumerate() {
            let at = format!(
                "{}/{n}{}",
                FOLDERS[file.folder],
                [".rs", ".test.ts", ".md"][file.ending]
            );
            let old = match file.status {
                3 | 4 => format!("{}/was{n}.rs", FOLDERS[file.from]),
                _ => at.clone(),
            };
            let (first, removed, added) = file.hunk;
            let status = match file.status {
                0 => Some((FileStatus::Added, [None, range(1, 2 * LINES)])),
                1 => Some((FileStatus::Deleted, [range(1, 2 * LINES), None])),
                2 => Some((
                    FileStatus::Modified,
                    [range(first, removed), range(first, added)],
                )),
                3 => Some((renamed(&old), [range(first, removed), range(first, added)])),
                4 => Some((renamed(&old), [None, None])),
                _ => None,
            };
            let sides = match file.status {
                0 | 5 => [false, true],
                1 | 6 => [true, false],
                _ => [true, true],
            };
            if let Some((status, [old, new])) = status {
                let hunks = Hunk::new(old, new).into_iter().collect();
                changes.push(FileChange::new(path(&at), status, Content::Text, hunks).unwrap());
            }
            for (side, at) in [(0, &old), (1, &at)] {
                if !sides[side] {
                    continue;
                }
                paths[side].push(at.clone());
                let mut names = BTreeSet::new();
                for (name, first, length, is_test) in &file.functions[side] {
                    if names.insert(name) {
                        functions[side].push(Function {
                            id: FunctionId {
                                path: path(at),
                                name: QualifiedName::new(&format!("f{name}")).unwrap(),
                            },
                            lines: FunctionLines::new(None, None, range(*first, length + 1))
                                .unwrap(),
                            is_test: *is_test,
                        });
                    }
                }
            }
        }
        let [in_base, in_head] = functions;
        let base = commit('b', &packages, 1, &paths[0], in_base);
        let head = commit('e', &packages, 2, &paths[1], in_head);
        let ends = PullRequestId {
            base: base.commit().clone(),
            head: head.commit().clone(),
        };
        PullRequest::of(base, head, Diff::new(ends, changes, vec![]).unwrap())
    })
}

/// Left, back, right and front.
type Edges = [f64; 4];

fn edges(place: Place) -> Edges {
    [
        place.x,
        place.y,
        place.x + place.width,
        place.y + place.depth,
    ]
}

fn edges_of(on: Rectangle) -> Edges {
    [on.x, on.y, on.x + on.width, on.y + on.depth]
}

const FLOOR: Edges = [0.0, 0.0, 100.0, 60.0];
/// What rounding may do to an edge.
const SLACK: f64 = 1e-9;

fn is_within(inner: Edges, outer: Edges) -> bool {
    let [left, back, right, front] = inner;
    let is_a_size = left < right && back < front;
    is_a_size
        && left >= outer[0] - SLACK
        && back >= outer[1] - SLACK
        && right <= outer[2] + SLACK
        && front <= outer[3] + SLACK
}

fn overlap(one: Edges, other: Edges) -> bool {
    one[0] < other[2] - SLACK
        && other[0] < one[2] - SLACK
        && one[1] < other[3] - SLACK
        && other[1] < one[3] - SLACK
}

fn assert_apart(on: Edges, things: &[Edges]) {
    for (at, thing) in things.iter().enumerate() {
        assert!(is_within(*thing, on), "{thing:?} reaches past {on:?}");
        for other in &things[..at] {
            assert!(!overlap(*thing, *other), "{thing:?} is on {other:?}");
        }
    }
}

/// A File as this test works it out, one by one: its path, who has it, its group, whether it is
/// drawn, and whether it is one of tests.
struct Expected {
    path: RepoPath,
    presence: Presence,
    group: BlockId,
    is_drawn: bool,
    is_of_tests: bool,
}

fn expected(of: &PullRequest) -> Vec<Expected> {
    let (base, head) = (&of.base, &of.head);
    let change = |at: &RepoPath| of.diff.files().iter().find(|change| change.path() == at);
    let mut pairs: Vec<(Option<RepoPath>, Option<RepoPath>)> = vec![];
    for file in head.files() {
        let at = file.path().clone();
        let old = match change(&at) {
            Some(change) => change.base_path().cloned(),
            None => base.file(&at).map(|_| at.clone()),
        };
        pairs.push((old, Some(at)));
    }
    for file in base.files() {
        let at = Some(file.path().clone());
        if pairs.iter().all(|(old, _)| *old != at) {
            pairs.push((at, None));
        }
    }

    let groups = group_packages(base.packages(), head.packages());
    let row = |(old, new): (Option<RepoPath>, Option<RepoPath>)| {
        let presence = match (&old, &new) {
            (Some(_), Some(_)) => Presence::InBoth,
            (Some(_), None) => Presence::OnlyBase,
            _ => Presence::OnlyHead,
        };
        let side = if new.is_some() { head } else { base };
        let at = new.clone().or(old.clone()).unwrap();
        let folder = side.packages().of(&at).root();
        let group = groups
            .iter()
            .find(|group| group.packages().iter().any(|p| p.root() == folder));
        let of_side = |side: &Snapshot, at: &Option<RepoPath>| -> Vec<Function> {
            let functions = side.functions().iter();
            functions
                .filter(|f| Some(&f.id.path) == at.as_ref())
                .cloned()
                .collect()
        };
        let functions = [of_side(base, &old), of_side(head, &new)].concat();
        let is_test_file = of.rules.kind_of(&at) == Kind::Tests;
        let has_code = !is_test_file && functions.iter().any(|f| !f.is_test);
        Expected {
            presence,
            group: BlockId::group(group.unwrap().id()),
            is_drawn: has_code || change(&at).is_some(),
            is_of_tests: is_test_file || !functions.is_empty(),
            path: at,
        }
    };
    pairs.into_iter().map(row).collect()
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

    #[test]
    fn nothing_overlaps_or_reaches_past_its_floor(
        pull_request in any_pull_request(),
        kept in prop::collection::btree_set(0..70_u32, 4),
    ) {
        // Four of the groups have a slot already, some of them past 14 or 59.
        let kept = ["a", "b", "c", "d"].map(named).into_iter().zip(kept);
        let slots = table(Some(BlockId::system()), kept);
        let (world, _) = place_world(&pull_request.opened(), &slots).unwrap();
        let cubes: Vec<_> = world.groups.iter().map(|group| edges(group.thing.place)).collect();
        assert_apart(FLOOR, &cubes);
        for group in &world.groups {
            let areas: Vec<_> = group.areas.iter().map(|area| edges_of(area.rectangle)).collect();
            assert_apart(FLOOR, &areas);
            let files: Vec<_> = group.files.iter().map(|file| edges(file.thing.place)).collect();
            assert_apart(FLOOR, &files);
        }
    }

    #[test]
    fn every_file_is_drawn_once_in_its_group_or_counted_once(pull_request in any_pull_request()) {
        let world = pull_request.world().unwrap();
        let expected = expected(&pull_request);
        let ids: BTreeSet<_> = world.groups.iter().map(|group| &group.thing.id).collect();
        prop_assert_eq!(ids.len(), world.groups.len());
        for group in &world.groups {
            let here = || expected.iter().filter(|file| file.group == group.thing.id);
            let mut drawn: Vec<_> = here().filter(|file| file.is_drawn).map(|file| (&file.path, file.presence)).collect();
            let mut found: Vec<_> = group.files.iter().map(|file| (&file.path, file.thing.presence)).collect();
            drawn.sort_by_key(|(at, _)| *at);
            found.sort_by_key(|(at, _)| *at);
            prop_assert_eq!(found, drawn);
            let (of_tests, others): (Vec<_>, Vec<_>) = here().filter(|file| !file.is_drawn).partition(|file| file.is_of_tests);
            prop_assert_eq!(group.left_out.tests, of_tests.len());
            prop_assert_eq!(group.left_out.without_functions, others.len());
        }
    }

    #[test]
    fn a_file_stands_on_the_area_of_its_package(pull_request in any_pull_request()) {
        let world = pull_request.world().unwrap();
        for group in world.groups.iter().filter(|group| !group.areas.is_empty()) {
            for file in &group.files {
                let side = match file.thing.presence {
                    Presence::OnlyBase => &pull_request.base,
                    _ => &pull_request.head,
                };
                let folder = side.packages().of(&file.path).root();
                let area = group.areas.iter().find(|area| area.package == *folder).unwrap();
                prop_assert!(is_within(edges(file.thing.place), edges_of(area.rectangle)));
            }
        }
    }
}
