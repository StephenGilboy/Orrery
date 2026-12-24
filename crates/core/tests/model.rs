//! What the model accepts, what it refuses and what its JSON gives back.
#![cfg(test)]

use std::fmt::Debug;
use std::num::NonZeroU32;

use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Hunk, LineCount,
    LineNumber, LineRange, ModelError, Problem, PullRequestId, RepoPath,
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
                r#"{{"pull_request":{{"base":"{commit}","head":"{commit}"}},"files":[{files}],"problems":[]}}"#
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

    #[test]
    fn a_diff_gives_its_problems_in_one_order() {
        let problem = |what: &str| Problem {
            what: what.to_owned(),
            place: "a".to_owned(),
            count: NonZeroU32::MIN,
        };
        let with = |problems| Diff::new(pull_request(), vec![], problems).unwrap();
        let one = with(vec![problem("b"), problem("a")]);
        assert_eq!(one.problems(), [problem("a"), problem("b")]);
        assert_eq!(one, with(vec![problem("a"), problem("b")]));
    }

    #[test]
    fn a_problem_has_a_count_of_at_least_one() {
        accepted_as_json::<Problem>(r#"{"what":"w","place":"p","count":1}"#);
        refused_as_json::<Problem>(r#"{"what":"w","place":"p","count":0}"#, "nonzero");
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
        (pull_requests(), files, problems).prop_map(|(id, files, problems)| {
            let mut files: Vec<_> = files.into_values().collect();
            files.sort_by(|a, b| a.path().cmp(b.path()));
            files.dedup_by(|a, b| a.path() == b.path());
            Diff::new(id, files, problems).unwrap()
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
