//! What differs between two Commits, and what one Diff may take.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use core_rules::model::{CommitId, Content, Diff, DiffGaps, FileChange, FileStatus, LineRange};
use git::changes::{DiffError, DiffLimits};
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use git::repo::{ByteCount, RepoError, Repository};
use proptest::prelude::*;

/// The id of no object at all.
const NOWHERE: &str = "1111111111111111111111111111111111111111";
const FILE: fn(&str, &[u8]) -> FixtureFile = |path, bytes| FixtureFile::file(path, bytes);

/// The Diff, after which no file of the Repository may be another than before.
fn within(
    fixture: &Fixture,
    base: &CommitId,
    head: &CommitId,
    limits: DiffLimits,
) -> Result<Diff, DiffError> {
    let before = fixture.contents().unwrap();
    let repository = Repository::open(fixture.folder()).unwrap();
    let given = repository.diff_within(base, head, limits);
    assert!(fixture.contents().unwrap() == before, "a file has changed");
    given
}

fn diff_of(fixture: &Fixture, base: &CommitId, head: &CommitId) -> Result<Diff, DiffError> {
    let given = within(fixture, base, head, DiffLimits::USUAL);
    let repository = Repository::open(fixture.folder()).unwrap();
    assert_eq!(repository.diff(base, head), given);
    given
}

fn commits(base: &[FixtureFile], head: &[FixtureFile]) -> (Fixture, CommitId, CommitId) {
    let mut fixture = Fixture::new().unwrap();
    let base = fixture.commit(&[], "base", base).unwrap();
    let head = fixture.commit(&[&base], "head", head).unwrap();
    (fixture, base, head)
}

fn between(base: &[FixtureFile], head: &[FixtureFile]) -> Diff {
    let (fixture, base, head) = commits(base, head);
    diff_of(&fixture, &base, &head).unwrap()
}

/// The Hunks of a File as git writes them, `-2,3 +2,0` say, but with first and last line.
fn hunks(file: &FileChange) -> String {
    let side = |range: Option<LineRange>| {
        range.map_or("none".to_owned(), |range| {
            format!("{}-{}", range.first().get(), range.last().get())
        })
    };
    let hunks = file.hunks().iter();
    let hunks = hunks.map(|hunk| format!("{}>{}", side(hunk.old_range()), side(hunk.new_range())));
    hunks.collect::<Vec<_>>().join(" ")
}

/// Each File in one line: what happened, where, what it is, its totals and its Hunks.
fn told(diff: &Diff) -> Vec<String> {
    let files = diff.files().iter();
    files
        .map(|file| {
            let status = match file.status() {
                FileStatus::Added => "added".to_owned(),
                FileStatus::Deleted => "deleted".to_owned(),
                FileStatus::Modified => "modified".to_owned(),
                FileStatus::Renamed { from } => format!("from {from}"),
            };
            let (path, content) = (file.path(), file.content());
            let (added, removed) = (file.added().get(), file.removed().get());
            let text = format!(
                "{path} {status} {content:?} +{added} -{removed} {}",
                hunks(file)
            );
            text.trim_end().to_owned()
        })
        .collect()
}

fn limits(bytes: u64, work: u64) -> DiffLimits {
    DiffLimits {
        bytes: ByteCount::new(bytes),
        work,
        ..DiffLimits::USUAL
    }
}

mod security {
    use super::*;

    #[test]
    fn given_a_repository_that_names_programs_when_its_diff_is_read_then_none_has_run() {
        let uses = "*.rs filter=trap diff=trap\n*.txt filter=long\n*.md -diff\n*.md5 binary\n";
        let old = b"one\ntwo\n";
        let new = b"one\n2\n";
        let files = |bytes: &[u8]| {
            let attributes = FILE(".gitattributes", uses.as_bytes());
            let names = ["a.rs", "b.txt", "c.md", "d.md5"].map(|path| FILE(path, bytes));
            [vec![attributes], names.to_vec()].concat()
        };
        let (fixture, base, head) = commits(&files(old), &files(new));
        let folder = fixture.folder().to_owned();
        let traps = folder.join("traps");
        fs::create_dir(&traps).unwrap();
        for name in ["external", "textconv", "clean", "smudge", "process"] {
            let marker = folder.join(format!("marker-{name}"));
            let text = format!("#!/bin/sh\ntouch '{}'\ncat\n", marker.display());
            let path = traps.join(name);
            fs::write(&path, text).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let config = "
            [core]
                bare = false
                attributesFile = TRAPS/attributes
            [diff]
                external = TRAPS/external
            [diff \"trap\"]
                command = TRAPS/external
                textconv = TRAPS/textconv
            [filter \"trap\"]
                clean = TRAPS/clean
                smudge = TRAPS/smudge
                required = true
            [filter \"long\"]
                process = TRAPS/process
                required = true
            ";
        let config = config.replace("TRAPS", &traps.display().to_string());
        fixture.raw("config", config.as_bytes()).unwrap();
        fixture.raw("info/attributes", uses.as_bytes()).unwrap();
        fs::write(traps.join("attributes"), uses).unwrap();
        fs::write(folder.join(".gitattributes"), uses).unwrap();

        let given = told(&diff_of(&fixture, &base, &head).unwrap());
        let expected = ["a.rs", "b.txt", "c.md", "d.md5"];
        let expected = expected.map(|path| format!("{path} modified Text +1 -1 2-2>2-2"));
        assert_eq!(given, expected);
        let names = fixture.contents().unwrap().into_keys();
        let markers = names.filter(|path| path.to_string_lossy().starts_with("marker-"));
        assert_eq!(markers.count(), 0);
    }

    /// Both sides change in one line of three. Each File is six bytes.
    fn two_changed_files() -> (Fixture, CommitId, CommitId) {
        let files = |text: &[u8]| [FILE("a", text), FILE("b", text)];
        commits(&files(b"1\n2\n3\n"), &files(b"1\nx\n3\n"))
    }

    #[test]
    fn given_more_bytes_than_a_diff_may_read_when_it_is_read_then_too_many_bytes_comes_back() {
        let (fixture, base, head) = two_changed_files();
        // Four times six bytes, and 2,000 for each time a File is read.
        let all = within(&fixture, &base, &head, limits(8_024, u64::MAX));
        assert_eq!(all.unwrap().files().len(), 2);
        let given = within(&fixture, &base, &head, limits(8_023, u64::MAX));
        assert_eq!(given, Err(DiffError::TooManyBytes));
    }

    #[test]
    fn given_a_file_that_is_too_large_when_the_diff_is_read_then_it_costs_only_its_look() {
        let large = vec![b'\n'; 2_000_001];
        let (fixture, base, head) = commits(&[], &[FILE("a", &large)]);
        let given = within(&fixture, &base, &head, limits(2_000, 0)).unwrap();
        assert_eq!(told(&given), ["a added TooLarge +0 -0"]);
        let given = within(&fixture, &base, &head, limits(1_999, 0));
        assert_eq!(given, Err(DiffError::TooManyBytes));
    }

    #[test]
    fn given_files_slow_to_compare_when_their_diff_is_read_then_too_much_work_comes_back() {
        let (fixture, base, head) = two_changed_files();
        // One line on each side, times 256, and two Files. To place a Hunk in six lines is free.
        let all = within(&fixture, &base, &head, limits(u64::MAX, 1_024));
        assert_eq!(all.unwrap().files().len(), 2);
        let given = within(&fixture, &base, &head, limits(u64::MAX, 1_023));
        assert_eq!(given, Err(DiffError::TooMuchWork));
    }

    #[test]
    fn given_more_lines_when_they_are_compared_then_the_work_grows_as_the_library_s_does() {
        // The library looks at 3 more than the lines of both sides, and cuts a search off at a
        // power of two: 256 below 65,536, and 512 from there on.
        for (lines, work) in [(32_766, 65_532 * 256), (32_767, 65_534 * 512)] {
            let (old, new) = ("a\n".repeat(lines), "b\n".repeat(lines));
            let old = [FILE("f", format!("same\n{old}end\nend\n").as_bytes())];
            let new = [FILE("f", format!("same\n{new}end\nend\n").as_bytes())];
            let (fixture, base, head) = commits(&old, &new);
            // And one Hunk is placed among all lines, the equal ones too.
            let work = work + (2 * lines as u64 + 6) / 8;
            let given = within(&fixture, &base, &head, limits(u64::MAX, work)).unwrap();
            assert_eq!(given.files()[0].added().get(), lines as u64);
            let given = within(&fixture, &base, &head, limits(u64::MAX, work - 1));
            assert_eq!(given, Err(DiffError::TooMuchWork));
        }
    }

    #[test]
    fn given_a_short_text_and_a_long_one_when_they_are_compared_then_the_lines_of_both_count() {
        let long = "b\n".repeat(1_000);
        let (fixture, one, other) = commits(&[FILE("f", b"a\n")], &[FILE("f", long.as_bytes())]);
        // 1,001 lines are searched, and then one Hunk is placed among them.
        for (base, head) in [(&one, &other), (&other, &one)] {
            let given = within(&fixture, base, head, limits(u64::MAX, 1_001 * 256 + 125));
            assert_eq!(given.unwrap().files().len(), 1);
            let given = within(&fixture, base, head, limits(u64::MAX, 1_001 * 256 + 124));
            assert_eq!(given, Err(DiffError::TooMuchWork));
        }
    }

    #[test]
    fn given_many_hunks_before_many_equal_lines_when_they_are_placed_then_each_costs_an_eighth_of_all_lines()
     {
        // The library would read the equal lines at the end once for each Hunk.
        let end = "\n".repeat(50_000);
        let old = format!("{}E\n{end}", "\n".repeat(100));
        let new = format!("{}E\n{end}", "x\n\n".repeat(100));
        let (fixture, base, head) =
            commits(&[FILE("f", old.as_bytes())], &[FILE("f", new.as_bytes())]);
        // What differs is 99 lines against 199, and there are 100 Hunks.
        let work = 298 * 256 + 100 * (50_101 + 50_201) / 8;
        let given = within(&fixture, &base, &head, limits(u64::MAX, work)).unwrap();
        assert_eq!(given.files()[0].hunks().len(), 100);
        let given = within(&fixture, &base, &head, limits(u64::MAX, work - 1));
        assert_eq!(given, Err(DiffError::TooMuchWork));
    }

    #[test]
    fn given_a_crafted_pair_with_many_hunks_when_its_diff_is_read_then_it_is_refused() {
        // Two Files under 2 MB that pack to little. To place their Hunks would take 2 minutes in
        // a release build and far longer here, so this also shows that none is placed first.
        let end = "\n".repeat(1_050_000);
        let old = format!("{}E\n{end}", "\n".repeat(300_000));
        let new = format!("{}E\n{end}", "x\n\n".repeat(300_000));
        let (fixture, base, head) =
            commits(&[FILE("f", old.as_bytes())], &[FILE("f", new.as_bytes())]);
        let given = within(&fixture, &base, &head, DiffLimits::USUAL);
        assert_eq!(given, Err(DiffError::TooMuchWork));
    }

    #[test]
    fn given_files_that_need_no_search_when_their_diff_is_read_then_they_take_no_work() {
        let old = [FILE("gone", b"1\n2\n"), FILE("less", b"1\n2\n3\n")];
        let new = [FILE("less", b"1\n3\n"), FILE("new", b"7\n")];
        let (fixture, base, head) = commits(&old, &new);
        let given = within(&fixture, &base, &head, limits(u64::MAX, 0)).unwrap();
        let expected = [
            "gone deleted Text +0 -2 1-2>none",
            "less modified Text +0 -1 2-2>none",
            "new added Text +1 -0 none>1-1",
        ];
        assert_eq!(told(&given), expected);
    }

    #[test]
    fn the_usual_limits_are_those_of_d_74() {
        let usual = DiffLimits {
            bytes: ByteCount::new(512_000_000),
            work: 10_000_000_000,
            rename_bytes: ByteCount::new(64_000_000),
            rename_steps: 500_000_000,
        };
        assert_eq!(DiffLimits::USUAL, usual);
    }

    /// One File is moved, one is moved and edited, and one is edited and has another name.
    fn three_renames() -> (Fixture, CommitId, CommitId) {
        let old = [
            FILE("a/edited", b"1\n2\n3\n4\n"),
            FILE("a/moved", b"5\n"),
            FILE("a/other", b"6\n7\n8\n"),
        ];
        let new = [
            FILE("b/edited", b"1\n2\n3\nx\n"),
            FILE("b/moved", b"5\n"),
            FILE("b/named", b"6\n7\ny\nz\n"),
        ];
        commits(&old, &new)
    }

    /// How many are renamed, and the problems with their places.
    fn found(diff: &Diff) -> (usize, Vec<(&str, &str)>) {
        let renames = diff.files().iter().filter(|file| file.old_path().is_some());
        let problems = diff.problems().iter();
        let problems = problems.map(|problem| (&*problem.place, &*problem.what));
        let problems: Vec<_> = problems.collect();
        let gaps = DiffGaps {
            refused_changed: false,
            renames_cut_short: problems.contains(&CUT_SHORT),
        };
        assert_eq!(diff.gaps(), gaps);
        (renames.count(), problems)
    }

    const CUT_SHORT: (&str, &str) = (
        ".",
        "too much has changed to look for every renamed File: some may be listed as deleted and added",
    );

    #[test]
    fn given_too_many_bytes_to_look_for_renames_when_the_diff_is_read_then_a_problem_says_so() {
        let (fixture, base, head) = three_renames();
        // Three Files of 8 bytes and one of 6, and 2,000 for the size of each. One that is only
        // moved is not looked at. The two of one name come first.
        for (bytes, renames) in [(8_030, 3), (8_029, 2), (4_016, 2), (4_015, 1), (0, 1)] {
            let limits = DiffLimits {
                rename_bytes: ByteCount::new(bytes),
                ..DiffLimits::USUAL
            };
            let diff = within(&fixture, &base, &head, limits).unwrap();
            let problems = if renames < 3 { vec![CUT_SHORT] } else { vec![] };
            assert_eq!(found(&diff), (renames, problems), "{bytes}");
            // What was not found is still there.
            assert_eq!(diff.files().len(), 3 + 3 - renames);
        }
    }

    #[test]
    fn given_files_of_too_different_a_size_when_renames_are_looked_for_then_they_are_not_read() {
        let old = [FILE("a", b"1\n2\n3\n4\n5\n")];
        let new = [FILE("b", b"1\n2\n"), FILE("c", b"2\n3\n")];
        let (fixture, base, head) = commits(&old, &new);
        // The size of each of the three is looked up once.
        for (bytes, problems) in [(6_000, vec![]), (5_999, vec![CUT_SHORT])] {
            let limits = DiffLimits {
                rename_bytes: ByteCount::new(bytes),
                rename_steps: 0,
                ..DiffLimits::USUAL
            };
            let diff = within(&fixture, &base, &head, limits).unwrap();
            assert_eq!(found(&diff), (0, problems));
        }
    }

    #[test]
    fn given_too_many_lines_to_look_for_renames_when_the_diff_is_read_then_a_problem_says_so() {
        let (fixture, base, head) = three_renames();
        // Four lines on each side, and then three and four.
        for (rename_steps, renames) in [(15, 3), (14, 2), (8, 2), (7, 1)] {
            let limits = DiffLimits {
                rename_steps,
                ..DiffLimits::USUAL
            };
            let diff = within(&fixture, &base, &head, limits).unwrap();
            let problems = if renames < 3 { vec![CUT_SHORT] } else { vec![] };
            assert_eq!(found(&diff), (renames, problems), "{rename_steps}");
        }
    }

    #[test]
    fn given_more_than_a_million_pairs_when_the_diff_is_read_then_a_problem_says_so() {
        // Links are pairs like all others, and cost nothing to compare.
        let links = |side: &str, count: usize| -> Vec<FixtureFile> {
            let names = (0..count).map(|at| format!("{side}{at}"));
            names.map(|name| FixtureFile::link(&name, &name)).collect()
        };
        let mut old = links("old", 999);
        let mut new = links("new", 999);
        old.push(FILE("one", b"1\n2\n3\n"));
        new.push(FILE("other", b"1\n2\nx\n"));
        let (fixture, base, head) = commits(&old, &new);
        let diff = diff_of(&fixture, &base, &head).unwrap();
        assert_eq!(found(&diff), (1, vec![]));
        new.push(FixtureFile::link("one more", "1"));
        let (fixture, base, head) = commits(&old, &new);
        let diff = diff_of(&fixture, &base, &head).unwrap();
        assert_eq!(found(&diff), (0, vec![CUT_SHORT]));
    }

    #[test]
    fn given_many_new_files_and_one_that_is_gone_when_the_diff_is_read_then_each_is_compared() {
        let new: Vec<FixtureFile> = (0..1_001)
            .map(|at| FILE(&format!("b/{at:04}"), format!("1\n2\n{at}\n").as_bytes()))
            .collect();
        let (fixture, base, head) = commits(&[FILE("a", b"1\n2\nx\n")], &new);
        let diff = diff_of(&fixture, &base, &head).unwrap();
        assert_eq!(found(&diff), (1, vec![]));
    }

    #[test]
    fn given_one_file_and_two_like_it_when_renames_are_looked_for_then_it_is_read_once() {
        let new = [FILE("b", b"1\n3\n"), FILE("c", b"1\n4\n")];
        let (fixture, base, head) = commits(&[FILE("a", b"1\n2\n")], &new);
        for (bytes, answer) in [(6_012, (1, vec![])), (6_011, (0, vec![CUT_SHORT]))] {
            let limits = DiffLimits {
                rename_bytes: ByteCount::new(bytes),
                ..DiffLimits::USUAL
            };
            let diff = within(&fixture, &base, &head, limits).unwrap();
            assert_eq!(found(&diff), answer);
        }
    }

    /// The one of our own words is the same in both, and the other has them and is no problem.
    #[test]
    fn given_names_with_our_own_words_when_the_diff_is_read_then_it_has_no_gap() {
        let mut fixture = Fixture::new().unwrap();
        let blobs = [b"1\n", b"2\n"].map(|text| fixture.object(ObjectKind::Blob, text).unwrap());
        let refused = format!("{}/", CUT_SHORT.1);
        let [base, head] = [&blobs[0], &blobs[1]].map(|blob| {
            let entries = [
                ("100644", refused.as_bytes(), &blobs[0]),
                ("100644", CUT_SHORT.1.as_bytes(), blob),
            ];
            let tree = fixture.tree(&entries).unwrap();
            fixture.commit_of(&tree, &[], "words").unwrap()
        });
        let diff = diff_of(&fixture, &base, &head).unwrap();
        assert_eq!((diff.files().len(), diff.problems().len()), (1, 1));
        assert_eq!(diff.gaps(), DiffGaps::default());
    }

    #[test]
    fn given_100_000_refused_names_when_one_has_changed_then_the_diff_says_so() {
        let mut fixture = Fixture::new().unwrap();
        let blobs = [b"1\n", b"2\n"].map(|text| fixture.object(ObjectKind::Blob, text).unwrap());
        let names: Vec<_> = (0..100_000).map(|at| format!("{at:06}/")).collect();
        let [base, head] = [&blobs[0], &blobs[1]].map(|last| {
            let entries = names
                .iter()
                .map(|name| ("100644", name.as_bytes(), &blobs[0]));
            let mut entries: Vec<_> = entries.collect();
            entries[99_999].2 = last;
            let tree = fixture.tree(&entries).unwrap();
            fixture.commit_of(&tree, &[], "many").unwrap()
        });
        let same = diff_of(&fixture, &base, &base).unwrap();
        assert!(!same.gaps().refused_changed);
        let diff = diff_of(&fixture, &base, &head).unwrap();
        assert!(diff.gaps().refused_changed);
        assert_eq!(diff.problems().len(), 100_000);
    }

    #[test]
    fn given_a_blob_that_is_missing_when_renames_are_looked_for_then_it_is_named() {
        let mut fixture = Fixture::new().unwrap();
        let gone = ObjectId::new(NOWHERE);
        let blob = fixture.object(ObjectKind::Blob, b"1\n").unwrap();
        let mut commit = |name: &[u8], id: &ObjectId| {
            let tree = fixture.tree(&[("100644", name, id)]).unwrap();
            fixture.commit_of(&tree, &[], "one").unwrap()
        };
        let (base, head) = (commit(b"a", &blob), commit(b"b", &gone));
        let missing = Err(DiffError::Repo(RepoError::MissingObject(
            NOWHERE.to_owned(),
        )));
        assert_eq!(diff_of(&fixture, &base, &head), missing);
    }

    #[test]
    fn given_an_object_that_is_not_what_its_id_says_when_the_diff_is_read_then_damaged_names_it() {
        let (fixture, base, head) = commits(&[FILE("a", b"one\n")], &[FILE("a", b"two\n")]);
        // `git hash-object` gives these ids for "one" and "two" with a newline.
        let (one, two) = (
            "5626abf0f72e58d7a153368ba57db4c673c0e171",
            "f719efd430d52bcfc8566a43b2eb655688d38871",
        );
        let path = |id: &str| format!("objects/{}/{}", &id[..2], &id[2..]);
        let bytes = fs::read(fixture.folder().join(".git").join(path(one))).unwrap();
        fixture.remove(&ObjectId::new(two)).unwrap();
        fixture.raw(&path(two), &bytes).unwrap();
        let damaged = DiffError::Repo(RepoError::Damaged(two.to_owned()));
        assert_eq!(diff_of(&fixture, &base, &head), Err(damaged));
    }

    /// Takes lines out of the base and puts lines of the head in, as the Hunks say.
    fn applied(old: &[u8], new: &[u8], file: &FileChange) -> Vec<u8> {
        fn lines(bytes: &[u8]) -> Vec<&[u8]> {
            bytes.split_inclusive(|byte| *byte == b'\n').collect()
        }
        let (old, new) = (lines(old), lines(new));
        let mut made = Vec::new();
        let mut taken = 0;
        for hunk in file.hunks() {
            // Up to where the Hunk begins, which only the head's lines say if it only adds.
            while match (hunk.old_range(), hunk.new_range()) {
                (Some(range), _) => taken + 1 < range.first().get() as usize,
                (None, Some(range)) => made.len() + 1 < range.first().get() as usize,
                (None, None) => false,
            } {
                made.push(old[taken]);
                taken += 1;
            }
            taken += hunk.removed().get() as usize;
            if let Some(range) = hunk.new_range() {
                let (first, last) = (range.first().get(), range.last().get());
                assert_eq!(made.len() + 1, first as usize);
                made.extend(&new[first as usize - 1..last as usize]);
            }
        }
        made.extend(&old[taken..]);
        made.concat()
    }

    /// Lines that often repeat, with a zero byte now and then, and any bytes at all.
    fn bytes() -> impl Strategy<Value = Vec<u8>> {
        let line = prop::sample::select(vec!["a\n", "b\n", "  c\n", "\n", "}\r\n", "a", "\r"]);
        let lines = prop::collection::vec(line, 0..60).prop_map(|lines| lines.concat().into());
        prop_oneof![4 => lines, 1 => any::<Vec<u8>>()]
    }

    proptest! {
        #[test]
        fn for_any_bytes_the_base_with_its_hunks_applied_gives_the_head(
            old in bytes(),
            new in bytes(),
        ) {
            let diff = between(&[FILE("f", &old)], &[FILE("f", &new)]);
            let Some(file) = diff.files().first() else {
                prop_assert_eq!(old, new);
                return Ok(());
            };
            if old.contains(&0) || new.contains(&0) {
                prop_assert_eq!(file.content(), Content::Binary);
                prop_assert_eq!(file.hunks(), &[]);
            } else {
                prop_assert_eq!(file.content(), Content::Text);
                prop_assert_eq!(applied(&old, &new, file), new);
            }
        }
    }
}

/// Expected ranges and totals are what git 2.43 gives with `git diff -U0` and `--numstat`.
mod hunks_and_totals {
    use super::*;

    fn told_of(old: &[u8], new: &[u8]) -> String {
        let diff = between(&[FILE("f", old)], &[FILE("f", new)]);
        let told = told(&diff);
        assert_eq!(told.len(), 1);
        told[0].strip_prefix("f modified Text ").unwrap().to_owned()
    }

    #[test]
    fn a_modified_file_has_the_line_ranges_that_git_gives() {
        for (old, new, expected) in [
            ("a\nb\nc\n", "x\nb\nc\n", "+1 -1 1-1>1-1"),
            (
                "a\nb\nc\nd\ne\nf\ng\n",
                "a\nB\nB\nc\ne\nf\ng\nh\n",
                "+3 -2 2-2>2-3 4-4>none none>8-8",
            ),
            ("a\nb\nc\nd\n", "b\nc\n", "+0 -2 1-1>none 4-4>none"),
            ("a\nb\nc\nd\n", "a\nx\ny\nd\n", "+2 -2 2-3>2-3"),
            ("a\nb\n", "b\na\n", "+1 -1 1-1>none none>2-2"),
            ("\n\n\n", "\n\n", "+0 -1 3-3>none"),
            ("a\nb\n", "", "+0 -2 1-2>none"),
            ("", "a\nb", "+2 -0 none>1-2"),
            // Git's histogram diff gives none>1-3 2-4>none.
            (
                "d\nc\nc\nb\n",
                "c\na\nc\nd\n",
                "+2 -2 1-1>none none>2-2 4-4>4-4",
            ),
        ] {
            assert_eq!(told_of(old.as_bytes(), new.as_bytes()), expected, "{old:?}");
        }
    }

    #[test]
    fn a_search_that_takes_long_is_cut_off_where_git_cuts_it_off() {
        let text = |step: u32| -> String {
            let lines = 0..3_000_u32;
            lines
                .map(|at| format!("{}\n", (at * at + step * at) / 7 % 50))
                .collect()
        };
        let given = told_of(text(1).as_bytes(), text(5).as_bytes());
        // With git's --minimal it is 2,108.
        assert!(given.starts_with("+2112 -2112 "), "{given}");
    }

    #[test]
    fn a_line_differs_by_its_ending_too() {
        for (old, new, expected) in [
            (&b"a\nb"[..], &b"a\nb\n"[..], "+1 -1 2-2>2-2"),
            (b"a\nb", b"a\nb\nc", "+2 -1 2-2>2-3"),
            (b"a\r\nb\r\nc\r\n", b"a\r\nb\nc\r\n", "+1 -1 2-2>2-2"),
            // A CR alone ends no line, and a line need not be UTF-8.
            (b"a\rb\n", b"a\rc\n", "+1 -1 1-1>1-1"),
            (b"caf\xe9\nb\n", b"caf\xe9\nc\n", "+1 -1 2-2>2-2"),
        ] {
            assert_eq!(told_of(old, new), expected);
        }
    }

    #[test]
    fn a_block_that_starts_and_ends_with_the_same_line_is_placed_where_git_places_it() {
        let test = |name| format!("    #[test]\n    fn {name}() {{\n        {name}();\n    }}\n");
        let (one, two) = (test("one"), test("two"));
        let old = format!("    }}\n\n{one}}}\n");
        let new = format!("    }}\n\n{two}\n{one}}}\n");
        // Without the slider heuristics it is one line further down: none>4-8.
        assert_eq!(told_of(old.as_bytes(), new.as_bytes()), "+5 -0 none>3-7");
    }

    #[test]
    fn whatever_the_config_says_about_diffs_the_answer_is_the_same() {
        let test = |name| format!("    #[test]\n    fn {name}() {{\n        {name}();\n    }}\n");
        let (one, two) = (test("one"), test("two"));
        let old = format!("    }}\n\n{one}}}\n");
        let new = format!("    }}\n\n{two}\n{one}}}\n");
        let files = |text: &str| [FILE("a", text.as_bytes()), FILE("b", b"x  y\n")];
        let mut last = files(&new);
        last[1] = FILE("b", b"x y\n");
        let (fixture, base, head) = commits(&files(&old), &last);
        let expected = [
            "a modified Text +5 -0 none>3-7",
            "b modified Text +1 -1 1-1>1-1",
        ];
        assert_eq!(told(&diff_of(&fixture, &base, &head).unwrap()), expected);
        let config = "[core]\n bare = false\n bigFileThreshold = 1\n whitespace = cr-at-eol\n\
            [diff]\n algorithm = histogram\n indentHeuristic = false\n context = 9\n\
            interHunkContext = 9\n ignoreSubmodules = all\n renames = copies\n renameLimit = 1\n";
        fixture.raw("config", config.as_bytes()).unwrap();
        assert_eq!(told(&diff_of(&fixture, &base, &head).unwrap()), expected);
    }
}

mod files {
    use super::*;

    #[test]
    fn an_added_and_a_deleted_file_are_one_hunk_each() {
        let old = [FILE("d/gone", b"1\n2\n3"), FILE("same", b"0\n")];
        let new = [FILE("a/new", b"4\n5\n"), FILE("same", b"0\n")];
        let given = between(&old, &new);
        assert!(given.problems().is_empty());
        let expected = [
            "a/new added Text +2 -0 none>1-2",
            "d/gone deleted Text +0 -3 1-3>none",
        ];
        assert_eq!(told(&given), expected);
        let empty = between(&[], &[FILE("empty", b"")]);
        assert_eq!(told(&empty), ["empty added Text +0 -0"]);
        let empty = between(&[FILE("empty", b"")], &[]);
        assert_eq!(told(&empty), ["empty deleted Text +0 -0"]);
    }

    #[test]
    fn a_change_of_mode_is_listed_with_the_hunks_of_the_bytes_alone() {
        let old = [FILE("a", b"1\n"), FILE("b", b"1\n")];
        let new = [
            FixtureFile::executable("a", "1\n"),
            FixtureFile::executable("b", "2\n"),
        ];
        let expected = ["a modified Text +0 -0", "b modified Text +1 -1 1-1>1-1"];
        assert_eq!(told(&between(&old, &new)), expected);
    }

    #[test]
    fn a_file_that_is_no_text_on_either_side_is_flagged_and_has_no_hunks() {
        let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
        let mut late = vec![b'\n'; 8_000];
        late.push(0);
        let largest = vec![b'\n'; 2_000_000];
        let too_large = [&largest[..], b"\0"].concat();
        let text = FILE("f", b"1\n");
        let binary = FILE("f", b"1\n\0");
        let large = FILE("f", &too_large);
        let link = FixtureFile::link("f", "there");
        let submodule = FixtureFile::submodule("f", &commit("1"));
        for (one, other, expected) in [
            (&text, &binary, "Binary"),
            (&binary, &FILE("f", b"2\0"), "Binary"),
            (&text, &large, "TooLarge"),
            (&binary, &large, "TooLarge"),
            (&text, &link, "Link"),
            (&large, &link, "Link"),
            (&link, &FixtureFile::link("f", "/etc/passwd"), "Link"),
            (&text, &submodule, "Submodule"),
            (&link, &submodule, "Submodule"),
            (
                &submodule,
                &FixtureFile::submodule("f", &commit("2")),
                "Submodule",
            ),
        ] {
            let expected = [format!("f modified {expected} +0 -0")];
            for (old, new) in [(one, other), (other, one)] {
                let given = between(std::slice::from_ref(old), std::slice::from_ref(new));
                assert_eq!(told(&given), expected);
            }
        }
        for (file, expected) in [
            (&binary, "Binary"),
            (&large, "TooLarge"),
            (&link, "Link"),
            (&submodule, "Submodule"),
        ] {
            let file = std::slice::from_ref(file);
            assert_eq!(
                told(&between(&[], file)),
                [format!("f added {expected} +0 -0")]
            );
            assert_eq!(
                told(&between(file, &[])),
                [format!("f deleted {expected} +0 -0")]
            );
        }
        // The last sizes that still are text: a zero byte after the first 8,000, and 2 MB.
        let given = told(&between(
            &[],
            &[FILE("late", &late), FILE("most", &largest)],
        ));
        let expected = [
            "late added Text +8001 -0 none>1-8001",
            "most added Text +2000000 -0 none>1-2000000",
        ];
        assert_eq!(given, expected);
    }

    #[test]
    fn a_change_of_mode_alone_says_what_the_file_is() {
        let given = between(&[FILE("f", b"\0")], &[FixtureFile::executable("f", "\0")]);
        assert_eq!(told(&given), ["f modified Binary +0 -0"]);
    }

    #[test]
    fn a_folder_in_the_place_of_a_file_is_one_deleted_and_one_added() {
        let given = between(&[FILE("a", b"1\n2\n")], &[FILE("a/b", b"3\n")]);
        let expected = [
            "a deleted Text +0 -2 1-2>none",
            "a/b added Text +1 -0 none>1-1",
        ];
        assert_eq!(told(&given), expected);
    }

    #[test]
    fn the_same_commit_twice_gives_no_file_and_names_both_commits() {
        let (fixture, base, head) = commits(&[FILE("a", b"1\n")], &[FILE("a", b"2\n3\n")]);
        let none = diff_of(&fixture, &head, &head).unwrap();
        assert_eq!((none.files(), none.problems()), (&[][..], &[][..]));
        // Any two Commits do, in any order.
        let back = diff_of(&fixture, &head, &base).unwrap();
        assert_eq!(told(&back), ["a modified Text +1 -2 1-2>1-1"]);
        assert_eq!(
            (&back.pull_request().base, &back.pull_request().head),
            (&head, &base)
        );
    }

    #[test]
    fn an_entry_that_a_tree_leaves_out_is_a_problem_of_the_diff_once() {
        let mut fixture = Fixture::new().unwrap();
        let blob = fixture.object(ObjectKind::Blob, b"1\n").unwrap();
        let mut commit = |names: [&[u8]; 3]| {
            let entries = names.map(|name| ("100644", name, &blob));
            let tree = fixture.tree(&entries).unwrap();
            fixture.commit_of(&tree, &[], "odd").unwrap()
        };
        let base = commit([b"both/", b"old/", b"same"]);
        let head = commit([b"both/", b"new/", b"same"]);
        let diff = diff_of(&fixture, &base, &head).unwrap();
        assert!(diff.files().is_empty());
        let problems = diff.problems().iter();
        let places: Vec<_> = problems
            .map(|problem| (&*problem.place, problem.count.get()))
            .collect();
        assert_eq!(places, [("both/", 1), ("new/", 1), ("old/", 1)]);
        assert!(diff.gaps().refused_changed);
    }

    /// Whether an entry with a refused name is the same in both goes by what it is and by its id,
    /// and never by the words of its problem.
    #[test]
    fn a_diff_says_whether_what_a_refused_name_stands_for_has_changed() {
        let mut fixture = Fixture::new().unwrap();
        let blob = |text: &[u8]| fixture.object(ObjectKind::Blob, text).unwrap();
        let (one, two, three) = (blob(b"1\n"), blob(b"2\n"), blob(b"3\n"));
        let folder = |id| fixture.tree(&[("100644", b"in it", id)]).unwrap();
        let (folder_one, folder_two) = (folder(&one), folder(&two));
        let odd: &[u8] = b"odd/";
        let file = |id| ("100644", odd, id);
        type Entries<'a> = Vec<(&'a str, &'a [u8], &'a ObjectId)>;
        let cases: Vec<(&str, Entries, Entries, bool, usize)> = vec![
            ("the same", vec![file(&one)], vec![file(&one)], false, 1),
            ("other bytes", vec![file(&one)], vec![file(&two)], true, 1),
            (
                "another mode",
                vec![file(&one)],
                vec![("100755", odd, &one)],
                true,
                1,
            ),
            (
                "a link to the same text",
                vec![file(&one)],
                vec![("120000", odd, &one)],
                true,
                1,
            ),
            ("only in the base", vec![file(&one)], vec![], true, 1),
            ("only in the head", vec![], vec![file(&one)], true, 1),
            (
                "the same folder",
                vec![("40000", b"..", &folder_one)],
                vec![("40000", b"..", &folder_one)],
                false,
                1,
            ),
            (
                "a folder with a change in it",
                vec![("40000", b"..", &folder_one)],
                vec![("40000", b"..", &folder_two)],
                true,
                1,
            ),
            (
                "two more of one name, in another order",
                vec![
                    ("100644", b"a", &one),
                    ("100644", b"a", &two),
                    ("100644", b"a", &three),
                ],
                vec![
                    ("100644", b"a", &one),
                    ("100644", b"a", &three),
                    ("100644", b"a", &two),
                ],
                false,
                2,
            ),
            (
                "the same beside another File that changed",
                vec![file(&one), ("100644", b"z", &one)],
                vec![file(&one), ("100644", b"z", &two)],
                false,
                1,
            ),
        ];
        for (case, base, head, refused_changed, problems) in cases {
            let [base, head] = [base, head].map(|entries| {
                let tree = fixture.tree(&entries).unwrap();
                fixture.commit_of(&tree, &[], case).unwrap()
            });
            for (base, head) in [(&base, &head), (&head, &base)] {
                let diff = diff_of(&fixture, base, head).unwrap();
                let gaps = DiffGaps {
                    refused_changed,
                    renames_cut_short: false,
                };
                assert_eq!(diff.gaps(), gaps, "{case}");
                // One that both have is there once, also if it changed.
                assert_eq!(diff.problems().len(), problems, "{case}");
            }
        }
    }

    fn file() -> impl Strategy<Value = FixtureFile> {
        let path = prop::sample::select(vec!["a", "a-b", "a.rs", "b/a", "b/c/a", "b/c-", "c"]);
        let text = prop::sample::select(vec!["1\n", "2\n", ""]);
        (path, text, any::<bool>()).prop_map(|(path, text, run)| match run {
            true => FixtureFile::executable(path, text),
            false => FixtureFile::file(path, text),
        })
    }

    /// One File at a path, by path. The Debug text of a File says all there is to it.
    fn by_path(files: Vec<FixtureFile>) -> BTreeMap<String, FixtureFile> {
        let path = |file: &FixtureFile| format!("{file:?}").split('"').nth(1).unwrap().to_owned();
        files.into_iter().map(|file| (path(&file), file)).collect()
    }

    proptest! {
        #[test]
        fn for_any_two_lists_of_files_every_difference_is_listed_and_nothing_else(
            old in prop::collection::vec(file(), 0..7),
            new in prop::collection::vec(file(), 0..7),
        ) {
            let (old, new) = (by_path(old), by_path(new));
            let list = |files: &BTreeMap<_, FixtureFile>| files.values().cloned().collect::<Vec<_>>();
            let diff = between(&list(&old), &list(&new));
            let mut listed: Vec<String> = Vec::new();
            for file in diff.files() {
                listed.extend(file.base_path().map(|path| format!("old {path}")));
                if *file.status() != FileStatus::Deleted {
                    listed.push(format!("new {}", file.path()));
                }
            }
            listed.sort();
            let same = |path: &str| format!("{:?}", old.get(path)) == format!("{:?}", new.get(path));
            let mut expected: Vec<String> = Vec::new();
            for (side, files) in [("old", &old), ("new", &new)] {
                let paths = files.keys().filter(|path| !same(path));
                expected.extend(paths.map(|path| format!("{side} {path}")));
            }
            expected.sort();
            prop_assert_eq!(listed, expected);
        }
    }
}

/// What is renamed is what git gives by default. Each case was tried with git 2.43, and the last
/// line without a newline with what its release notes say of 2.44.
mod renames {
    use super::*;

    /// Lines of ten bytes, one for each letter.
    fn lines(letters: &str) -> Vec<u8> {
        let lines = letters.chars().map(|letter| format!("{letter}........\n"));
        lines.collect::<String>().into_bytes()
    }

    fn files(files: &[(&str, &str)]) -> Vec<FixtureFile> {
        let files = files.iter();
        files
            .map(|(path, letters)| FILE(path, &lines(letters)))
            .collect()
    }

    /// Where each File comes from: `new<old` if it is renamed, `+new` or `-old` if not.
    fn moves(old: &[FixtureFile], new: &[FixtureFile]) -> String {
        let diff = between(old, new);
        assert!(diff.problems().is_empty());
        let moves = diff.files().iter().map(|file| match file.status() {
            FileStatus::Added => format!("+{}", file.path()),
            FileStatus::Deleted => format!("-{}", file.path()),
            FileStatus::Modified => file.path().to_string(),
            FileStatus::Renamed { from } => format!("{}<{from}", file.path()),
        });
        moves.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_renamed_file_is_reported_once_with_both_paths_and_the_hunks_of_its_edit() {
        let old = [
            FILE("a", b"1\n2\n3\n"),
            FILE("c", b"4\n"),
            FILE("e", b"\0\n7\n8\n"),
            FILE("g", b"5\n6\n"),
        ];
        let new = [
            FILE("b", b"1\n2\nx\ny\n"),
            FixtureFile::executable("d", "4\n"),
            FILE("f", b"\0\n7\n9\n"),
            FixtureFile::executable("h", "5\n0\n"),
        ];
        let expected = [
            "b from a Text +2 -1 3-3>3-4",
            "d from c Text +0 -0",
            "f from e Binary +0 -0",
            "h from g Text +1 -1 2-2>2-2",
        ];
        assert_eq!(told(&between(&old, &new)), expected);
    }

    #[test]
    fn of_equal_files_the_one_with_its_name_is_taken_and_else_the_first_unused() {
        for (old, new, expected) in [
            (&["x/a", "y/b"][..], &["z/b"][..], "-x/a z/b<y/b"),
            (&["a", "b"], &["c", "d"], "c<a d<b"),
            (&["a"], &["b", "c"], "b<a +c"),
            (&["a/b/f", "c/d/g"], &["p/q/g"], "-a/b/f p/q/g<c/d/g"),
            // The first new File takes `b`, which the second would have had by its name.
            (
                &["a/x", "b/y"],
                &["c/x", "d/x", "e/y"],
                "c/x<a/x d/x<b/y +e/y",
            ),
            (
                &["a/x", "b/x", "c/y"],
                &["d/x", "e/x"],
                "-c/y d/x<a/x e/x<b/x",
            ),
        ] {
            let all = |paths: &[&str]| -> Vec<FixtureFile> {
                paths.iter().map(|path| FILE(path, b"same\n")).collect()
            };
            assert_eq!(moves(&all(old), &all(new)), expected);
        }
        assert_eq!(moves(&[FILE("a", b"")], &[FILE("b", b"")]), "b<a");
    }

    #[test]
    fn of_very_many_equal_files_each_is_still_found_by_its_name() {
        // Git gives up on the names after about a hundred.
        let all = |folder: &str| -> Vec<FixtureFile> {
            let paths = (0..3_000).map(|at| format!("{folder}/{at:04}"));
            paths.map(|path| FILE(&path, b"same\n")).collect()
        };
        let old = all("a");
        let new = [&all("b")[2_500..], &[FILE("b/x", b"same\n")]].concat();
        let diff = between(&old, &new);
        let renamed = diff.files().iter();
        let renamed = renamed.filter_map(|file| Some((file.path(), file.old_path()?)));
        let renamed: Vec<(String, String)> = renamed
            .map(|(to, from)| (to.to_string(), from.to_string()))
            .collect();
        let mut expected: Vec<(String, String)> = (2_500..3_000)
            .map(|at| (format!("b/{at:04}"), format!("a/{at:04}")))
            .collect();
        expected.push(("b/x".to_owned(), "a/0000".to_owned()));
        assert_eq!(renamed, expected);
    }

    #[test]
    fn a_file_is_renamed_if_half_of_the_larger_one_is_the_same() {
        for (old, new, expected) in [
            ("abcd", "abxy", "b<a"),
            ("abcd", "ab", "b<a"),
            ("ab", "abcd", "b<a"),
            ("abcd", "axyz", "-a +b"),
            // Lines count as often as both have them, in any order.
            ("aabb", "bbca", "b<a"),
            ("abbb", "aaab", "b<a"),
            ("aaaa", "abcd", "-a +b"),
            ("abcd", "aaaa", "-a +b"),
        ] {
            let (old, new) = (FILE("a", &lines(old)), FILE("b", &lines(new)));
            assert_eq!(moves(&[old], &[new]), expected);
        }
        // Twenty bytes of 40, and of 41, on either side.
        let one_more = [lines("abx"), b"y.........\n".to_vec()].concat();
        let (one, other) = (FILE("a", &lines("abcd")), FILE("a", &one_more));
        assert_eq!(moves(&[one], &[FILE("b", &one_more)]), "-a +b");
        assert_eq!(moves(&[other], &[FILE("b", &lines("abcd"))]), "-a +b");
        // 500 bytes of 1,000, and of 1,001.
        let half = |other: &str, last: &str| {
            let half = lines("a").repeat(50);
            [half, lines(other).repeat(50), last.into()].concat()
        };
        let old = FILE("a", &half("b", ""));
        let old = &[old];
        assert_eq!(moves(old, &[FILE("b", &half("c", ""))]), "b<a");
        assert_eq!(moves(old, &[FILE("b", &half("c", "\n"))]), "-a +b");
    }

    #[test]
    fn the_only_two_files_of_one_name_go_together_if_three_quarters_are_the_same() {
        // `y/z` is more alike to the old File than `y/a` is.
        let old = files(&[("x/a", "abcdefgh")]);
        let enough = files(&[("y/a", "abcdef12"), ("y/z", "abcdefg1")]);
        assert_eq!(moves(&old, &enough), "y/a<x/a +y/z");
        let less = files(&[("y/a", "abcde123"), ("y/z", "abcdefg1")]);
        assert_eq!(moves(&old, &less), "+y/a y/z<x/a");
        // With a second File of that name on either side it is no longer the only one.
        let twice = files(&[
            ("w/a", "12345678"),
            ("y/a", "abcdef12"),
            ("y/z", "abcdefg1"),
        ]);
        assert_eq!(moves(&old, &twice), "+w/a +y/a y/z<x/a");
        let old = files(&[("w/a", "12345678"), ("x/a", "abcdefgh")]);
        assert_eq!(moves(&old, &enough), "-w/a +y/a y/z<x/a");
        // One that was moved without an edit no longer counts.
        let old = files(&[("w/a", "12345678"), ("x/a", "abcdefgh")]);
        let new = files(&[("v", "12345678"), ("y/a", "abcdef12"), ("y/z", "abcdefg1")]);
        assert_eq!(moves(&old, &new), "v<w/a y/a<x/a +y/z");
    }

    #[test]
    fn of_all_pairs_the_most_alike_go_first() {
        for (old, new, expected) in [
            // The second new File is more alike to `a`, so the first gets what is left.
            (
                &[("a", "abcdefgh"), ("b", "abcd1234")][..],
                &[("m", "abcdef12"), ("n", "abcdefg1")][..],
                "m<b n<a",
            ),
            // Equally alike: an equal name first, then the first new path, then the first old.
            (
                &[("a/k", "abcd"), ("b/k", "abcd12345")],
                &[("m/x", "abce"), ("n/k", "abcf"), ("o/k", "wxyz")],
                "-b/k +m/x n/k<a/k +o/k",
            ),
            (&[("a", "abcd")], &[("m", "abce"), ("n", "abcf")], "m<a +n"),
            (&[("a", "abce"), ("b", "abcf")], &[("m", "abcd")], "-b m<a"),
        ] {
            assert_eq!(moves(&files(old), &files(new)), expected);
        }
    }

    #[test]
    fn a_new_file_is_held_against_its_four_most_alike_only() {
        // Each of the first four goes with a new File of its own. The fifth is the next best for
        // `z`, and is not looked at any more.
        let old = files(&[
            ("a", "abcdefgh1"),
            ("b", "abcdefgh2"),
            ("c", "abcdefgh3"),
            ("d", "abcdefgh4"),
            ("e", "abcdefg56"),
        ]);
        let new = |last: &'static str| {
            files(&[
                ("m", "abcdefgh1x"),
                ("n", "abcdefgh2x"),
                ("o", "abcdefgh3x"),
                ("p", "abcdefgh4x"),
                ("z", last),
            ])
        };
        let given = moves(&old, &new("abcdefghi"));
        assert_eq!(given, "-e m<a n<b o<c p<d +z");
        // As alike as the fourth is not enough, and more alike is.
        let given = moves(&old, &new("abcdefg5i"));
        assert_eq!(given, "m<a n<b o<c p<d z<e");
        // The fourth is still looked at.
        let mut three = new("abcdefghi");
        three.remove(3);
        assert_eq!(moves(&old, &three), "-e m<a n<b o<c z<d");
    }

    #[test]
    fn of_five_equally_alike_files_git_s_choice_is_taken() {
        // The first four are kept, alike or not. The fifth takes the place of the first of the
        // worst, `a`, and so comes before `b`.
        let old = files(&[
            ("a", "qwe"),
            ("b", "1234"),
            ("c", "rty"),
            ("d", "uio"),
            ("e", "1235"),
        ]);
        let given = moves(&old, &files(&[("z", "1236")]));
        assert_eq!(given, "-a -b -c -d z<e");
        // With `a` as alike as they are, `c` is the first of the worst, and `a` stays first.
        let old = [&files(&[("a", "1237")]), &old[1..]].concat();
        let given = moves(&old, &files(&[("z", "1236")]));
        assert_eq!(given, "-b -c -d -e z<a");
        // An equally good one takes no place, but for one with the same name.
        let half = |last| {
            files(&[
                ("a", "12ab"),
                ("b", "12cd"),
                ("c", "12ef"),
                ("d", "12gh"),
                (last, "12ij"),
            ])
        };
        let new = files(&[("z", "12xy")]);
        assert_eq!(moves(&half("e"), &new), "-b -c -d -e z<a");
        assert_eq!(moves(&half("e/z"), &new), "-a -b -c -d z<e/z");
    }

    #[test]
    fn line_endings_long_lines_and_the_last_line_count_as_in_git() {
        // The CR of a CRLF doesn't count as a change, and does in a binary File.
        let (unix, dos) = (b"ab\ncd\nef\n", b"ab\r\ncd\r\nef\r\n");
        assert_eq!(moves(&[FILE("a", unix)], &[FILE("b", dos)]), "b<a");
        assert_eq!(moves(&[FILE("a", dos)], &[FILE("b", unix)]), "b<a");
        let binary = |bytes: &[u8]| [b"\0\n", bytes].concat();
        let (unix, dos) = (binary(unix), binary(dos));
        assert_eq!(moves(&[FILE("a", &unix)], &[FILE("b", &dos)]), "-a +b");
        // A line of 129 bytes is two pieces of 64 and its end.
        let long = |start: char, end: char| {
            let line = format!(
                "{}{}\n",
                start.to_string().repeat(64),
                end.to_string().repeat(64)
            );
            FILE(if start == end { "a" } else { "b" }, line.as_bytes())
        };
        let last = |end: &str| format!("{}{end}", "x".repeat(65)).into_bytes();
        assert_eq!(moves(&[long('y', 'y')], &[long('y', 'z')]), "b<a");
        let (one, other) = (FILE("a", &last("1")), FILE("b", &last("2")));
        assert_eq!(moves(&[one], &[other]), "b<a");
        // A last line without a newline is a line, and not the same one as with it.
        assert_eq!(
            moves(&[FILE("a", b"1\n2345")], &[FILE("b", b"x\n2345")]),
            "b<a"
        );
        assert_eq!(
            moves(&[FILE("a", b"1\n2345")], &[FILE("b", b"x\n2345\n")]),
            "-a +b"
        );
    }

    #[test]
    fn a_link_and_a_submodule_are_renamed_only_whole_and_to_their_own_kind() {
        let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
        let link = |path| FixtureFile::link(path, "to/a/long/target");
        let submodule = |path, digit| FixtureFile::submodule(path, &commit(digit));
        assert_eq!(moves(&[link("a")], &[link("b")]), "b<a");
        assert_eq!(moves(&[submodule("a", "1")], &[submodule("b", "1")]), "b<a");
        assert_eq!(
            moves(&[submodule("a", "1")], &[submodule("b", "2")]),
            "-a +b"
        );
        let file = |path| FILE(path, b"to/a/long/target");
        assert_eq!(moves(&[file("a")], &[link("b")]), "-a +b");
        assert_eq!(moves(&[link("a")], &[file("b")]), "-a +b");
        // One line of two is the same, which would do for a File.
        let two = |path, end| FixtureFile::link(path, &format!("a line\n{end}"));
        assert_eq!(moves(&[two("a", "1")], &[two("b", "2")]), "-a +b");
        let edited = FILE("b", b"a line\n2");
        assert_eq!(moves(&[two("a", "1")], &[edited]), "-a +b");
    }

    #[test]
    fn a_file_over_2_mb_is_renamed_only_without_an_edit() {
        let large = |path: &str, last: &[u8]| {
            let bytes = [&b"line\n".repeat(400_000)[..], last].concat();
            FILE(path, &bytes)
        };
        assert_eq!(moves(&[large("a", b"1")], &[large("b", b"1")]), "b<a");
        let bytes = [&b"line\n".repeat(400_000)[..], b"1"].concat();
        let run = FixtureFile::executable("b", &bytes);
        assert_eq!(moves(&[large("a", b"1")], &[run]), "b<a");
        assert_eq!(moves(&[large("a", b"1")], &[large("b", b"2")]), "-a +b");
        assert_eq!(moves(&[large("a", b"")], &[large("b", b"2")]), "-a +b");
        let edited = [&b"line\n".repeat(399_999)[..], b"LINE\n"].concat();
        assert_eq!(moves(&[large("a", b"")], &[FILE("b", &edited)]), "b<a");
    }

    #[test]
    fn a_file_that_both_commits_have_at_its_path_is_never_the_source_or_the_target() {
        let old = [FILE("a", &lines("abcd"))];
        let link = FixtureFile::link("a", "b");
        let new = [link, FILE("b", &lines("abcd"))];
        assert_eq!(moves(&old, &new), "a +b");
        assert_eq!(moves(&new, &old), "a -b");
        // A copy is an added File.
        let new = [FILE("a", &lines("abcd")), FILE("b", &lines("abcd"))];
        assert_eq!(moves(&old, &new), "+b");
    }

    #[test]
    fn whatever_the_config_says_about_renames_the_answer_is_the_same() {
        let old = files(&[("a", "abcd"), ("c", "1234")]);
        let new = files(&[("b", "abxy"), ("d", "1239")]);
        let (fixture, base, head) = commits(&old, &new);
        for renames in ["false", "copies"] {
            let config =
                format!("[core]\n bare = false\n[diff]\n renames = {renames}\n renameLimit = 1\n");
            fixture.raw("config", config.as_bytes()).unwrap();
            let diff = diff_of(&fixture, &base, &head).unwrap();
            let from: Vec<_> = diff
                .files()
                .iter()
                .map(|file| file.old_path().unwrap().as_str())
                .collect();
            assert_eq!(from, ["a", "c"]);
        }
    }
}

mod missing {
    use super::*;

    #[test]
    fn an_unknown_commit_on_either_side_is_named() {
        let (fixture, base, _) = commits(&[], &[]);
        let nowhere = CommitId::new(NOWHERE).unwrap();
        let unknown = Err(DiffError::Repo(RepoError::UnknownCommit(
            NOWHERE.to_owned(),
        )));
        assert_eq!(diff_of(&fixture, &nowhere, &base), unknown);
        assert_eq!(diff_of(&fixture, &base, &nowhere), unknown);
    }

    #[test]
    fn a_base_that_a_shallow_clone_lacks_is_a_missing_object() {
        let (fixture, base, head) = commits(&[], &[FILE("a", b"1\n")]);
        fixture.remove(&ObjectId::from(&base)).unwrap();
        let shallow = format!("{head}\n");
        fixture.raw("shallow", shallow.as_bytes()).unwrap();
        let missing = Err(DiffError::Repo(RepoError::MissingObject(base.to_string())));
        assert_eq!(diff_of(&fixture, &base, &head), missing);
    }

    #[test]
    fn a_blob_that_is_not_there_is_named_and_one_that_no_side_changed_is_not_read() {
        let mut fixture = Fixture::new().unwrap();
        let gone = ObjectId::new(NOWHERE);
        let blob = fixture.object(ObjectKind::Blob, b"1\n").unwrap();
        let mut commit = |a: &ObjectId| {
            let tree = fixture.tree(&[("100644", b"a", a), ("100644", b"z", &gone)]);
            fixture.commit_of(&tree.unwrap(), &[], "a").unwrap()
        };
        let (whole, lacking) = (commit(&blob), commit(&gone));
        let missing = Err(DiffError::Repo(RepoError::MissingObject(
            NOWHERE.to_owned(),
        )));
        assert_eq!(diff_of(&fixture, &whole, &lacking), missing);
        assert_eq!(diff_of(&fixture, &whole, &whole).unwrap().files(), &[]);
    }

    #[test]
    fn each_refusal_says_what_is_wrong() {
        let unknown = DiffError::from(RepoError::UnknownCommit("abcd".to_owned()));
        assert_eq!(unknown.to_string(), "there is no Commit \"abcd\"");
        let bytes = "the Files that changed are too many or too large to compare";
        assert_eq!(DiffError::TooManyBytes.to_string(), bytes);
        let work = "the lines that changed are too many to compare";
        assert_eq!(DiffError::TooMuchWork.to_string(), work);
    }
}
