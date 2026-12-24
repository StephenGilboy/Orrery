//! Where every Block of the Scene sits, what it is called and what it belongs to.
#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};

use core_rules::map::{
    Block, BlockId, BlockState, Change, Kinds, Label, MapError, PackageState, Plate, PlateName,
    Scene, Sheet, Slot, SlotEntry, SlotTable, lay_out,
};
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionChange,
    FunctionEdit, FunctionId, FunctionLines, Kind, LineCount, LineRange, Package, PackageKind,
    PackageRoot, Packages, PullRequestId, QualifiedName, RepoPath, Snapshot,
};
use proptest::prelude::*;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

/// The id of the Package in a folder, or of the root for an empty text.
fn package_id(folder: &str) -> BlockId {
    BlockId::package(&PackageRoot::try_from(folder.to_owned()).unwrap())
}

fn file_id(at: &str) -> BlockId {
    BlockId::file(&path(at))
}

fn function_id(at: &str, name: &str) -> BlockId {
    BlockId::function(&path(at), &QualifiedName::new(name).unwrap())
}

fn entry(parent: Option<BlockId>, child: BlockId, slot: u32) -> SlotEntry {
    SlotEntry {
        parent,
        child,
        slot: Slot::new(slot),
    }
}

/// A table of Packages, each with its slot.
fn slots(of: &[(&str, u32)]) -> SlotTable {
    let entries = of
        .iter()
        .map(|(folder, slot)| entry(None, package_id(folder), *slot));
    SlotTable::new(entries.collect()).unwrap()
}

fn commit(digit: char) -> CommitId {
    CommitId::new(&digit.to_string().repeat(40)).unwrap()
}

/// A Snapshot of Packages, by folder and name, and Files, by path and line count.
fn snapshot(digit: char, packages: &[(&str, &str)], files: &[(&str, u64)]) -> Snapshot {
    let member = |(folder, name): &(&str, &str)| {
        Package::new(path(folder), name, PackageKind::Crate).unwrap()
    };
    let entry = |(at, lines): &(&str, u64)| {
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        FileEntry::new(path(at), blob, Content::Text, LineCount::new(*lines)).unwrap()
    };
    Snapshot::new(
        commit(digit),
        Packages::new(packages.iter().map(member).collect()).unwrap(),
        files.iter().map(entry).collect(),
        vec![],
        vec![],
    )
    .unwrap()
}

fn base(packages: &[(&str, &str)], files: &[(&str, u64)]) -> Snapshot {
    snapshot('a', packages, files)
}

fn head(packages: &[(&str, &str)], files: &[(&str, u64)]) -> Snapshot {
    snapshot('b', packages, files)
}

fn renamed(from: &str) -> FileStatus {
    FileStatus::Renamed { from: path(from) }
}

/// A Diff between those two Commits.
fn diff(files: Vec<(&str, FileStatus)>) -> Diff {
    let pull_request = PullRequestId {
        base: commit('a'),
        head: commit('b'),
    };
    let change = |(at, status)| FileChange::new(path(at), status, Content::Text, vec![]).unwrap();
    Diff::new(
        pull_request,
        files.into_iter().map(change).collect(),
        vec![],
    )
    .unwrap()
}

fn function_in(at: &str, name: &str) -> FunctionId {
    FunctionId {
        path: path(at),
        name: QualifiedName::new(name).unwrap(),
    }
}

/// The Snapshot with these Functions, by File, name, first and last line.
fn having(snapshot: &Snapshot, functions: &[(&str, &str, u32, u32)]) -> Snapshot {
    let function = |(at, name, first, last): &(&str, &str, u32, u32)| Function {
        id: function_in(at, name),
        lines: FunctionLines::new(None, None, LineRange::new(*first, *last).ok()).unwrap(),
        is_test: false,
    };
    with_functions(snapshot, functions.iter().map(function).collect())
}

fn with_functions(snapshot: &Snapshot, functions: Vec<Function>) -> Snapshot {
    Snapshot::new(
        snapshot.commit().clone(),
        snapshot.packages().clone(),
        snapshot.files().to_vec(),
        functions,
        vec![],
    )
    .unwrap()
}

/// What happened to a Function, by its File and name.
fn edited(at: &str, name: &str, edit: FunctionEdit) -> FunctionChange {
    edited_test(at, name, edit, false)
}

fn edited_test(at: &str, name: &str, edit: FunctionEdit, is_test: bool) -> FunctionChange {
    let lines = |on| LineCount::new(u64::from(on));
    let (added, removed) = (edit != FunctionEdit::Removed, edit != FunctionEdit::Added);
    FunctionChange::new(
        function_in(at, name),
        edit,
        is_test,
        lines(added),
        lines(removed),
    )
    .unwrap()
}

/// Rules of its own, so that a Kind can only come from here.
fn kind_of(file: &RepoPath) -> Kind {
    match file.as_str() {
        at if at.ends_with("_test.rs") => Kind::Tests,
        at if at.ends_with(".md") => Kind::PaperTrail,
        _ => Kind::Code,
    }
}

/// A Pull request without Function changes.
fn change<'a>(base: &'a Snapshot, head: &'a Snapshot, diff: &'a Diff) -> Change<'a> {
    Change {
        base,
        head,
        diff,
        functions: &[],
        kind_of: &kind_of,
    }
}

/// The Scene of a Pull request on an empty slot table.
fn scene(base: &Snapshot, head: &Snapshot, diff: &Diff) -> Result<Scene, MapError> {
    scene_with(base, head, diff, &[])
}

fn scene_with(
    base: &Snapshot,
    head: &Snapshot,
    diff: &Diff,
    functions: &[FunctionChange],
) -> Result<Scene, MapError> {
    let change = Change {
        functions,
        ..change(base, head, diff)
    };
    lay_out(&change, &SlotTable::default()).map(|(scene, _)| scene)
}

/// The Blocks of one Plate.
fn on(scene: &Scene, plate: PlateName) -> Vec<Block> {
    let blocks = scene.blocks.iter().filter(|block| block.plate == plate);
    blocks.cloned().collect()
}

/// The ids of the Blocks of one Plate, in their order.
fn ids_on(scene: &Scene, plate: PlateName) -> Vec<String> {
    on(scene, plate)
        .iter()
        .map(|block| block.id.to_string())
        .collect()
}

/// The tangent of 50 degrees.
const STEEPNESS: f64 = 1.191_753_592_594_21;

fn sheet(depth: f64, elevation: f64) -> Sheet {
    Sheet {
        x: -10.0,
        y: -10.0,
        width: 800.0,
        depth,
        elevation,
    }
}

/// Three sheets of these depths, each above the next by its own depth on a slope of 50 degrees
/// and 70 more.
fn plates(depths: [f64; 3]) -> Vec<Plate> {
    let [packages, files, functions] = depths;
    let above_functions = files * STEEPNESS + 70.0;
    let above_files = above_functions + (packages * STEEPNESS + 70.0);
    vec![
        Plate {
            name: PlateName::Packages,
            sheet: sheet(packages, above_files),
        },
        Plate {
            name: PlateName::Files,
            sheet: sheet(files, above_functions),
        },
        Plate {
            name: PlateName::Functions,
            sheet: sheet(functions, 0.0),
        },
    ]
}

/// A Block of the Packages Plate, by folder, name, corner and height.
fn package_block(
    folder: &str,
    name: &str,
    (x, y): (f64, f64),
    height: f64,
    state: PackageState,
) -> Block {
    Block {
        id: package_id(folder),
        parent: None,
        plate: PlateName::Packages,
        x,
        y,
        width: 150.0,
        depth: 74.0,
        height,
        label: Label::new(PlateName::Packages, name, name),
        state: BlockState::Package(state),
    }
}

/// The Kinds of a Package in which these changed.
fn kinds(of: &[Kind]) -> Kinds {
    let (first, more) = of.split_first().unwrap();
    more.iter()
        .fold(Kinds::of(*first), |kinds, kind| kinds.with(*kind))
}

/// The state of a Package in which only code changed.
const CHANGED: PackageState = PackageState::Changed(Kinds::of(Kind::Code));
/// The state of one that only the base has, and that lost only code.
const REMOVED: PackageState = PackageState::Removed(Kinds::of(Kind::Code));

/// The state of each Package that is drawn, by the text of its id.
fn package_states(scene: &Scene) -> Vec<(String, PackageState)> {
    let packages = scene.blocks.iter().filter_map(|block| match block.state {
        BlockState::Package(state) => Some((block.id.to_string(), state)),
        _ => None,
    });
    packages.collect()
}

mod ids {
    use super::*;

    #[test]
    fn the_text_of_an_id_is_the_kind_of_thing_and_where_it_is() {
        for (id, text) in [
            (package_id(""), "package:"),
            (package_id("crates/core"), "package:crates/core"),
            (file_id("src/a.rs"), "file:src/a.rs"),
            (
                function_id("src/a.rs", "Type::method"),
                "function:src/a.rs//Type::method",
            ),
            (function_id("a", "/b//c"), "function:a///b//c"),
            (file_id("it's; \"x\"\n"), "file:it's; \"x\"\n"),
        ] {
            assert_eq!(id.to_string(), text);
            assert_eq!(BlockId::parse(text), Ok(id));
        }
    }

    #[test]
    fn a_package_a_file_and_a_function_at_one_path_have_three_ids() {
        let ids = [package_id("a"), file_id("a"), function_id("a", "a")];
        assert_ne!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
        assert_ne!(ids[0], ids[2]);
    }

    #[test]
    fn text_that_is_no_id_is_refused() {
        for text in [
            "",
            "crates/core",
            "block:a",
            "Package:a",
            " package:a",
            "package:a//b",
            "package:/a",
            "file:",
            "file:../a",
            "file:a//b",
            "function:a",
            "function:a//",
            "function://f",
            "function:a/../b//f",
        ] {
            let error = MapError::NotABlockId(text.to_owned());
            assert_eq!(BlockId::parse(text), Err(error), "{text:?}");
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

        #[test]
        fn any_path_and_name_come_back_from_the_text(
            at in "[ab/:.\n ]{1,8}",
            name in "[ab/:.\n ]{1,8}",
        ) {
            let Ok(at) = RepoPath::new(&at) else { return Ok(()) };
            let name = QualifiedName::new(&name).unwrap();
            for id in [
                BlockId::package(&PackageRoot::Folder(at.clone())),
                BlockId::file(&at),
                BlockId::function(&at, &name),
            ] {
                prop_assert_eq!(BlockId::parse(&id.to_string()), Ok(id));
            }
        }
    }
}

mod slot_table {
    use super::*;

    fn held(table: &SlotTable, folder: &str) -> Option<u32> {
        table.slot(None, &package_id(folder)).map(Slot::get)
    }

    #[test]
    fn given_a_table_with_a_gap_when_packages_are_new_then_they_take_the_lowest_free_slots() {
        // `gone` is in no Snapshot any more and still holds its slot.
        let before = slots(&[("b", 0), ("gone", 1), ("", 4)]);
        let children = ["z", "b", "a", "", "c"].map(package_id);
        let after = before.with(None, children.clone());
        let expected = slots(&[("b", 0), ("gone", 1), ("a", 2), ("c", 3), ("", 4), ("z", 5)]);
        assert_eq!(after, expected);
        // Nothing is new any more.
        assert_eq!(after.with(None, children), after);
        assert_eq!(held(&after, "a"), Some(2));
        assert_eq!(held(&before, "a"), None);
        assert_eq!(before.with(Some(package_id("")), []), before);
    }

    #[test]
    fn in_an_empty_table_the_root_comes_first_and_the_others_by_path() {
        let children = ["b", "a/b", "", "a-b"].map(package_id);
        assert_eq!(
            SlotTable::default().with(None, children),
            slots(&[("", 0), ("a-b", 1), ("a/b", 2), ("b", 3)])
        );
    }

    #[test]
    fn a_package_handed_in_twice_takes_one_slot() {
        let children = ["a", "a", "b"].map(package_id);
        assert_eq!(
            SlotTable::default().with(None, children),
            slots(&[("a", 0), ("b", 1)])
        );
    }

    #[test]
    fn a_child_has_a_slot_of_its_own_under_each_parent() {
        let child = file_id("a");
        let root = Some(package_id(""));
        let entries = vec![
            entry(root.clone(), child.clone(), 7),
            entry(None, child.clone(), 3),
        ];
        let table = SlotTable::new(entries).unwrap();
        assert_eq!(table.slot(None, &child), Some(Slot::new(3)));
        assert_eq!(table.slot(root.as_ref(), &child), Some(Slot::new(7)));
        assert_eq!(table.slot(Some(&package_id("a")), &child), None);

        // What one parent's children hold takes nothing from another's.
        let one = SlotTable::default().with(None, [child.clone()]);
        let two = one.with(root.clone(), [file_id("b")]);
        assert_eq!(two.slot(None, &child), Some(Slot::new(0)));
        assert_eq!(two.slot(root.as_ref(), &file_id("b")), Some(Slot::new(0)));
        // Nor the other way round, and not when it is the same child.
        let one = SlotTable::default().with(root.clone(), [child.clone()]);
        let two = one.with(None, [child.clone()]);
        assert_eq!(two.slot(None, &child), Some(Slot::new(0)));
        let more = table.with(root.clone(), [file_id("b")]);
        assert_eq!(more.slot(root.as_ref(), &file_id("b")), Some(Slot::new(0)));
        assert_eq!(more.slot(None, &file_id("b")), None);
        let more = table.with(None, ["a", "b", "c", "d"].map(file_id));
        assert_eq!(more.slot(None, &file_id("d")), Some(Slot::new(2)));
        assert_eq!(more.slot(root.as_ref(), &child), Some(Slot::new(7)));
    }

    #[test]
    fn a_table_gives_back_the_entries_it_was_made_from() {
        let root = Some(package_id(""));
        let entries = vec![
            entry(None, package_id("a"), u32::MAX),
            entry(None, package_id("b"), 0),
            entry(root, file_id("a"), 0),
        ];
        let mut shuffled = entries.clone();
        shuffled.reverse();
        let table = SlotTable::new(shuffled).unwrap();
        assert_eq!(table.entries().collect::<Vec<_>>(), entries);
    }

    #[test]
    fn one_child_or_one_slot_twice_under_one_parent_is_refused() {
        let (a, b) = (package_id("a"), package_id("b"));
        let root = Some(package_id(""));
        for parent in [None, root.clone()] {
            let table =
                |other: SlotEntry| SlotTable::new(vec![entry(parent.clone(), a.clone(), 1), other]);
            assert_eq!(
                table(entry(parent.clone(), a.clone(), 2)),
                Err(MapError::ChildTwice(a.clone()))
            );
            assert_eq!(
                table(entry(parent.clone(), b.clone(), 1)),
                Err(MapError::SlotTwice(Slot::new(1)))
            );
        }
        // The same two under different parents are fine.
        let entries = vec![entry(None, a.clone(), 1), entry(root, a, 1)];
        assert!(SlotTable::new(entries).is_ok());
    }

    /// Up to twelve entries for five children under three parents, none twice.
    fn any_table() -> impl Strategy<Value = Vec<SlotEntry>> {
        prop::collection::vec((0..3_usize, 0..5_usize, 0..7_u32), 0..12).prop_map(|given| {
            let mut entries: Vec<SlotEntry> = vec![];
            for (parent, child, slot) in given {
                let new = entry(parents()[parent].clone(), children()[child].clone(), slot);
                let clash = |old: &SlotEntry| {
                    old.parent == new.parent && (old.child == new.child || old.slot == new.slot)
                };
                if !entries.iter().any(clash) {
                    entries.push(new);
                }
            }
            entries
        })
    }

    fn parents() -> [Option<BlockId>; 3] {
        [None, Some(package_id("")), Some(package_id("a"))]
    }

    /// In the order of their ids.
    fn children() -> [BlockId; 5] {
        ["", "a", "a/b", "b", "c"].map(package_id)
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

        #[test]
        fn new_children_take_the_lowest_free_slots_of_their_parent_and_nothing_else_changes(
            given in any_table(),
            under in 0..3_usize,
            asked in prop::collection::vec(0..5_usize, 0..6),
        ) {
            let parent = parents()[under].clone();
            let table = SlotTable::new(given.clone()).unwrap();
            let after = table.with(parent.clone(), asked.iter().map(|c| children()[*c].clone()));

            // The same again, one child at a time.
            let mut expected = given;
            for (number, child) in children().into_iter().enumerate() {
                let (held, siblings): (Vec<_>, Vec<_>) = expected
                    .iter()
                    .filter(|e| e.parent == parent)
                    .partition(|e| e.child == child);
                if held.is_empty() && asked.contains(&number) {
                    let free = (0..).find(|slot| siblings.iter().all(|e| e.slot.get() != *slot));
                    expected.push(entry(parent.clone(), child, free.unwrap()));
                }
            }
            prop_assert_eq!(after, SlotTable::new(expected).unwrap());
        }
    }
}

mod packages_plate {
    use super::*;
    use Kind::{Code, PaperTrail, Tests};
    use PackageState::{Changed, Removed, Untouched};

    #[test]
    fn five_packages_sit_in_their_slots_with_the_height_of_their_lines() {
        let base = base(
            &[("crates/a", "a"), ("crates/a/in", "inner"), ("old", "gone")],
            &[("crates/a/x.rs", 1), ("old/x.rs", 1000), ("old/y.ts", 500)],
        );
        let head = head(
            &[
                ("crates/a", "a"),
                ("crates/a/in", "inner"),
                ("web", "@orrery/web"),
            ],
            &[
                ("crates/a/x.rs", 2000),
                ("crates/a/in/x.rs", 1125),
                ("crates/ab/x.rs", 11_000),
                ("web/a.tsx", 700),
                ("web/b.mts", 50),
                ("README.md", 9000),
            ],
        );
        let diff = diff(vec![
            ("crates/a/x.rs", FileStatus::Modified),
            ("old/x.rs", FileStatus::Deleted),
            ("old/y.ts", FileStatus::Deleted),
        ]);
        let given = slots(&[("crates/a", 9), ("left", 0), ("old", 2), ("web", 1)]);
        let change = change(&base, &head, &diff);
        let (scene, slots_after) = lay_out(&change, &given).unwrap();

        let expected = Scene {
            plates: plates([180.0, 90.0, 122.0]),
            blocks: vec![
                package_block("web", "@orrery/web", (160.0, 0.0), 0.75, Untouched),
                package_block("old", "gone", (320.0, 0.0), 1.5, REMOVED),
                package_block("", "(root)", (480.0, 0.0), 11.0, Untouched),
                package_block("crates/a/in", "inner", (640.0, 0.0), 1.125, Untouched),
                package_block("crates/a", "a", (640.0, 90.0), 2.0, CHANGED),
            ],
        };
        assert_eq!(scene.plates, expected.plates);
        assert_eq!(on(&scene, PlateName::Packages), expected.blocks);
        assert_eq!(
            slots_after,
            slots(&[
                ("crates/a", 9),
                ("left", 0),
                ("old", 2),
                ("web", 1),
                ("", 3),
                ("crates/a/in", 4),
            ])
        );
    }

    #[test]
    fn two_pull_requests_with_one_table_place_every_package_alike() {
        let packages = [("a", "a"), ("b", "b"), ("c", "c")];
        let given = slots(&[("", 5), ("a", 3), ("b", 8), ("c", 0)]);
        let corners = |files: &[(&str, u64)], status: FileStatus| {
            let (base, head) = (base(&packages, files), head(&packages, files));
            let diff = diff(vec![(files[0].0, status)]);
            let change = change(&base, &head, &diff);
            let (scene, after) = lay_out(&change, &given).unwrap();
            assert_eq!(after, given);
            let corner = |b: &Block| (b.id.clone(), b.x, b.y);
            let packages = on(&scene, PlateName::Packages);
            packages.iter().map(corner).collect::<Vec<_>>()
        };
        let one = corners(&[("a/x.rs", 1)], FileStatus::Modified);
        let other = corners(&[("c/y.rs", 7), ("b/z.rs", 9000)], FileStatus::Deleted);
        assert_eq!(one, other);
        assert_eq!(one[3], (package_id("b"), 480.0, 90.0));
    }

    #[test]
    fn a_package_only_the_base_has_is_drawn_if_a_changed_file_was_in_it() {
        let members = ["deleted", "modified", "nothing", "renamed", "stays"].map(|p| (p, p));
        let base = base(
            &members,
            &[
                ("deleted/a.rs", 250_000),
                ("modified/a.rs", 1),
                ("nothing/a.rs", 1),
                ("renamed/a.rs", 1),
                ("stays/a.rs", 1),
                ("stays/b.rs", 1),
            ],
        );
        let head = head(
            &[("stays", "stays"), ("to", "to")],
            &[
                ("modified/a.rs", 2),
                ("nothing/a.rs", 1),
                ("stays/a.rs", 1),
                ("to/a.rs", 1),
                ("to/b.rs", 1),
            ],
        );
        let diff = diff(vec![
            ("deleted/a.rs", FileStatus::Deleted),
            ("modified/a.rs", FileStatus::Modified),
            ("to/a.rs", renamed("renamed/a.rs")),
            // One that both have loses a File to another.
            ("to/b.rs", renamed("stays/b.rs")),
        ]);
        let scene = scene(&base, &head, &diff).unwrap();
        let expected = [
            ("package:", CHANGED),
            ("package:deleted", REMOVED),
            ("package:modified", REMOVED),
            ("package:renamed", REMOVED),
            ("package:stays", Untouched),
            ("package:to", CHANGED),
        ]
        .map(|(id, state)| (id.to_owned(), state));
        assert_eq!(package_states(&scene), expected);
        // Its lines are the base's.
        assert_eq!(scene.blocks[1].height, 30.0);
    }

    #[test]
    fn a_package_is_changed_by_a_file_that_is_added_modified_or_deleted_in_it() {
        let members = ["added", "deleted", "modified", "outer", "outer/in"].map(|p| (p, p));
        let base = base(
            &members,
            &[("deleted/a.md", 1), ("modified/a", 1), ("outer/in/a", 1)],
        );
        let head = head(
            &members,
            &[("added/a", 1), ("modified/a", 1), ("outer/in/a", 2)],
        );
        let diff = diff(vec![
            ("added/a", FileStatus::Added),
            ("deleted/a.md", FileStatus::Deleted),
            ("modified/a", FileStatus::Modified),
            ("outer/in/a", FileStatus::Modified),
        ]);
        let expected = [
            ("package:", Untouched),
            ("package:added", CHANGED),
            ("package:deleted", Changed(kinds(&[PaperTrail]))),
            ("package:modified", CHANGED),
            ("package:outer", Untouched),
            ("package:outer/in", CHANGED),
        ]
        .map(|(id, state)| (id.to_owned(), state));
        let scene = scene(&base, &head, &diff).unwrap();
        assert_eq!(package_states(&scene), expected);
    }

    #[test]
    fn the_package_of_a_file_both_have_is_the_one_in_the_head() {
        let file = [("p/in/a", 1)];
        let base = base(&[("p", "p")], &file);
        let head = head(&[("p", "p"), ("p/in", "in")], &file);
        let diff = diff(vec![("p/in/a", FileStatus::Modified)]);
        let expected = [
            ("package:", Untouched),
            ("package:p", Untouched),
            ("package:p/in", CHANGED),
        ]
        .map(|(id, state)| (id.to_owned(), state));
        let scene = scene(&base, &head, &diff).unwrap();
        assert_eq!(package_states(&scene), expected);
    }

    #[test]
    fn a_file_that_comes_to_the_folder_of_a_package_only_the_base_has_does_not_draw_it() {
        let base = base(&[("p", "p")], &[("p/x", 1), ("o", 1)]);
        let head = head(&[], &[("p/x", 1), ("p/new", 1)]);
        for status in [FileStatus::Added, renamed("o")] {
            let scene = scene(&base, &head, &diff(vec![("p/new", status)])).unwrap();
            assert_eq!(package_states(&scene), [("package:".to_owned(), CHANGED)]);
        }
    }

    #[test]
    fn a_removed_package_counts_every_line_it_had() {
        let base = base(&[("p", "p")], &[("p/a.rs", 1000), ("p/b.rs", 1000)]);
        let head = head(&[], &[("p/b.rs", 1000)]);
        let scene = scene(&base, &head, &diff(vec![("p/a.rs", FileStatus::Deleted)])).unwrap();
        assert_eq!(scene.blocks[1].height, 2.0);
    }

    #[test]
    fn a_package_that_is_gone_does_not_deepen_the_sheets() {
        let (base, head, diff) = (base(&[], &[]), head(&[], &[]), diff(vec![]));
        let change = change(&base, &head, &diff);
        let (scene, _) = lay_out(&change, &slots(&[("gone", 9)])).unwrap();
        assert_eq!(scene.plates, plates([90.0, 90.0, 122.0]));
    }

    #[test]
    fn a_package_counts_the_lines_of_its_rust_and_typescript_files_between_three_quarters_and_30() {
        for (files, height) in [
            (vec![("a.rs", 11_825)], 11.825),
            (vec![], 0.75),
            (vec![("a.rs", 749)], 0.75),
            (vec![("a.rs", 750)], 0.75),
            (vec![("a.rs", 751)], 0.751),
            (vec![("a.rs", 29_999)], 29.999),
            (vec![("a.rs", 30_000)], 30.0),
            (vec![("a.rs", 30_001)], 30.0),
            (vec![("a.rs", 1 << 32)], 30.0),
            (vec![("a.rs", u64::MAX), ("b.rs", 1)], 30.0),
            (
                vec![
                    ("a.rs", 1000),
                    ("b.ts", 2000),
                    ("c.tsx", 4000),
                    ("d.mts", 8000),
                    ("e/f.d.cts", 10_000),
                ],
                25.0,
            ),
            (
                vec![
                    ("a.js", 1000),
                    ("b.rs.bak", 1000),
                    ("rs", 1000),
                    ("c.RS", 1000),
                    ("ts/d.jsx", 1000),
                    ("exts", 1000),
                ],
                0.75,
            ),
        ] {
            let scene = scene(&base(&[], &files), &head(&[], &files), &diff(vec![])).unwrap();
            assert_eq!(scene.blocks[0].height, height, "{files:?}");
        }
    }

    #[test]
    fn an_empty_diff_gives_three_plates_and_a_block_for_each_package() {
        let (base, head) = (base(&[], &[]), head(&[], &[]));
        let expected = Scene {
            plates: plates([90.0, 90.0, 122.0]),
            blocks: vec![package_block("", "(root)", (0.0, 0.0), 0.75, Untouched)],
        };
        assert_eq!(scene(&base, &head, &diff(vec![])), Ok(expected));
    }

    #[test]
    fn the_packages_sheet_has_a_row_for_every_five_slots_and_the_others_do_not_follow() {
        let (base, head) = (base(&[], &[]), head(&[], &[]));
        let diff = diff(vec![]);
        let change = change(&base, &head, &diff);
        for (slot, depth) in [
            (4, 90.0),
            (5, 180.0),
            (9, 180.0),
            (u32::MAX, 77_309_411_400.0),
        ] {
            let (scene, _) = lay_out(&change, &slots(&[("", slot)])).unwrap();
            assert_eq!(scene.plates, plates([depth, 90.0, 122.0]));
            assert_eq!(scene.blocks[0].y, depth - 90.0);
        }
    }

    #[test]
    fn a_package_says_which_kinds_of_file_changed_in_it_and_the_most_telling_one_first() {
        for (files, expected) in [
            (&["p/a.rs"][..], &[Code][..]),
            (&["p/a_test.rs"], &[Tests]),
            (&["p/a.md"], &[PaperTrail]),
            (&["p/a_test.rs", "p/b.rs"], &[Code, Tests]),
            (&["p/a.md", "p/b.rs"], &[Code, PaperTrail]),
            (&["p/a.md", "p/b_test.rs"], &[Tests, PaperTrail]),
            (
                &["p/a.md", "p/b_test.rs", "p/c.rs"],
                &[Code, Tests, PaperTrail],
            ),
            (&["p/a.rs", "p/b.rs", "p/c.rs"], &[Code]),
        ] {
            let in_it: Vec<_> = files.iter().map(|at| (*at, 1)).collect();
            let members = [("p", "p"), ("q", "q")];
            let changes =
                |status: FileStatus| diff(files.iter().map(|at| (*at, status.clone())).collect());
            // Of the root and of `q` no File changed.
            let (none, all) = (base(&members, &[]), head(&members, &in_it));
            let added = scene(&none, &all, &changes(FileStatus::Added)).unwrap();
            let state = |state| {
                [
                    ("package:", Untouched),
                    ("package:p", state),
                    ("package:q", Untouched),
                ]
                .map(|(id, state)| (id.to_owned(), state))
            };
            assert_eq!(package_states(&added), state(Changed(kinds(expected))));

            let (all, none) = (base(&members, &in_it), head(&members[1..], &[]));
            let removed = scene(&all, &none, &changes(FileStatus::Deleted)).unwrap();
            assert_eq!(package_states(&removed), state(Removed(kinds(expected))));

            let of_it = kinds(expected);
            assert_eq!(of_it.first(), expected[0]);
            assert_eq!(of_it.iter().collect::<Vec<_>>(), expected);
            for kind in [Code, Tests, PaperTrail] {
                assert_eq!(of_it.contains(kind), expected.contains(&kind));
            }
        }
    }

    #[test]
    fn the_kinds_of_a_package_are_the_same_in_any_order() {
        let all = kinds(&[Code, Tests, PaperTrail]);
        assert_eq!(kinds(&[PaperTrail, Tests, Code]), all);
        assert_eq!(kinds(&[Tests, Code, PaperTrail, Tests]), all);
        assert_eq!(kinds(&[Tests, Code]), kinds(&[Code, Tests]));
        assert_ne!(kinds(&[Tests, Code]), all);
    }

    #[test]
    fn a_renamed_file_counts_with_its_new_kind_in_the_package_it_left_and_the_one_it_came_to() {
        let base = base(
            &[("old", "old"), ("stays", "stays")],
            &[("old/a_test.rs", 1), ("old/b.md", 1), ("stays/c.rs", 1)],
        );
        let head = head(
            &[("new", "new"), ("new/in", "in"), ("stays", "stays")],
            &[("new/a.rs", 1), ("new/in/c_test.rs", 1)],
        );
        let diff = diff(vec![
            ("new/a.rs", renamed("old/a_test.rs")),
            ("new/in/c_test.rs", renamed("stays/c.rs")),
            ("old/b.md", FileStatus::Deleted),
        ]);
        let expected = [
            ("package:", Untouched),
            ("package:new", CHANGED),
            ("package:new/in", Changed(kinds(&[Tests]))),
            ("package:old", Removed(kinds(&[Code, PaperTrail]))),
            ("package:stays", Untouched),
        ]
        .map(|(id, state)| (id.to_owned(), state));
        let scene = scene(&base, &head, &diff).unwrap();
        assert_eq!(package_states(&scene), expected);
    }
}

mod files_and_functions {
    use super::*;
    use FunctionEdit::{Added, Body, DocOnly, Removed, Signature};

    /// A Block of the Files Plate, by path, the folder of its Package, corner and height.
    fn file_block(
        (at, package): (&str, &str),
        (x, y): (f64, f64),
        height: f64,
        (kind, is_removed): (Kind, bool),
    ) -> Block {
        Block {
            id: file_id(at),
            parent: Some(package_id(package)),
            plate: PlateName::Files,
            x,
            y,
            width: 800.0 / 3.0 - 12.0,
            depth: 74.0,
            height,
            label: Label::new(PlateName::Files, at.rsplit('/').next().unwrap(), at),
            state: BlockState::File { kind, is_removed },
        }
    }

    /// A Block of the Functions Plate, by its File, name and label, corner and height.
    fn function_block(
        (at, name, label): (&str, &str, &str),
        (x, y): (f64, f64),
        height: f64,
        (edit, is_test): (FunctionEdit, bool),
    ) -> Block {
        Block {
            id: function_id(at, name),
            parent: Some(file_id(at)),
            plate: PlateName::Functions,
            x,
            y,
            width: 800.0 / 3.0 - 12.0,
            depth: 106.0,
            height,
            label: Label::new(PlateName::Functions, label, name),
            state: BlockState::Function { edit, is_test },
        }
    }

    #[test]
    fn six_packages_their_files_and_functions_sit_where_the_grid_puts_them() {
        let base = having(
            &base(
                &[("a", "a"), ("b", "b"), ("gone", "gone")],
                &[
                    ("README.md", 7),
                    ("a/del.rs", 40),
                    ("a/from.rs", 100),
                    ("a/mod_test.rs", 9),
                    ("b/logo.bin", 0),
                    ("gone/x.rs", 1500),
                ],
            ),
            &[
                ("a/del.rs", "d", 1, 20),
                ("a/from.rs", "T::old", 10, 39),
                ("a/from.rs", "T::run", 50, 99),
                ("gone/x.rs", "all", 1, 1500),
            ],
        );
        let head = having(
            &head(
                &[("a", "a"), ("b", "b"), ("new", "new"), ("six", "six")],
                &[
                    ("README.md", 50),
                    ("a/mod_test.rs", 526),
                    ("a/same.rs", 1),
                    ("b/logo.bin", 0),
                    ("b/to.rs", 300),
                    ("new/added.ts", 45),
                    ("six/same.ts", 11_825),
                ],
            ),
            &[
                ("a/mod_test.rs", "helper", 200, 203),
                ("a/mod_test.rs", "s", 100, 149),
                ("a/mod_test.rs", "t", 300, 419),
                ("a/mod_test.rs", "u", 500, 503),
                ("a/mod_test.rs", "untouched", 1, 2),
                ("b/to.rs", "T::run", 3, 9),
                ("new/added.ts", "C.m", 2, 4),
            ],
        );
        let diff = diff(vec![
            ("README.md", FileStatus::Modified),
            ("a/del.rs", FileStatus::Deleted),
            ("a/mod_test.rs", FileStatus::Modified),
            ("b/logo.bin", FileStatus::Modified),
            ("b/to.rs", renamed("a/from.rs")),
            ("gone/x.rs", FileStatus::Deleted),
            ("new/added.ts", FileStatus::Added),
        ]);
        let functions = [
            edited("a/del.rs", "d", Removed),
            edited("a/from.rs", "T::old", Removed),
            edited("a/mod_test.rs", "helper", DocOnly),
            edited("a/mod_test.rs", "s", Signature),
            edited_test("a/mod_test.rs", "t", Body, true),
            edited("a/mod_test.rs", "u", Added),
            edited("b/to.rs", "T::run", Body),
            edited("gone/x.rs", "all", Removed),
            edited("new/added.ts", "C.m", Added),
        ];
        let change = Change {
            functions: &functions,
            ..change(&base, &head, &diff)
        };
        let (scene, _) = lay_out(&change, &slots(&[("b", 0), ("a", 4)])).unwrap();

        let untouched = PackageState::Untouched;
        let paper_trail = PackageState::Changed(kinds(&[Kind::PaperTrail]));
        let both = PackageState::Changed(kinds(&[Kind::Code, Kind::Tests]));
        let code = (Kind::Code, false);
        // The three columns of the Files and Functions Plates.
        let (one, two, three) = (0.0, 800.0 / 3.0, 1600.0 / 3.0);
        let expected = Scene {
            plates: plates([180.0, 270.0, 366.0]),
            blocks: vec![
                package_block("b", "b", (0.0, 0.0), 0.75, CHANGED),
                package_block("", "(root)", (160.0, 0.0), 0.75, paper_trail),
                package_block("gone", "gone", (320.0, 0.0), 1.5, REMOVED),
                package_block("new", "new", (480.0, 0.0), 0.75, CHANGED),
                package_block("a", "a", (640.0, 0.0), 0.75, both),
                package_block("six", "six", (0.0, 90.0), 11.825, untouched),
                file_block(("b/logo.bin", "b"), (one, 0.0), 0.75, code),
                file_block(("b/to.rs", "b"), (two, 0.0), 7.5, code),
                file_block(
                    ("README.md", ""),
                    (three, 0.0),
                    1.25,
                    (Kind::PaperTrail, false),
                ),
                file_block(("gone/x.rs", "gone"), (one, 90.0), 30.0, (Kind::Code, true)),
                file_block(("new/added.ts", "new"), (two, 90.0), 1.125, code),
                file_block(("a/del.rs", "a"), (three, 90.0), 1.0, (Kind::Code, true)),
                file_block(
                    ("a/mod_test.rs", "a"),
                    (one, 180.0),
                    13.15,
                    (Kind::Tests, false),
                ),
                function_block(
                    ("b/to.rs", "T::run", "run"),
                    (one, 0.0),
                    1.75,
                    (Body, false),
                ),
                function_block(
                    ("b/to.rs", "T::old", "old"),
                    (two, 0.0),
                    7.5,
                    (Removed, false),
                ),
                function_block(
                    ("gone/x.rs", "all", "all"),
                    (three, 0.0),
                    30.0,
                    (Removed, false),
                ),
                function_block(
                    ("new/added.ts", "C.m", "m"),
                    (one, 122.0),
                    0.75,
                    (Added, false),
                ),
                function_block(("a/del.rs", "d", "d"), (two, 122.0), 5.0, (Removed, false)),
                function_block(
                    ("a/mod_test.rs", "s", "s"),
                    (three, 122.0),
                    12.5,
                    (Signature, true),
                ),
                function_block(
                    ("a/mod_test.rs", "helper", "helper"),
                    (one, 244.0),
                    1.0,
                    (DocOnly, true),
                ),
                function_block(
                    ("a/mod_test.rs", "t", "t"),
                    (two, 244.0),
                    30.0,
                    (Body, true),
                ),
                function_block(
                    ("a/mod_test.rs", "u", "u"),
                    (three, 244.0),
                    1.0,
                    (Added, true),
                ),
            ],
        };
        assert_eq!(scene, expected);
        // Its id is written with the path its File has now.
        assert_eq!(scene.blocks[14].id.to_string(), "function:b/to.rs//T::old");
    }

    #[test]
    fn functions_stand_by_first_line_and_then_by_name() {
        let lines = |doc: Option<(u32, u32)>, body: (u32, u32)| {
            let range = |(first, last)| LineRange::new(first, last).unwrap();
            FunctionLines::new(doc.map(range), None, Some(range(body))).unwrap()
        };
        let function = |name, lines| Function {
            id: function_in("x.rs", name),
            lines,
            is_test: false,
        };
        // `outer` starts first and ends last; the doc comment of `doc` starts above `a`.
        let head = with_functions(
            &head(&[], &[("x.rs", 90)]),
            vec![
                function("outer", lines(None, (1, 90))),
                function("a", lines(None, (20, 21))),
                function("doc", lines(Some((10, 18)), (30, 40))),
                function("z", lines(None, (50, 50))),
                function("y", lines(None, (50, 60))),
            ],
        );
        let base = base(&[], &[("x.rs", 1)]);
        let mut functions = ["a", "doc", "outer", "y", "z"].map(|name| edited("x.rs", name, Body));
        let diff = diff(vec![("x.rs", FileStatus::Modified)]);
        let one = scene_with(&base, &head, &diff, &functions).unwrap();
        assert_eq!(
            ids_on(&one, PlateName::Functions),
            ["outer", "doc", "a", "y", "z"].map(|name| format!("function:x.rs//{name}"))
        );
        // From the first line to the last, the doc comment and what follows it included.
        let heights = on(&one, PlateName::Functions)
            .iter()
            .map(|b| b.height)
            .collect::<Vec<_>>();
        assert_eq!(heights, [22.5, 7.75, 0.75, 2.75, 0.75]);
        // The order they are handed in makes no difference.
        functions.reverse();
        assert_eq!(scene_with(&base, &head, &diff, &functions), Ok(one));
    }

    #[test]
    fn what_both_have_is_drawn_with_the_lines_of_the_head() {
        let functions = [
            ("a.rs", "f", 1, 40),
            ("a.rs", "g", 50, 80),
            ("a.rs", "old", 20, 25),
        ];
        let base = having(&base(&[], &[("a.rs", 900), ("old.rs", 900)]), &functions);
        let functions = [("a.rs", "f", 30, 50), ("a.rs", "g", 1, 10)];
        let head = having(&head(&[], &[("a.rs", 100), ("b.rs", 100)]), &functions);
        let diff = diff(vec![
            ("a.rs", FileStatus::Modified),
            ("b.rs", renamed("old.rs")),
        ]);
        for edit in [Body, Signature, DocOnly] {
            // `old` is only in the base, and stands among them by its line there.
            let edits = [
                edited("a.rs", "f", edit),
                edited("a.rs", "g", edit),
                edited("a.rs", "old", Removed),
            ];
            let scene = scene_with(&base, &head, &diff, &edits).unwrap();
            let heights = on(&scene, PlateName::Files).into_iter().map(|b| b.height);
            assert_eq!(heights.collect::<Vec<_>>(), [2.5, 2.5]);
            let functions = on(&scene, PlateName::Functions).into_iter();
            assert_eq!(
                functions.map(|b| (b.id, b.height)).collect::<Vec<_>>(),
                [
                    (function_id("a.rs", "g"), 2.5),
                    (function_id("a.rs", "old"), 1.5),
                    (function_id("a.rs", "f"), 5.25),
                ]
            );
        }
    }

    #[test]
    fn a_file_that_is_not_text_is_drawn_too() {
        let unread = [
            ("binary", Content::Binary),
            ("large", Content::TooLarge),
            ("link", Content::Link),
            ("submodule", Content::Submodule),
        ];
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        let entry = |(at, content): (&str, Content)| {
            FileEntry::new(path(at), blob.clone(), content, LineCount::ZERO).unwrap()
        };
        let side = |digit| {
            let packages = Packages::new(vec![]).unwrap();
            let files = unread.map(entry).to_vec();
            Snapshot::new(commit(digit), packages, files, vec![], vec![]).unwrap()
        };
        let change = |(at, content)| {
            FileChange::new(path(at), FileStatus::Modified, content, vec![]).unwrap()
        };
        let pull_request = diff(vec![]).pull_request().clone();
        let diff = Diff::new(pull_request, unread.map(change).to_vec(), vec![]).unwrap();
        let scene = scene(&side('a'), &side('b'), &diff).unwrap();
        assert_eq!(
            ids_on(&scene, PlateName::Files),
            unread.map(|(at, _)| format!("file:{at}"))
        );
        assert!(scene.blocks.iter().all(|block| block.height == 0.75));
    }

    #[test]
    fn a_new_file_at_the_old_path_of_a_renamed_one_keeps_its_functions_apart() {
        let base = having(&base(&[], &[("a.rs", 9)]), &[("a.rs", "f", 1, 9)]);
        let head = having(
            &head(&[], &[("a.rs", 5), ("b.rs", 5)]),
            &[("a.rs", "f", 1, 5)],
        );
        let diff = diff(vec![("a.rs", FileStatus::Added), ("b.rs", renamed("a.rs"))]);
        let functions = [edited("a.rs", "f", Removed), edited("a.rs", "f", Added)];
        let scene = scene_with(&base, &head, &diff, &functions).unwrap();
        let found = on(&scene, PlateName::Functions)
            .into_iter()
            .map(|b| (b.id.to_string(), b.parent, b.height, b.state));
        let state = |edit| BlockState::Function {
            edit,
            is_test: false,
        };
        assert_eq!(
            found.collect::<Vec<_>>(),
            [
                (
                    "function:a.rs//f".to_owned(),
                    Some(file_id("a.rs")),
                    1.25,
                    state(Added)
                ),
                (
                    "function:b.rs//f".to_owned(),
                    Some(file_id("b.rs")),
                    2.25,
                    state(Removed)
                ),
            ]
        );
    }

    #[test]
    fn a_function_is_test_code_by_its_own_flag_or_by_the_kind_of_its_file() {
        let files = [("a.md", 9), ("a.rs", 9), ("a_test.rs", 9)];
        let functions = [
            ("a.md", "h", 1, 1),
            ("a.rs", "flagged", 1, 1),
            ("a.rs", "code", 2, 2),
            ("a_test.rs", "g", 1, 1),
        ];
        let base = base(&[], &[("a.rs", 9), ("old.rs", 9)]);
        let head = having(&head(&[], &files), &functions);
        // The Kind of a renamed File is that of its new path.
        let diff = diff(vec![
            ("a.md", FileStatus::Added),
            ("a.rs", FileStatus::Modified),
            ("a_test.rs", renamed("old.rs")),
        ]);
        let functions = [
            edited_test("a.rs", "flagged", Body, true),
            edited("a.rs", "code", Body),
            edited("a_test.rs", "g", Body),
            edited("a.md", "h", Body),
        ];
        let scene = scene_with(&base, &head, &diff, &functions).unwrap();
        let states = on(&scene, PlateName::Functions)
            .into_iter()
            .map(|b| b.state);
        let state = |is_test| BlockState::Function {
            edit: Body,
            is_test,
        };
        assert_eq!(
            states.collect::<Vec<_>>(),
            [false, true, false, true].map(state)
        );
    }

    #[test]
    fn a_file_renamed_out_of_the_tests_is_code_and_so_is_what_was_removed_from_it() {
        let base = having(&base(&[], &[("a_test.rs", 9)]), &[("a_test.rs", "f", 1, 1)]);
        let head = head(&[], &[("a.rs", 9)]);
        let diff = diff(vec![("a.rs", renamed("a_test.rs"))]);
        let removed = [edited("a_test.rs", "f", Removed)];
        let scene = scene_with(&base, &head, &diff, &removed).unwrap();
        let (kind, is_removed) = (Kind::Code, false);
        assert_eq!(scene.blocks[1].state, BlockState::File { kind, is_removed });
        let (edit, is_test) = (Removed, false);
        assert_eq!(
            scene.blocks[2].state,
            BlockState::Function { edit, is_test }
        );
    }

    #[test]
    fn the_height_of_a_file_and_of_a_function_is_held_between_three_quarters_and_30() {
        for (lines, file, function) in [
            (1, 0.75, 0.75),
            (3, 0.75, 0.75),
            (4, 0.75, 1.0),
            (30, 0.75, 7.5),
            (31, 0.775, 7.75),
            (119, 2.975, 29.75),
            (121, 3.025, 30.0),
            (526, 13.15, 30.0),
            (1199, 29.975, 30.0),
            (1201, 30.0, 30.0),
        ] {
            let base = base(&[], &[]);
            let head = having(
                &head(&[], &[("a", u64::from(lines))]),
                &[("a", "f", 1, lines)],
            );
            let diff = diff(vec![("a", FileStatus::Added)]);
            let scene = scene_with(&base, &head, &diff, &[edited("a", "f", Added)]).unwrap();
            let heights = scene.blocks[1..]
                .iter()
                .map(|b| b.height)
                .collect::<Vec<_>>();
            assert_eq!(heights, [file, function], "{lines}");
        }
        let empty = head(&[], &[("a", 0)]);
        let scene = scene(
            &base(&[], &[]),
            &empty,
            &diff(vec![("a", FileStatus::Added)]),
        )
        .unwrap();
        assert_eq!(scene.blocks[1].height, 0.75);
    }

    /// The Scene with this many Packages, Files in the root and Functions in the first File.
    fn crowded(packages: usize, files: usize, functions: usize) -> Scene {
        let names: Vec<_> = (10..50).map(|n| format!("n{n}")).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        // The root is a Package too.
        let members: Vec<_> = names[1..packages].iter().map(|n| (*n, *n)).collect();
        let paths: Vec<_> = names[..files].iter().map(|n| format!("{n}.rs")).collect();
        let at: Vec<_> = paths.iter().map(|at| (at.as_str(), 90)).collect();
        let of: Vec<_> = names[..functions]
            .iter()
            .map(|n| (at[0].0, *n, 1, 9))
            .collect();
        let (base, head) = (base(&members, &[]), having(&head(&members, &at), &of));
        let diff = diff(at.iter().map(|(at, _)| (*at, FileStatus::Added)).collect());
        let edits: Vec<_> = of.iter().map(|(at, n, ..)| edited(at, n, Added)).collect();
        scene_with(&base, &head, &diff, &edits).unwrap()
    }

    #[test]
    fn a_sheet_is_as_deep_as_its_own_rows_and_one_row_when_it_is_empty() {
        for (packages, files, functions, depths) in [
            (1, 0, 0, [90.0, 90.0, 122.0]),
            (1, 1, 0, [90.0, 90.0, 122.0]),
            (5, 3, 3, [90.0, 90.0, 122.0]),
            (6, 3, 4, [180.0, 90.0, 244.0]),
            (1, 4, 3, [90.0, 180.0, 122.0]),
            (10, 6, 6, [180.0, 180.0, 244.0]),
            (11, 7, 7, [270.0, 270.0, 366.0]),
            (31, 1, 25, [630.0, 90.0, 1098.0]),
        ] {
            let scene = crowded(packages, files, functions);
            assert_eq!(
                scene.plates,
                plates(depths),
                "{packages} {files} {functions}"
            );
        }
    }

    #[test]
    fn given_33_packages_ten_files_and_eight_functions_then_the_sheets_lie_at_1320_499_and_0() {
        let scene = crowded(33, 10, 8);
        let sheets = scene.plates.iter().map(|plate| {
            let to_one_decimal = format!("{:.1}", plate.sheet.elevation);
            (plate.name, plate.sheet.depth, to_one_decimal)
        });
        let expected = [
            (PlateName::Packages, 630.0, "1319.8"),
            (PlateName::Files, 360.0, "499.0"),
            (PlateName::Functions, 366.0, "0.0"),
        ]
        .map(|(name, depth, elevation)| (name, depth, elevation.to_owned()));
        assert_eq!(sheets.collect::<Vec<_>>(), expected);
        let sides = |plate: &Plate| (plate.sheet.x, plate.sheet.y, plate.sheet.width);
        assert!(
            scene
                .plates
                .iter()
                .all(|p| sides(p) == (-10.0, -10.0, 800.0))
        );
    }

    #[test]
    fn a_thing_has_the_same_id_in_the_scenes_of_two_pull_requests() {
        let packages = [("p", "p"), ("q", "q")];
        let both = base(&packages, &[("p/a.rs", 9), ("q/b.rs", 9)]);
        let both = having(&both, &[("p/a.rs", "f", 2, 3)]);
        let one = having(
            &head(&packages, &[("p/a.rs", 20)]),
            &[("p/a.rs", "f", 5, 9)],
        );
        let other = head(&packages, &[("q/b.rs", 9)]);
        let one = scene_with(
            &both,
            &one,
            &diff(vec![
                ("p/a.rs", FileStatus::Modified),
                ("q/b.rs", FileStatus::Deleted),
            ]),
            &[edited("p/a.rs", "f", Signature)],
        );
        let other = scene_with(
            &both,
            &other,
            &diff(vec![("p/a.rs", FileStatus::Deleted)]),
            &[edited("p/a.rs", "f", Removed)],
        );
        let (one, other) = (one.unwrap(), other.unwrap());
        for id in [
            package_id("p"),
            file_id("p/a.rs"),
            function_id("p/a.rs", "f"),
        ] {
            let is_in = |scene: &Scene| scene.blocks.iter().any(|block| block.id == id);
            assert!(is_in(&one) && is_in(&other), "{id}");
        }
    }
}

mod labels {
    use super::*;

    use PackageKind::{Crate, Npm};
    use PlateName::{Files, Functions, Packages as PackagesPlate};

    fn lines(label: &Label) -> Vec<&str> {
        label.lines().collect()
    }

    #[test]
    fn a_name_too_long_for_a_line_is_broken_after_the_last_joint_that_fits() {
        for (plate, name, expected) in [
            (PackagesPlate, "a", &["a"][..]),
            // 14 characters fit on a Package, and 20 on the others.
            (PackagesPlate, "abcdefghijklmn", &["abcdefghijklmn"]),
            (PackagesPlate, "abcdefghijklmno", &["abcdefghijklmn", "o"]),
            (PackagesPlate, "a-bcdefghijklm", &["a-bcdefghijklm"]),
            (PackagesPlate, "repertoire-wasm", &["repertoire-", "wasm"]),
            (Files, "a-name.of_twenty.txt", &["a-name.of_twenty.txt"]),
            (
                Files,
                "a-name.of_twenty1.txt",
                &["a-name.of_twenty1.", "txt"],
            ),
            (
                Functions,
                "abcdefghijklmnopqrstuvwxyzabcd",
                &["abcdefghijklmnopqrst", "uvwxyzabcd"],
            ),
            // Each of the joints, and the last of them.
            (PackagesPlate, "abc-defghijklmn", &["abc-", "defghijklmn"]),
            (PackagesPlate, "abc_defghijklmn", &["abc_", "defghijklmn"]),
            (PackagesPlate, "abc.defghijklmn", &["abc.", "defghijklmn"]),
            (PackagesPlate, "abc/defghijklmn", &["abc/", "defghijklmn"]),
            (PackagesPlate, "abc:defghijklmn", &["abc:defghijklm", "n"]),
            (
                PackagesPlate,
                "a/b-c.d_efghijklm",
                &["a/b-c.d_", "efghijklm"],
            ),
            // The joint is the last character that fits, and the first that does not.
            (PackagesPlate, "abcdefghijklm-n", &["abcdefghijklm-", "n"]),
            (PackagesPlate, "abcdefghijklmn-", &["abcdefghijklmn", "-"]),
            (PackagesPlate, "a-cdefghijklmn-", &["a-", "cdefghijklmn-"]),
            // More than one byte to a letter.
            (PackagesPlate, "éééééééééééééé", &["éééééééééééééé"]),
            (PackagesPlate, "ééééééééééééééé", &["éééééééééééééé", "é"]),
            (PackagesPlate, "ééé-ééééééééééé", &["ééé-", "ééééééééééé"]),
        ] {
            let label = Label::new(plate, name, "crates/the whole of it");
            assert_eq!(lines(&label), expected, "{name}");
            assert_eq!(label.full(), "crates/the whole of it");
        }
    }

    #[test]
    fn a_second_line_that_is_still_too_long_is_an_ellipsis_and_the_end() {
        for (plate, name, expected) in [
            (
                Functions,
                "given_a_token_allowing_the_tool_when_claims_are_built_then_audience_scopes_and_times_are_the_routed_motifs",
                ["given_a_token_", "…the_routed_motifs"],
            ),
            // A rest as long as the line, and one longer.
            (
                PackagesPlate,
                "abc-defghijklmnopq",
                ["abc-", "defghijklmnopq"],
            ),
            (
                PackagesPlate,
                "abc-defghijklmnopqr",
                ["abc-", "…fghijklmnopqr"],
            ),
            (
                Files,
                "abc-defghijklmnopqrstuvwxyz",
                ["abc-", "…hijklmnopqrstuvwxyz"],
            ),
            // Only what stands before the first joint goes.
            (
                PackagesPlate,
                "abc-defghijklmno.ijk-lm_nopq",
                ["abc-", "…ijk-lm_nopq"],
            ),
            (
                PackagesPlate,
                "abc-defghijklmno/pqrstuv",
                ["abc-", "…pqrstuv"],
            ),
            // The first of the 13 characters kept is a joint, or the last that is not kept.
            (
                PackagesPlate,
                "abc-defghijklmno-pqrstuvwxyza",
                ["abc-", "…pqrstuvwxyza"],
            ),
            (
                PackagesPlate,
                "abc-defghijklmno-pqrstuvwxyzab",
                ["abc-", "…pqrstuvwxyzab"],
            ),
            // A name that ends in a joint keeps its end.
            (
                PackagesPlate,
                "abc-defghijklmnopqrstu_",
                ["abc-", "…jklmnopqrstu_"],
            ),
            (
                PackagesPlate,
                "abc-defghijklmnopqrst__",
                ["abc-", "…jklmnopqrst__"],
            ),
            (
                PackagesPlate,
                "abc-defghijklm_nopqrst_",
                ["abc-", "…nopqrst_"],
            ),
            (
                PackagesPlate,
                "ééé-éééééééééééééééé",
                ["ééé-", "…ééééééééééééé"],
            ),
            (
                PackagesPlate,
                "------------------------------",
                ["--------------", "…-------------"],
            ),
        ] {
            let label = Label::new(plate, name, name);
            assert_eq!(lines(&label), expected, "{name}");
            assert_eq!(label.full(), name);
        }
    }

    /// The label of each Package that is drawn, but for the root: its lines and its full name.
    fn labels_of(base: &Snapshot, head: &Snapshot, diff: &Diff) -> Vec<(String, String)> {
        let blocks = on(&scene(base, head, diff).unwrap(), PackagesPlate);
        let labels = blocks.iter().filter(|b| b.id != package_id("")).map(|b| {
            let label = &b.label;
            (lines(label).join("|"), label.full().to_owned())
        });
        labels.collect()
    }

    /// The Snapshot with these Packages, each in a folder that is its number.
    fn holding(snapshot: &Snapshot, packages: &[(&str, PackageKind)]) -> Snapshot {
        let folder = |n: usize| path(&format!("p{n:02}"));
        let packages = packages.iter().enumerate();
        let packages =
            packages.map(|(n, (name, kind))| Package::new(folder(n), name, *kind).unwrap());
        Snapshot::new(
            snapshot.commit().clone(),
            Packages::new(packages.collect()).unwrap(),
            snapshot.files().to_vec(),
            vec![],
            vec![],
        )
        .unwrap()
    }

    #[test]
    fn a_scope_that_two_npm_packages_share_is_left_off_unless_two_names_would_be_equal() {
        for of in [
            &[
                ("@polyphony/fugue", Npm, "fugue"),
                ("@polyphony/counterpoint", Npm, "@polyphony/|counterpoint"),
                ("counterpoint", Crate, "counterpoint"),
            ][..],
            // What is left is broken like any other name, and only what is left counts.
            &[
                ("@polyphony/motif-repertoire", Npm, "motif-|repertoire"),
                ("@polyphony/abcdefghijklmn", Npm, "abcdefghijklmn"),
            ],
            // A scope of one Package is a part of its name.
            &[
                ("@solo/x", Npm, "@solo/x"),
                ("@solitary/fugue", Npm, "@solitary/|fugue"),
                ("x", Crate, "x"),
            ],
            // Only `@a/` is shared, so only it is left off.
            &[
                ("@a/x", Npm, "x"),
                ("@a/y", Npm, "y"),
                ("@b/x", Npm, "@b/x"),
            ],
            // Both are shared, and both have an `x`.
            &[
                ("@a/x", Npm, "@a/|x"),
                ("@a/y", Npm, "y"),
                ("@b/x", Npm, "@b/|x"),
                ("@b/z", Npm, "z"),
            ],
            // A crate has no scope, whatever it is called.
            &[("@a/x", Npm, "@a/x"), ("@a/y", Crate, "@a/y")],
            &[
                ("@a/x", Npm, "x"),
                ("@a/y", Npm, "y"),
                ("@a/z", Crate, "@a/z"),
            ],
            // Nor has a name without an `@` at the start or without a `/`.
            &[("a@b/x", Npm, "a@b/x"), ("a@b/y", Npm, "a@b/y")],
            &[("@ax", Npm, "@ax"), ("@ay", Npm, "@ay")],
            // Nothing comes after this one.
            &[("@a/", Npm, "@a/"), ("@a/x", Npm, "@a/x")],
            &[("@a/", Npm, "@a/"), ("@a/x", Npm, "x"), ("@a/y", Npm, "y")],
            // It ends at the first `/`.
            &[("@a/b/x", Npm, "b/x"), ("@a/c/x", Npm, "c/x")],
            &[("@a/(root)", Npm, "@a/|(root)"), ("@a/y", Npm, "y")],
        ] {
            let packages: Vec<_> = of.iter().map(|(name, kind, _)| (*name, *kind)).collect();
            let (base, head) = (base(&[], &[]), holding(&head(&[], &[]), &packages));
            let expected: Vec<_> = of
                .iter()
                .map(|(name, _, label)| (label.to_string(), name.to_string()))
                .collect();
            assert_eq!(labels_of(&base, &head, &diff(vec![])), expected);
        }
    }

    #[test]
    fn a_scope_that_is_kept_and_the_name_after_it_are_each_cut_to_14_characters() {
        for (scope, name, expected) in [
            ("@long-organisation/", "x", ["@long-organis…", "x"]),
            ("@twelve-char/", "x", ["@twelve-char/", "x"]),
            ("@twelve-chars/", "x", ["@twelve-chars/", "x"]),
            ("@twelve-charss/", "x", ["@twelve-chars…", "x"]),
            ("@éééééééééééé/", "x", ["@éééééééééééé/", "x"]),
            ("@ééééééééééééé/", "x", ["@éééééééééééé…", "x"]),
            // There is no third line for a joint to break the name to.
            ("@a/", "repertoire-was", ["@a/", "repertoire-was"]),
            ("@a/", "repertoire-wasm", ["@a/", "…wasm"]),
            ("@a/", "abcdefghijklmno", ["@a/", "…cdefghijklmno"]),
        ] {
            let full = format!("{scope}{name}");
            let other = format!("{scope}other");
            let packages = [(full.as_str(), Npm), (&other, Npm), (name, Crate)];
            let (base, head) = (base(&[], &[]), holding(&head(&[], &[]), &packages));
            let labels = labels_of(&base, &head, &diff(vec![]));
            assert_eq!(labels[0], (expected.join("|"), full.clone()));
            assert_eq!(labels[1], ("other".to_owned(), other.clone()));
            assert_eq!(
                Label::under_scope(scope, name, &full)
                    .lines()
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }

    #[test]
    fn a_package_that_only_the_base_has_counts_for_the_scopes_if_it_is_drawn() {
        for (packages, drawn, not_drawn) in [
            // Without the one that is gone, no other has the scope.
            (
                &[("@a/x", Npm), ("@a/y", Npm)][..],
                &["x", "y"][..],
                &["@a/x"][..],
            ),
            // Without the crate that is gone, no other is called `x`.
            (
                &[("@a/x", Npm), ("@a/y", Npm), ("x", Crate)],
                &["@a/|x", "y", "x"],
                &["x", "y"],
            ),
        ] {
            // The last is gone, and is drawn if a File was deleted in it.
            let last = packages.len() - 1;
            let gone = format!("p{last:02}/f.rs");
            let before = holding(&base(&[], &[(&gone, 1)]), packages);
            let after = holding(&head(&[], &[]), &packages[..last]);
            for (changes, expected) in [
                (vec![(gone.as_str(), FileStatus::Deleted)], drawn),
                (vec![], not_drawn),
            ] {
                let labels = labels_of(&before, &after, &diff(changes)).into_iter();
                let labels: Vec<_> = labels.map(|(label, _)| label).collect();
                assert_eq!(labels, expected);
            }
        }
    }

    /// The labels when the folder `old` became `p00`: the Package as it is now, the others of the
    /// head, and the Package as it was.
    fn labels_after_a_move(of: &[(&str, PackageKind)]) -> Vec<String> {
        let (name, kind) = of[0];
        let was = Package::new(path("old"), name, kind).unwrap();
        let before = base(&[], &[("old/f.rs", 1)]);
        let before = Snapshot::new(
            commit('a'),
            Packages::new(vec![was]).unwrap(),
            before.files().to_vec(),
            vec![],
            vec![],
        )
        .unwrap();
        let after = holding(&head(&[], &[("p00/f.rs", 1)]), of);
        let diff = diff(vec![("p00/f.rs", renamed("old/f.rs"))]);
        let mut blocks = on(&scene(&before, &after, &diff).unwrap(), PackagesPlate);
        blocks.retain(|block| block.id != package_id(""));
        blocks.sort_by_key(|block| block.id == package_id("old"));
        blocks.iter().map(|b| lines(&b.label).join("|")).collect()
    }

    #[test]
    fn a_package_whose_folder_was_renamed_does_not_keep_its_scope_for_itself() {
        // Alone it is two Packages with one scope.
        assert_eq!(labels_after_a_move(&[("@a/x", Npm)]), ["x", "x"]);
        assert_eq!(
            labels_after_a_move(&[("@a/x", Npm), ("@a/y", Npm)]),
            ["x", "y", "x"]
        );
        // A crate has the name too.
        assert_eq!(
            labels_after_a_move(&[("@a/x", Npm), ("x", Crate)]),
            ["@a/|x", "x", "@a/|x"]
        );
    }

    #[test]
    fn a_package_both_have_is_called_by_its_name_in_the_head() {
        let (base, head) = (base(&[("p", "old")], &[]), head(&[("p", "new")], &[]));
        let scene = scene(&base, &head, &diff(vec![])).unwrap();
        assert_eq!(
            scene.blocks[1].label,
            Label::new(PackagesPlate, "new", "new")
        );
    }

    #[test]
    fn a_file_is_called_by_its_file_name_and_keeps_its_path() {
        let at = "src/deep/a_file_with_a_rather_long_name.rs";
        let files = [("README.md", 1), (at, 1)];
        let diff = diff(files.map(|(at, _)| (at, FileStatus::Added)).to_vec());
        let scene = scene(&base(&[], &[]), &head(&[], &files), &diff).unwrap();
        let blocks = on(&scene, Files);
        let labels = blocks.iter().map(|b| (lines(&b.label), b.label.full()));
        assert_eq!(
            labels.collect::<Vec<_>>(),
            [
                (vec!["README.md"], "README.md"),
                (vec!["a_file_with_a_", "rather_long_name.rs"], at),
            ]
        );
    }

    #[test]
    fn a_function_is_called_by_the_last_part_of_its_name_and_keeps_the_whole() {
        for (name, short) in [
            ("f", "f"),
            ("Type::method", "method"),
            ("Type::method#2", "method#2"),
            ("<T as From<a::B>>::from", "from"),
            ("outer::inner::g", "g"),
            ("Class.method", "method"),
            ("Class.#secret", "#secret"),
            ("outer.a::b.c", "c"),
            ("odd::", "odd::"),
            ("odd.", "odd."),
            ("a::odd.", "a::odd."),
            ("Type::a_name_of_20_letters", "a_name_of_20_letters"),
            ("Type::a_name_of_21_letters_", "a_name_of_21_|letters_"),
        ] {
            let head = having(&head(&[], &[("a", 1)]), &[("a", name, 1, 1)]);
            let diff = diff(vec![("a", FileStatus::Added)]);
            let edit = [edited("a", name, FunctionEdit::Added)];
            let scene = scene_with(&base(&[], &[]), &head, &diff, &edit).unwrap();
            let label = &scene.blocks[2].label;
            assert_eq!(
                (lines(label).join("|").as_str(), label.full()),
                (short, name)
            );
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

        #[test]
        fn no_line_is_too_long_or_empty_and_both_come_from_the_name(
            name in "[ab…é_./-]{1,50}|[a-z]{1,8}([-_./][a-z]{1,12}){0,8}",
            plate in prop::sample::select(vec![PackagesPlate, Files, Functions]),
        ) {
            let longest = if plate == PackagesPlate { 14 } else { 20 };
            let label = Label::new(plate, &name, &name);
            let lines = lines(&label);
            for line in &lines {
                prop_assert!((1..=longest).contains(&line.chars().count()), "{:?}", lines);
            }
            prop_assert_eq!(lines.len() == 1, name.chars().count() <= longest);
            if lines.concat() != name {
                prop_assert_eq!(lines.len(), 2);
                prop_assert!(name.starts_with(lines[0]));
                let end = lines[1].strip_prefix('…').unwrap();
                prop_assert!(!end.is_empty() && name.ends_with(end));
                // Something is left out, and not without need.
                let rest = &name[lines[0].len()..];
                prop_assert!(rest.chars().count() > longest);
            }
        }
    }

    #[test]
    fn each_plate_has_a_name() {
        let names = [PlateName::Packages, PlateName::Files, PlateName::Functions];
        assert_eq!(
            names.map(|name| name.to_string()),
            ["Packages", "Files", "Functions"]
        );
    }
}

mod refusals {
    use super::*;

    #[test]
    fn a_snapshot_of_another_commit_is_refused() {
        let (base, head, diff) = (base(&[], &[]), head(&[], &[]), diff(vec![]));
        let other = |expected, found| {
            Err(MapError::OtherCommit {
                expected: commit(expected),
                found: commit(found),
            })
        };
        assert_eq!(scene(&head, &head, &diff), other('a', 'b'));
        assert_eq!(scene(&base, &base, &diff), other('b', 'a'));
    }

    #[test]
    fn a_file_of_the_diff_that_its_snapshot_lacks_is_refused() {
        let both = [("a", 1)];
        for (status, in_base, in_head, missing) in [
            (FileStatus::Added, &[][..], &[][..], "a"),
            (FileStatus::Modified, &both, &[], "a"),
            (FileStatus::Modified, &[], &both, "a"),
            (FileStatus::Deleted, &[], &both, "a"),
            (renamed("b"), &both, &both, "b"),
            (renamed("b"), &[("b", 1)], &[("b", 1)], "a"),
        ] {
            let (base, head) = (base(&[], in_base), head(&[], in_head));
            assert_eq!(
                scene(&base, &head, &diff(vec![("a", status)])),
                Err(MapError::FileMissing(path(missing)))
            );
        }
    }

    #[test]
    fn a_function_change_that_does_not_belong_is_refused() {
        use FunctionEdit::{Added, Body, Removed};
        let files = [("a", 9), ("c", 9), ("same", 9)];
        let base = having(
            &base(&[], &[("a", 9), ("from", 9), ("same", 9), ("gone", 9)]),
            &[
                ("a", "f", 1, 1),
                ("a", "old", 1, 1),
                ("from", "f", 1, 1),
                ("same", "f", 1, 1),
            ],
        );
        let head = having(
            &head(&[], &[files[0], files[1], files[2], ("to", 9)]),
            &[
                ("a", "f", 1, 1),
                ("a", "new", 1, 1),
                ("c", "f", 1, 1),
                ("same", "f", 1, 1),
                ("to", "f", 1, 1),
            ],
        );
        let diff = diff(vec![
            ("a", FileStatus::Modified),
            ("c", FileStatus::Added),
            ("gone", FileStatus::Deleted),
            ("to", renamed("from")),
        ]);
        let refused =
            |functions: &[FunctionChange]| scene_with(&base, &head, &diff, functions).unwrap_err();
        let missing = |at, name| MapError::FunctionMissing(function_in(at, name));
        assert_eq!(refused(&[edited("a", "old", Body)]), missing("a", "old"));
        assert_eq!(refused(&[edited("a", "new", Removed)]), missing("a", "new"));
        assert_eq!(refused(&[edited("gone", "f", Added)]), missing("gone", "f"));

        let outside = |at| MapError::FunctionOutsideDiff(function_in(at, "f"));
        assert_eq!(refused(&[edited("same", "f", Body)]), outside("same"));
        assert_eq!(refused(&[edited("same", "f", Removed)]), outside("same"));
        // The base has no `c` and no `to`, and the head no `from`.
        assert_eq!(refused(&[edited("c", "f", Removed)]), outside("c"));
        assert_eq!(refused(&[edited("to", "f", Removed)]), outside("to"));
        assert_eq!(refused(&[edited("from", "f", Body)]), outside("from"));

        let twice = |at| MapError::FunctionTwice(function_in(at, "f"));
        let f = edited("a", "f", Body);
        assert_eq!(
            refused(&[f.clone(), edited("a", "new", Added), f]),
            twice("a")
        );
        // One id from two paths.
        let both = [edited("from", "f", Removed), edited("to", "f", Added)];
        assert_eq!(refused(&both), twice("to"));
    }
}

mod any_pull_request {
    use super::*;

    #[derive(Debug)]
    struct Generated {
        base: Snapshot,
        head: Snapshot,
        diff: Diff,
        functions: Vec<FunctionChange>,
        slots: SlotTable,
    }

    impl Generated {
        fn change(&self) -> Change<'_> {
            Change {
                functions: &self.functions,
                ..change(&self.base, &self.head, &self.diff)
            }
        }
    }

    /// Folder `n`. Each odd one lies in the even one before it.
    fn folder(n: usize) -> String {
        match n % 2 {
            0 => format!("p{n}"),
            _ => format!("p{}/q{n}", n - 1),
        }
    }

    fn by_ref(files: &[(String, u64)]) -> Vec<(&str, u64)> {
        files
            .iter()
            .map(|(at, lines)| (at.as_str(), *lines))
            .collect()
    }

    fn named(functions: &[(String, String, u32, u32)]) -> Vec<(&str, &str, u32, u32)> {
        functions
            .iter()
            .map(|(at, name, first, last)| (at.as_str(), name.as_str(), *first, *last))
            .collect()
    }

    /// Up to 199 Packages and the root, of which the base, the head or both have some; a File in
    /// some of them, changed or not, with up to two changed Functions; and a table with some of
    /// them and some that are gone.
    fn generated() -> impl Strategy<Value = Generated> {
        let members = prop::collection::btree_map(0..199_usize, 1..4_u8, 0..199);
        let function = (0..5_u8, 0..9_u32, 0..200_u32, any::<bool>());
        let functions = prop::collection::vec(function, 0..3);
        let file = (
            0..210_usize,
            0..210_usize,
            0..5_u8,
            0..40_000_u64,
            functions,
        );
        let files = prop::collection::vec(file, 0..60);
        let held = prop::collection::vec((0..210_usize, 0..250_u32), 0..150);
        (members, files, held).prop_map(|(members, files, held)| {
            let folders: Vec<_> = members.iter().map(|(n, on)| (folder(*n), *on)).collect();
            let of = |side: u8| -> Vec<(&str, &str)> {
                let on_it = folders.iter().filter(|(_, on)| on & side != 0);
                on_it.map(|(at, _)| (at.as_str(), at.as_str())).collect()
            };
            let (mut old, mut new, mut changes) = (vec![], vec![], vec![]);
            let (mut were, mut are, mut functions) = (vec![], vec![], vec![]);
            for (n, (at, from, status, lines, inside)) in files.into_iter().enumerate() {
                let ending = ["_test.rs", ".rs", ".md"][n % 3];
                let at = format!("{}/f{n}{ending}", folder(at));
                // Another Kind than it has now.
                let from = format!("{}/old{n}{}", folder(from), [".rs", ".md", ""][n % 3]);
                let status = match status {
                    0 => None,
                    1 => Some(FileStatus::Added),
                    2 => Some(FileStatus::Deleted),
                    3 => Some(FileStatus::Modified),
                    _ => Some(renamed(&from)),
                };
                for (m, (edit, first, count, is_test)) in inside.into_iter().enumerate() {
                    let edit = match (&status, edit) {
                        (None, _) => continue,
                        (Some(FileStatus::Added), _) => FunctionEdit::Added,
                        (Some(FileStatus::Deleted), _) => FunctionEdit::Removed,
                        (_, 0) => FunctionEdit::Added,
                        (_, 1) => FunctionEdit::Removed,
                        (_, 2) => FunctionEdit::Signature,
                        (_, 3) => FunctionEdit::Body,
                        _ => FunctionEdit::DocOnly,
                    };
                    let is_old = edit == FunctionEdit::Removed;
                    let in_it = u32::try_from(if is_old { lines / 2 } else { lines }).unwrap();
                    if in_it <= first {
                        continue;
                    }
                    let its_path = match &status {
                        Some(FileStatus::Renamed { .. }) if is_old => &from,
                        _ => &at,
                    };
                    // Named against their order, so that names and lines disagree.
                    let name = format!("f{}", 9 - m);
                    let last = in_it.min(first + 1 + count);
                    let side = if is_old { &mut were } else { &mut are };
                    side.push((its_path.clone(), name.clone(), first + 1, last));
                    functions.push(edited_test(its_path, &name, edit, is_test));
                }
                match &status {
                    Some(FileStatus::Added) => {}
                    Some(FileStatus::Renamed { .. }) => old.push((from, lines / 2)),
                    _ => old.push((at.clone(), lines / 2)),
                }
                if status != Some(FileStatus::Deleted) {
                    new.push((at.clone(), lines));
                }
                changes.extend(status.map(|status| (at, status)));
            }
            let mut entries: Vec<SlotEntry> = vec![];
            for (n, slot) in held {
                let new = entry(None, package_id(&folder(n)), slot);
                if entries
                    .iter()
                    .all(|e| e.child != new.child && e.slot != new.slot)
                {
                    entries.push(new);
                }
            }
            Generated {
                base: having(&base(&of(1), &by_ref(&old)), &named(&were)),
                head: having(&head(&of(2), &by_ref(&new)), &named(&are)),
                functions,
                diff: diff(
                    changes
                        .iter()
                        .map(|(p, s)| (p.as_str(), s.clone()))
                        .collect(),
                ),
                slots: SlotTable::new(entries).unwrap(),
            }
        })
    }

    fn apart(one: &Block, other: &Block) -> bool {
        one.x + one.width <= other.x
            || other.x + other.width <= one.x
            || one.y + one.depth <= other.y
            || other.y + other.depth <= one.y
    }

    fn lies_on(block: &Block, sheet: &Sheet) -> bool {
        sheet.x <= block.x
            && sheet.y <= block.y
            && block.x + block.width <= sheet.x + sheet.width
            && block.y + block.depth <= sheet.y + sheet.depth
    }

    /// The folder of the deepest Package that holds a File, worked out by itself.
    fn holder<'a>(packages: &[&'a str], file: &str) -> &'a str {
        let holds = |folder: &&&str| folder.is_empty() || file.starts_with(&format!("{folder}/"));
        packages
            .iter()
            .filter(holds)
            .max_by_key(|p| p.len())
            .unwrap()
    }

    fn folders(snapshot: &Snapshot) -> Vec<&str> {
        snapshot
            .packages()
            .iter()
            .map(|package| match package.root() {
                PackageRoot::Repository => "",
                PackageRoot::Folder(at) => at.as_str(),
            })
            .collect()
    }

    /// The state and height every Package has to have, worked out the slow way.
    fn expected_packages(of: &Generated) -> BTreeMap<BlockId, (PackageState, f64)> {
        let (old, new) = (folders(&of.base), folders(&of.head));
        let lines = |side: &Snapshot, packages: &[&str], folder: &str| -> u64 {
            let its = side.files().iter();
            its.filter(|f| f.path().as_str().ends_with(".rs"))
                .filter(|f| holder(packages, f.path().as_str()) == folder)
                .map(|f| f.lines().get())
                .sum()
        };
        let mut expected = BTreeMap::new();
        for folder in &new {
            let is_in_it = |file: &&FileChange| {
                let side = if *file.status() == FileStatus::Deleted {
                    &old
                } else {
                    &new
                };
                holder(side, file.path().as_str()) == *folder
            };
            let its: Vec<_> = of.diff.files().iter().filter(|f| is_in_it(f)).collect();
            let state = match its.is_empty() {
                true => PackageState::Untouched,
                false => PackageState::Changed(kinds_of(&its)),
            };
            expected.insert(package_id(folder), (state, lines(&of.head, &new, folder)));
        }
        for folder in old.iter().filter(|folder| !new.contains(folder)) {
            let was_in_it = |file: &&FileChange| {
                let before = file.base_path().map(RepoPath::as_str);
                before.is_some_and(|at| holder(&old, at) == *folder)
            };
            let its: Vec<_> = of.diff.files().iter().filter(was_in_it).collect();
            if !its.is_empty() {
                let state = PackageState::Removed(kinds_of(&its));
                let lines = lines(&of.base, &old, folder);
                expected.insert(package_id(folder), (state, lines));
            }
        }
        let with_height = |(id, (state, lines))| (id, (state, height(lines, 1000.0)));
        expected.into_iter().map(with_height).collect()
    }

    /// The Kinds these Files have where they are now.
    fn kinds_of(files: &[&FileChange]) -> Kinds {
        let of: Vec<_> = files.iter().map(|file| kind_of(file.path())).collect();
        kinds(&of)
    }

    fn height(lines: u64, per: f64) -> f64 {
        (lines as f64 / per).clamp(0.75, 30.0)
    }

    type Expected = (BlockId, Option<BlockId>, f64, BlockState);

    /// The id, parent, height and state of every File and then every Function, in their order,
    /// worked out the slow way.
    fn expected_changes(of: &Generated, slots: &SlotTable) -> (Vec<Expected>, Vec<Expected>) {
        let (old, new) = (folders(&of.base), folders(&of.head));
        let mut files = vec![];
        for file in of.diff.files() {
            let is_removed = *file.status() == FileStatus::Deleted;
            let (side, packages) = if is_removed {
                (&of.base, &old)
            } else {
                (&of.head, &new)
            };
            let package = package_id(holder(packages, file.path().as_str()));
            let lines = side.file(file.path()).unwrap().lines().get();
            let kind = kind_of(file.path());
            let state = BlockState::File { kind, is_removed };
            let block = (
                file_id(file.path().as_str()),
                Some(package.clone()),
                height(lines, 40.0),
                state,
            );
            files.push(((slots.slot(None, &package), file.path().clone()), block));
        }
        files.sort_by(|(one, _), (other, _)| one.cmp(other));

        let mut functions = vec![];
        for edited in &of.functions {
            let (edit, id) = (edited.edit(), edited.id());
            let is_old = edit == FunctionEdit::Removed;
            let side = if is_old { &of.base } else { &of.head };
            let its_file = |file: &&FileChange| match is_old {
                true => file.base_path() == Some(&id.path),
                false => *file.path() == id.path,
            };
            let file = of.diff.files().iter().find(its_file).unwrap().path();
            let place = files.iter().position(|((_, at), _)| at == file).unwrap();
            let lines = side.functions().iter().find(|f| f.id == *id).unwrap().lines;
            let (first, last) = (lines.first().get(), lines.last().get());
            let is_test = edited.is_test() || kind_of(file) == Kind::Tests;
            let block = (
                BlockId::function(file, &id.name),
                Some(BlockId::file(file)),
                height(u64::from(last - first + 1), 4.0),
                BlockState::Function { edit, is_test },
            );
            functions.push(((place, first, id.name.clone()), block));
        }
        functions.sort_by(|(one, _), (other, _)| one.cmp(other));
        let blocks = files.into_iter().map(|(_, block)| block).collect();
        (
            blocks,
            functions.into_iter().map(|(_, block)| block).collect(),
        )
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

        #[test]
        fn every_block_has_a_place_and_an_id_of_its_own(of in generated()) {
            let change = of.change();
            let (scene, after) = lay_out(&change, &of.slots).unwrap();

            let names: Vec<_> = scene.plates.iter().map(|plate| plate.name).collect();
            prop_assert_eq!(names, [PlateName::Packages, PlateName::Files, PlateName::Functions]);
            let ids: BTreeSet<_> = scene.blocks.iter().map(|block| &block.id).collect();
            prop_assert_eq!(ids.len(), scene.blocks.len());
            for (n, block) in scene.blocks.iter().enumerate() {
                let plate = scene.plates.iter().find(|plate| plate.name == block.plate).unwrap();
                prop_assert!(lies_on(block, &plate.sheet), "{:?}", block);
                for other in &scene.blocks[..n] {
                    prop_assert!(block.plate != other.plate || apart(block, other));
                }
                prop_assert!((0.75..=30.0).contains(&block.height));
            }

            let packages = scene.blocks.iter().filter_map(|block| match block.state {
                BlockState::Package(state) => Some((block.id.clone(), (state, block.height))),
                _ => None,
            });
            prop_assert_eq!(packages.collect::<BTreeMap<_, _>>(), expected_packages(&of));
            let (files, functions) = expected_changes(&of, &after);
            for (plate, row, expected) in [
                (PlateName::Files, 90.0, files),
                (PlateName::Functions, 122.0, functions),
            ] {
                let blocks = on(&scene, plate);
                for (n, block) in (0_u32..).zip(&blocks) {
                    let place = (f64::from(n % 3) * (800.0 / 3.0), f64::from(n / 3) * row);
                    prop_assert_eq!((block.x, block.y), place);
                }
                let found = blocks.into_iter().map(|b| (b.id, b.parent, b.height, b.state));
                prop_assert_eq!(found.collect::<Vec<_>>(), expected);
            }
            let above = |plate| match plate {
                PlateName::Packages => None,
                PlateName::Files => Some(PlateName::Packages),
                PlateName::Functions => Some(PlateName::Files),
            };
            for block in &scene.blocks {
                let parent = scene.blocks.iter().find(|other| Some(&other.id) == block.parent.as_ref());
                prop_assert_eq!(parent.map(|parent| parent.plate), above(block.plate));
                prop_assert_eq!(parent.is_some(), block.parent.is_some());
            }

            let depths = [
                (PlateName::Packages, 90.0),
                (PlateName::Files, 90.0),
                (PlateName::Functions, 122.0),
            ];
            let depths = depths.map(|(plate, row)| {
                on(&scene, plate).iter().map(|block| block.y).fold(0.0, f64::max) + row
            });
            prop_assert_eq!(&scene.plates, &plates(depths));

            // Nothing that has a slot moves.
            for old in of.slots.entries() {
                prop_assert_eq!(after.slot(None, &old.child), Some(old.slot));
            }
            prop_assert_eq!(lay_out(&change, &after).unwrap(), (scene, after));
        }
    }
}
