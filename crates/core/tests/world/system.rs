//! The System's floor. The numbers were worked out from the text of D-137, apart from the code.

use super::*;
use core_rules::model::GroupKind;
use core_rules::world::Presence;

/// The Packages of Polyphony at c9588bc, as folder and name without its scope.
pub(super) const POLYPHONY: [(&str, &str); 34] = [
    ("crates/antiphon-core", "antiphon-core"),
    ("crates/antiphon-wasm", "antiphon-wasm"),
    ("crates/arpeggio-core", "arpeggio-core"),
    ("crates/arpeggio-wasm", "arpeggio-wasm"),
    ("crates/counterpoint", "counterpoint"),
    ("crates/counterpoint-wasm", "counterpoint-wasm"),
    ("crates/fugue-core", "fugue-core"),
    ("crates/fugue-wasm", "fugue-wasm"),
    ("crates/repertoire-core", "repertoire-core"),
    ("crates/repertoire-wasm", "repertoire-wasm"),
    ("crates/subject-id", "subject-id"),
    ("edge/packages/a11y-testkit", "a11y-testkit"),
    ("edge/packages/access-gate", "access-gate"),
    ("edge/packages/antiphon", "antiphon"),
    ("edge/packages/backup", "backup"),
    ("edge/packages/counterpoint", "counterpoint"),
    ("edge/packages/fugue", "fugue"),
    ("edge/packages/logging", "logging"),
    ("edge/packages/motif", "motif"),
    ("edge/packages/repertoire", "repertoire"),
    ("edge/packages/site-shell", "site-shell"),
    ("edge/packages/testkit", "testkit"),
    ("edge/packages/tonic", "tonic"),
    ("edge/packages/wasm-runtime", "wasm-runtime"),
    ("edge/workers/backup", "backup-worker"),
    ("edge/workers/cadence", "cadence"),
    ("edge/workers/fermata", "fermata"),
    ("edge/workers/mail-capture", "mail-capture"),
    ("edge/workers/motif-antiphon", "motif-antiphon"),
    ("edge/workers/motif-echo", "motif-echo"),
    ("edge/workers/motif-fugue", "motif-fugue"),
    ("edge/workers/motif-repertoire", "motif-repertoire"),
    ("edge/workers/motif-tonic", "motif-tonic"),
    ("edge/workers/overture", "overture"),
];

/// A World of these two Commits, on this table.
fn world(base: &Snapshot, head: &Snapshot, slots: &SlotTable) -> (World, SlotTable) {
    let pull_request = read_me(base.clone(), head.clone());
    place_world(&pull_request.opened(), slots).unwrap()
}

/// The World of one Commit, with a Worker in each of these folders under `workers/`.
fn of_workers(names: &[&str], slots: &SlotTable) -> (World, SlotTable) {
    let folders: Vec<String> = names.iter().map(|name| format!("workers/{name}")).collect();
    let rows: Vec<(&str, &str)> = folders
        .iter()
        .map(String::as_str)
        .zip(names.iter().copied())
        .collect();
    world(
        &snapshot('b', &rows, &[]),
        &snapshot('e', &rows, &[]),
        slots,
    )
}

/// A table with these short names under the System.
fn kept(children: &[(&str, u32)]) -> SlotTable {
    let children = children.iter().map(|(name, slot)| (named(name), *slot));
    table(Some(BlockId::system()), children)
}

fn slot_of(slots: &SlotTable, child: &BlockId) -> Option<u32> {
    slots.slot(Some(&BlockId::system()), child).map(Slot::get)
}

#[test]
fn the_fourteen_groups_of_polyphony_stand_row_by_row_each_as_high_as_its_code_asks() {
    let names: Vec<String> = POLYPHONY
        .iter()
        .map(|(_, name)| format!("@polyphony/{name}"))
        .collect();
    let packages: Vec<(&str, &str)> = POLYPHONY
        .iter()
        .zip(&names)
        .map(|((folder, _), name)| (*folder, name.as_str()))
        .collect();
    // The lines at bafd109, all in one File of the first Package of each group.
    let files = [
        ("crates/antiphon-core/a.rs", 19_656),
        ("crates/arpeggio-core/a.rs", 7_441),
        ("edge/packages/backup/a.ts", 3_057),
        ("edge/workers/cadence/a.ts", 10_522),
        ("crates/counterpoint/a.rs", 40_690),
        ("edge/workers/motif-echo/a.ts", 1_556),
        ("edge/workers/fermata/a.ts", 20_981),
        ("crates/fugue-core/a.rs", 46_091),
        ("edge/workers/mail-capture/a.ts", 1_473),
        ("edge/workers/overture/a.ts", 16_289),
        ("crates/repertoire-core/a.rs", 29_515),
        ("edge/packages/tonic/a.ts", 8_340),
        ("crates/subject-id/a.rs", 10_408),
        ("tools/a.ts", 1_094),
    ];
    let (base, head) = (
        snapshot('b', &packages, &files),
        snapshot('e', &packages, &files),
    );
    let (world, _) = world(&base, &head, &SlotTable::default());

    use GroupKind::{Application, Library, Root, Shared};
    let shared = BlockId::group(&GroupId::Shared);
    let root = BlockId::group(&GroupId::Root);
    let expected = [
        (
            named("antiphon"),
            Application,
            "Antiphon",
            2.5,
            6.0,
            2.607320301143,
        ),
        (
            named("arpeggio"),
            Library,
            "Arpeggio",
            22.5,
            6.0,
            1.732756937363,
        ),
        (
            named("backup"),
            Application,
            "Backup",
            42.5,
            6.0,
            1.418873532794,
        ),
        (
            named("cadence"),
            Application,
            "Cadence",
            62.5,
            6.0,
            1.953348809963,
        ),
        (
            named("counterpoint"),
            Library,
            "Counterpoint",
            82.5,
            6.0,
            4.113301946150,
        ),
        (
            named("echo"),
            Application,
            "Echo",
            2.5,
            26.0,
            1.311405697425,
        ),
        (
            named("fermata"),
            Application,
            "Fermata",
            22.5,
            26.0,
            2.702186977935,
        ),
        (
            named("fugue"),
            Application,
            "Fugue",
            42.5,
            26.0,
            4.500000000000,
        ),
        (
            named("mail-capture"),
            Application,
            "Mail capture",
            62.5,
            26.0,
            1.305463105595,
        ),
        (
            named("overture"),
            Application,
            "Overture",
            82.5,
            26.0,
            2.366251545855,
        ),
        (
            named("repertoire"),
            Application,
            "Repertoire",
            2.5,
            46.0,
            3.313199973965,
        ),
        (
            named("tonic"),
            Application,
            "Tonic",
            22.5,
            46.0,
            1.797123082597,
        ),
        (
            shared,
            Shared,
            "Shared packages",
            42.5,
            46.0,
            1.945186695884,
        ),
        (root, Root, "(root)", 62.5, 46.0, 1.278327656158),
    ];
    assert_eq!(world.groups.len(), 14);
    for (group, (id, kind, name, x, y, height)) in world.groups.iter().zip(expected) {
        assert_eq!(
            (&group.thing.id, group.kind, group.name.as_str()),
            (&id, kind, name)
        );
        assert_eq!(group.thing.presence, Presence::InBoth);
        assert_place(group.thing.place, [x, y, 15.0, 9.0, height], name);
    }
}

#[test]
fn new_groups_take_the_lowest_free_slots_in_their_order_and_the_others_keep_theirs() {
    let before = kept(&[("m", 1), ("z", 3)]);
    let (_, slots) = of_workers(&["z", "c", "a", "m"], &before);
    let expected = [("a", 0), ("m", 1), ("c", 2), ("z", 3)];
    for (name, slot) in expected {
        assert_eq!(slot_of(&slots, &named(name)), Some(slot), "{name}");
    }
    assert_eq!(slot_of(&slots, &BlockId::group(&GroupId::Root)), Some(4));
    assert_eq!(slots.entries().count(), 5);
}

#[test]
fn applications_come_before_the_shared_packages_and_those_before_the_root() {
    let rows = [("lib/x", "x"), ("workers/z", "z")];
    let one = snapshot('b', &rows, &[]);
    let (world, slots) = world(&one, &snapshot('e', &rows, &[]), &SlotTable::default());
    let ids = [
        named("z"),
        BlockId::group(&GroupId::Shared),
        BlockId::group(&GroupId::Root),
    ];
    for (slot, id) in (0..).zip(&ids) {
        assert_eq!(slot_of(&slots, id), Some(slot), "{id}");
    }
    let order: Vec<&BlockId> = world.groups.iter().map(|group| &group.thing.id).collect();
    assert_eq!(order, ids.iter().collect::<Vec<_>>());
}

#[test]
fn packages_without_an_application_have_a_slot_each_by_their_folder() {
    let rows = [("lib/b", "x"), ("lib/a", "y")];
    let one = snapshot('b', &rows, &[]);
    let (_, slots) = world(&one, &snapshot('e', &rows, &[]), &SlotTable::default());
    let alone = |folder| BlockId::group(&GroupId::Alone(path(folder)));
    assert_eq!(slot_of(&slots, &alone("lib/a")), Some(0));
    assert_eq!(slot_of(&slots, &alone("lib/b")), Some(1));
}

#[test]
fn a_table_that_holds_34_packages_gives_the_groups_the_first_slots_and_keeps_the_packages() {
    let packages = (0..)
        .zip(POLYPHONY)
        .map(|(slot, (folder, _))| (package_id(folder), slot));
    let before = table(None, packages);
    let (_, slots) = of_workers(&["a", "b"], &before);
    assert_eq!(slot_of(&slots, &named("a")), Some(0));
    assert_eq!(slot_of(&slots, &named("b")), Some(1));
    assert_eq!(slots.entries().count(), 34 + 3);
    for entry in before.entries() {
        assert_eq!(slots.slot(None, &entry.child), Some(entry.slot));
    }
}

#[test]
fn a_group_that_is_gone_keeps_its_slot_and_comes_back_to_it() {
    let (_, first) = of_workers(&["a", "b", "c"], &SlotTable::default());
    let (without, second) = of_workers(&["a", "c", "d"], &first);
    assert_eq!(slot_of(&second, &named("b")), Some(1));
    assert_eq!(slot_of(&second, &named("d")), Some(4));
    assert!(
        without
            .groups
            .iter()
            .all(|group| group.thing.id != named("b"))
    );
    let (again, third) = of_workers(&["a", "b", "c", "d"], &second);
    assert_eq!(third, second);
    assert_place(
        find(&again, &named("b")).thing.place,
        [22.5, 6.0, 15.0, 9.0, 1.2],
        "b",
    );
}

#[test]
fn a_slot_past_14_makes_the_floor_larger_and_one_past_59_again() {
    // Slot, and the column and row of its cell, whatever the size of the floor.
    let cells = [
        (0, 0, 0),
        (4, 4, 0),
        (5, 0, 1),
        (14, 4, 2),
        (15, 5, 0),
        (19, 9, 0),
        (20, 5, 1),
        (29, 9, 2),
        (30, 0, 3),
        (39, 9, 3),
        (40, 0, 4),
        (59, 9, 5),
        (60, 10, 0),
        (64, 14, 0),
        (65, 10, 1),
        (89, 14, 5),
        (90, 0, 6),
        (134, 14, 8),
        (135, 15, 0),
    ];
    // The highest slot, and how many times smaller everything is.
    for (highest, times) in [
        (14, 1.0),
        (15, 2.0),
        (59, 2.0),
        (60, 3.0),
        (134, 3.0),
        (135, 4.0),
    ] {
        let here: Vec<_> = cells.iter().filter(|(slot, ..)| *slot <= highest).collect();
        let names: Vec<String> = here.iter().map(|(slot, ..)| format!("w{slot}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut children: Vec<_> = names
            .iter()
            .zip(&here)
            .map(|(name, (slot, ..))| (named(name), *slot))
            .collect();
        children.push((BlockId::group(&GroupId::Root), 1));
        let slots = table(Some(BlockId::system()), children);
        let (world, after) = of_workers(&names, &slots);
        assert_eq!(after, slots);
        for (name, (slot, column, row)) in names.iter().zip(here) {
            let place = [
                (20.0 * f64::from(*column) + 2.5) / times,
                (20.0 * f64::from(*row) + 6.0) / times,
                15.0 / times,
                9.0 / times,
                1.2 / times,
            ];
            let what = format!("slot {slot} with {highest} as the highest");
            assert_place(find(&world, &named(name)).thing.place, place, &what);
        }
    }
}

#[test]
fn a_slot_of_a_group_that_is_not_there_leaves_the_floor_as_it_is() {
    let (world, _) = of_workers(&["a"], &kept(&[("a", 2), ("gone", 15)]));
    assert_place(
        find(&world, &named("a")).thing.place,
        [42.5, 6.0, 15.0, 9.0, 1.2],
        "a",
    );
}

#[test]
fn the_last_slot_there_is_has_a_place_too() {
    let (world, _) = of_workers(&["a"], &kept(&[("a", u32::MAX)]));
    let place = find(&world, &named("a")).thing.place;
    let numbers = [place.x, place.y, place.width, place.depth, place.height];
    assert!(
        numbers
            .iter()
            .all(|number| number.is_finite() && *number > 0.0)
    );
    assert!(
        place.x + place.width < 100.0 && place.y + place.depth < 60.0,
        "{place:?}"
    );
}

/// The heights of the groups of Workers `a` and `b`.
fn heights(base: &[(&str, u64)], head: &[(&str, u64)]) -> [f64; 2] {
    let rows = [("workers/a", "a"), ("workers/b", "b")];
    let (base, head) = (snapshot('b', &rows, base), snapshot('e', &rows, head));
    let (world, _) = world(&base, &head, &SlotTable::default());
    ["a", "b"].map(|name| find(&world, &named(name)).thing.place.height)
}

#[test]
fn a_group_is_as_high_as_its_share_of_the_lines_of_the_largest() {
    let largest = ("workers/b/x.rs", 400);
    for (lines, height) in [(400, 4.5), (200, 2.85), (100, 2.025), (0, 1.2)] {
        let files = [("workers/a/x.ts", lines), largest];
        let found = heights(&files, &files);
        assert!(is_near(found[0], height), "{lines}: {found:?}");
        assert!(is_near(found[1], 4.5), "{found:?}");
    }
    assert_eq!(heights(&[], &[]), [1.2, 1.2]);
    let one_line = [("workers/a/x.rs", 1)];
    assert_eq!(heights(&one_line, &one_line), [4.5, 1.2]);
}

#[test]
fn the_lines_are_those_of_the_head_in_rust_and_typescript_tests_included() {
    let head = [
        ("workers/a/README.md", 1000),
        ("workers/a/test/x.test.ts", 60),
        ("workers/a/x.rs", 40),
        ("workers/b/x.rs", 200),
    ];
    let base = [("workers/a/x.rs", 200), ("workers/b/x.rs", 10)];
    let found = heights(&base, &head);
    assert!(is_near(found[0], 2.85), "{found:?}");
    assert!(is_near(found[1], 4.5), "{found:?}");
}

#[test]
fn each_ending_of_rust_and_typescript_counts_and_no_other() {
    let largest = ("workers/b/x.rs", 400);
    for (name, height) in [
        ("x.rs", 2.85),
        ("x.ts", 2.85),
        ("x.tsx", 2.85),
        ("x.mts", 2.85),
        ("x.cts", 2.85),
        ("x.js", 1.2),
        ("x.toml", 1.2),
        ("rs", 1.2),
    ] {
        let name = format!("workers/a/{name}");
        let files = [(name.as_str(), 200), largest];
        assert!(is_near(heights(&files, &files)[0], height), "{name}");
    }
}

#[test]
fn a_group_says_which_commit_has_it_and_has_the_lines_of_that_one() {
    let base = snapshot(
        'b',
        &[
            ("workers/old", "old"),
            ("workers/same", "same"),
            ("lib/was", "fugue-core"),
        ],
        &[
            ("workers/old/x.rs", 50),
            ("workers/same/x.rs", 1),
            ("lib/was/x.rs", 100),
        ],
    );
    let head = snapshot(
        'e',
        &[
            ("workers/new", "new"),
            ("workers/same", "same"),
            ("lib/is", "fugue-wasm"),
        ],
        &[
            ("workers/new/x.rs", 100),
            ("workers/same/x.rs", 25),
            ("lib/is/x.rs", 75),
        ],
    );
    let (world, slots) = world(&base, &head, &SlotTable::default());
    for (name, presence, height) in [
        ("fugue", Presence::InBoth, 1.2 + 3.3 * 0.75),
        ("new", Presence::OnlyHead, 4.5),
        ("old", Presence::OnlyBase, 1.2 + 3.3 * 0.5),
        ("same", Presence::InBoth, 1.2 + 3.3 * 0.25),
    ] {
        let thing = &find(&world, &named(name)).thing;
        assert_eq!(thing.presence, presence, "{name}");
        assert!(is_near(thing.place.height, height), "{name}: {thing:?}");
    }
    assert_eq!(world.groups.len(), 5);
    assert_eq!(slots.entries().count(), 5);
}

#[test]
fn the_floor_in_a_thing_lies_a_little_in_from_the_left_and_the_back() {
    let place = Place {
        x: 22.5,
        y: 6.0,
        width: 15.0,
        depth: 9.0,
        height: 1.2,
    };
    let floor = place.floor();
    assert!(
        is_near(floor.x, 22.725) && is_near(floor.y, 6.135),
        "{floor:?}"
    );
    assert!(is_near(floor.scale, 0.1455), "{floor:?}");
}

#[test]
fn the_lines_of_all_packages_of_a_group_count() {
    let rows = [
        ("lib/a", "a-core"),
        ("lib/b", "b"),
        ("workers/a", "a"),
        ("workers/c", "c"),
    ];
    let files = [
        ("lib/a/x.rs", 30),
        ("workers/a/x.ts", 20),
        ("workers/c/x.ts", 100),
    ];
    let (base, head) = (snapshot('b', &rows, &files), snapshot('e', &rows, &files));
    let (world, _) = world(&base, &head, &SlotTable::default());
    let height = find(&world, &named("a")).thing.place.height;
    assert!(is_near(height, 2.85), "{height}");
}

#[test]
fn a_package_with_another_name_in_the_head_is_in_the_group_of_that_name() {
    let base = snapshot('b', &[("workers/x", "before")], &[]);
    let head = snapshot('e', &[("workers/x", "after")], &[]);
    let (world, slots) = world(&base, &head, &SlotTable::default());
    let thing = &find(&world, &named("after")).thing;
    assert_eq!(thing.presence, Presence::InBoth);
    assert_eq!(slot_of(&slots, &named("before")), None);
}
