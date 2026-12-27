//! What the model accepts, what it refuses and what its JSON gives back.
#![cfg(test)]

use std::fmt::Debug;
use std::num::NonZeroU32;

use core_rules::model::{
    BlobId, CommitId, Content, Diff, DiffGaps, ErrorCount, FileChange, FileEntry, FileStatus,
    Function, FunctionChange, FunctionEdit, FunctionId, FunctionLines, Hunk, Indexer, IndexerTag,
    Kind, LineCount, LineNumber, LineRange, ModelError, Package, PackageKind, PackageRoot,
    Packages, ParsedFile, ParsedFunction, Problem, PullRequestId, QualifiedName, RepoPath,
    Snapshot, StepContents, StepFile, StepKey,
};
use proptest::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn range(first: u32, last: u32) -> LineRange {
    LineRange::new(first, last).unwrap()
}

/// A Hunk from the first and last line of each side.
fn hunk(old: Option<(u32, u32)>, new: Option<(u32, u32)>) -> Hunk {
    let side = |ends: Option<(u32, u32)>| ends.map(|(first, last)| range(first, last));
    Hunk::new(side(old), side(new)).unwrap()
}

fn renamed(from: &str) -> FileStatus {
    FileStatus::Renamed { from: path(from) }
}

fn change(status: FileStatus, hunks: Vec<Hunk>) -> Result<FileChange, ModelError> {
    FileChange::new(path("src/a.rs"), status, Content::Text, hunks)
}

fn change_at(at: &str, status: FileStatus) -> FileChange {
    FileChange::new(path(at), status, Content::Text, vec![]).unwrap()
}

fn pull_request() -> PullRequestId {
    PullRequestId {
        base: CommitId::new(&"a".repeat(40)).unwrap(),
        head: CommitId::new(&"b".repeat(40)).unwrap(),
    }
}

fn diff(files: Vec<FileChange>) -> Result<Diff, ModelError> {
    Diff::new(pull_request(), files, vec![])
}

fn name(text: &str) -> QualifiedName {
    QualifiedName::new(text).unwrap()
}

fn sides(ends: Option<(u32, u32)>) -> Option<LineRange> {
    ends.map(|(first, last)| range(first, last))
}

type Ends = Option<(u32, u32)>;

fn function_lines(doc: Ends, signature: Ends, body: Ends) -> Result<FunctionLines, ModelError> {
    FunctionLines::new(sides(doc), sides(signature), sides(body))
}

/// A Function with a body and nothing else.
fn body_only(called: &str, body: (u32, u32)) -> ParsedFunction {
    ParsedFunction::new(called, None, None, sides(Some(body)), false).unwrap()
}

/// The type refuses this JSON, and for the reason given, not for a field that is misspelt.
fn refused_as_json<T: DeserializeOwned + Debug>(json: &str, reason: &str) {
    let error = serde_json::from_str::<T>(json).unwrap_err().to_string();
    assert!(error.contains(reason), "{json}: {error}");
}

fn accepted_as_json<T: DeserializeOwned>(json: &str) {
    if let Err(error) = serde_json::from_str::<T>(json) {
        panic!("{json}: {error}");
    }
}

mod ids {
    use super::*;

    #[test]
    fn a_commit_id_and_a_blob_id_are_40_or_64_lowercase_hex_digits() {
        for good in ["0123456789abcdef0123456789abcdef01234567", &"f".repeat(64)] {
            assert_eq!(CommitId::new(good).unwrap().as_str(), good);
            assert_eq!(BlobId::new(good).unwrap().to_string(), good);
        }
        for bad in [
            "",
            "abc",
            &"a".repeat(39),
            &"a".repeat(41),
            &"a".repeat(63),
            &"A".repeat(40),
            &"g".repeat(40),
        ] {
            let error = ModelError::NotAnObjectId(bad.to_owned());
            assert_eq!(CommitId::new(bad), Err(error.clone()));
            assert_eq!(BlobId::new(bad), Err(error));
        }
    }

    #[test]
    fn a_repo_path_refuses_what_is_empty_absolute_or_climbs_out() {
        for good in [
            "a",
            "a/b.rs",
            ".github/x.yml",
            "a/..b/c..",
            "...",
            "with space/é",
        ] {
            assert_eq!(path(good).as_str(), good);
        }
        assert_eq!(RepoPath::new(""), Err(ModelError::EmptyPath));
        for absolute in ["/", "/a"] {
            let error = ModelError::AbsolutePath(absolute.to_owned());
            assert_eq!(RepoPath::new(absolute), Err(error));
        }
        for bad in [
            "..", "../a", "a/../b", "a/..", ".", "./a", "a/./b", "a//b", "a/", "a\0b",
        ] {
            let error = ModelError::PathSegment(bad.to_owned());
            assert_eq!(RepoPath::new(bad), Err(error), "{bad:?}");
        }
    }

    #[test]
    fn json_that_is_no_id_or_path_is_refused() {
        refused_as_json::<CommitId>(r#""abc""#, "not an object id");
        refused_as_json::<BlobId>(r#""abc""#, "not an object id");
        refused_as_json::<RepoPath>(r#""../a""#, "not one path");
        refused_as_json::<PullRequestId>(r#"{"base":"abc","head":"abc"}"#, "not an object id");
    }

    #[test]
    fn the_stored_json_of_a_pull_request_id_is_its_two_commits() {
        let json = format!(
            r#"{{"base":"{}","head":"{}"}}"#,
            "a".repeat(40),
            "b".repeat(40)
        );
        assert_eq!(serde_json::to_string(&pull_request()).unwrap(), json);
    }
}

mod lines {
    use super::*;

    #[test]
    fn a_range_refuses_line_0_and_an_end_before_its_start() {
        assert_eq!(LineNumber::new(0), Err(ModelError::LineZero));
        assert_eq!(LineRange::new(0, 0), Err(ModelError::LineZero));
        assert_eq!(LineRange::new(0, 3), Err(ModelError::LineZero));
        assert_eq!(
            LineRange::new(3, 2),
            Err(ModelError::RangeBackwards { first: 3, last: 2 })
        );
    }

    #[test]
    fn a_range_counts_from_1_and_holds_both_its_ends() {
        let lines = range(1, 3);
        assert_eq!((lines.first().get(), lines.last().get()), (1, 3));
        assert_eq!(lines.count(), LineCount::new(3));
        assert_eq!(range(7, 7).count(), LineCount::new(1));
        assert_eq!(range(1, u32::MAX).count(), LineCount::new(4_294_967_295));

        let holds = |line| range(2, 3).contains(LineNumber::new(line).unwrap());
        assert_eq!([1, 2, 3, 4].map(holds), [false, true, true, false]);
    }

    #[test]
    fn ranges_overlap_when_they_share_a_line() {
        for (one, other, shared) in [
            ((1, 3), (3, 5), true),
            ((1, 3), (4, 5), false),
            ((1, 9), (4, 5), true),
            ((4, 4), (4, 4), true),
        ] {
            let (one, other) = (range(one.0, one.1), range(other.0, other.1));
            assert_eq!(one.overlaps(other), shared, "{one:?} {other:?}");
            assert_eq!(other.overlaps(one), shared, "{other:?} {one:?}");
        }
    }

    #[test]
    fn json_with_a_wrong_line_is_refused() {
        refused_as_json::<LineNumber>("0", "line 0");
        refused_as_json::<LineRange>(r#"{"first":3,"last":2}"#, "before");
        refused_as_json::<LineRange>(r#"{"first":0,"last":2}"#, "line 0");
        accepted_as_json::<LineRange>(r#"{"first":2,"last":2}"#);
    }
}

mod files {
    use super::*;

    #[test]
    fn the_line_count_is_the_newlines_and_a_last_line_without_one() {
        for (text, lines) in [
            ("", 0),
            ("a", 1),
            ("a\nb", 2),
            ("a\nb\n", 2),
            ("\n", 1),
            ("a\r\nb", 2),
        ] {
            assert_eq!(Content::of(text.as_bytes()), Content::Text);
            assert_eq!(
                LineCount::of(text.as_bytes()),
                LineCount::new(lines),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_zero_byte_in_the_first_8000_makes_a_file_binary_with_no_lines() {
        let mut bytes = vec![b'\n'; 9_000];
        bytes[8_000] = 0;
        assert_eq!(Content::of(&bytes), Content::Text);
        assert_eq!(LineCount::of(&bytes), LineCount::new(8_999));

        bytes[7_999] = 0;
        assert_eq!(Content::of(&bytes), Content::Binary);
        assert_eq!(LineCount::of(&bytes), LineCount::ZERO);
    }

    #[test]
    fn a_file_over_two_million_bytes_is_too_large_binary_or_not() {
        assert!(!Content::is_too_large(2_000_000));
        assert!(Content::is_too_large(2_000_001));

        let mut bytes = vec![b'\n'; 2_000_000];
        assert_eq!(Content::of(&bytes), Content::Text);
        assert_eq!(LineCount::of(&bytes), LineCount::new(2_000_000));
        bytes.push(b'\n');
        assert_eq!(Content::of(&bytes), Content::TooLarge);
        assert_eq!(LineCount::of(&bytes), LineCount::ZERO);
        bytes[0] = 0;
        assert_eq!(Content::of(&bytes), Content::TooLarge);
    }

    #[test]
    fn only_text_has_lines() {
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        let entry = |content, lines| {
            FileEntry::new(path("a.rs"), blob.clone(), content, LineCount::new(lines))
        };
        assert_eq!(entry(Content::Text, 3).unwrap().lines(), LineCount::new(3));
        for content in [
            Content::Binary,
            Content::TooLarge,
            Content::Link,
            Content::Submodule,
        ] {
            assert_eq!(entry(content, 0).unwrap().content(), content);
            let error = ModelError::LinesWithoutText(path("a.rs"));
            assert_eq!(entry(content, 1), Err(error));
        }
        let json = |lines: u32| {
            let blob = "c".repeat(40);
            format!(r#"{{"path":"a.rs","blob":"{blob}","content":"Link","lines":{lines}}}"#)
        };
        accepted_as_json::<FileEntry>(&json(0));
        refused_as_json::<FileEntry>(&json(1), "not text");
    }
}

mod changes {
    use super::*;

    #[test]
    fn a_hunk_has_an_old_range_or_a_new_one() {
        assert_eq!(Hunk::new(None, None), Err(ModelError::EmptyHunk));
        let both = hunk(Some((3, 4)), Some((3, 7)));
        assert_eq!(
            (both.old_range(), both.new_range()),
            (Some(range(3, 4)), Some(range(3, 7)))
        );
        assert_eq!(both.removed(), LineCount::new(2));
        assert_eq!(both.added(), LineCount::new(5));
        assert_eq!(hunk(None, Some((1, 2))).removed(), LineCount::ZERO);
        assert_eq!(hunk(Some((1, 2)), None).added(), LineCount::ZERO);
        refused_as_json::<Hunk>(r#"{"old":null,"new":null}"#, "neither");
        // A side that is missing or misspelt is not a side with no lines.
        let side = r#"{"first":1,"last":1}"#;
        accepted_as_json::<Hunk>(&format!(r#"{{"old":{side},"new":null}}"#));
        refused_as_json::<Hunk>(&format!(r#"{{"old":{side}}}"#), "missing field `new`");
        refused_as_json::<Hunk>(
            &format!(r#"{{"odl":{side},"new":{side}}}"#),
            "missing field `old`",
        );
    }

    #[test]
    fn hunks_that_fit_together_are_taken_and_their_lines_counted() {
        // Line 3 becomes 3 and 4, a line goes in after the old line 10, and line 21 goes.
        let hunks = vec![
            hunk(Some((3, 3)), Some((3, 4))),
            hunk(None, Some((12, 12))),
            hunk(Some((21, 21)), None),
            hunk(Some((30, 32)), Some((31, 31))),
        ];
        let file = change(FileStatus::Modified, hunks.clone()).unwrap();
        assert_eq!(file.hunks(), hunks);
        assert_eq!(file.added(), LineCount::new(4));
        assert_eq!(file.removed(), LineCount::new(5));
    }

    #[test]
    fn hunks_that_do_not_fit_together_are_refused() {
        for (why, hunks) in [
            ("the sides disagree", vec![hunk(Some((3, 3)), Some((4, 4)))]),
            (
                "the sides disagree further on",
                vec![
                    hunk(Some((3, 3)), Some((3, 4))),
                    hunk(Some((9, 9)), Some((9, 9))),
                ],
            ),
            (
                "they disagree after a Hunk that only adds",
                vec![hunk(None, Some((2, 3))), hunk(Some((9, 9)), Some((10, 10)))],
            ),
            (
                "they disagree after a Hunk that only removes",
                vec![hunk(Some((2, 3)), None), hunk(Some((9, 9)), Some((8, 8)))],
            ),
            (
                "they go backwards",
                vec![
                    hunk(Some((9, 9)), Some((9, 9))),
                    hunk(Some((3, 3)), Some((3, 3))),
                ],
            ),
            (
                "they overlap",
                vec![hunk(Some((3, 5)), None), hunk(Some((5, 6)), None)],
            ),
            (
                "they overlap on the other side",
                vec![hunk(None, Some((3, 5))), hunk(None, Some((5, 6)))],
            ),
            (
                "they touch",
                vec![
                    hunk(Some((3, 3)), Some((3, 3))),
                    hunk(Some((4, 4)), Some((4, 4))),
                ],
            ),
        ] {
            let error = ModelError::HunksDoNotFit {
                path: path("src/a.rs"),
                hunk: hunks.len(),
            };
            for status in [FileStatus::Modified, renamed("src/b.rs")] {
                let refused = change(status.clone(), hunks.clone());
                assert_eq!(refused, Err(error.clone()), "{why}, {status:?}");
            }
        }
        // One line between them is enough, and a first Hunk may start at line 1.
        let apart = vec![
            hunk(Some((1, 1)), Some((1, 1))),
            hunk(Some((3, 3)), Some((3, 3))),
        ];
        assert!(change(FileStatus::Modified, apart).is_ok());
    }

    #[test]
    fn hunks_at_the_largest_line_do_not_overflow() {
        let last = u32::MAX;
        let hunks = vec![hunk(Some((1, 1)), None), hunk(None, Some((last, last)))];
        assert!(change(FileStatus::Modified, hunks).is_ok());
        let hunks = vec![
            hunk(None, Some((1, last))),
            hunk(Some((last, last)), Some((last, last))),
        ];
        assert!(change(FileStatus::Modified, hunks).is_err());
    }

    #[test]
    fn a_file_without_text_has_no_hunks() {
        for content in [
            Content::Binary,
            Content::TooLarge,
            Content::Link,
            Content::Submodule,
        ] {
            let file = |hunks| FileChange::new(path("a"), FileStatus::Modified, content, hunks);
            assert!(file(vec![]).is_ok());
            let error = ModelError::HunksWithoutText(path("a"));
            assert_eq!(file(vec![hunk(Some((1, 1)), None)]), Err(error));
        }
    }

    #[test]
    fn an_added_file_has_only_new_lines_and_a_deleted_one_only_old_ones() {
        let all_new = || vec![hunk(None, Some((1, 4)))];
        let all_old = || vec![hunk(Some((1, 4)), None)];
        // An empty File has no Hunk.
        for (status, hunks) in [
            (FileStatus::Added, vec![]),
            (FileStatus::Added, all_new()),
            (FileStatus::Deleted, vec![]),
            (FileStatus::Deleted, all_old()),
        ] {
            assert!(change(status, hunks).is_ok());
        }
        for (status, hunks) in [
            (FileStatus::Added, all_old()),
            (FileStatus::Added, vec![hunk(Some((1, 1)), Some((1, 4)))]),
            (FileStatus::Added, vec![hunk(None, Some((2, 4)))]),
            (
                FileStatus::Added,
                vec![hunk(None, Some((1, 1))), hunk(None, Some((3, 3)))],
            ),
            (FileStatus::Deleted, all_new()),
            (FileStatus::Deleted, vec![hunk(Some((1, 4)), Some((1, 1)))]),
            (FileStatus::Deleted, vec![hunk(Some((2, 4)), None)]),
        ] {
            let error = ModelError::NotTheWholeFile(path("src/a.rs"));
            assert_eq!(change(status, hunks), Err(error));
        }
    }

    #[test]
    fn a_renamed_file_carries_another_old_path_and_no_other_does() {
        let file = change(renamed("src/b.rs"), vec![]).unwrap();
        assert_eq!(file.old_path(), Some(&path("src/b.rs")));
        let error = ModelError::RenamedToItself(path("src/a.rs"));
        assert_eq!(change(renamed("src/a.rs"), vec![]), Err(error));
        // A change of mode only.
        let file = change(FileStatus::Modified, vec![]).unwrap();
        assert_eq!(file.old_path(), None);

        let json = |status: &str| {
            format!(r#"{{"path":"a","status":{status},"content":"Text","hunks":[]}}"#)
        };
        accepted_as_json::<FileChange>(&json(r#"{"Renamed":{"from":"b"}}"#));
        refused_as_json::<FileChange>(&json(r#"{"Renamed":{"from":"a"}}"#), "renamed to itself");
        refused_as_json::<FileChange>(&json(r#""Renamed""#), "struct variant");
    }

    #[test]
    fn a_diff_has_one_change_for_each_path() {
        for (one, other) in [
            (FileStatus::Modified, FileStatus::Modified),
            (FileStatus::Added, FileStatus::Deleted),
            (renamed("b"), FileStatus::Deleted),
        ] {
            let files = vec![change_at("a", one), change_at("a", other)];
            assert_eq!(diff(files), Err(ModelError::PathTwice(path("a"))));
        }
    }

    #[test]
    fn a_diff_uses_a_file_of_the_base_once() {
        for other in [
            change_at("old", FileStatus::Deleted),
            change_at("old", FileStatus::Modified),
            change_at("b", renamed("old")),
        ] {
            let files = vec![change_at("a", renamed("old")), other];
            assert_eq!(diff(files), Err(ModelError::BaseFileTwice(path("old"))));
        }
        // A new File may take the place of a renamed one, and two may swap.
        let files = vec![
            change_at("a", renamed("old")),
            change_at("old", FileStatus::Added),
        ];
        assert!(diff(files).is_ok());
        let files = vec![change_at("a", renamed("b")), change_at("b", renamed("a"))];
        assert!(diff(files).is_ok());

        let file = r#"{"path":"a","status":"Modified","content":"Text","hunks":[]}"#;
        let commit = "a".repeat(40);
        let json = |files: &str| {
            format!(
                r#"{{"pull_request":{{"base":"{commit}","head":"{commit}"}},"files":[{files}],"problems":[],"gaps":{{"refused_changed":false,"renames_cut_short":false}}}}"#
            )
        };
        accepted_as_json::<Diff>(&json(file));
        refused_as_json::<Diff>(&json(&format!("{file},{file}")), "twice");
    }

    #[test]
    fn a_diff_gives_its_files_by_path_in_whatever_order_they_came() {
        let files = ["b", "a/z", "a"].map(|at| change_at(at, FileStatus::Modified));
        let one = diff(files.to_vec()).unwrap();
        let paths: Vec<_> = one.files().iter().map(|f| f.path().as_str()).collect();
        assert_eq!(paths, ["a", "a/z", "b"]);
        let mut turned = files.to_vec();
        turned.reverse();
        assert_eq!(diff(turned).unwrap(), one);
    }

    /// The base side of a File is looked for in the first set, and its head side in the second.
    #[test]
    fn a_diff_finds_its_files_by_the_path_that_each_has_on_a_side() {
        let diff = diff(vec![
            change_at("added", FileStatus::Added),
            change_at("deleted", FileStatus::Deleted),
            change_at("changed", FileStatus::Modified),
            change_at("to", renamed("from")),
        ])
        .unwrap();
        let set = |paths: &[&str]| paths.iter().map(|text| path(text)).collect();
        let found = |base: &[&str], head: &[&str]| {
            let found = diff.files_in(&set(base), &set(head)).into_iter();
            found.map(|path| path.to_string()).collect::<Vec<_>>()
        };
        let all = ["added", "changed", "deleted", "from", "other", "to"];
        assert_eq!(found(&[], &[]), [""; 0]);
        assert_eq!(found(&["other"], &["other"]), [""; 0]);
        // The one that was moved is told by its path in the head, whichever side it is found by.
        assert_eq!(found(&all, &[]), ["changed", "deleted", "to"]);
        assert_eq!(found(&["from"], &[]), ["to"]);
        // A File of the base that has the path of one added or moved to is another one.
        assert_eq!(found(&["added", "to"], &[]), [""; 0]);
        assert_eq!(found(&[], &all), ["added", "changed", "to"]);
        // What is there at the old path in the head is no File of this Diff.
        assert_eq!(found(&[], &["from", "deleted"]), [""; 0]);
        assert_eq!(found(&["changed"], &["changed"]), ["changed"]);
        assert_eq!(found(&all, &all), ["added", "changed", "deleted", "to"]);
    }

    #[test]
    fn a_diff_gives_its_problems_in_one_order() {
        let problem = |what: &str, place: &str, count: u32| Problem {
            what: what.to_owned(),
            place: place.to_owned(),
            count: NonZeroU32::new(count).unwrap(),
        };
        // By what, then where, then count, and one that is told twice stays twice.
        let sorted = vec![
            problem("a", "p", 1),
            problem("a", "p", 1),
            problem("a", "p", 2),
            problem("a", "q", 1),
            problem("b", "o", 1),
        ];
        let mut turned = sorted.clone();
        turned.reverse();
        let diff = Diff::new(pull_request(), vec![], turned).unwrap();
        assert_eq!(diff.problems(), sorted);
    }

    /// Who makes a Diff has to say so. Its problems are words for people, and none of them does.
    #[test]
    fn a_diff_has_only_the_gaps_that_it_is_given_and_nothing_else_of_it_changes() {
        let problem = Problem {
            what: "too much has changed to look for every renamed File".to_owned(),
            place: ".".to_owned(),
            count: NonZeroU32::MIN,
        };
        let diff = Diff::new(pull_request(), vec![], vec![problem]).unwrap();
        let none = DiffGaps {
            refused_changed: false,
            renames_cut_short: false,
        };
        assert_eq!(diff.gaps(), none);
        for (refused_changed, renames_cut_short) in [(true, false), (false, true), (true, true)] {
            let gaps = DiffGaps {
                refused_changed,
                renames_cut_short,
            };
            let given = diff.clone().with_gaps(gaps);
            assert_eq!(given.gaps(), gaps);
            assert_eq!(given.problems(), diff.problems());
            assert_eq!(given.with_gaps(none), diff);
        }
    }

    #[test]
    fn a_problem_has_a_count_of_at_least_one() {
        accepted_as_json::<Problem>(r#"{"what":"w","place":"p","count":1}"#);
        refused_as_json::<Problem>(r#"{"what":"w","place":"p","count":0}"#, "nonzero");
    }
}

mod functions {
    use super::*;

    #[test]
    fn a_function_has_a_name_and_a_signature_or_a_body() {
        assert_eq!(QualifiedName::new(""), Err(ModelError::EmptyName));
        assert_eq!(name("<A as B>::f#2\n\";").as_str(), "<A as B>::f#2\n\";");
        assert_eq!(function_lines(None, None, None), Err(ModelError::NoCode));
        let only_doc = function_lines(Some((1, 1)), None, None);
        assert_eq!(only_doc, Err(ModelError::NoCode));
        assert!(function_lines(None, Some((1, 1)), None).is_ok());
        assert!(function_lines(None, None, Some((1, 1))).is_ok());
    }

    #[test]
    fn the_parts_of_a_function_stand_in_order_and_share_no_line() {
        let lines = function_lines(Some((1, 2)), Some((4, 5)), Some((6, 9))).unwrap();
        assert_eq!(lines.doc(), Some(range(1, 2)));
        assert_eq!(lines.signature(), Some(range(4, 5)));
        assert_eq!(lines.body(), Some(range(6, 9)));
        assert_eq!((lines.first().get(), lines.last().get()), (1, 9));
        let lines = function_lines(None, Some((4, 5)), None).unwrap();
        assert_eq!((lines.first().get(), lines.last().get()), (4, 5));

        for (why, doc, signature, body) in [
            ("a shared line", None, Some((1, 2)), Some((2, 3))),
            ("the body first", None, Some((5, 6)), Some((2, 3))),
            ("the doc below", Some((5, 5)), Some((1, 2)), Some((3, 4))),
            ("the doc below a body", Some((5, 5)), None, Some((3, 4))),
        ] {
            let lines = function_lines(doc, signature, body);
            assert_eq!(lines, Err(ModelError::PartsOutOfOrder), "{why}");
        }
    }

    #[test]
    fn a_line_shared_by_a_doc_and_the_code_is_settled() {
        for (why, handed_in, kept) in [
            (
                "an attribute above the doc",
                (Some((2, 3)), Some((1, 4)), Some((5, 6))),
                (Some((2, 3)), Some((4, 4)), Some((5, 6))),
            ),
            (
                "an attribute above the doc of a one-line function",
                (Some((2, 2)), None, Some((1, 3))),
                (Some((2, 2)), None, Some((3, 3))),
            ),
            (
                "a doc on the code's own line",
                (Some((1, 1)), Some((1, 1)), Some((2, 3))),
                (None, Some((1, 1)), Some((2, 3))),
            ),
            (
                "a doc on the first of the code's lines",
                (Some((1, 1)), Some((1, 3)), Some((4, 5))),
                (None, Some((1, 3)), Some((4, 5))),
            ),
            (
                "a doc that ends on the code's first line",
                (Some((1, 3)), Some((3, 4)), Some((5, 6))),
                (Some((1, 2)), Some((3, 4)), Some((5, 6))),
            ),
            (
                "the same with a body only",
                (Some((1, 3)), None, Some((3, 3))),
                (Some((1, 2)), None, Some((3, 3))),
            ),
            (
                "a doc that ends on the code's last line",
                (Some((2, 4)), Some((1, 4)), None),
                (None, Some((1, 4)), None),
            ),
            (
                "a doc that ends below the code",
                (Some((1, 5)), None, Some((3, 4))),
                (Some((1, 2)), None, Some((3, 4))),
            ),
            (
                "a blank line after the doc",
                (Some((1, 1)), Some((3, 3)), None),
                (Some((1, 1)), Some((3, 3)), None),
            ),
        ] {
            let settled = function_lines(handed_in.0, handed_in.1, handed_in.2).unwrap();
            assert_eq!(settled.doc(), sides(kept.0), "{why}");
            assert_eq!(settled.signature(), sides(kept.1), "{why}");
            assert_eq!(settled.body(), sides(kept.2), "{why}");
            let again =
                FunctionLines::new(settled.doc(), settled.signature(), settled.body()).unwrap();
            assert_eq!(again, settled, "{why}");
        }
    }

    #[test]
    fn a_function_change_has_the_lines_its_edit_can_have() {
        use FunctionEdit::{Added, Body, DocOnly, Removed, Signature};
        let of = |edit, added, removed| {
            let id = FunctionId {
                path: path("a.rs"),
                name: name("f"),
            };
            let (added, removed) = (LineCount::new(added), LineCount::new(removed));
            FunctionChange::new(id, edit, true, added, removed)
        };
        // When `impl A {` becomes `impl B {`, its methods have new names and no changed line.
        for (edit, added, removed) in [
            (Added, 0, 0),
            (Added, 3, 0),
            (Removed, 0, 0),
            (Removed, 0, 3),
            (Signature, 1, 1),
            (Body, 1, 0),
            (DocOnly, 0, 1),
        ] {
            let change = of(edit, added, removed).unwrap();
            assert_eq!((change.edit(), change.is_test()), (edit, true));
            assert_eq!(change.id().name, name("f"));
            assert_eq!(change.added(), LineCount::new(added));
            assert_eq!(change.removed(), LineCount::new(removed));
        }
        for (edit, added, removed) in [
            (Added, 0, 1),
            (Added, 3, 1),
            (Removed, 1, 0),
            (Removed, 1, 3),
            (Signature, 0, 0),
            (Body, 0, 0),
            (DocOnly, 0, 0),
        ] {
            let error = ModelError::LinesDoNotFitEdit(name("f"));
            assert_eq!(of(edit, added, removed), Err(error), "{edit:?}");
        }
    }

    #[test]
    fn json_of_a_function_that_breaks_a_rule_is_refused() {
        refused_as_json::<QualifiedName>(r#""""#, "no name");
        let lines = |signature: &str| {
            format!(r#"{{"doc":null,"signature":{signature},"body":{{"first":2,"last":3}}}}"#)
        };
        accepted_as_json::<FunctionLines>(&lines(r#"{"first":1,"last":1}"#));
        refused_as_json::<FunctionLines>(&lines(r#"{"first":1,"last":2}"#), "order");
        for (json, missing) in [
            (r#"{"signature":null,"body":{"first":2,"last":3}}"#, "`doc`"),
            (r#"{"doc":null,"body":{"first":2,"last":3}}"#, "`signature`"),
            (r#"{"doc":null,"signature":{"first":2,"last":3}}"#, "`body`"),
        ] {
            refused_as_json::<FunctionLines>(json, &format!("missing field {missing}"));
        }

        let change = |added: u32| {
            let id = r#"{"path":"a","name":"f"}"#;
            format!(r#"{{"id":{id},"edit":"Body","is_test":false,"added":{added},"removed":0}}"#)
        };
        accepted_as_json::<FunctionChange>(&change(1));
        refused_as_json::<FunctionChange>(&change(0), "do not fit");
    }
}

mod parsed_files {
    use super::*;

    const TEXT: &[u8] = b"one\ntwo\nthree\n";

    fn names(file: &ParsedFile) -> Vec<&str> {
        file.functions().iter().map(|f| f.name.as_str()).collect()
    }

    #[test]
    fn a_cache_entry_read_at_two_paths_gives_the_same_functions_at_each() {
        let doc = sides(Some((1, 1)));
        let f = ParsedFunction::new("T::f", doc, sides(Some((2, 2))), sides(Some((3, 3))), true);
        let entry = ParsedFile::read(TEXT, [f.clone()], ErrorCount::new(0));
        for at in ["a.rs", "b/c.rs"] {
            let id = FunctionId {
                path: path(at),
                name: name("T::f"),
            };
            let function = Function {
                id,
                lines: function_lines(Some((1, 1)), Some((2, 2)), Some((3, 3))).unwrap(),
                is_test: true,
            };
            assert_eq!(entry.functions_at(&path(at)), [function]);
        }
    }

    #[test]
    fn a_parsed_file_counts_its_own_lines_and_keeps_the_errors() {
        let functions = [Ok(body_only("a", (2, 2))), Ok(body_only("f", (1, 3)))];
        let file = ParsedFile::read(TEXT, functions, ErrorCount::new(2));
        assert_eq!(file.content(), Content::Text);
        assert_eq!(file.lines(), LineCount::new(3));
        assert_eq!(file.parse_errors(), ErrorCount::new(2));
        // By first line, not by name or last line, and one inside the other.
        assert_eq!(names(&file), ["f", "a"]);
    }

    #[test]
    fn two_functions_on_one_line_are_both_kept_in_one_order() {
        let (f, g) = (Ok(body_only("f", (2, 2))), Ok(body_only("g", (2, 2))));
        let one = ParsedFile::read(TEXT, [f.clone(), g.clone()], ErrorCount::new(0));
        assert_eq!(names(&one), ["f", "g"]);
        assert_eq!(ParsedFile::read(TEXT, [g, f], ErrorCount::new(0)), one);
    }

    #[test]
    fn a_refused_function_is_left_out_and_counted_as_an_error() {
        let functions = [
            Ok(body_only("f", (1, 1))),
            ParsedFunction::new("no code", None, None, None, false),
            ParsedFunction::new("", None, None, sides(Some((1, 1))), false),
            Ok(body_only("past the end", (3, 4))),
            Ok(body_only("f", (2, 2))),
            Ok(body_only("on the last line", (3, 3))),
            Ok(body_only("past the end", (3, 3))),
        ];
        let file = ParsedFile::read(TEXT, functions, ErrorCount::new(1));
        // One left out does not use up its name.
        assert_eq!(names(&file), ["f", "on the last line", "past the end"]);
        // The first of two with one name is the one that stays.
        assert_eq!(file.functions()[0].lines.body(), Some(range(1, 1)));
        assert_eq!(file.parse_errors(), ErrorCount::new(5));

        let refused = ParsedFunction::new("f", None, None, None, false);
        let file = ParsedFile::read(TEXT, [refused], ErrorCount::new(u32::MAX));
        assert_eq!(file.parse_errors(), ErrorCount::new(u32::MAX));
    }

    #[test]
    fn a_file_that_is_not_text_has_no_functions_and_no_errors() {
        let large = vec![b'\n'; 2_000_001];
        for (bytes, content) in [
            (b"a\0b\n".as_slice(), Content::Binary),
            (large.as_slice(), Content::TooLarge),
        ] {
            let functions = [Ok(body_only("f", (1, 1)))];
            let file = ParsedFile::read(bytes, functions, ErrorCount::new(3));
            assert_eq!(file.content(), content);
            assert_eq!(file.lines(), LineCount::ZERO);
            assert_eq!(file.parse_errors(), ErrorCount::new(0));
            assert_eq!(names(&file), [""; 0]);
            assert_eq!(ParsedFile::plain(bytes), file);
        }
        assert_eq!(ParsedFile::too_large(), ParsedFile::plain(&large));
        assert_eq!(ParsedFile::plain(TEXT).lines(), LineCount::new(3));
    }

    #[test]
    fn json_of_a_parsed_file_that_breaks_a_rule_is_refused() {
        let json = |content: &str, lines: u32, errors: u32, functions: &[(&str, u32)]| {
            let functions: Vec<_> = functions
                .iter()
                .map(|(name, last)| {
                    let body = format!(r#"{{"first":1,"last":{last}}}"#);
                    let lines = format!(r#"{{"doc":null,"signature":null,"body":{body}}}"#);
                    format!(r#"{{"name":"{name}","lines":{lines},"is_test":false}}"#)
                })
                .collect();
            let functions = functions.join(",");
            format!(
                r#"{{"content":"{content}","lines":{lines},"parse_errors":{errors},"functions":[{functions}]}}"#
            )
        };
        accepted_as_json::<ParsedFile>(&json("Text", 2, 1, &[("f", 2), ("g", 1)]));
        accepted_as_json::<ParsedFile>(&json("Binary", 0, 0, &[]));
        accepted_as_json::<ParsedFile>(&json("TooLarge", 0, 0, &[]));
        let turned = json("Text", 2, 0, &[("g", 1), ("f", 1)]);
        assert_eq!(names(&serde_json::from_str(&turned).unwrap()), ["f", "g"]);
        for (json, reason) in [
            (json("Text", 2, 0, &[("f", 3)]), "outside"),
            (json("Text", 2, 0, &[("f", 1), ("f", 2)]), "twice"),
            (json("Binary", 1, 0, &[]), "not text"),
            (json("Binary", 0, 1, &[]), "not text"),
            (json("TooLarge", 0, 0, &[("f", 1)]), "not text"),
            (json("Link", 0, 0, &[]), "never parsed"),
            (json("Submodule", 0, 0, &[]), "never parsed"),
        ] {
            refused_as_json::<ParsedFile>(&json, reason);
        }
    }
}

mod indexers {
    use super::*;

    /// Finds a Function on every line `fn <name>` of a `.toy` File. `fn` alone has no name.
    struct Toy;

    impl Indexer for Toy {
        fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
            let known = path.as_str().ends_with(".toy");
            known.then(|| IndexerTag::new("toy", 3).unwrap())
        }

        fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
            if self.tag(path).is_none() {
                return Some(ParsedFile::plain(bytes));
            }
            let text = String::from_utf8_lossy(bytes);
            let functions = (1..).zip(text.lines()).filter_map(|(line, text)| {
                let name = text.strip_prefix("fn")?.trim();
                let body = sides(Some((line, line)));
                Some(ParsedFunction::new(name, None, None, body, false))
            });
            Some(ParsedFile::read(bytes, functions, ErrorCount::new(0)))
        }
    }

    #[test]
    fn an_indexer_is_called_through_the_trait() {
        let indexer: &dyn Indexer = &Toy;
        let tag = indexer.tag(&path("src/a.toy")).unwrap();
        assert_eq!((tag.name(), tag.version()), ("toy", 3));
        assert_eq!(indexer.tag(&path("src/a.rs")), None);

        let file = indexer.parse(&path("a.toy"), b"fn f\nfn\n\nfn g").unwrap();
        let found: Vec<_> = file.functions().iter().map(|f| f.name.as_str()).collect();
        assert_eq!(found, ["f", "g"]);
        assert_eq!(file.lines(), LineCount::new(4));
        assert_eq!(file.parse_errors(), ErrorCount::new(1));

        let binary = indexer.parse(&path("a.toy"), b"fn f\n\0").unwrap();
        assert_eq!(binary, ParsedFile::plain(b"\0"));
        assert_eq!(binary.content(), Content::Binary);
        let unknown = indexer.parse(&path("a.rs"), b"fn f\n").unwrap();
        assert_eq!(unknown, ParsedFile::plain(b"fn f\n"));
    }

    #[test]
    fn a_tag_has_a_name_and_a_path_no_indexer_knows_is_plain() {
        assert_eq!(IndexerTag::new("", 1), Err(ModelError::EmptyName));
        refused_as_json::<IndexerTag>(r#"{"name":"","version":1}"#, "no name");
        assert_eq!(IndexerTag::plain().name(), "plain");
    }
}

mod packages {
    use super::*;

    fn crate_at(root: &str, called: &str) -> Package {
        Package::new(path(root), called, PackageKind::Crate).unwrap()
    }

    #[test]
    fn a_file_is_in_the_deepest_package_whose_root_contains_it() {
        let packages = Packages::new(vec![
            crate_at("a/b", "inner"),
            crate_at("a", "outer"),
            crate_at("a/b/c/d", "innermost"),
        ])
        .unwrap();
        for (file, package) in [
            ("a/b/x.rs", "inner"),
            ("a/bc/x.rs", "outer"),
            ("a/x.rs", "outer"),
            ("x.rs", "(root)"),
            ("a/b/c/x.rs", "inner"),
            ("a/b/c/d/e/x.rs", "innermost"),
            ("ab/x.rs", "(root)"),
            // A File at the root's own path is not inside it.
            ("a/b", "outer"),
            ("a", "(root)"),
        ] {
            assert_eq!(packages.of(&path(file)).name(), package, "{file}");
        }
    }

    #[test]
    fn the_root_is_always_a_package_and_comes_first() {
        let packages = Packages::new(vec![]).unwrap();
        let root = packages.of(&path("x.rs"));
        assert_eq!(root.root(), &PackageRoot::Repository);
        assert_eq!((root.name(), root.kind()), ("(root)", PackageKind::Root));

        let web = Package::new(path("web"), "@x/web", PackageKind::Npm).unwrap();
        let packages = Packages::new(vec![web.clone(), crate_at("a", "z")]).unwrap();
        let names: Vec<_> = packages.iter().map(Package::name).collect();
        assert_eq!(names, ["(root)", "z", "@x/web"]);
        assert_eq!(packages.iter().count(), 3);
        assert_eq!(web.root(), &PackageRoot::Folder(path("web")));
        assert_eq!(web.kind(), PackageKind::Npm);
    }

    #[test]
    fn a_package_has_a_name_and_only_the_repository_s_root_is_the_root() {
        let new = |called, kind| Package::new(path("a"), called, kind);
        assert_eq!(new("", PackageKind::Npm), Err(ModelError::EmptyName));
        let error = ModelError::RootInFolder(path("a"));
        assert_eq!(new("a", PackageKind::Root), Err(error));
        let twice = Packages::new(vec![crate_at("a", "one"), crate_at("a", "other")]);
        assert_eq!(twice, Err(ModelError::PathTwice(path("a"))));
        // The root is there already, so it can't be handed back in.
        let all = Packages::new(vec![crate_at("a", "one")]).unwrap();
        let again = Packages::new(all.iter().cloned().collect());
        assert_eq!(again, Err(ModelError::NotOneRoot));
        // Nor behind another, and a folder's Package may be called what the root is.
        let mut turned: Vec<_> = all.iter().cloned().collect();
        turned.reverse();
        let turned = Packages::new(turned);
        assert_eq!(turned, Err(ModelError::NotOneRoot));
        let namesake = Packages::new(vec![crate_at("a", "(root)")]).unwrap();
        assert_eq!(namesake.of(&path("a/x.rs")).kind(), PackageKind::Crate);
    }

    #[test]
    fn packages_are_the_same_whatever_order_they_came_in() {
        let members = ["b", "a", "c", "a/d"].map(|at| crate_at(at, "x")).to_vec();
        let one = Packages::new(members.clone()).unwrap();
        let mut turned = members;
        turned.reverse();
        assert_eq!(Packages::new(turned).unwrap(), one);
        let roots: Vec<_> = one.iter().map(|p| p.root().to_string()).collect();
        assert_eq!(roots, ["", "a", "a/d", "b", "c"]);
        // Two at one path are found with others of the same length between them.
        let apart = ["b", "a", "b"].map(|at| crate_at(at, "x")).to_vec();
        assert_eq!(Packages::new(apart), Err(ModelError::PathTwice(path("b"))));
    }

    #[test]
    fn json_of_packages_that_break_a_rule_is_refused() {
        let json = |root: &str, name: &str, kind: &str| {
            format!(r#"{{"root":"{root}","name":"{name}","kind":"{kind}"}}"#)
        };
        accepted_as_json::<Package>(&json("a", "a", "Crate"));
        accepted_as_json::<Package>(&json("", "(root)", "Root"));
        refused_as_json::<Package>(&json("../a", "a", "Crate"), "not one path");
        refused_as_json::<Package>(&json("a", "", "Crate"), "no name");
        refused_as_json::<Package>(&json("a", "a", "Root"), "is the root");
        refused_as_json::<Package>(&json("", "a", "Crate"), "not the root");
        refused_as_json::<Package>(&json("", "a", "Root"), "not the root");
        refused_as_json::<Package>(&json("", "(root)", "Crate"), "not the root");

        let (root, a) = (json("", "(root)", "Root"), json("a", "a", "Npm"));
        accepted_as_json::<Packages>(&format!("[{root},{a}]"));
        refused_as_json::<Packages>(&format!("[{root},{a},{a}]"), "twice");
        refused_as_json::<Packages>(&format!("[{root},{root}]"), "one root");
        refused_as_json::<Packages>(&format!("[{a}]"), "one root");
    }
}

mod snapshots {
    use super::*;

    fn file(at: &str, content: Content, lines: u64) -> FileEntry {
        let blob = BlobId::new(&"c".repeat(40)).unwrap();
        FileEntry::new(path(at), blob, content, LineCount::new(lines)).unwrap()
    }

    fn function(at: &str, called: &str, body: (u32, u32)) -> Function {
        Function {
            id: FunctionId {
                path: path(at),
                name: name(called),
            },
            lines: function_lines(None, None, Some(body)).unwrap(),
            is_test: false,
        }
    }

    fn snapshot(files: Vec<FileEntry>, functions: Vec<Function>) -> Result<Snapshot, ModelError> {
        let packages = Packages::new(vec![]).unwrap();
        Snapshot::new(pull_request().head, packages, files, functions, vec![])
    }

    #[test]
    fn a_snapshot_refuses_what_can_not_be_in_one_commit() {
        let text = || vec![file("a.rs", Content::Text, 5)];
        let f = function("a.rs", "f", (1, 5));
        for (files, functions, error) in [
            (
                [text(), text()].concat(),
                vec![],
                ModelError::PathTwice(path("a.rs")),
            ),
            (
                text(),
                vec![f.clone(), function("a.rs", "f", (2, 3))],
                ModelError::FunctionTwice(name("f")),
            ),
            (
                text(),
                vec![function("b.rs", "f", (1, 1))],
                ModelError::FunctionWithoutFile(path("b.rs")),
            ),
            (
                text(),
                vec![function("a.rs", "f", (5, 6))],
                ModelError::FunctionOutsideFile(name("f")),
            ),
            (
                vec![file("a.rs", Content::Binary, 0)],
                vec![f.clone()],
                ModelError::FunctionOutsideFile(name("f")),
            ),
        ] {
            assert_eq!(snapshot(files, functions), Err(error));
        }
        // The same name in two Files, and a Function up to the last line.
        let files = vec![
            file("a.rs", Content::Text, 5),
            file("b.rs", Content::Text, 1),
        ];
        assert!(snapshot(files, vec![f, function("b.rs", "f", (1, 1))]).is_ok());
    }

    #[test]
    fn a_snapshot_is_the_same_whatever_order_its_parts_came_in() {
        let problem = |what: &str, place: &str| Problem {
            what: what.to_owned(),
            place: place.to_owned(),
            count: NonZeroU32::MIN,
        };
        let build = |turn: bool| {
            let mut files = ["b", "a/c", "a"]
                .map(|at| file(at, Content::Text, 9))
                .to_vec();
            let mut functions = vec![
                function("b", "z", (1, 1)),
                function("a", "y", (1, 1)),
                function("a", "x", (4, 4)),
                // It starts first and ends last, around the others.
                function("a", "w", (1, 9)),
            ];
            let mut problems = vec![
                problem("b", "o"),
                problem("a", "q"),
                problem("a", "p"),
                problem("a", "p"),
            ];
            if turn {
                files.reverse();
                functions.reverse();
                problems.reverse();
            }
            let packages = Packages::new(vec![]).unwrap();
            Snapshot::new(pull_request().head, packages, files, functions, problems).unwrap()
        };
        let one = build(false);
        assert_eq!(build(true), one);
        assert_eq!(one.commit(), &pull_request().head);
        let paths: Vec<_> = one.files().iter().map(|f| f.path().as_str()).collect();
        assert_eq!(paths, ["a", "a/c", "b"]);
        // By File, and in a File in the order of the source.
        let functions = one.functions().iter().map(|f| f.id.name.as_str());
        assert_eq!(functions.collect::<Vec<_>>(), ["w", "y", "x", "z"]);
        let problems = [("a", "p"), ("a", "p"), ("a", "q"), ("b", "o")];
        assert_eq!(
            one.problems(),
            problems.map(|(what, place)| problem(what, place))
        );
        assert_eq!(one.packages().of(&path("b")).name(), "(root)");
    }

    #[test]
    fn a_file_and_its_functions_are_found_by_path() {
        let files = ["a", "a/c", "b"]
            .map(|at| file(at, Content::Text, 9))
            .to_vec();
        let functions = vec![
            function("a", "f", (1, 1)),
            function("a", "g", (2, 2)),
            function("b", "f", (1, 1)),
        ];
        let one = snapshot(files, functions).unwrap();
        assert_eq!(
            one.file(&path("a/c")).map(FileEntry::path),
            Some(&path("a/c"))
        );
        assert_eq!(one.file(&path("c")), None);
        let named = |at| -> Vec<_> {
            let functions = one.functions_in(&path(at)).iter();
            functions
                .map(|f| (f.id.path.as_str(), f.id.name.as_str()))
                .collect()
        };
        assert_eq!(named("a"), [("a", "f"), ("a", "g")]);
        assert_eq!(named("a/c"), []);
        assert_eq!(named("b"), [("b", "f")]);
        assert_eq!(named("c"), []);
    }

    #[test]
    fn json_of_a_snapshot_that_breaks_a_rule_is_refused() {
        let (commit, blob) = ("a".repeat(40), "c".repeat(40));
        let json = |files: usize| {
            let file = format!(r#"{{"path":"a","blob":"{blob}","content":"Text","lines":1}}"#);
            let files = vec![file; files].join(",");
            let root = r#"{"root":"","name":"(root)","kind":"Root"}"#;
            format!(
                r#"{{"commit":"{commit}","packages":[{root}],"files":[{files}],"functions":[],"problems":[]}}"#
            )
        };
        accepted_as_json::<Snapshot>(&json(1));
        refused_as_json::<Snapshot>(&json(2), "twice");
    }
}

mod steps {
    use super::*;

    fn step_file(at: &str, hunks: Vec<Hunk>) -> Result<StepFile, ModelError> {
        StepFile::new(path(at), None, hunks)
    }

    #[test]
    fn the_stored_json_of_a_step_key_is_its_text() {
        for (key, text, kind) in [
            (
                StepKey::Code(PackageRoot::Folder(path("crates/counterpoint"))),
                "code:crates/counterpoint",
                Kind::Code,
            ),
            (StepKey::Code(PackageRoot::Repository), "code:", Kind::Code),
            (StepKey::Tests, "tests", Kind::Tests),
            (StepKey::PaperTrail, "paper-trail", Kind::PaperTrail),
        ] {
            assert_eq!(key.to_string(), text);
            assert_eq!(serde_json::to_string(&key).unwrap(), format!("\"{text}\""));
            assert_eq!(StepKey::parse(text), Ok(key.clone()));
            assert_eq!(key.kind(), kind);
        }
        for bad in [
            "",
            "code",
            "Tests",
            "tests:",
            "paper trail",
            "code:../a",
            "code:/a",
        ] {
            let error = ModelError::NotAStepKey(bad.to_owned());
            assert_eq!(StepKey::parse(bad), Err(error));
        }
        refused_as_json::<StepKey>(r#""code""#, "not a Step's key");
    }

    #[test]
    fn the_stored_json_of_step_contents_is_paths_and_ranges() {
        let renamed = StepFile::new(
            path("b.rs"),
            Some(path("a.rs")),
            vec![hunk(Some((3, 4)), Some((3, 3))), hunk(None, Some((9, 9)))],
        );
        let files = vec![renamed.unwrap(), step_file("a.png", vec![]).unwrap()];
        let contents = StepContents::new(files).unwrap();
        let json = concat!(
            r#"[{"path":"a.png","old_path":null,"hunks":[]},"#,
            r#"{"path":"b.rs","old_path":"a.rs","hunks":["#,
            r#"{"old":null,"new":{"first":9,"last":9}},"#,
            r#"{"old":{"first":3,"last":4},"new":{"first":3,"last":3}}]}]"#
        );
        assert_eq!(serde_json::to_string(&contents).unwrap(), json);
        assert_eq!(
            serde_json::from_str::<StepContents>(json).unwrap(),
            contents
        );
    }

    #[test]
    fn step_contents_hold_something_and_nothing_twice() {
        assert_eq!(StepContents::new(vec![]), Err(ModelError::EmptyStep));
        let file = || step_file("a", vec![]).unwrap();
        let twice = StepContents::new(vec![file(), file()]);
        assert_eq!(twice, Err(ModelError::PathTwice(path("a"))));
        let itself = StepFile::new(path("a"), Some(path("a")), vec![]);
        assert_eq!(itself, Err(ModelError::RenamedToItself(path("a"))));

        let (first, last) = (
            hunk(Some((1, 3)), Some((1, 4))),
            hunk(Some((9, 9)), Some((10, 10))),
        );
        for (why, other) in [
            ("the same Hunk", first),
            ("a shared old line", hunk(Some((3, 5)), Some((20, 20)))),
            ("a shared new line", hunk(None, Some((4, 5)))),
            ("a new range inside", hunk(Some((30, 30)), Some((2, 2)))),
        ] {
            // Also when another Hunk sorts between the two.
            for hunks in [vec![first, other], vec![other, last, first]] {
                let error = ModelError::HunkTwice(path("a"));
                assert_eq!(step_file("a", hunks), Err(error), "{why}");
            }
        }
        refused_as_json::<StepContents>("[]", "nothing");
        let one = r#"{"old":{"first":1,"last":1},"new":null}"#;
        let json = |hunks: &str| format!(r#"{{"path":"a","old_path":null,"hunks":[{hunks}]}}"#);
        accepted_as_json::<StepFile>(&json(one));
        refused_as_json::<StepFile>(&json(&format!("{one},{one}")), "twice");
        refused_as_json::<StepFile>(r#"{"path":"a","hunks":[]}"#, "missing field `old_path`");
    }

    #[test]
    fn step_contents_take_some_of_a_file_s_hunks_and_have_one_order() {
        // The last two of three Hunks: they no longer fit together as in a FileChange.
        let (one, other) = (
            hunk(Some((9, 9)), Some((12, 12))),
            hunk(Some((20, 20)), None),
        );
        let files = |hunks: Vec<Hunk>| {
            [
                step_file("b", hunks).unwrap(),
                step_file("a", vec![]).unwrap(),
            ]
        };
        let contents = StepContents::new(files(vec![one, other]).to_vec()).unwrap();
        let mut turned = files(vec![other, one]).to_vec();
        turned.reverse();
        assert_eq!(StepContents::new(turned).unwrap(), contents);

        let paths: Vec<_> = contents.files().iter().map(|f| f.path().as_str()).collect();
        assert_eq!(paths, ["a", "b"]);
        assert_eq!(contents.files()[1].hunks(), [one, other]);
        assert_eq!(contents.files()[1].old_path(), None);
    }

    #[test]
    fn a_changed_file_can_be_a_step_file_whole() {
        // In the File the second Hunk is below the first, and in a Step it sorts before it.
        let hunks = vec![hunk(Some((3, 3)), Some((3, 4))), hunk(None, Some((9, 9)))];
        let change = change(renamed("src/b.rs"), hunks.clone()).unwrap();
        let expected = StepFile::new(path("src/a.rs"), Some(path("src/b.rs")), hunks).unwrap();
        assert_eq!(StepFile::whole(&change), expected);
        // Only a renamed File has an old path.
        for status in [FileStatus::Added, FileStatus::Deleted, FileStatus::Modified] {
            let expected = StepFile::new(path("a"), None, vec![]).unwrap();
            assert_eq!(StepFile::whole(&change_at("a", status)), expected);
        }
    }
}

mod round_trips {
    use super::*;

    fn paths() -> impl Strategy<Value = RepoPath> {
        proptest::collection::vec("[a-zé.\"]{0,3}[a-z]", 1..4)
            .prop_map(|segments| path(&segments.join("/")))
    }

    fn object_ids() -> impl Strategy<Value = String> {
        prop_oneof!["[0-9a-f]{40}", "[0-9a-f]{64}"]
    }

    fn pull_requests() -> impl Strategy<Value = PullRequestId> {
        (object_ids(), object_ids()).prop_map(|(base, head)| PullRequestId {
            base: CommitId::new(&base).unwrap(),
            head: CommitId::new(&head).unwrap(),
        })
    }

    fn ranges() -> impl Strategy<Value = LineRange> {
        let line = || prop_oneof![1..99_u32, 1..=u32::MAX];
        (line(), line()).prop_map(|(a, b)| range(a.min(b), a.max(b)))
    }

    /// Hunks as a real diff has them: runs of kept lines with removed and added ones between.
    fn hunks() -> impl Strategy<Value = Vec<Hunk>> {
        let side = |at: &mut u32, lines: u32| {
            let first = *at;
            *at += lines;
            (lines > 0).then(|| range(first, first + lines - 1))
        };
        let run = (1..9_u32, 0..4_u32, 0..4_u32).prop_filter("a change", |r| r.1 + r.2 > 0);
        (0..2_u32, proptest::collection::vec(run, 0..6)).prop_map(move |(first_kept, runs)| {
            let (mut old, mut new) = (first_kept, first_kept);
            runs.into_iter()
                .map(|(kept, removed, added)| {
                    old += kept;
                    new += kept;
                    let (old, new) = (side(&mut old, removed), side(&mut new, added));
                    Hunk::new(old, new).unwrap()
                })
                .collect()
        })
    }

    fn contents() -> impl Strategy<Value = Content> {
        prop_oneof![
            Just(Content::Text),
            Just(Content::Binary),
            Just(Content::TooLarge),
            Just(Content::Link),
            Just(Content::Submodule),
        ]
    }

    fn entries() -> impl Strategy<Value = FileEntry> {
        (paths(), object_ids(), contents(), any::<u32>()).prop_map(|(at, blob, content, lines)| {
            let lines = match content {
                Content::Text => LineCount::new(lines.into()),
                _ => LineCount::ZERO,
            };
            FileEntry::new(at, BlobId::new(&blob).unwrap(), content, lines).unwrap()
        })
    }

    /// Changes at a path and, for a rename, an old path that no other change has.
    fn changes() -> impl Strategy<Value = FileChange> {
        let whole = |lines: u32| (lines > 0).then(|| range(1, lines));
        (paths(), 0..4, contents(), 0..5_u32, hunks()).prop_map(
            move |(at, status, content, lines, hunks)| {
                let (status, hunks) = match status {
                    0 => (
                        FileStatus::Added,
                        Hunk::new(None, whole(lines)).into_iter().collect(),
                    ),
                    1 => (
                        FileStatus::Deleted,
                        Hunk::new(whole(lines), None).into_iter().collect(),
                    ),
                    2 => (FileStatus::Modified, hunks),
                    _ => (renamed(&format!("old/0/{}", at.as_str())), hunks),
                };
                let hunks = match content {
                    Content::Text => hunks,
                    _ => vec![],
                };
                FileChange::new(at, status, content, hunks).unwrap()
            },
        )
    }

    fn texts() -> impl Strategy<Value = String> {
        proptest::string::string_regex("(?s).{1,8}").unwrap()
    }

    /// The parts of a Function in lines 1 to 9, before the Core settles them.
    fn parts() -> impl Strategy<Value = [Option<LineRange>; 3]> {
        let ends = || proptest::option::of((1..9_u32, 1..9_u32));
        let sorted = |ends: Ends| sides(ends.map(|(a, b)| (a.min(b), a.max(b))));
        [ends(), ends(), ends()].prop_map(move |parts| parts.map(sorted))
    }

    fn parsed_functions() -> impl Strategy<Value = Result<ParsedFunction, ModelError>> {
        (texts(), parts(), any::<bool>()).prop_map(|(name, [doc, signature, body], is_test)| {
            ParsedFunction::new(&name, doc, signature, body, is_test)
        })
    }

    fn parsed_files() -> impl Strategy<Value = ParsedFile> {
        let functions = proptest::collection::vec(parsed_functions(), 0..8);
        let bytes = prop_oneof![9 => Just(b"\n".repeat(7)), 1 => any::<Vec<u8>>()];
        (bytes, functions, any::<u32>()).prop_map(|(bytes, functions, errors)| {
            ParsedFile::read(&bytes, functions, ErrorCount::new(errors))
        })
    }

    fn function_changes() -> impl Strategy<Value = FunctionChange> {
        let lines = || (0..9_u64).prop_map(LineCount::new);
        let what = (0..5, any::<bool>(), lines(), lines());
        (paths(), texts(), what).prop_map(|(path, text, (edit, is_test, added, removed))| {
            let one = LineCount::new(added.get() + 1);
            let (edit, added, removed) = match edit {
                0 => (FunctionEdit::Added, added, LineCount::ZERO),
                1 => (FunctionEdit::Removed, LineCount::ZERO, removed),
                2 => (FunctionEdit::Signature, one, removed),
                3 => (FunctionEdit::Body, removed, one),
                _ => (FunctionEdit::DocOnly, one, removed),
            };
            let id = FunctionId {
                path,
                name: name(&text),
            };
            FunctionChange::new(id, edit, is_test, added, removed).unwrap()
        })
    }

    fn packages() -> impl Strategy<Value = Packages> {
        let kinds = prop_oneof![Just(PackageKind::Crate), Just(PackageKind::Npm)];
        proptest::collection::btree_map(paths(), (texts(), kinds), 0..5).prop_map(|packages| {
            let package = |(root, (name, kind)): (_, (String, _))| Package::new(root, &name, kind);
            let packages = packages.into_iter().map(|p| package(p).unwrap());
            Packages::new(packages.collect()).unwrap()
        })
    }

    /// Files with their own Functions, so that none is refused.
    fn snapshots() -> impl Strategy<Value = Snapshot> {
        let files = (object_ids(), parsed_files(), 0..9);
        let files = proptest::collection::btree_map(paths(), files, 0..5);
        let problems = proptest::collection::vec(problems(), 0..3);
        (object_ids(), packages(), files, problems).prop_map(|(id, packages, files, problems)| {
            let mut functions = vec![];
            let mut entries = vec![];
            for (at, (blob, parsed, what)) in files {
                let (content, lines) = match what {
                    0 => (Content::Link, LineCount::ZERO),
                    1 => (Content::Submodule, LineCount::ZERO),
                    _ => {
                        functions.extend(parsed.functions_at(&at));
                        (parsed.content(), parsed.lines())
                    }
                };
                let blob = BlobId::new(&blob).unwrap();
                entries.push(FileEntry::new(at, blob, content, lines).unwrap());
            }
            let commit = CommitId::new(&id).unwrap();
            Snapshot::new(commit, packages, entries, functions, problems).unwrap()
        })
    }

    fn step_keys() -> impl Strategy<Value = StepKey> {
        prop_oneof![
            paths().prop_map(|root| StepKey::Code(PackageRoot::Folder(root))),
            Just(StepKey::Code(PackageRoot::Repository)),
            Just(StepKey::Tests),
            Just(StepKey::PaperTrail),
        ]
    }

    fn step_contents() -> impl Strategy<Value = StepContents> {
        proptest::collection::btree_map(paths(), changes(), 1..5).prop_map(|files| {
            let files = files.into_iter().map(|(at, change)| {
                let old_path = change.old_path().cloned().filter(|old| *old != at);
                StepFile::new(at, old_path, change.hunks().to_vec()).unwrap()
            });
            StepContents::new(files.collect()).unwrap()
        })
    }

    fn problems() -> impl Strategy<Value = Problem> {
        (".*", ".*", 1..=u32::MAX).prop_map(|(what, place, count)| Problem {
            what,
            place,
            count: NonZeroU32::new(count).unwrap(),
        })
    }

    fn diffs() -> impl Strategy<Value = Diff> {
        let files = proptest::collection::btree_map(paths(), changes(), 0..5);
        let problems = proptest::collection::vec(problems(), 0..3);
        let gaps =
            any::<(bool, bool)>().prop_map(|(refused_changed, renames_cut_short)| DiffGaps {
                refused_changed,
                renames_cut_short,
            });
        (pull_requests(), files, problems, gaps).prop_map(|(id, files, problems, gaps)| {
            let mut files: Vec<_> = files.into_values().collect();
            files.sort_by(|a, b| a.path().cmp(b.path()));
            files.dedup_by(|a, b| a.path() == b.path());
            Diff::new(id, files, problems).unwrap().with_gaps(gaps)
        })
    }

    fn comes_back<T>(value: &T) -> Result<(), TestCaseError>
    where
        T: Serialize + DeserializeOwned + PartialEq + Debug,
    {
        let json = serde_json::to_string(value).unwrap();
        prop_assert_eq!(&serde_json::from_str::<T>(&json).unwrap(), value);
        Ok(())
    }

    proptest! {
        // A run that fails writes no file of failed cases into the checkout.
        #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

        #[test]
        fn ids_and_ranges_come_back(id in pull_requests(), at in paths(), lines in ranges()) {
            comes_back(&id)?;
            comes_back(&at)?;
            comes_back(&lines)?;
            comes_back(&lines.last())?;
            comes_back(&lines.count())?;
        }

        #[test]
        fn a_file_entry_comes_back(entry in entries()) {
            comes_back(&entry)?;
            comes_back(entry.blob())?;
        }

        #[test]
        fn a_diff_comes_back(diff in diffs()) {
            comes_back(&diff)?;
        }

        #[test]
        fn a_function_and_its_change_come_back(change in function_changes(), found in parsed_functions()) {
            comes_back(&change)?;
            comes_back(change.id())?;
            if let Ok(found) = found {
                comes_back(&found)?;
                let ParsedFunction { lines, is_test, .. } = found;
                comes_back(&Function { id: change.id().clone(), lines, is_test })?;
            }
        }

        #[test]
        fn a_parsed_file_comes_back(file in parsed_files()) {
            comes_back(&file)?;
        }

        #[test]
        fn packages_come_back(packages in packages()) {
            comes_back(&packages)?;
            for package in packages.iter() {
                comes_back(package)?;
                comes_back(package.root())?;
            }
        }

        #[test]
        fn a_snapshot_comes_back(snapshot in snapshots()) {
            comes_back(&snapshot)?;
        }

        #[test]
        fn a_step_comes_back(key in step_keys(), contents in step_contents()) {
            comes_back(&key)?;
            comes_back(&key.kind())?;
            comes_back(&contents)?;
        }

        #[test]
        fn any_text_is_refused_as_a_step_key_or_is_its_text(text in "(code:|tests)?[a/.]{0,4}") {
            if let Ok(key) = StepKey::parse(&text) {
                prop_assert_eq!(key.to_string(), text);
            }
        }

        #[test]
        fn an_indexer_tag_comes_back(name in texts(), version in any::<u32>()) {
            comes_back(&IndexerTag::new(&name, version).unwrap())?;
        }

        #[test]
        fn any_parts_of_a_function_are_refused_or_share_no_line([doc, signature, body] in parts()) {
            if let Ok(lines) = FunctionLines::new(doc, signature, body) {
                let kept: Vec<_> = [lines.doc(), lines.signature(), lines.body()].into_iter().flatten().collect();
                prop_assert!(kept.windows(2).all(|pair| pair[0].last() < pair[1].first()));
                prop_assert_eq!(kept.first().map(|part| part.first()), Some(lines.first()));
                prop_assert_eq!(kept.last().map(|part| part.last()), Some(lines.last()));
                prop_assert_eq!(FunctionLines::new(lines.doc(), lines.signature(), lines.body()), Ok(lines));
            }
        }

        #[test]
        fn any_path_is_refused_or_kept_as_it_is(text in ".*") {
            if let Ok(path) = RepoPath::new(&text) {
                prop_assert_eq!(path.as_str(), text);
            }
        }

        #[test]
        fn any_bytes_have_a_content_and_a_line_count(bytes in any::<Vec<u8>>()) {
            let binary = bytes.contains(&0);
            let content = if binary { Content::Binary } else { Content::Text };
            prop_assert_eq!(Content::of(&bytes), content);
            let lines = bytes.split_inclusive(|byte| *byte == b'\n').count();
            let lines = if binary { 0 } else { lines as u64 };
            prop_assert_eq!(LineCount::of(&bytes), LineCount::new(lines));
        }

        #[test]
        fn any_ranges_make_hunks_or_are_refused(pairs in proptest::collection::vec((ranges(), ranges()), 0..4)) {
            let hunks = pairs.into_iter().map(|(old, new)| Hunk::new(Some(old), Some(new)).unwrap());
            let _ = change(FileStatus::Modified, hunks.collect());
        }
    }
}
