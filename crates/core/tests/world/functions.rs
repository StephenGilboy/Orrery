//! The Functions of a File on its floor.

use super::*;
use core_rules::world::{File, Presence};

const FILE: &str = "workers/x/a.rs";

/// A Function as these tests write it: name, first line, last line and whether it is a test.
type Row<'a> = (&'a str, u32, u32, bool);

/// A Commit with this one File and what is in it.
fn commit(digit: char, at: &str, rows: &[Row<'_>]) -> Snapshot {
    let empty = snapshot(digit, &[("workers/x", "x")], &[(at, 10_000)]);
    let function = |(name, first, last, is_test): &Row<'_>| Function {
        id: FunctionId {
            path: path(at),
            name: QualifiedName::new(name).unwrap(),
        },
        lines: FunctionLines::new(None, None, LineRange::new(*first, *last).ok()).unwrap(),
        is_test: *is_test,
    };
    let functions = rows.iter().map(function).collect();
    let (id, packages) = (empty.commit().clone(), empty.packages().clone());
    Snapshot::new(id, packages, empty.files().to_vec(), functions, vec![]).unwrap()
}

/// The File in a World that has only this one in its group.
fn the_file(pull_request: &PullRequest) -> File {
    let world = pull_request.world().unwrap();
    let files = &find(&world, &named("x")).files;
    assert_eq!(files.len(), 1);
    files[0].clone()
}

/// The File with these Functions in both Commits, which nothing changed.
fn untouched(rows: &[Row<'_>]) -> File {
    the_file(&read_me(commit('b', FILE, rows), commit('e', FILE, rows)))
}

/// The File with these Functions in the base and in the head, and one Hunk: from line 1, so many
/// lines removed and added.
fn changed(base: &[Row<'_>], head: &[Row<'_>], removed: u32, added: u32) -> File {
    let (base, head) = (commit('b', FILE, base), commit('e', FILE, head));
    the_file(&with_a_hunk(
        base,
        head,
        (FILE, FileStatus::Modified),
        removed,
        added,
    ))
}

fn names(file: &File) -> Vec<(&str, Presence)> {
    let functions = file.functions.iter();
    functions
        .map(|one| (one.name.as_str(), one.thing.presence))
        .collect()
}

#[test]
fn functions_stand_in_rows_in_the_order_of_the_code() {
    // How many, the columns, and the first and the last. With 20 and with 97 another number of
    // columns, 7 and 14, is as good.
    let expected = [
        (1, 1, [6.1, 2.0, 17.0, 10.2], [6.1, 2.0, 17.0, 10.2]),
        (5, 3, [6.1, 2.0, 17.0, 10.2], [33.3, 30.0, 17.0, 10.2]),
        (6, 3, [6.1, 2.0, 17.0, 10.2], [60.5, 30.0, 17.0, 10.2]),
        (
            20,
            5,
            [4.276, 2.0, 10.92, 6.552],
            [74.164, 44.0, 10.92, 6.552],
        ),
        (
            78,
            12,
            [1.963333333, 2.0, 6.24, 3.744],
            [42.796666667, 50.0, 6.24, 3.744],
        ),
        (
            97,
            13,
            [2.039230769, 2.0, 5.46, 3.276],
            [39.731538462, 51.0, 5.46, 3.276],
        ),
        (
            109,
            14,
            [1.77, 2.0, 5.46, 3.276],
            [71.77, 51.0, 5.46, 3.276],
        ),
    ];
    for (count, columns, first, last) in expected {
        // Named against their order.
        let names: Vec<String> = (0..count).map(|n| format!("f{:03}", 999 - n)).collect();
        let rows: Vec<Row<'_>> = names
            .iter()
            .zip(1..)
            .map(|(name, line)| (name.as_str(), line, line, false))
            .collect();
        let file = untouched(&rows);
        let found: Vec<&str> = file.functions.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(found, names);
        let place = |at: usize| file.functions[at].thing.place;
        assert_near(&flat(place(0)), &first, &format!("first of {count}"));
        assert_near(&flat(place(count - 1)), &last, &format!("last of {count}"));
        let row = file.functions.iter().filter(|one| one.thing.place.y == 2.0);
        assert_eq!(row.count(), columns, "columns of {count}");
    }
}

#[test]
fn a_function_is_as_high_as_its_lines_ask_up_to_eighty() {
    for (lines, height) in [
        (1, 0.06175),
        (40, 0.13),
        (79, 0.19825),
        (80, 0.2),
        (81, 0.2),
        (4_000, 0.2),
    ] {
        let file = untouched(&[("f", 11, 10 + lines, false)]);
        let place = file.functions[0].thing.place;
        assert!(is_near(place.height, height * 17.0), "{lines}: {place:?}");
    }
}

#[test]
fn the_lines_are_those_of_the_head_or_of_the_base_if_only_that_has_it() {
    let base = [("both", 1, 10, false), ("gone", 11, 90, false)];
    let head = [("both", 1, 40, false)];
    let file = changed(&base, &head, 90, 40);
    assert_eq!(
        names(&file),
        [("both", Presence::InBoth), ("gone", Presence::OnlyBase)]
    );
    let heights = file
        .functions
        .iter()
        .map(|one| one.thing.place.height / 17.0);
    assert_near(&heights.collect::<Vec<_>>(), &[0.13, 0.2], "heights");
}

/// The names in the order in which they stand, for the names of the two Commits in theirs. One in
/// capitals is a test.
fn order(base: &str, head: &str) -> String {
    let rows = |names: &str| -> Vec<(String, u32, bool)> {
        let names = names.chars().zip(1..);
        names
            .map(|(name, line)| (name.to_string(), line, name.is_uppercase()))
            .collect()
    };
    let (base, head) = (rows(base), rows(head));
    let of = |digit, rows: &[(String, u32, bool)]| {
        let rows: Vec<Row<'_>> = rows
            .iter()
            .map(|(name, line, is_test)| (name.as_str(), *line, *line, *is_test))
            .collect();
        commit(digit, FILE, &rows)
    };
    // The Hunk is below every Function, so what both have didn't change.
    let change = FileChange::new(
        path(FILE),
        FileStatus::Modified,
        Content::Text,
        vec![hunk(500, 1, 1)],
    )
    .unwrap();
    let (base, head) = (of('b', &base), of('e', &head));
    let diff = diff_with(&base, &head, change);
    let file = the_file(&PullRequest::of(base, head, diff));
    file.functions.iter().map(|one| one.name.as_str()).collect()
}

#[test]
fn a_function_that_only_the_base_has_stands_behind_the_one_it_stood_behind_there() {
    for (base, head, expected) in [
        ("xab", "ab", "xab"),
        ("axb", "ab", "axb"),
        ("abx", "ab", "abx"),
        ("axyb", "ab", "axyb"),
        ("xayb", "ab", "xayb"),
        ("axb", "ba", "bax"),
        ("axb", "acb", "axcb"),
        ("xy", "ab", "xyab"),
        ("xy", "", "xy"),
        ("", "ba", "ba"),
        // Behind a test that didn't change, which isn't drawn.
        ("aTxb", "aTb", "axb"),
        ("aTxb", "Tab", "xab"),
        // A test that is gone or new did change.
        ("aTb", "ab", "aTb"),
        ("ab", "abT", "abT"),
    ] {
        assert_eq!(order(base, head), expected, "{base} to {head}");
    }
}

#[test]
fn a_test_that_did_not_change_is_only_counted() {
    let rows = [("a", 1, 1, true), ("b", 2, 2, false), ("c", 3, 3, true)];
    let file = untouched(&rows);
    assert_eq!(names(&file), [("b", Presence::InBoth)]);
    assert!(!file.functions[0].is_test);
    assert_eq!(file.tests_left_out, 2);

    let file = changed(&rows, &rows, 1, 1);
    assert_eq!(
        names(&file),
        [("a", Presence::InBoth), ("b", Presence::InBoth)]
    );
    assert!(file.functions[0].is_test);
    assert_eq!(file.tests_left_out, 1);
}

#[test]
fn every_function_in_a_file_of_tests_is_one() {
    let at = "workers/x/test/a.rs";
    let rows = [("a", 1, 1, false), ("b", 2, 2, false), ("c", 3, 3, true)];
    let (base, head) = (commit('b', at, &rows), commit('e', at, &rows));
    let file = the_file(&with_a_hunk(base, head, (at, FileStatus::Modified), 1, 1));
    assert_eq!(names(&file), [("a", Presence::InBoth)]);
    assert!(file.functions[0].is_test);
    assert_eq!(file.tests_left_out, 2);
}

#[test]
fn a_function_says_which_commit_has_it() {
    let base = [("a", 1, 1, false), ("b", 2, 2, false)];
    let head = [("b", 1, 1, false), ("c", 2, 2, false)];
    let expected = [
        ("a", Presence::OnlyBase),
        ("b", Presence::InBoth),
        ("c", Presence::OnlyHead),
    ];
    assert_eq!(names(&changed(&base, &head, 1, 1)), expected);
}

#[test]
fn the_functions_of_a_file_outside_the_diff_are_in_whatever_commit_has_the_file() {
    let rows = [("a", 1, 1, false)];
    // One of the two couldn't be read, and the bytes are the same.
    for (base, head) in [(&rows[..], &[][..]), (&[], &rows), (&rows, &rows)] {
        let file = the_file(&read_me(commit('b', FILE, base), commit('e', FILE, head)));
        assert_eq!(names(&file), [("a", Presence::InBoth)]);
    }
    // The app makes no such File: one that is left out with a Problem is in no Snapshot either.
    let nothing = |digit| snapshot(digit, &[("workers/x", "x")], &[]);
    let file = the_file(&read_me(commit('b', FILE, &rows), nothing('e')));
    assert_eq!(names(&file), [("a", Presence::OnlyBase)]);
    let file = the_file(&read_me(nothing('b'), commit('e', FILE, &rows)));
    assert_eq!(names(&file), [("a", Presence::OnlyHead)]);
}

#[test]
fn a_function_of_a_renamed_file_has_the_id_of_the_new_path_also_if_it_is_gone() {
    let was = "workers/x/was.rs";
    let base = commit('b', was, &[("both", 1, 1, false), ("gone", 2, 2, false)]);
    let head = commit('e', FILE, &[("both", 1, 1, false)]);
    let file = the_file(&with_a_hunk(base, head, (FILE, renamed(was)), 2, 1));
    let ids: Vec<BlockId> = file
        .functions
        .iter()
        .map(|one| one.thing.id.clone())
        .collect();
    let id = |name| BlockId::function(&path(FILE), &QualifiedName::new(name).unwrap());
    assert_eq!(ids, [id("both"), id("gone")]);
    assert_eq!(file.thing.id, BlockId::file(&path(FILE)));
}
