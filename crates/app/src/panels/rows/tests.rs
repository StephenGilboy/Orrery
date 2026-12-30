use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;

use core_rules::model::{FunctionChange, FunctionId, QualifiedName};
use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use service::api::{
    ChangeInFile, ChangedPart, CommitId, FileStatus, LineMark, LineNumber, LineRun, NoHunks,
    PullRequestId, RepoPath, StepNumber,
};
use service::map::{BlockId, FunctionEdit};
use service::open::{CameFrom, OriginKind};

use super::super::letters::{Letters, tests::in_a_window};
use super::*;
use crate::look;
use crate::look::marks;

/// Each row of a line begins with `+`, `-` or a space. One that ends with `$` has no newline.
pub(in crate::panels) fn file(path: &str, runs: &[&[&str]]) -> FileDiff {
    let at = LineNumber::new(7).unwrap();
    let path = RepoPath::new(path).unwrap();
    let change = Arc::new(BlockId::file(&path));
    let line = |row: &&str| {
        let change = Arc::clone(&change);
        DiffLine {
            mark: match &row[..1] {
                "+" => LineMark::Added { new: at, change },
                "-" => LineMark::Removed { old: at, change },
                _ => LineMark::Context {
                    old: Some(at),
                    new: at,
                },
            },
            text: row[1..].trim_end_matches('$').to_owned(),
            has_newline: !row.ends_with('$'),
        }
    };
    let runs = runs.iter().map(|run| LineRun {
        change: Arc::clone(&change),
        lines: run.iter().map(line).collect(),
    });
    FileDiff {
        path: path.clone(),
        status: FileStatus::Modified,
        changes: vec![ChangeInFile {
            id: BlockId::file(&path),
            part: ChangedPart::Outside {
                added: LineCount::new(12),
                removed: LineCount::new(3),
            },
        }],
        is_read_in_full: true,
        lines: FileLines::Runs(runs.collect()),
    }
}

pub(in crate::panels) fn diff(files: Vec<FileDiff>) -> StepDiff {
    let [base, head] = ["a", "b"].map(|digit| CommitId::new(&digit.repeat(40)).unwrap());
    StepDiff {
        pull_request: PullRequestId { base, head },
        step: StepNumber::FIRST,
        files,
        annotated: vec![],
    }
}

/// What is said of the one change of each File here.
const WHOLE: &str = "All of this file";

/// Every change of whole Files.
pub(in crate::panels) const ALL: Shown<'_> = Shown {
    folded: &BTreeSet::new(),
    folded_files: &BTreeSet::new(),
    is_by_change: false,
    origins: None,
};

/// One wide, but for a few.
fn width_of(c: char) -> Option<f32> {
    match c {
        'W' => Some(3.0),
        '\u{202e}' | '\r' | '中' | '\u{10ffff}' => None,
        _ => Some(1.0),
    }
}

pub(in crate::panels) fn rows_of(diff: &StepDiff, width: f32, letters: usize) -> Rows {
    let widths = Widths {
        line: width,
        name: 1_000.0,
        change: 1_000.0,
        words: 1_000.0,
        path: 1_000.0,
        under_path: 1_000.0,
        other: 1_000.0,
    };
    Rows::new(diff, ALL, widths, letters, &mut width_of)
}

/// The text of each row.
fn told(diff: &StepDiff, rows: &Rows) -> Vec<String> {
    let all = rows.get(diff, 0..rows.len());
    let told = all.map(|row| {
        let text = rows.text(diff, row.item)[row.bytes].to_owned();
        match row.item {
            Item::Space => "(space)".to_owned(),
            Item::Gap => "(gap)".to_owned(),
            _ => text,
        }
    });
    told.collect()
}

fn wrapped(text: &str, width: f32) -> Vec<String> {
    // The second line keeps the first from being taken for one that ends the Windows way.
    let diff = diff(vec![file("a", &[&[&format!("+{text}"), " "]])]);
    let mut rows = told(&diff, &rows_of(&diff, width, LETTERS)).split_off(2);
    rows.pop();
    rows
}

#[test]
fn a_line_is_broken_after_a_blank_or_anywhere_if_a_row_has_none() {
    let cases: [(&str, &[&str]); 13] = [
        ("", &[""]),
        ("abcde", &["abcde"]),
        ("ab cdef", &["ab ", "cdef"]),
        ("ab cd ef", &["ab cd", " ef"]),
        ("abcdefgh", &["abcde", "fgh"]),
        ("ab cdefghij", &["ab ", "cdefg", "hij"]),
        // The blanks that a line starts with are no place to break it.
        ("   abcdef", &["   ab", "cdef"]),
        ("abcde fgh", &["abcde", " fgh"]),
        ("ab  WW", &["ab  ", "W", "W"]),
        ("abcde   fgh", &["abcde", "   fg", "h"]),
        // What was after the blank can still be too wide with the next letter.
        ("a bcdW", &["a ", "bcd", "W"]),
        ("a\tbc", &["a\t", "bc"]),
        // The number of a mark is never broken, and has a row of its own if it is too wide.
        ("ab\u{202e}cd", &["ab", "\u{202e}", "cd"]),
    ];
    for (text, rows) in cases {
        assert_eq!(wrapped(text, 5.0), rows, "{text:?}");
    }
    assert_eq!(wrapped("ab\tcdef", 7.0), ["ab\t", "cdef"]);
}

/// What has no name in its row has the room beside the number of lines, as a name has.
#[test]
fn each_kind_of_row_has_a_width_of_its_own() {
    let mut its = in_part(file("abcdefghij", &[&["+abcdefgh$"]]));
    let id = &its.changes[0].id.clone();
    its.changes
        .insert(0, function(id, "abcdefgh", FunctionEdit::Added));
    its.status = FileStatus::Added;
    let diff = diff(vec![its]);
    let widths = Widths {
        line: 4.0,
        name: 7.0,
        change: 7.0,
        words: 5.0,
        path: 9.0,
        under_path: 8.0,
        other: 11.0,
    };
    let rows = Rows::new(&diff, ALL, widths, LETTERS, &mut width_of);
    let told = told(&diff, &rows);
    assert_eq!(told[..3], ["abcdefghi", "j", "New file"]);
    let said = told.iter().position(|row| row == "abcdefg").unwrap();
    assert_eq!(told[3..said].concat(), AND_WHOLE);
    assert!(told[3..said].iter().all(|row| row.len() <= 8));
    let words = [
        "abcdefg", "h", "New ", "funct", "ion", "Rest of", " the ", "file",
    ];
    assert_eq!(told[said..said + 8], words);
    assert_eq!(told[said + 8..][..2], ["abcd", "efgh"]);
    assert_eq!(told[said + 10..].concat(), words::NO_NEWLINE);
    assert_eq!(told[said + 10].trim_end(), "No newline");
}

/// A change of the File with this id: a Function to which this happened.
fn function(file: &BlockId, name: &str, edit: FunctionEdit) -> ChangeInFile {
    let id = FunctionId {
        path: RepoPath::new("a").unwrap(),
        name: QualifiedName::new(name).unwrap(),
    };
    let count = |is: bool| LineCount::new(u64::from(is));
    let [added, removed] =
        [FunctionEdit::Removed, FunctionEdit::Added].map(|not| count(edit != not));
    let its = FunctionChange::new(id, edit, false, added, removed).unwrap();
    ChangeInFile {
        id: file.clone(),
        part: ChangedPart::Function(its),
    }
}

#[test]
fn the_words_under_a_name_start_a_row_whatever_the_width() {
    let mut its = file("a", &[]);
    let id = its.changes[0].id.clone();
    let name = "New function New";
    its.changes = vec![function(&id, name, FunctionEdit::Signature)];
    let diff = diff(vec![its]);
    for width in 1..60 {
        let mut widths = Widths {
            line: 1.0,
            name: 0.0,
            change: 0.0,
            words: 60.0,
            path: 60.0,
            under_path: 60.0,
            other: 1.0,
        };
        widths.name = width as f32;
        widths.change = width as f32;
        let rows = Rows::new(&diff, ALL, widths, LETTERS, &mut width_of);
        let told = told(&diff, &rows);
        let (words, before) = told[1..].split_last().unwrap();
        assert_eq!(words, "How it is called, or what it gives back, changed");
        assert_eq!(before.concat(), name, "{width}");
    }
}

#[test]
fn a_number_is_as_wide_as_the_letters_it_is_written_with() {
    for c in ['中', '\u{10ffff}', '\r'] {
        let width = marks::number(c).len() as f32;
        let text = format!("{c}b");
        assert_eq!(wrapped(&text, width + 1.0), [&*text], "{c:?}");
        assert_eq!(wrapped(&text, width + 0.9).len(), 2, "{c:?}");
    }
    assert_eq!(wrapped("\tb", 5.0), ["\tb"]);
    assert_eq!(wrapped("\tb", 4.9), ["\t", "b"]);
}

#[test]
fn the_files_come_in_order_with_their_paths_runs_and_ends() {
    let diff = diff(vec![
        file("one.rs", &[&[" a", "-b", "+c$"], &["+d"]]),
        FileDiff {
            lines: FileLines::NoHunks(NoHunks::Binary),
            ..file("two.png", &[])
        },
        FileDiff {
            lines: FileLines::TooMuch,
            ..file("three.rs", &[])
        },
        // Every change of it is folded.
        file("four.rs", &[]),
    ]);
    let missing = "Lines are missing here: +12 −3. This step has more than can be shown at once.";
    let expected = [
        "one.rs",
        WHOLE,
        "a",
        "b",
        "c",
        "No newline at the end of the file",
        "(gap)",
        "d",
        "(space)",
        "two.png",
        WHOLE,
        "Before or after the change it is a binary file, so its lines are not shown.",
        "(space)",
        "three.rs",
        WHOLE,
        missing,
        "(space)",
        "four.rs",
        WHOLE,
    ];
    assert_eq!(told(&diff, &rows_of(&diff, 100.0, LETTERS)), expected);
}

#[test]
fn the_first_file_that_does_not_fit_and_those_after_it_are_without_lines() {
    let two = |second: &str| {
        diff(vec![
            file("one", &[&["+abcd"]]),
            file("two", &[&[&format!("+{second}")]]),
            file("three", &[&["+a"]]),
        ])
    };
    let has_lines = |diff: &StepDiff, letters| {
        let rows = rows_of(diff, 100.0, letters);
        let is_missing = |file| {
            rows.items
                .iter()
                .any(|(_, item)| matches!(item, Item::Missing { file: its, .. } if *its == file))
        };
        let missing = [is_missing(0), is_missing(1), is_missing(2)];
        missing.map(|is_missing| !is_missing)
    };
    // A line and a change count 16 letters more than they have, and a path as many as it has.
    let all = (3 + 16 + 20) + (3 + 16 + 26) + (5 + 16 + 17);
    let diff = two("abcdefghij");
    assert_eq!(has_lines(&diff, all), [true, true, true]);
    assert_eq!(has_lines(&diff, all - 1), [true, true, false]);
    // The third would fit, but one can't tell then why the second is left out.
    assert_eq!(has_lines(&diff, 39 + 44), [true, false, false]);
    assert_eq!(has_lines(&diff, 38), [false, false, false]);

    // Nor are the words about the File free, which can hold another path.
    let mut moved = two("abcdefghij");
    let from = RepoPath::new("0123456789").unwrap();
    moved.files[0].status = FileStatus::Renamed { from };
    let more = "Moved from 0123456789".len();
    assert_eq!(has_lines(&moved, all + more), [true, true, true]);
    assert_eq!(has_lines(&moved, all + more - 1), [true, true, false]);

    // Nor are a name and the words that have a row under it.
    let mut named = two("abcdefghij");
    let id = named.files[0].changes[0].id.clone();
    named.files[0].changes = vec![function(&id, "name", FunctionEdit::Body)];
    let more = "nameIts code changed".len();
    assert_eq!(has_lines(&named, all + more), [true, true, true]);
    assert_eq!(has_lines(&named, all + more - 1), [true, true, false]);
}

/// The same File, not read in full.
fn in_part(file: FileDiff) -> FileDiff {
    FileDiff {
        is_read_in_full: false,
        ..file
    }
}

const IN_PART: &str = "Orrery couldn't read all of this file's code, so a function may be missing \
    on the map.";
const AND_WHOLE: &str = "Orrery couldn't read all of this file's code, so a function may be \
    missing on the map. Every changed line is here.";

#[test]
fn a_file_read_in_part_says_so_below_what_happened_to_it_and_above_its_changes() {
    let mut moved = in_part(file("to.rs", &[&["+a"], &["+b"]]));
    let from = RepoPath::new("from.rs").unwrap();
    moved.status = FileStatus::Renamed { from };
    let diff = diff(vec![file("one.rs", &[&["+c"]]), moved]);
    let expected = [
        "one.rs",
        WHOLE,
        "c",
        "(space)",
        "to.rs",
        "Moved from from.rs",
        AND_WHOLE,
        WHOLE,
        "a",
        "(gap)",
        "b",
    ];
    assert_eq!(told(&diff, &rows_of(&diff, 100.0, LETTERS)), expected);
}

#[test]
fn every_changed_line_is_said_to_be_here_unless_the_file_says_that_some_are_not() {
    let runs = || file("a", &[&["+a"]]).lines;
    for (lines, expected) in [
        (runs(), AND_WHOLE),
        // Every change of it is folded.
        (FileLines::Runs(vec![]), AND_WHOLE),
        (FileLines::NoHunks(NoHunks::Renamed), AND_WHOLE),
        (FileLines::NoHunks(NoHunks::Mode), AND_WHOLE),
        (FileLines::NoHunks(NoHunks::Empty), AND_WHOLE),
        (FileLines::NoHunks(NoHunks::Binary), IN_PART),
        (FileLines::NoHunks(NoHunks::TooLarge), IN_PART),
        (FileLines::NoHunks(NoHunks::Link), IN_PART),
        (FileLines::NoHunks(NoHunks::Submodule), IN_PART),
        (FileLines::TooMuch, IN_PART),
    ] {
        let mut its = in_part(file("a", &[]));
        its.lines = lines.clone();
        let diff = diff(vec![its]);
        let told = told(&diff, &rows_of(&diff, 100.0, LETTERS));
        assert_eq!(told[1], expected, "{lines:?}");
        assert_eq!(told[2], WHOLE);
    }
}

/// The old name of a Function counts as its own does: it can be as long.
#[test]
fn where_a_function_came_from_counts_as_letters() {
    let mut its = file("a", &[&["+last"]]);
    let id = its.changes[0].id.clone();
    its.changes = vec![function(&id, "new", FunctionEdit::Added)];
    let diff = diff(vec![its]);
    let old = FunctionId {
        path: RepoPath::new("a").unwrap(),
        name: QualifiedName::new("0123456789").unwrap(),
    };
    let from = CameFrom {
        function: Arc::new(old),
        kind: OriginKind::Moved,
    };
    let origins = Arc::new([(id, from)].into_iter().collect());
    let shown = Shown {
        origins: Some(&origins),
        ..ALL
    };
    let words = "New function, moved from 0123456789";
    let all = "a".len() + "new".len() + words.len() + 16 + "last".len() + 16;
    for (letters, is_there) in [(all, true), (all - 1, false)] {
        let told = told_of(&diff, &[], shown, letters);
        assert_eq!(told[..3], ["a", "new", words]);
        assert_eq!(told.contains(&"last".to_owned()), is_there, "{told:?}");
    }
}

#[test]
fn only_the_function_that_came_from_another_one_says_so() {
    let mut its = file("a", &[&["+line"]]);
    let id = |name: &str| {
        BlockId::function(
            &RepoPath::new("a").unwrap(),
            &QualifiedName::new(name).unwrap(),
        )
    };
    let new = ["first", "it", "last"].map(|name| function(&id(name), name, FunctionEdit::Added));
    its.changes = new.into();
    let diff = diff(vec![its]);
    let from = CameFrom {
        function: Arc::new(FunctionId {
            path: RepoPath::new("a").unwrap(),
            name: QualifiedName::new("old").unwrap(),
        }),
        kind: OriginKind::Moved,
    };
    let origins = Arc::new([(id("it"), from)].into_iter().collect());
    let shown = Shown {
        origins: Some(&origins),
        ..ALL
    };
    let rows = rows_with(&diff, &[], shown, LETTERS);
    let words = [0, 1, 2].map(|change| rows.text(&diff, Item::Change { file: 0, change }));
    assert_eq!(
        words,
        [
            "firstNew function",
            "itNew function, moved from old",
            "lastNew function"
        ]
    );
}

/// Also after a File that took all the room for letters.
#[test]
fn a_file_with_every_change_folded_has_all_its_lines_wherever_it_stands() {
    let second = in_part(by_change("b.rs", &[("two", [1, 0], &[&["+b"]])]));
    let first = by_change("a.rs", &[("one", [1, 0], &[&["+a"]])]);
    let diff = diff(vec![first, second]);
    for (folded, said) in [(&[][..], IN_PART), (&["two"], AND_WHOLE)] {
        let told = told_of(&diff, folded, BY_CHANGE, 1);
        let at = told.iter().position(|row| row == "b.rs").unwrap();
        assert_eq!(told[at + 1], said, "{folded:?}");
    }
}

/// Both sentences count, whether or not the second is there, or the answer would depend on itself.
#[test]
fn the_sentences_of_a_file_read_in_part_count_as_letters() {
    let diff = diff(vec![
        in_part(file("one", &[&["+abcd"]])),
        in_part(file("two", &[&["+a"]])),
    ]);
    let all = (3 + 16 + 20) + (3 + 16 + 17) + 2 * AND_WHOLE.len();
    let said = |letters| {
        let told = told(&diff, &rows_of(&diff, 100.0, letters));
        let said = told.into_iter().filter(|row| row.starts_with("Orrery"));
        said.collect::<Vec<_>>()
    };
    assert_eq!(said(all), [AND_WHOLE, AND_WHOLE]);
    assert_eq!(said(all - 1), [AND_WHOLE, IN_PART]);
    assert_eq!(said(3 + 16 + 20 + AND_WHOLE.len() - 1), [IN_PART, IN_PART]);
}

#[test]
fn carriage_returns_are_left_out_only_if_every_line_that_ends_has_one() {
    let shown = |lines: &[&str]| {
        let diff = diff(vec![file("a", &[lines]), file("b", &[&["+x\r", " y"]])]);
        let mut shown = told(&diff, &rows_of(&diff, 100.0, LETTERS));
        assert_eq!(shown.split_off(shown.len() - 2), ["x\r", "y"]);
        shown.retain(|row| row != words::NO_NEWLINE);
        shown.retain(|row| row != WHOLE);
        shown[1..=lines.len()].to_vec()
    };
    assert_eq!(shown(&["-a\r", "+b\r\r"]), ["a", "b\r"]);
    assert_eq!(shown(&["-a\r", "+b"]), ["a\r", "b"]);
    assert_eq!(shown(&["-a", "+b\r"]), ["a", "b\r"]);
    assert_eq!(shown(&["-a\r", "+b$"]), ["a", "b"]);
    // Without a newline it is no end of a line, and may be all that changed.
    assert_eq!(shown(&["-a$", "+a\r$"]), ["a", "a\r"]);
    assert_eq!(shown(&["-a\r", "-b$", "+b\r$"]), ["a", "b", "b\r"]);
}

#[test]
fn a_line_has_its_number_in_the_head_or_in_the_base_if_it_is_removed() {
    let at = |number| LineNumber::new(number).unwrap();
    let change = Arc::new(BlockId::file(&RepoPath::new("a").unwrap()));
    let marks = [
        (
            LineMark::Context {
                old: Some(at(9)),
                new: at(10),
            },
            10,
        ),
        (
            LineMark::Removed {
                old: at(99),
                change: Arc::clone(&change),
            },
            99,
        ),
        (
            LineMark::Added {
                new: at(100),
                change,
            },
            100,
        ),
    ];
    let mut its = file("a", &[&[" a"]]);
    for (i, (mark, expected)) in marks.into_iter().enumerate() {
        let line = DiffLine {
            mark,
            text: String::new(),
            has_newline: true,
        };
        assert_eq!(number(&line), Some(expected));
        its.lines = FileLines::Runs(vec![LineRun {
            change: Arc::new(BlockId::file(&its.path)),
            lines: vec![line],
        }]);
        assert_eq!(digits(&diff(vec![its.clone()])), [2, 2, 3][i]);
    }
    assert_eq!(digits(&diff(vec![])), 1);
}

/// The Files that say how many lines are missing, with what they say.
fn missing(diff: &StepDiff, folded: &[&str], letters: usize) -> Vec<(usize, u64, u64)> {
    let folded = folded
        .iter()
        .map(|path| BlockId::file(&RepoPath::new(path).unwrap()));
    let widths = Widths {
        line: 100.0,
        name: 100.0,
        change: 100.0,
        words: 100.0,
        path: 100.0,
        under_path: 100.0,
        other: 100.0,
    };
    let shown = Shown {
        folded: &folded.collect(),
        ..ALL
    };
    let rows = Rows::new(diff, shown, widths, letters, &mut width_of);
    let missing = rows.items.iter().filter_map(|(_, item)| match item {
        Item::Missing {
            file,
            added,
            removed,
        } => Some((*file, added.get(), removed.get())),
        _ => None,
    });
    missing.collect()
}

#[test]
fn a_file_with_every_change_folded_never_says_that_lines_are_missing() {
    let diff = diff(vec![
        file("one", &[&["+abcd"]]),
        file("two", &[]),
        file("three", &[&["+a"]]),
    ]);
    assert_eq!(missing(&diff, &["two"], LETTERS), []);
    assert_eq!(missing(&diff, &["two"], 38), [(0, 12, 3), (2, 12, 3)]);
}

#[test]
fn only_the_lines_of_the_changes_that_are_shown_are_missing() {
    let mut its = file("one", &[&["+abcd"]]);
    its.changes.push(ChangeInFile {
        id: BlockId::file(&RepoPath::new("other").unwrap()),
        part: ChangedPart::Outside {
            added: LineCount::new(5),
            removed: LineCount::new(7),
        },
    });
    let diff = diff(vec![its]);
    assert_eq!(missing(&diff, &[], 10), [(0, 17, 10)]);
    assert_eq!(missing(&diff, &["other"], 10), [(0, 12, 3)]);
}

/// Every change with its own lines right under it.
pub(in crate::panels) const BY_CHANGE: Shown<'_> = Shown {
    is_by_change: true,
    ..ALL
};

/// The id of the change with this name in [`by_change`].
fn id(name: &str) -> BlockId {
    BlockId::file(&RepoPath::new(name).unwrap())
}

/// The name of a Function, how many lines it adds and removes, and its runs.
pub(in crate::panels) type Made<'a> = (&'a str, [u64; 2], &'a [&'a [&'a str]]);

/// A File with these Functions.
pub(in crate::panels) fn by_change(path: &str, changes: &[Made<'_>]) -> FileDiff {
    let mut its = file(path, &[]);
    let mut all = Vec::new();
    its.changes.clear();
    for (name, [added, removed], runs) in changes {
        // They have the id of the File with that name.
        if let FileLines::Runs(runs) = file(name, runs).lines {
            all.extend(runs);
        }
        // Only an added or a removed one can be without a line.
        let edit = match added + removed {
            0 => FunctionEdit::Added,
            _ => FunctionEdit::Body,
        };
        let mut change = function(&id(name), name, edit);
        if let ChangedPart::Function(function) = &mut change.part {
            let [added, removed] = [*added, *removed].map(LineCount::new);
            let id = function.id().clone();
            *function = FunctionChange::new(id, edit, false, added, removed).unwrap();
        }
        its.changes.push(change);
    }
    its.lines = FileLines::Runs(all);
    its
}

/// All rows but those of what happened to a change.
fn told_of(diff: &StepDiff, folded: &[&str], shown: Shown<'_>, letters: usize) -> Vec<String> {
    let rows = rows_with(diff, folded, shown, letters);
    let mut told = told(diff, &rows);
    told.retain(|row| row != "Its code changed" && row != "New function");
    told
}

pub(in crate::panels) fn rows_with(
    diff: &StepDiff,
    folded: &[&str],
    shown: Shown<'_>,
    letters: usize,
) -> Rows {
    let folded = folded.iter().map(|name| id(name)).collect();
    let shown = Shown {
        folded: &folded,
        ..shown
    };
    let widths = Widths {
        line: 1_000.0,
        name: 1_000.0,
        change: 1_000.0,
        words: 1_000.0,
        path: 1_000.0,
        under_path: 1_000.0,
        other: 1_000.0,
    };
    Rows::new(diff, shown, widths, letters, &mut width_of)
}

/// `one` has two places, `two` no line, and `three` ends without a newline.
pub(in crate::panels) fn three() -> StepDiff {
    let changes = by_change(
        "a.rs",
        &[
            ("one", [2, 0], &[&[" a", "+b"], &["+c", " d"]]),
            ("three", [1, 1], &[&["-e", "+f$"]]),
            ("two", [0, 0], &[]),
        ],
    );
    diff(vec![
        changes,
        by_change("b.rs", &[("four", [1, 0], &[&["+g"]])]),
    ])
}

const NO_NEWLINE: &str = "No newline at the end of the file";
const UNCHANGED: &str = "No line of it changed.";

#[test]
fn by_change_the_lines_of_each_are_right_under_it_and_a_folded_one_has_none() {
    let diff = three();
    let told = |folded: &[&str]| told_of(&diff, folded, BY_CHANGE, LETTERS);
    let one = ["a.rs", "one", "a", "b", "(gap)", "c", "d"];
    let last = ["(space)", "b.rs", "four", "g"];
    let of_three = ["three", "e", "f", NO_NEWLINE];
    let all = [&one[..], &of_three, &["two", UNCHANGED], &last].concat();
    assert_eq!(told(&[]), all);
    let without = [&["a.rs", "one"], &of_three[..], &["two", UNCHANGED], &last].concat();
    assert_eq!(told(&["one"]), without);
    let without = [&one[..], &["three", "two"], &last].concat();
    assert_eq!(told(&["three", "two"]), without);
    let names = ["a.rs", "one", "three", "two", "(space)", "b.rs", "four"];
    assert_eq!(told(&["one", "two", "three", "four"]), names);
}

/// Such a run is there for what is said about its lines (D-153).
#[test]
fn by_change_a_run_without_a_changed_line_stands_under_its_change_and_loses_none_after_it() {
    let changes = by_change(
        "a.rs",
        &[
            ("one", [1, 0], &[&[" a"], &["+b"], &[" c"]]),
            ("two", [1, 0], &[&["+d"], &[" e"], &["+f"]]),
            ("three", [1, 0], &[&[" g"], &[" h"], &["+i"]]),
        ],
    );
    let diff = diff(vec![
        changes,
        by_change("b.rs", &[("four", [1, 0], &[&["+j"]])]),
    ]);
    let told = |folded: &[&str]| told_of(&diff, folded, BY_CHANGE, LETTERS);
    let one = ["one", "a", "(gap)", "b", "(gap)", "c"];
    let two = ["two", "d", "(gap)", "e", "(gap)", "f"];
    let three = ["three", "g", "(gap)", "h", "(gap)", "i"];
    let last = ["(space)", "b.rs", "four", "j"];
    let all = [&["a.rs"], &one[..], &two, &three, &last].concat();
    assert_eq!(told(&[]), all);
    let without = [&["a.rs", "one"], &two[..], &["three"], &last].concat();
    assert_eq!(told(&["one", "three"]), without);
    let without = [&["a.rs"], &one[..], &["two"], &three, &last].concat();
    assert_eq!(told(&["two"]), without);
}

/// There the lines are those of the answer, whatever is folded.
#[test]
fn of_whole_files_the_lines_stand_once_below_all_changes() {
    let diff = three();
    let told = |folded: &[&str]| told_of(&diff, folded, ALL, LETTERS);
    let lines = ["a", "b", "(gap)", "c", "d", "(gap)", "e", "f", NO_NEWLINE];
    let last = ["(space)", "b.rs", "four", "g"];
    let names = ["a.rs", "one", "three", "two"];
    let all = [&names[..], &[UNCHANGED], &lines, &last].concat();
    assert_eq!(told(&[]), all);
    let without = [&names[..], &lines, &last].concat();
    assert_eq!(told(&["one", "two"]), without);
}

/// That a change has no lines here doesn't say that none of it changed (D-148).
#[test]
fn where_lines_are_missing_it_is_said_once_and_only_a_change_without_any_has_none() {
    let mut diff = three();
    let missing = |lines: &str| {
        format!("Lines are missing here: {lines}. This step has more than can be shown at once.")
    };
    let cut =
        |told: Vec<String>| told[..told.iter().position(|row| row == "(space)").unwrap()].to_vec();
    for is_by_change in [true, false] {
        for is_too_much in [true, false] {
            let shown = Shown {
                is_by_change,
                ..ALL
            };
            // Else it is beyond what the window has room for.
            let letters = if is_too_much { LETTERS } else { 10 };
            if is_too_much {
                diff.files[0].lines = FileLines::TooMuch;
            } else {
                diff = three();
            }
            let told = |folded: &[&str]| cut(told_of(&diff, folded, shown, letters));
            let all = missing("+3 −1");
            let expected = ["a.rs", "one", "three", "two", UNCHANGED, &all];
            assert_eq!(told(&[]), expected);
            let of_three = missing("+1 −1");
            assert_eq!(
                told(&["one", "two"]),
                ["a.rs", "one", "three", "two", &of_three]
            );
            // What is shown misses nothing.
            assert_eq!(
                told(&["one", "three"]),
                ["a.rs", "one", "three", "two", UNCHANGED]
            );
        }
    }
}

/// Folded lines take no room by change, so with fewer changes shown more Files have theirs.
#[test]
fn by_change_only_the_lines_that_are_shown_count_as_letters() {
    let file = |path, name, line: &str| by_change(path, &[(name, [1, 0], &[&[line]])]);
    let diff = diff(vec![file("a", "one", "+abcdef"), file("b", "two", "+a")]);
    let is_there = |folded: &[&str], letters| {
        let told = told_of(&diff, folded, BY_CHANGE, letters);
        [
            told.contains(&"abcdef".to_owned()),
            told.contains(&"a".to_owned()) && told.last().unwrap() == "a",
        ]
    };
    let name = 1 + 3 + "Its code changed".len() + 16;
    let all = 2 * name + (6 + 16) + (1 + 16);
    assert_eq!(is_there(&[], all), [true, true]);
    assert_eq!(is_there(&[], all - 1), [true, false]);
    let without = all - (6 + 16);
    assert_eq!(is_there(&["one"], without), [false, true]);
    assert_eq!(is_there(&["one"], without - 1), [false, false]);
}

/// Security (D-159). A line far from any change is only there for an Annotation. By change it takes
/// no room from others, however long it is. Of whole Files every line counts.
#[test]
fn by_change_an_annotated_line_takes_no_room_from_a_changed_one() {
    let long = format!(" {}", "x".repeat(1_000));
    let far: &[&[&str]] = &[&["+abc"], &[&long]];
    let joined: &[&[&str]] = &[&["+abc", " 1", " 2", " 3", &long]];
    // Those of one change can stand on both sides of it.
    let between: &[&[&str]] = &[&["+abc", " 1", " 2", " 3", &long, " 4", " 5", " 6", "+def"]];
    let two_runs: &[&[&str]] = &[&["+abc"], &["+def", " 1", " 2", " 3", &long]];
    let with = |runs| {
        diff(vec![
            by_change("a", &[("one", [1, 0], runs)]),
            by_change("b", &[("two", [1, 0], &[&["+last"]])]),
        ])
    };
    let is_last_there = |diff: &StepDiff, shown, letters| {
        told_of(diff, &[], shown, letters).contains(&"last".to_owned())
    };
    let name = 1 + 3 + "Its code changed".len() + 16;
    let changed = 2 * name + (3 + 16) + (4 + 16);
    for (runs, usual) in [
        (far, changed),
        (joined, changed + 3 * (1 + 16)),
        (between, changed + 6 * (1 + 16) + (3 + 16)),
        // Two runs that both have usual lines.
        (two_runs, changed + 3 * (1 + 16) + (3 + 16)),
    ] {
        let diff = with(runs);
        assert!(is_last_there(&diff, BY_CHANGE, usual));
        assert!(!is_last_there(&diff, BY_CHANGE, usual - 1));
        assert!(told_of(&diff, &[], BY_CHANGE, usual).contains(&long[1..].to_owned()));
        assert!(!is_last_there(&diff, ALL, usual + 1_000 + 15));
        assert!(is_last_there(&diff, ALL, usual + 1_000 + 16));
    }
}

#[test]
fn a_change_is_found_by_its_first_changed_line_or_else_by_its_own_row() {
    let diff = three();
    let row = |rows: &Rows, name: &str| {
        let first = rows.first_of(&diff, &id(name));
        let of_block = rows.of_block(&diff, &id(name));
        // The ids here are those of Files that aren't there, which no path has.
        assert_eq!(first, of_block, "{name}");
        let row = rows.get(&diff, first.unwrap()..first.unwrap() + 1).next();
        let row = row.unwrap();
        rows.text(&diff, row.item)[row.bytes].to_owned()
    };
    let rows = rows_with(&diff, &[], BY_CHANGE, LETTERS);
    let found = ["one", "two", "three", "four"].map(|name| row(&rows, name));
    assert_eq!(found, ["b", "two", "e", "g"]);
    let rows = rows_with(&diff, &["one", "four"], BY_CHANGE, LETTERS);
    let found = ["one", "two", "three", "four"].map(|name| row(&rows, name));
    assert_eq!(found, ["one", "two", "e", "four"]);
    let rows = rows_with(&diff, &[], ALL, LETTERS);
    let found = ["one", "two", "three", "four"].map(|name| row(&rows, name));
    assert_eq!(found, ["b", "two", "e", "g"]);
    assert_eq!(rows.first_of(&diff, &id("none")), None);
}

/// A File that a change of [`three`] is in is folded, and with it each of its changes.
fn with_folded_file(folded: &[&str], shown: Shown<'_>, letters: usize) -> Rows {
    let its = ["one", "two", "three"];
    let shown = Shown {
        folded_files: &[id("a.rs")].into(),
        ..shown
    };
    rows_with(&three(), &[&its, folded].concat(), shown, letters)
}

#[test]
fn a_folded_file_has_only_its_path_and_what_is_said_of_it() {
    let mut diff = three();
    diff.files[0].status = FileStatus::Added;
    diff.files[0].is_read_in_full = false;
    let folded = ["one", "two", "three"].map(id).into();
    for is_by_change in [true, false] {
        let shown = Shown {
            folded: &folded,
            folded_files: &[id("a.rs")].into(),
            is_by_change,
            origins: None,
        };
        for is_too_much in [false, true] {
            if is_too_much {
                diff.files[0].lines = FileLines::TooMuch;
            }
            let widths = Widths {
                line: 1_000.0,
                name: 1_000.0,
                change: 1_000.0,
                words: 1_000.0,
                path: 1_000.0,
                under_path: 1_000.0,
                other: 1_000.0,
            };
            let rows = Rows::new(&diff, shown, widths, LETTERS, &mut width_of);
            // Folded lines count as being there, but not those that nobody has.
            let in_part = if is_too_much { IN_PART } else { AND_WHOLE };
            let expected = [
                "a.rs",
                "New file",
                in_part,
                "(space)",
                "b.rs",
                "four",
                "Its code changed",
                "g",
            ];
            assert_eq!(told(&diff, &rows), expected, "{is_by_change}");
        }
        diff.files[0].lines = three().files.swap_remove(0).lines;
    }
}

/// Its names and its lines take no room, so more Files have their lines.
#[test]
fn of_a_folded_file_only_what_is_shown_counts_as_letters() {
    let of_b = "b.rs".len() + "fourIts code changed".len() + 16 + (1 + 16);
    let all = "a.rs".len() + of_b;
    for shown in [BY_CHANGE, ALL] {
        let is_there = |letters| {
            let rows = with_folded_file(&[], shown, letters);
            told(&three(), &rows).last().unwrap() == "g"
        };
        assert!(is_there(all) && !is_there(all - 1));
    }
}

#[test]
fn a_change_of_a_folded_file_is_found_at_its_path() {
    let diff = three();
    for shown in [BY_CHANGE, ALL] {
        let rows = with_folded_file(&[], shown, LETTERS);
        for name in ["one", "two", "three"] {
            assert_eq!(rows.first_of(&diff, &id(name)), Some(0), "{name}");
            assert_eq!(rows.of_block(&diff, &id(name)), Some(0), "{name}");
            assert!(rows.is_of(&diff, Item::Path(0), &id(name)));
            assert!(!rows.is_of(&diff, Item::Path(1), &id(name)));
        }
        assert_eq!(rows.of_block(&diff, &id("a.rs")), Some(0));
        assert!(rows.first_of(&diff, &id("four")).unwrap() > 2);
        assert!(!rows.is_of(&diff, Item::Path(1), &id("four")), "it is open");
    }
    let open = rows_with(&diff, &["one"], BY_CHANGE, LETTERS);
    assert!(!open.is_of(&diff, Item::Path(0), &id("one")));
}

/// A File with only lines outside every function has one arrow for both, and one without a change
/// has none.
#[test]
fn a_file_has_an_arrow_and_each_of_its_changes_unless_the_two_are_one() {
    let alone = file("alone", &[&["+a"]]);
    let mut empty = file("empty", &[]);
    empty.changes.clear();
    empty.lines = FileLines::NoHunks(NoHunks::Binary);
    let mut both = by_change("both", &[("one", [1, 0], &[&["+b"]])]);
    both.changes.extend(file("both", &[]).changes);
    let mut diff = three();
    diff.files.truncate(1);
    diff.files.extend([alone, empty, both]);
    let arrows = |rows: &Rows| rows.arrows().map(|(item, _)| item).collect::<Vec<_>>();
    let change = |file, change| Item::Change { file, change };
    let of_first = [Item::Path(0), change(0, 0), change(0, 1), change(0, 2)];
    let others = [Item::Path(1), Item::Path(3), change(3, 0), change(3, 1)];
    let rows = rows_with(&diff, &[], BY_CHANGE, LETTERS);
    assert_eq!(arrows(&rows), [of_first, others].concat());
    for (item, its) in rows.arrows() {
        let first = rows.get(&diff, its.clone()).next().unwrap();
        assert_eq!((first.item, first.number), (item, its.start));
    }
    let shown = Shown {
        folded_files: &[id("a.rs"), id("both")].into(),
        ..BY_CHANGE
    };
    let rows = rows_with(&diff, &["one", "two", "three", "both"], shown, LETTERS);
    assert_eq!(arrows(&rows), [0, 1, 3].map(Item::Path));
}

/// Text with what is hard about it: blanks, wide letters, letters of another font beside each
/// other, marks that vanish, and letters that no font has.
fn text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        "[a-zA-Z0-9!=<>.-]{1,30}",
        "[ \t]{1,5}",
        "ḯ{1,60}",
        "[ἲȉΩжﬁ]{1,20}",
        "[a-z][\u{301}\u{e31}\u{20dd}\u{336}]{1,3}",
        "[中国😀\u{202e}\u{a0}\u{3000}\r]{1,6}",
        any::<char>().prop_map(String::from),
    ];
    let pieces = proptest::collection::vec(piece, 0..12);
    pieces.prop_map(|pieces| pieces.concat().replace(['\n', '$'], ""))
}

proptest! {
    #[test]
    fn the_rows_of_a_line_put_together_are_the_line(text in text(), width in 0.0..40.0_f32) {
        let rows = wrapped(&text, width);
        prop_assert_eq!(rows.concat(), text.clone());
        prop_assert!(rows.iter().all(|row| !row.is_empty()) || text.is_empty());
    }

    #[test]
    fn the_rows_in_view_are_those_that_all_rows_have_there(
        texts in proptest::collection::vec(text(), 1..8),
        width in 1.0..40.0_f32,
        from in 0..40_usize,
        count in 0..40_usize,
    ) {
        let lines: Vec<_> = texts.iter().map(|text| format!("+{text}")).collect();
        let lines: Vec<_> = lines.iter().map(String::as_str).collect();
        let diff = diff(vec![file("a", &[&lines]), file("b", &[&lines, &lines])]);
        let rows = rows_of(&diff, width, LETTERS);
        let all: Vec<_> = rows.get(&diff, 0..rows.len()).collect();
        prop_assert!(all.iter().map(|row| row.number).eq(0..rows.len()));
        let expected: Vec<_> = all.into_iter().skip(from).take(count).collect();
        let in_view: Vec<_> = rows.get(&diff, from..from + count).collect();
        prop_assert_eq!(in_view, expected);
    }

    /// Whichever notes were there before, only those that are put in are there, each before its
    /// item, and all other rows and arrows are as without any.
    #[test]
    fn notes_come_between_the_rows_and_go_again_and_change_no_other(
        width in 1.0..40.0_f32,
        first in proptest::collection::vec((0..12_usize, 1..4_usize), 0..5),
        second in proptest::collection::vec((0..30_usize, 1..4_usize), 0..5),
    ) {
        let diff = three();
        let mut rows = rows_of(&diff, width, LETTERS);
        let plain = |rows: &Rows| -> Vec<_> {
            let its = rows.get(&diff, 0..rows.len());
            its.filter(|row| !is_note(&row.item))
                .map(|row| (row.item, row.number - row.first, row.bytes))
                .collect()
        };
        let arrows = |rows: &Rows| -> Vec<_> {
            rows.arrows().map(|(item, its)| (item, its.len())).collect()
        };
        let before = (plain(&rows), arrows(&rows), rows.items().to_vec());
        for mut notes in [first, second, vec![]] {
            notes.sort_by_key(|(before, _)| *before);
            let put: Vec<_> = notes
                .iter()
                .enumerate()
                .map(|(note, (before, rows))| {
                    (*before, Item::Note { note, is_shown: true, is_cut: false }, *rows)
                })
                .collect();
            rows.put_notes(&put);
            prop_assert_eq!((plain(&rows), arrows(&rows)), (before.0.clone(), before.1.clone()));
            let count: usize = notes.iter().map(|(_, rows)| rows).sum();
            prop_assert_eq!(rows.len(), before.0.len() + count);
            for (item, its) in rows.arrows() {
                prop_assert_eq!(rows.items()[rows.item_at(its.start).unwrap()].1, item);
            }
            let mut others = 0;
            let mut found = Vec::new();
            for (at, (_, item)) in rows.items().iter().enumerate() {
                if is_note(item) {
                    found.push((others, *item, rows.rows_of(at).unwrap().len()));
                } else {
                    others += 1;
                }
            }
            // One that is to stand after more items than there are is the last.
            let expected = put.into_iter().map(|(at, item, rows)| (at.min(others), item, rows));
            prop_assert_eq!(found, expected.collect::<Vec<_>>());
        }
        prop_assert_eq!(rows.items(), &before.2[..]);
    }
}

fn is_note(item: &Item) -> bool {
    matches!(item, Item::Note { .. })
}

/// As egui lays them out, with the fonts of the app. In one window, because each takes long to
/// make.
#[test]
fn no_row_is_drawn_wider_than_the_pane_but_for_one_letter_that_is() {
    in_a_window(|ui| {
        let letters = RefCell::new(Letters::new(look::code(11.5)));
        let mut runner = TestRunner::default();
        let ran = runner.run(&(text(), 5.0..400.0_f32), |(text, width)| {
            let mut letters = letters.borrow_mut();
            let diff = diff(vec![file("a", &[&[&format!("+{text}")]])]);
            let widths = Widths {
                line: width,
                name: 1_000.0,
                change: 1_000.0,
                words: 1_000.0,
                path: 1_000.0,
                under_path: 1_000.0,
                other: 1_000.0,
            };
            let rows = Rows::new(&diff, ALL, widths, LETTERS, &mut |c| letters.width(ui, c));
            for row in rows.get(&diff, 2..rows.len()) {
                let text = rows.text(&diff, row.item)[row.bytes].to_owned();
                let pieces = letters.row(ui, &text, look::TEXT);
                // Where each piece has to end, so that it isn't drawn over the next.
                let starts = pieces.iter().skip(1).map(|(x, _)| *x);
                let ends: Vec<_> = starts.chain([width]).collect();
                for ((x, piece), end) in pieces.into_iter().zip(ends) {
                    let drawn = x + ui.fonts_mut(|fonts| fonts.layout_job(piece)).size().x;
                    let is_one = text.chars().count() == 1;
                    prop_assert!(is_one || drawn <= end + 1.0, "{text}: {drawn} in {end}");
                }
            }
            Ok(())
        });
        ran.unwrap();
    });
}

/// Letters that are taken for ones of the code font, by their width, stay in one piece.
#[test]
fn letters_as_wide_as_those_of_the_code_font_are_as_wide_beside_each_other() {
    in_a_window(|ui| {
        let font = look::code(11.5);
        let mut letters = Letters::new(font.clone());
        let cell = letters.width(ui, '0').unwrap();
        let has = ui.fonts_mut(|fonts| fonts.characters(&font.family).clone());
        let of_one_width = has
            .into_keys()
            .filter(|c| letters.width(ui, *c) == Some(cell));
        for c in of_one_width.collect::<Vec<_>>() {
            let text = c.to_string().repeat(10);
            let pieces = letters.row(ui, &text, look::TEXT);
            assert_eq!(pieces.len(), 1);
            let job = pieces.into_iter().next().unwrap().1;
            let drawn = ui.fonts_mut(|fonts| fonts.layout_job(job)).size().x;
            assert!((drawn - 10.0 * cell).abs() < 1.0, "{c}: {drawn}");
        }
    });
}
