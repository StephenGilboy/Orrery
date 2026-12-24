//! Where every Block of the Scene sits, what it is called and what it belongs to.
#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};

use core_rules::map::{
    Block, BlockId, BlockState, Change, Label, MapError, PackageState, Plate, PlateName, Scene,
    Sheet, Slot, SlotEntry, SlotTable, lay_out,
};
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, LineCount, Package,
    PackageKind, PackageRoot, Packages, PullRequestId, QualifiedName, RepoPath, Snapshot,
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

/// The Scene of a Pull request on an empty slot table.
fn scene(base: &Snapshot, head: &Snapshot, diff: &Diff) -> Result<Scene, MapError> {
    lay_out(&Change { base, head, diff }, &SlotTable::default()).map(|(scene, _)| scene)
}

fn sheet(depth: f64, elevation: f64) -> Sheet {
    Sheet {
        x: -10.0,
        y: -10.0,
        width: 1280.0,
        depth,
        elevation,
    }
}

fn plates(depths: [f64; 3]) -> Vec<Plate> {
    let [packages, files, functions] = depths;
    vec![
        Plate {
            name: PlateName::Packages,
            sheet: sheet(packages, 400.0),
        },
        Plate {
            name: PlateName::Files,
            sheet: sheet(files, 200.0),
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
        width: 140.0,
        depth: 80.0,
        height,
        label: Label::new(name, name),
        state: BlockState::Package(state),
    }
}

/// The state of each Package that is drawn, by the text of its id.
fn package_states(scene: &Scene) -> Vec<(String, PackageState)> {
    let packages = scene.blocks.iter().map(|block| match block.state {
        BlockState::Package(state) => (block.id.to_string(), state),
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
        let change = Change {
            base: &base,
            head: &head,
            diff: &diff,
        };
        let (scene, slots_after) = lay_out(&change, &given).unwrap();

        let expected = Scene {
            plates: plates([200.0, 200.0, 200.0]),
            blocks: vec![
                package_block("web", "@orrery/web", (160.0, 0.0), 3.0, Untouched),
                package_block("old", "gone", (320.0, 0.0), 6.0, Removed),
                package_block("", "(root)", (480.0, 0.0), 44.0, Untouched),
                package_block("crates/a/in", "inner", (640.0, 0.0), 4.5, Untouched),
                package_block("crates/a", "a", (160.0, 100.0), 8.0, Changed),
            ],
        };
        assert_eq!(scene, expected);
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
            let change = Change {
                base: &base,
                head: &head,
                diff: &diff,
            };
            let (scene, after) = lay_out(&change, &given).unwrap();
            assert_eq!(after, given);
            let corner = |b: &Block| (b.id.clone(), b.x, b.y);
            scene.blocks.iter().map(corner).collect::<Vec<_>>()
        };
        let one = corners(&[("a/x.rs", 1)], FileStatus::Modified);
        let other = corners(&[("c/y.rs", 7), ("b/z.rs", 9000)], FileStatus::Deleted);
        assert_eq!(one, other);
        assert_eq!(one[3], (package_id("b"), 0.0, 100.0));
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
            ("package:", Changed),
            ("package:deleted", Removed),
            ("package:modified", Removed),
            ("package:renamed", Removed),
            ("package:stays", Untouched),
            ("package:to", Changed),
        ]
        .map(|(id, state)| (id.to_owned(), state));
        assert_eq!(package_states(&scene), expected);
        // Its lines are the base's.
        assert_eq!(scene.blocks[1].height, 120.0);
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
            ("package:added", Changed),
            ("package:deleted", Changed),
            ("package:modified", Changed),
            ("package:outer", Untouched),
            ("package:outer/in", Changed),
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
            ("package:p/in", Changed),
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
            assert_eq!(package_states(&scene), [("package:".to_owned(), Changed)]);
        }
    }

    #[test]
    fn a_removed_package_counts_every_line_it_had() {
        let base = base(&[("p", "p")], &[("p/a.rs", 1000), ("p/b.rs", 1000)]);
        let head = head(&[], &[("p/b.rs", 1000)]);
        let scene = scene(&base, &head, &diff(vec![("p/a.rs", FileStatus::Deleted)])).unwrap();
        assert_eq!(scene.blocks[1].height, 8.0);
    }

    #[test]
    fn a_package_that_is_gone_does_not_deepen_the_sheets() {
        let (base, head, diff) = (base(&[], &[]), head(&[], &[]), diff(vec![]));
        let change = Change {
            base: &base,
            head: &head,
            diff: &diff,
        };
        let (scene, _) = lay_out(&change, &slots(&[("gone", 9)])).unwrap();
        assert_eq!(scene.plates, plates([100.0; 3]));
    }

    #[test]
    fn a_package_counts_the_lines_of_its_rust_and_typescript_files_between_3_and_120() {
        for (files, height) in [
            (vec![("a.rs", 11_825)], 47.3),
            (vec![], 3.0),
            (vec![("a.rs", 749)], 3.0),
            (vec![("a.rs", 750)], 3.0),
            (vec![("a.rs", 751)], 3.004),
            (vec![("a.rs", 29_999)], 119.996),
            (vec![("a.rs", 30_000)], 120.0),
            (vec![("a.rs", 30_001)], 120.0),
            (vec![("a.rs", u64::MAX), ("b.rs", 1)], 120.0),
            (
                vec![
                    ("a.rs", 1000),
                    ("b.ts", 2000),
                    ("c.tsx", 4000),
                    ("d.mts", 8000),
                    ("e/f.d.cts", 10_000),
                ],
                100.0,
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
                3.0,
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
            plates: plates([100.0; 3]),
            blocks: vec![package_block("", "(root)", (0.0, 0.0), 3.0, Untouched)],
        };
        assert_eq!(scene(&base, &head, &diff(vec![])), Ok(expected));
    }

    #[test]
    fn a_sheet_has_a_row_for_every_eight_slots() {
        let (base, head) = (base(&[], &[]), head(&[], &[]));
        let change = Change {
            base: &base,
            head: &head,
            diff: &diff(vec![]),
        };
        for (slot, depth) in [(7, 100.0), (8, 200.0), (u32::MAX, 53_687_091_200.0)] {
            let (scene, _) = lay_out(&change, &slots(&[("", slot)])).unwrap();
            assert_eq!(scene.plates, plates([depth; 3]));
        }
    }
}

mod labels {
    use super::*;

    #[test]
    fn a_label_over_24_characters_is_its_first_23_and_an_ellipsis() {
        for (text, short) in [
            ("a", "a"),
            ("abcdefghijklmnopqrstuvwx", "abcdefghijklmnopqrstuvwx"),
            ("abcdefghijklmnopqrstuvwxy", "abcdefghijklmnopqrstuvw…"),
            ("éééééééééééééééééééééééé", "éééééééééééééééééééééééé"),
            ("ééééééééééééééééééééééééé", "ééééééééééééééééééééééé…"),
        ] {
            let label = Label::new(text, "crates/the whole of it");
            assert_eq!(label.short(), short);
            assert_eq!(label.full(), "crates/the whole of it");
        }
    }

    #[test]
    fn a_package_is_called_by_its_name_and_keeps_the_whole_of_it() {
        let packages = [("a", "@orrery/a-package-with-a-long-name")];
        let (base, head) = (base(&packages, &[]), head(&packages, &[]));
        let scene = scene(&base, &head, &diff(vec![])).unwrap();
        assert_eq!(scene.blocks[1].label.short(), "@orrery/a-package-with-…");
        assert_eq!(
            scene.blocks[1].label.full(),
            "@orrery/a-package-with-a-long-name"
        );
    }

    #[test]
    fn a_package_both_have_is_called_by_its_name_in_the_head() {
        let (base, head) = (base(&[("p", "old")], &[]), head(&[("p", "new")], &[]));
        let scene = scene(&base, &head, &diff(vec![])).unwrap();
        assert_eq!(scene.blocks[1].label, Label::new("new", "new"));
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
}

mod any_pull_request {
    use super::*;

    #[derive(Debug)]
    struct Generated {
        base: Snapshot,
        head: Snapshot,
        diff: Diff,
        slots: SlotTable,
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

    /// Up to 199 Packages and the root, of which the base, the head or both have some; a File in
    /// some of them, changed or not; and a table with some of them and some that are gone.
    fn generated() -> impl Strategy<Value = Generated> {
        let members = prop::collection::btree_map(0..199_usize, 1..4_u8, 0..199);
        let files =
            prop::collection::vec((0..210_usize, 0..210_usize, 0..5_u8, 0..40_000_u64), 0..60);
        let held = prop::collection::vec((0..210_usize, 0..250_u32), 0..150);
        (members, files, held).prop_map(|(members, files, held)| {
            let folders: Vec<_> = members.iter().map(|(n, on)| (folder(*n), *on)).collect();
            let of = |side: u8| -> Vec<(&str, &str)> {
                let on_it = folders.iter().filter(|(_, on)| on & side != 0);
                on_it.map(|(at, _)| (at.as_str(), at.as_str())).collect()
            };
            let (mut old, mut new, mut changes) = (vec![], vec![], vec![]);
            for (n, (at, from, status, lines)) in files.into_iter().enumerate() {
                let at = format!("{}/f{n}.rs", folder(at));
                let from = format!("{}/old{n}.rs", folder(from));
                let status = match status {
                    0 => None,
                    1 => Some(FileStatus::Added),
                    2 => Some(FileStatus::Deleted),
                    3 => Some(FileStatus::Modified),
                    _ => Some(renamed(&from)),
                };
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
                base: base(&of(1), &by_ref(&old)),
                head: head(&of(2), &by_ref(&new)),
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
            its.filter(|f| holder(packages, f.path().as_str()) == folder)
                .map(|f| f.lines().get())
                .sum()
        };
        let mut expected = BTreeMap::new();
        for folder in &new {
            let is_in_it = |file: &FileChange| {
                let side = if *file.status() == FileStatus::Deleted {
                    &old
                } else {
                    &new
                };
                holder(side, file.path().as_str()) == *folder
            };
            let changed = of.diff.files().iter().any(is_in_it);
            let state = if changed {
                PackageState::Changed
            } else {
                PackageState::Untouched
            };
            expected.insert(package_id(folder), (state, lines(&of.head, &new, folder)));
        }
        for file in of.diff.files().iter().filter_map(FileChange::base_path) {
            let folder = holder(&old, file.as_str());
            if !new.contains(&folder) {
                let lines = lines(&of.base, &old, folder);
                expected.insert(package_id(folder), (PackageState::Removed, lines));
            }
        }
        let height = |lines: u64| (lines as f64 / 250.0).clamp(3.0, 120.0);
        let with_height = |(id, (state, lines))| (id, (state, height(lines)));
        expected.into_iter().map(with_height).collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

        #[test]
        fn every_block_has_a_place_and_an_id_of_its_own(of in generated()) {
            let change = Change { base: &of.base, head: &of.head, diff: &of.diff };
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
                prop_assert!((3.0..=120.0).contains(&block.height));
            }

            let packages = scene.blocks.iter().map(|block| match block.state {
                BlockState::Package(state) => (block.id.clone(), (state, block.height)),
            });
            prop_assert_eq!(packages.collect::<BTreeMap<_, _>>(), expected_packages(&of));
            let rows = scene.blocks.iter().map(|block| block.y).fold(0.0, f64::max) / 100.0 + 1.0;
            prop_assert_eq!(&scene.plates, &plates([rows * 100.0; 3]));

            // Nothing that has a slot moves.
            for old in of.slots.entries() {
                prop_assert_eq!(after.slot(None, &old.child), Some(old.slot));
            }
            prop_assert_eq!(lay_out(&change, &after).unwrap(), (scene, after));
        }
    }
}
