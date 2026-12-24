//! Where every Block of the Scene sits, what it is called and what it belongs to.
#![cfg(test)]

use core_rules::map::{BlockId, MapError, Slot, SlotEntry, SlotTable};
use core_rules::model::{PackageRoot, QualifiedName, RepoPath};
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
