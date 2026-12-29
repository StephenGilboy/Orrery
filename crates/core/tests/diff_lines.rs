//! The lines of a diff.
//!
//! A File is written as rows, as a diff has them: `= kept`, `- only in the base` and
//! `+ only in the head`. A row that ends in `\` has no newline. Both texts and the Hunks are
//! worked out from the rows, so they always fit.
//!
//! What comes back is written one line a row: the number in the base, the number in the head, a
//! dot where there is none, then the sign and the text. `~` stands between two runs.
#![cfg(test)]

use std::collections::BTreeSet;

use core_rules::change::kinds::KindRules;
use core_rules::change::lines::{
    CONTEXT_LINES, DiffLine, Extent, LineMark, LineRun, LinesError, NoHunks, changed_within,
    why_no_hunks,
};
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Hunk, LineCount,
    LineNumber, LineRange, Packages, PullRequestId, RepoPath, Side, Snapshot,
};
use core_rules::steps::steps_of;
use proptest::prelude::*;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

/// The lines with nothing hidden and three lines of context. No File here has a Function.
fn diff_lines(change: &FileChange, base: &[u8], head: &[u8]) -> Result<Vec<LineRun>, LinesError> {
    let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
    let snapshot = |digit, at: Option<&RepoPath>| {
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        let entry = |at: &RepoPath| {
            FileEntry::new(at.clone(), blob, Content::Text, LineCount::ZERO).unwrap()
        };
        let packages = Packages::new(vec![]).unwrap();
        let entries = at.map(entry).into_iter().collect();
        Snapshot::new(commit(digit), packages, entries, vec![], vec![]).unwrap()
    };
    let in_head = (*change.status() != FileStatus::Deleted).then(|| change.path());
    let (old, new) = (snapshot("a", change.base_path()), snapshot("b", in_head));
    let ends = PullRequestId {
        base: commit("a"),
        head: commit("b"),
    };
    let diff = Diff::new(ends, vec![change.clone()], vec![]).unwrap();
    let steps = steps_of(&old, &new, &diff, &KindRules::default()).unwrap();
    let file = &steps.as_slice()[0].files()[0];
    let nothing = BTreeSet::new();
    core_rules::change::lines::diff_lines(file, base, head, &nothing, Extent::Context)
}

/// A change of a File, with its text in the base and in the head.
#[derive(Debug, Clone)]
struct Texts {
    change: FileChange,
    base: Vec<u8>,
    head: Vec<u8>,
}

/// The mark of a row, and its line with the newline if it has one.
type Row = (char, Vec<u8>);

/// First and last line of a range that is still growing.
type Ends = Option<(u32, u32)>;

fn texts(status: FileStatus, rows: &[Row]) -> Texts {
    let (mut base, mut head) = ((vec![], 0), (vec![], 0));
    let (mut hunks, mut old, mut new): (Vec<Hunk>, Ends, Ends) = (vec![], None, None);
    let mut close = |old: &mut Ends, new: &mut Ends| {
        let range = |ends: &mut Ends| ends.take().map(|(a, b)| LineRange::new(a, b).unwrap());
        hunks.extend(Hunk::new(range(old), range(new)).ok());
    };
    for (mark, line) in rows {
        if *mark == '=' {
            close(&mut old, &mut new);
        }
        for (own, (text, count), ends) in [('-', &mut base, &mut old), ('+', &mut head, &mut new)] {
            if *mark == '=' || *mark == own {
                text.extend_from_slice(line);
                *count += 1;
            }
            if *mark == own {
                *ends = Some((ends.map_or(*count, |(first, _)| first), *count));
            }
        }
    }
    close(&mut old, &mut new);
    Texts {
        change: FileChange::new(path("a.rs"), status, Content::Text, hunks).unwrap(),
        base: base.0,
        head: head.0,
    }
}

fn row(text: &str) -> Row {
    let (mark, line) = text.split_at(1);
    let mark = mark.chars().next().unwrap();
    assert!("=-+".contains(mark), "{mark} is no mark");
    let line = line.strip_prefix(' ').unwrap_or(line);
    let line = line
        .strip_suffix('\\')
        .map_or_else(|| format!("{line}\n"), str::to_owned);
    (mark, line.into_bytes())
}

fn file(rows: &[&str]) -> Texts {
    let rows: Vec<_> = rows.iter().map(|text| row(text)).collect();
    texts(FileStatus::Modified, &rows)
}

impl Texts {
    fn read(&self) -> Result<Vec<LineRun>, LinesError> {
        diff_lines(&self.change, &self.base, &self.head)
    }

    fn told(&self) -> Vec<String> {
        tell(&self.read().unwrap())
    }
}

fn tell(runs: &[LineRun]) -> Vec<String> {
    let runs: Vec<Vec<_>> = runs
        .iter()
        .map(|run| run.lines.iter().map(tell_line).collect())
        .collect();
    runs.join(&"~".to_owned())
}

fn tell_line(line: &DiffLine) -> String {
    let sign = match line.mark {
        LineMark::Added { .. } => '+',
        LineMark::Removed { .. } => '-',
        LineMark::Context { .. } => ' ',
    };
    let number =
        |line: Option<LineNumber>| line.map_or(".".to_owned(), |line| line.get().to_string());
    let (old, new) = (number(line.mark.old_line()), number(line.mark.new_line()));
    let end = if line.has_newline { "" } else { "\\" };
    format!("{old} {new} {sign}{}{end}", line.text)
}

/// The rows of some texts, one for each place of a File of `count` kept lines `a`, `b` and so on,
/// with other rows put after some of them.
fn kept_with(count: usize, extra: &[(usize, &[&str])]) -> Texts {
    let mut rows = vec![];
    for at in 0..=count {
        if at > 0 {
            let letter = ('a'..='z').nth(at - 1).unwrap();
            rows.push(format!("= {letter}"));
        }
        let here = extra.iter().filter(|(after, _)| *after == at);
        rows.extend(here.flat_map(|(_, more)| more.iter().map(|row| (*row).to_owned())));
    }
    file(&rows.iter().map(String::as_str).collect::<Vec<_>>())
}

mod context {
    use super::*;

    #[test]
    fn a_hunk_in_the_middle_has_three_context_lines_on_each_side() {
        assert_eq!(CONTEXT_LINES, 3);
        let told = kept_with(10, &[(5, &["- x", "- y", "+ z"])]).told();
        assert_eq!(
            told,
            [
                "3 3  c", "4 4  d", "5 5  e", "6 . -x", "7 . -y", ". 6 +z", "8 7  f", "9 8  g",
                "10 9  h"
            ]
        );
    }

    #[test]
    fn after_a_hunk_with_one_side_the_context_has_a_number_of_each_side() {
        let told = kept_with(10, &[(5, &["+ x", "+ y"])]).told();
        assert_eq!(
            told,
            [
                "3 3  c", "4 4  d", "5 5  e", ". 6 +x", ". 7 +y", "6 8  f", "7 9  g", "8 10  h"
            ]
        );
        let told = kept_with(10, &[(5, &["- x"])]).told();
        assert_eq!(
            told,
            [
                "3 3  c", "4 4  d", "5 5  e", "6 . -x", "7 6  f", "8 7  g", "9 8  h"
            ]
        );
    }

    #[test]
    fn at_the_start_and_the_end_there_are_only_the_lines_the_file_has() {
        let change: &[&str] = &["- x", "+ y"];
        assert_eq!(
            kept_with(5, &[(0, change)]).told(),
            ["1 . -x", ". 1 +y", "2 2  a", "3 3  b", "4 4  c"]
        );
        assert_eq!(
            kept_with(5, &[(5, change)]).told(),
            ["3 3  c", "4 4  d", "5 5  e", "6 . -x", ". 6 +y"]
        );
        assert_eq!(
            kept_with(3, &[(1, change)]).told(),
            ["1 1  a", "2 . -x", ". 2 +y", "3 3  b", "4 4  c"]
        );
        assert_eq!(
            kept_with(3, &[(2, change)]).told(),
            ["1 1  a", "2 2  b", "3 . -x", ". 3 +y", "4 4  c"]
        );
        assert_eq!(kept_with(0, &[(0, change)]).told(), ["1 . -x", ". 1 +y"]);
    }

    #[test]
    fn two_hunks_up_to_six_lines_apart_share_a_run_and_seven_apart_do_not() {
        let apart = |lines| kept_with(lines, &[(0, &["- x"]), (lines, &["+ y"])]).told();
        assert_eq!(apart(1), ["1 . -x", "2 1  a", ". 2 +y"]);
        assert_eq!(
            apart(5),
            [
                "1 . -x", "2 1  a", "3 2  b", "4 3  c", "5 4  d", "6 5  e", ". 6 +y"
            ]
        );
        assert_eq!(
            apart(6),
            [
                "1 . -x", "2 1  a", "3 2  b", "4 3  c", "5 4  d", "6 5  e", "7 6  f", ". 7 +y"
            ]
        );
        assert_eq!(
            apart(7),
            [
                "1 . -x", "2 1  a", "3 2  b", "4 3  c", "~", "6 5  e", "7 6  f", "8 7  g", ". 8 +y"
            ]
        );
    }

    #[test]
    fn of_three_hunks_the_two_that_are_close_share_a_run() {
        let told = kept_with(12, &[(1, &["+ x"]), (3, &["- y"]), (12, &["+ z"])]).told();
        assert_eq!(
            told,
            [
                "1 1  a", ". 2 +x", "2 3  b", "3 4  c", "4 . -y", "5 5  d", "6 6  e", "7 7  f",
                "~", "11 11  j", "12 12  k", "13 13  l", ". 14 +z"
            ]
        );
    }
}

mod whole_files {
    use super::*;

    #[test]
    fn an_added_file_gives_only_added_lines_and_a_deleted_one_only_removed_lines() {
        let added = texts(FileStatus::Added, &["+ a", "+", "+ c"].map(row));
        assert_eq!(added.base, b"");
        assert_eq!(added.told(), [". 1 +a", ". 2 +", ". 3 +c"]);
        let deleted = texts(FileStatus::Deleted, &["- a", "-", "- c"].map(row));
        assert_eq!(deleted.head, b"");
        assert_eq!(deleted.told(), ["1 . -a", "2 . -", "3 . -c"]);
    }

    #[test]
    fn a_file_with_no_hunks_gives_no_lines_whatever_its_texts() {
        let renamed = FileStatus::Renamed { from: path("b.rs") };
        for (status, content) in [
            (FileStatus::Modified, Content::Text),
            (renamed, Content::Text),
            (FileStatus::Added, Content::Text),
            (FileStatus::Modified, Content::Binary),
        ] {
            let change = FileChange::new(path("a.rs"), status, content, vec![]).unwrap();
            assert_eq!(diff_lines(&change, b"a\n", b"a\n"), Ok(vec![]));
            assert_eq!(diff_lines(&change, b"a\0\n", b"b\nc"), Ok(vec![]));
        }
    }
}

mod no_hunks {
    use super::*;

    #[test]
    fn a_file_with_no_hunks_has_a_reason_that_its_content_and_then_its_status_give() {
        let from = path("b.rs");
        let statuses = [
            FileStatus::Added,
            FileStatus::Deleted,
            FileStatus::Modified,
            FileStatus::Renamed { from },
        ];
        let reasons = |content| {
            statuses.clone().map(|status| {
                let change = FileChange::new(path("a.rs"), status, content, vec![]);
                why_no_hunks(&change.unwrap()).unwrap()
            })
        };
        assert_eq!(reasons(Content::Binary), [NoHunks::Binary; 4]);
        assert_eq!(reasons(Content::TooLarge), [NoHunks::TooLarge; 4]);
        assert_eq!(reasons(Content::Link), [NoHunks::Link; 4]);
        assert_eq!(reasons(Content::Submodule), [NoHunks::Submodule; 4]);
        let of_text = [
            NoHunks::Empty,
            NoHunks::Empty,
            NoHunks::Mode,
            NoHunks::Renamed,
        ];
        assert_eq!(reasons(Content::Text), of_text);
    }

    #[test]
    fn a_file_with_a_hunk_has_no_reason() {
        assert_eq!(why_no_hunks(&file(&["= a", "+ b"]).change), None);
    }
}

mod the_text_of_a_line {
    use super::*;

    #[test]
    fn a_last_line_with_no_newline_is_marked_on_the_side_that_lacks_it() {
        assert_eq!(
            file(&["= a", "- b\\", "+ b"]).told(),
            ["1 1  a", "2 . -b\\", ". 2 +b"]
        );
        assert_eq!(
            file(&["= a", "- b", "+ b\\"]).told(),
            ["1 1  a", "2 . -b", ". 2 +b\\"]
        );
        assert_eq!(
            file(&["= a", "- b\\", "+ c\\"]).told(),
            ["1 1  a", "2 . -b\\", ". 2 +c\\"]
        );
        assert_eq!(
            file(&["- a", "+ b", "= c\\"]).told(),
            ["1 . -a", ". 1 +b", "2 2  c\\"]
        );
    }

    #[test]
    fn an_empty_line_is_a_line_also_at_the_end() {
        assert_eq!(
            file(&["=", "- a", "+", "="]).told(),
            ["1 1  ", "2 . -a", ". 2 +", "3 3  "]
        );
    }

    #[test]
    fn a_line_that_is_not_utf_8_has_replacement_characters_and_is_counted() {
        let rows = [
            ('=', b"a\xff\n".to_vec()),
            ('+', b"\xc3\n".to_vec()),
            ('=', "\u{e9}\n".into()),
        ];
        assert_eq!(
            texts(FileStatus::Modified, &rows).told(),
            ["1 1  a\u{fffd}", ". 2 +\u{fffd}", "2 3  \u{e9}"]
        );
    }

    #[test]
    fn a_carriage_return_and_a_zero_byte_stay_in_the_text() {
        assert_eq!(
            file(&["- a\r", "+ b\rc", "+ d\0", "= e\r"]).told(),
            ["1 . -a\r", ". 1 +b\rc", ". 2 +d\0", "2 3  e\r"]
        );
    }
}

mod refusals {
    use super::*;

    fn outside(hunk: usize) -> Result<Vec<LineRun>, LinesError> {
        Err(LinesError::RangeOutsideFile {
            path: path("a.rs"),
            hunk,
        })
    }

    fn other_text() -> Result<Vec<LineRun>, LinesError> {
        Err(LinesError::OtherText(path("a.rs")))
    }

    fn texts_of_odd_bytes() -> Texts {
        let odd = texts(
            FileStatus::Modified,
            &[('=', b"\xff\n".to_vec()), row("+ n")],
        );
        assert!(odd.read().is_ok());
        odd
    }

    /// Two Hunks, the first with one line for two and the second with two for one.
    fn two_hunks() -> Texts {
        file(&[
            "= a", "- b", "+ c", "+ d", "= e", "= f", "- g", "- h", "+ i",
        ])
    }

    #[test]
    fn a_hunk_that_ends_past_the_last_line_is_outside_its_file() {
        let Texts { change, base, head } = two_hunks();
        assert!(diff_lines(&change, &base, &head).is_ok());
        // Without its last line, then without all but the first.
        assert_eq!(diff_lines(&change, b"a\nb\ne\nf\ng\n", &head), outside(2));
        assert_eq!(diff_lines(&change, &base, b"a\nc\nd\ne\nf\n"), outside(2));
        assert_eq!(diff_lines(&change, b"a\n", &head), outside(1));
        assert_eq!(diff_lines(&change, &base, b"a\nc\n"), outside(1));
        assert_eq!(diff_lines(&change, b"", b""), outside(1));
        // The text is another one too, and the range is said first.
        assert_eq!(diff_lines(&change, b"x\nb\ne\nf\ng", &head), outside(2));
    }

    #[test]
    fn an_unchanged_line_that_differs_is_of_another_text() {
        let texts = kept_with(9, &[(2, &["- x", "+ y"]), (6, &["+ z"])]);
        let Texts { change, base, head } = &texts;
        assert!(texts.read().is_ok());
        // Before, between and after the Hunks, and too far from both to be shown.
        for letter in ["a", "d", "g", "i"] {
            let swap = |text: &[u8]| {
                let text = String::from_utf8(text.to_vec()).unwrap();
                text.replace(letter, "?").into_bytes()
            };
            assert_eq!(diff_lines(change, &swap(base), head), other_text());
            assert_eq!(diff_lines(change, base, &swap(head)), other_text());
        }
        // Two bytes that are not UTF-8 would be the same text.
        let odd = texts_of_odd_bytes();
        assert_eq!(diff_lines(&odd.change, b"\xfe\n", &odd.head), other_text());
        let unended = base.strip_suffix(b"\n").unwrap();
        assert_eq!(diff_lines(change, unended, head), other_text());
    }

    #[test]
    fn lines_left_over_on_one_side_are_of_another_text() {
        let Texts { change, base, head } = two_hunks();
        let longer = |text: &[u8]| [text, b"x\n"].concat();
        assert_eq!(diff_lines(&change, &longer(&base), &head), other_text());
        assert_eq!(diff_lines(&change, &base, &longer(&head)), other_text());
        // A side that an added or a deleted File doesn't have.
        let added = texts(FileStatus::Added, &[row("+ a")]);
        assert_eq!(diff_lines(&added.change, b"a\n", b"a\n"), other_text());
        let deleted = texts(FileStatus::Deleted, &[row("- a")]);
        assert_eq!(diff_lines(&deleted.change, b"a\n", b"a\n"), other_text());
    }

    #[test]
    fn a_side_that_ends_before_the_next_hunk_starts_is_of_another_text() {
        let adds = kept_with(3, &[(3, &["+ x"])]);
        assert_eq!(diff_lines(&adds.change, b"a\n", &adds.head), other_text());
        let removes = kept_with(3, &[(3, &["- x"])]);
        assert_eq!(
            diff_lines(&removes.change, &removes.base, b"a\n"),
            other_text()
        );
    }

    #[test]
    fn two_texts_that_change_places_are_refused_where_their_lengths_differ() {
        let texts = kept_with(4, &[(2, &["- x", "+ y", "+ z"])]);
        assert_eq!(
            diff_lines(&texts.change, &texts.head, &texts.base),
            other_text()
        );
    }
}

mod any_file {
    use super::*;

    /// Few different lines, so that equal ones stand on both sides of a Hunk.
    fn rows() -> impl Strategy<Value = Vec<Row>> {
        let mark = prop_oneof![6 => Just('='), 1 => Just('-'), 1 => Just('+')];
        let line = prop_oneof![
            Just(&b""[..]),
            Just(&b"a"[..]),
            Just(&b"b\r"[..]),
            Just(&b"\xff"[..]),
        ];
        let rows = proptest::collection::vec((mark, line), 0..40);
        (rows, any::<[bool; 2]>()).prop_map(|(rows, lacks)| {
            let mut rows: Vec<Row> = rows
                .into_iter()
                .map(|(mark, line)| (mark, [line, b"\n"].concat()))
                .collect();
            // A File ends without a newline only in the last row of a side. A kept one has to be
            // the last of both. An empty line without a newline would be no line.
            for (side, other, lacks) in [('-', '+', lacks[0]), ('+', '-', lacks[1])] {
                let Some(last) = rows.iter().rposition(|(mark, _)| *mark != other) else {
                    continue;
                };
                let is_last = last + 1 == rows.len();
                let (mark, line) = &mut rows[last];
                if lacks && line.len() > 1 && line.ends_with(b"\n") && (*mark == side || is_last) {
                    line.pop();
                }
            }
            rows
        })
    }

    /// The runs, by looking three rows up and down from each row. In the order of the diff, the
    /// removed lines of a Hunk come before its added ones.
    fn expected(rows: &[Row]) -> Vec<String> {
        let mut ordered: Vec<&Row> = vec![];
        for group in rows.chunk_by(|(one, _), (other, _)| (*one == '=') == (*other == '=')) {
            ordered.extend(group.iter().filter(|(mark, _)| *mark != '+'));
            ordered.extend(group.iter().filter(|(mark, _)| *mark == '+'));
        }
        let (mut old, mut new) = (0, 0);
        let mut told = vec![];
        let mut last_given = None;
        for (at, (mark, line)) in ordered.iter().enumerate() {
            old += u32::from(*mark != '+');
            new += u32::from(*mark != '-');
            let near = &ordered[at.saturating_sub(3)..ordered.len().min(at + 4)];
            if near.iter().all(|(mark, _)| *mark == '=') {
                continue;
            }
            if last_given.is_some_and(|last| last + 1 < at) {
                told.push("~".to_owned());
            }
            last_given = Some(at);
            let numbers = match mark {
                '=' => format!("{old} {new}  "),
                '-' => format!("{old} . -"),
                _ => format!(". {new} +"),
            };
            let text = String::from_utf8_lossy(line);
            let text = text
                .strip_suffix('\n')
                .map_or_else(|| format!("{text}\\"), str::to_owned);
            told.push(format!("{numbers}{text}"));
        }
        told
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn every_changed_line_and_its_context_are_given_once(rows in rows()) {
            let texts = texts(FileStatus::Modified, &rows);
            let runs = texts.read().unwrap();
            prop_assert_eq!(tell(&runs), expected(&rows));

            let lines = || runs.iter().flat_map(|run| &run.lines);
            let added = lines().filter(|line| matches!(line.mark, LineMark::Added { .. }));
            let removed = lines().filter(|line| matches!(line.mark, LineMark::Removed { .. }));
            prop_assert_eq!(LineCount::new(added.count() as u64), texts.change.added());
            prop_assert_eq!(LineCount::new(removed.count() as u64), texts.change.removed());
        }
    }
}

/// What changed within the lines of a Function (D-184).
mod within {
    use super::*;

    fn changed(texts: &Texts, side: Side, first: u32, last: u32) -> Vec<(u32, u32)> {
        let lines = LineRange::new(first, last).unwrap();
        let ranges = changed_within(&texts.change, side, lines).into_iter();
        ranges
            .map(|range| (range.first().get(), range.last().get()))
            .collect()
    }

    #[test]
    fn hunks_are_cut_to_the_lines_and_each_side_has_its_own() {
        // The head has 2 to 4 and 7 added, and the base has 3 and 5 to 6 removed.
        let texts = file(&[
            "= a", "+ b", "+ c", "+ d", "= e", "- f", "= g", "- h", "- i", "+ j", "= k",
        ]);
        let head = |first, last| changed(&texts, Side::Head, first, last);
        assert_eq!(head(1, 8), [(2, 4), (7, 7)]);
        assert_eq!(head(3, 3), [(3, 3)]);
        assert_eq!(head(1, 2), [(2, 2)]);
        assert_eq!(head(4, 7), [(4, 4), (7, 7)]);
        assert_eq!(head(5, 6), []);
        assert_eq!(head(8, 8), []);
        assert_eq!(head(1, 1), []);
        let base = |first, last| changed(&texts, Side::Base, first, last);
        assert_eq!(base(1, 7), [(3, 3), (5, 6)]);
        assert_eq!(base(6, 7), [(6, 6)]);
        assert_eq!(base(1, 2), []);
    }

    proptest! {
        #[test]
        fn they_are_the_lines_that_a_diff_marks(
            marks in prop::collection::vec(prop::sample::select(vec!['=', '-', '+']), 1..30),
            first in 1_u32..30,
            more in 0_u32..30,
        ) {
            let rows: Vec<_> = marks.iter().map(|mark| row(&format!("{mark} x"))).collect();
            let texts = texts(FileStatus::Modified, &rows);
            let last = first + more;
            for (side, own) in [(Side::Base, '-'), (Side::Head, '+')] {
                let of_side = marks.iter().filter(|mark| **mark == '=' || **mark == own);
                let marked = (1_u32..).zip(of_side).filter(|(_, mark)| **mark == own);
                let marked = marked.map(|(line, _)| line);
                let marked = marked.filter(|line| (first..=last).contains(line));
                let found = changed(&texts, side, first, last).into_iter();
                let found: Vec<_> = found.flat_map(|(first, last)| first..=last).collect();
                prop_assert_eq!(found, marked.collect::<Vec<_>>());
            }
        }
    }
}
