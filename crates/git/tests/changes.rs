//! What differs between two Commits, and what one Diff may take.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use core_rules::model::{CommitId, Content, Diff, FileChange, FileStatus, LineRange};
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
        // Two Files under 2 MB that pack to little. To place their Hunks took 18 seconds.
        let end = "\n".repeat(1_920_000);
        let old = format!("{}E\n{end}", "\n".repeat(22_000));
        let new = format!("{}E\n{end}", "x\n\n".repeat(22_000));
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
        assert_eq!(DiffLimits::USUAL, limits(512_000_000, 10_000_000_000));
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
        let old = [
            FILE("d/empty", b""),
            FILE("d/gone", b"1\n2\n3"),
            FILE("same", b"0\n"),
        ];
        let new = [
            FILE("a/bare", b""),
            FILE("a/new", b"4\n5\n"),
            FILE("same", b"0\n"),
        ];
        let given = between(&old, &new);
        assert!(given.problems().is_empty());
        let given: Vec<String> = told(&given)
            .into_iter()
            .filter(|line| line.contains("+0 -3") || line.contains("+2 -0"))
            .collect();
        let expected = [
            "a/new added Text +2 -0 none>1-2",
            "d/gone deleted Text +0 -3 1-3>none",
        ];
        assert_eq!(given, expected);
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
