//! The Steps of a Pull request, and that nothing of its Diff is lost.
#![cfg(test)]

use std::cell::RefCell;
use std::collections::BTreeSet;

use core_rules::change::functions::{FunctionsError, function_changes};
use core_rules::change::kinds::{KindRule, KindRules, Pattern};
use core_rules::model::{
    BlobId, CommitId, Content, Diff, FileChange, FileEntry, FileStatus, Function, FunctionId,
    FunctionLines, Hunk, Kind, LineCount, LineRange, Package, PackageKind, Packages, Problem,
    PullRequestId, QualifiedName, RepoPath, Snapshot, StepContents, StepFile, StepKey,
};
use core_rules::steps::{
    ChangedFile, Step, StepNumber, Steps, StepsError, refuse_unless_whole, steps_of,
};
use proptest::prelude::*;
use proptest::test_runner::TestRunner;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn commit(digit: char) -> CommitId {
    CommitId::new(&digit.to_string().repeat(40)).unwrap()
}

/// The first and last line of one side of a Hunk.
type Ends = Option<(u32, u32)>;

fn hunk((old, new): (Ends, Ends)) -> Hunk {
    let range = |ends: Ends| ends.map(|(first, last)| LineRange::new(first, last).unwrap());
    Hunk::new(range(old), range(new)).unwrap()
}

fn renamed(from: &str) -> FileStatus {
    FileStatus::Renamed { from: path(from) }
}

fn changed(at: &str, status: FileStatus, content: Content, hunks: &[(Ends, Ends)]) -> FileChange {
    let hunks = hunks.iter().copied().map(hunk).collect();
    FileChange::new(path(at), status, content, hunks).unwrap()
}

fn diff(files: Vec<FileChange>) -> Diff {
    let ends = PullRequestId {
        base: commit('b'),
        head: commit('e'),
    };
    Diff::new(ends, files, Vec::new()).unwrap()
}

/// Two lines become one.
const TOP: (Ends, Ends) = (Some((2, 3)), Some((2, 2)));
/// Two lines are new. Sorted by range this one comes before the others.
const MIDDLE: (Ends, Ends) = (None, Some((5, 6)));
/// One line is gone.
const LAST: (Ends, Ends) = (Some((8, 8)), None);

/// All three, from the top of the File down.
const ALL: &[(Ends, Ends)] = &[TOP, MIDDLE, LAST];

mod the_check {
    use super::*;

    /// A File with three Hunks, a renamed one with one, a binary one and one that only moved.
    fn four_files() -> Diff {
        let modified = FileStatus::Modified;
        diff(vec![
            changed(
                "a.rs",
                modified.clone(),
                Content::Text,
                &[TOP, MIDDLE, LAST],
            ),
            changed("b.rs", renamed("old.rs"), Content::Text, &[TOP]),
            changed("c.png", modified, Content::Binary, &[]),
            changed("d.md", renamed("old.md"), Content::Text, &[]),
        ])
    }

    fn part(at: &str, old: Option<&str>, hunks: &[(Ends, Ends)]) -> StepFile {
        let hunks = hunks.iter().copied().map(hunk).collect();
        StepFile::new(path(at), old.map(path), hunks).unwrap()
    }

    fn a(hunks: &[(Ends, Ends)]) -> StepFile {
        part("a.rs", None, hunks)
    }

    fn b() -> StepFile {
        part("b.rs", Some("old.rs"), &[TOP])
    }

    fn c() -> StepFile {
        part("c.png", None, &[])
    }

    fn d() -> StepFile {
        part("d.md", Some("old.md"), &[])
    }

    /// Checks Steps that hold these Files against the four.
    fn check(steps: Vec<Vec<StepFile>>) -> Result<(), StepsError> {
        let steps: Vec<_> = steps
            .into_iter()
            .map(|files| StepContents::new(files).unwrap())
            .collect();
        refuse_unless_whole(&four_files(), &steps)
    }

    fn not_in_diff(at: &str) -> Result<(), StepsError> {
        Err(StepsError::NotInDiff(path(at)))
    }

    fn not_covered(at: &str, missing: (Ends, Ends)) -> Result<(), StepsError> {
        Err(StepsError::HunkNotCovered {
            path: path(at),
            hunk: hunk(missing),
        })
    }

    fn repeated(at: &str, twice: (Ends, Ends)) -> Result<(), StepsError> {
        Err(StepsError::HunkRepeated {
            path: path(at),
            hunk: hunk(twice),
        })
    }

    #[test]
    fn steps_that_hold_every_file_with_all_its_hunks_are_whole() {
        assert_eq!(check(vec![vec![a(ALL), b(), c(), d()]]), Ok(()));
        assert_eq!(check(vec![vec![d(), b()], vec![c()], vec![a(ALL)]]), Ok(()));
    }

    #[test]
    fn two_steps_may_share_a_file_if_each_has_other_hunks_of_it() {
        let steps = vec![vec![a(&[LAST, TOP]), b()], vec![a(&[MIDDLE]), c(), d()]];
        assert_eq!(check(steps), Ok(()));
    }

    #[test]
    fn a_hunk_in_no_step_is_refused() {
        for (left, missing) in [
            ([MIDDLE, LAST], TOP),
            ([TOP, LAST], MIDDLE),
            ([TOP, MIDDLE], LAST),
        ] {
            let steps = vec![vec![a(&left), b()], vec![c(), d()]];
            assert_eq!(check(steps), not_covered("a.rs", missing));
        }
    }

    #[test]
    fn of_more_than_one_missing_the_first_in_the_diff_is_told() {
        // Sorted by range, the middle Hunk would come first.
        assert_eq!(check(vec![vec![b(), c(), d()]]), not_covered("a.rs", TOP));
        assert_eq!(check(vec![vec![a(ALL), c()]]), not_covered("b.rs", TOP));
        assert_eq!(check(Vec::new()), not_covered("a.rs", TOP));
    }

    #[test]
    fn a_file_with_no_hunks_in_no_step_is_refused() {
        let missing = |at| Err(StepsError::FileNotCovered(path(at)));
        assert_eq!(check(vec![vec![a(ALL), b(), d()]]), missing("c.png"));
        assert_eq!(check(vec![vec![a(ALL), b(), c()]]), missing("d.md"));
    }

    #[test]
    fn a_hunk_in_two_steps_is_refused() {
        let steps = vec![vec![a(ALL), b()], vec![a(&[LAST]), c(), d()]];
        assert_eq!(check(steps), repeated("a.rs", LAST));
        let steps = vec![vec![a(ALL), b()], vec![b(), c(), d()]];
        assert_eq!(check(steps), repeated("b.rs", TOP));
        // Of more than one, the first by range is told.
        let steps = vec![vec![a(ALL), b()], vec![a(ALL), c(), d()]];
        assert_eq!(check(steps), repeated("a.rs", MIDDLE));
    }

    #[test]
    fn a_file_with_no_hunks_in_two_steps_is_refused() {
        let twice = |at| Err(StepsError::FileRepeated(path(at)));
        let steps = vec![vec![a(ALL), b(), c()], vec![c(), d()]];
        assert_eq!(check(steps), twice("c.png"));
        let steps = vec![vec![a(ALL), b(), d()], vec![c()], vec![d()]];
        assert_eq!(check(steps), twice("d.md"));
    }

    #[test]
    fn what_the_diff_does_not_have_is_refused() {
        let other = (Some((2, 3)), Some((2, 3)));
        for (wrong, at) in [
            (part("e.rs", None, &[TOP]), "e.rs"),
            (part("e.rs", None, &[]), "e.rs"),
            // The old path of a renamed File is not in the Diff as a File of its own.
            (part("old.rs", None, &[TOP]), "old.rs"),
            // Another old path than the Diff's, one too many and one too few.
            (part("b.rs", Some("a.rs"), &[TOP]), "b.rs"),
            (part("b.rs", None, &[TOP]), "b.rs"),
            (part("a.rs", Some("old.rs"), ALL), "a.rs"),
            (part("d.md", None, &[]), "d.md"),
            // A Hunk that isn't there, alone, beside one that is, and in a File that has none.
            (a(&[other]), "a.rs"),
            (a(&[MIDDLE, other]), "a.rs"),
            (part("c.png", None, &[TOP]), "c.png"),
            // A File with Hunks, listed as if it had none.
            (a(&[]), "a.rs"),
        ] {
            assert_eq!(
                check(vec![vec![wrong.clone()]]),
                not_in_diff(at),
                "{wrong:?}"
            );
        }
    }

    #[test]
    fn what_is_not_in_the_diff_is_told_before_what_is_repeated_and_that_before_what_is_missing() {
        // One File with both faults, and Hunks left out besides.
        let other = (None, Some((9, 9)));
        let steps = vec![vec![a(&[TOP])], vec![a(&[TOP, other])]];
        assert_eq!(check(steps), not_in_diff("a.rs"));
        let steps = vec![vec![a(&[TOP])], vec![a(&[TOP])]];
        assert_eq!(check(steps), repeated("a.rs", TOP));
        // Two Files: the Steps are gone through in the order given.
        let unknown = || part("e.rs", None, &[]);
        let steps = vec![vec![c()], vec![c()], vec![unknown()]];
        assert_eq!(check(steps), Err(StepsError::FileRepeated(path("c.png"))));
        let steps = vec![vec![c()], vec![unknown()], vec![c()]];
        assert_eq!(check(steps), not_in_diff("e.rs"));
    }

    #[test]
    fn a_diff_with_no_files_is_covered_by_no_steps_only() {
        assert_eq!(refuse_unless_whole(&diff(Vec::new()), &[]), Ok(()));
        let steps = [StepContents::new(vec![c()]).unwrap()];
        let answer = refuse_unless_whole(&diff(Vec::new()), &steps);
        assert_eq!(answer, not_in_diff("c.png"));
    }
}

#[test]
fn the_numbers_of_steps_start_at_1() {
    assert_eq!(StepNumber::new(0), None);
    assert_eq!(StepNumber::new(1).unwrap().get(), 1);
    assert_eq!(StepNumber::new(12).unwrap().to_string(), "12");
    assert!(StepNumber::new(2) < StepNumber::new(10));
}

/// One side of a Pull request: its Packages, by folder and name, and Functions, each with a body
/// alone: its File, its name and its first and last line.
#[derive(Debug, Clone, Default)]
struct Side {
    packages: Vec<(&'static str, &'static str)>,
    functions: Vec<(String, &'static str, u32, u32)>,
}

/// A Pull request: its two Snapshots and its Diff.
struct Pull {
    base: Snapshot,
    head: Snapshot,
    diff: Diff,
}

/// How many lines a File has in the base if both Commits have it and it is text.
const LINES: u64 = 20;

impl Pull {
    /// Each File stands in the Commits that have it, with the lines that its Hunks leave it.
    fn of(files: Vec<FileChange>, base: &Side, head: &Side) -> Self {
        let blob = || BlobId::new(&"c".repeat(40)).unwrap();
        let entry = |at: &RepoPath, content, lines| {
            let lines = if content == Content::Text { lines } else { 0 };
            FileEntry::new(at.clone(), blob(), content, LineCount::new(lines)).unwrap()
        };
        let (mut old, mut new) = (vec![], vec![]);
        for file in &files {
            let (added, removed) = (file.added().get(), file.removed().get());
            let content = file.content();
            match file.status() {
                FileStatus::Added => new.push(entry(file.path(), content, added)),
                FileStatus::Deleted => old.push(entry(file.path(), content, removed)),
                FileStatus::Modified | FileStatus::Renamed { .. } => {
                    old.push(entry(file.base_path().unwrap(), content, LINES));
                    new.push(entry(file.path(), content, LINES + added - removed));
                }
            }
        }
        Self {
            base: snapshot('b', base, old),
            head: snapshot('e', head, new),
            diff: diff(files),
        }
    }

    fn steps(&self) -> Result<Steps, StepsError> {
        steps_of(&self.base, &self.head, &self.diff, &KindRules::default())
    }

    fn told(&self) -> Vec<String> {
        told(&self.steps().unwrap())
    }
}

fn snapshot(digit: char, side: &Side, files: Vec<FileEntry>) -> Snapshot {
    let member = |(folder, name): &(&str, &str)| {
        Package::new(path(folder), name, PackageKind::Crate).unwrap()
    };
    let function = |(at, name, first, last): &(String, &str, u32, u32)| Function {
        id: FunctionId {
            path: path(at),
            name: QualifiedName::new(name).unwrap(),
        },
        lines: FunctionLines::new(None, None, LineRange::new(*first, *last).ok()).unwrap(),
        is_test: false,
    };
    Snapshot::new(
        commit(digit),
        Packages::new(side.packages.iter().map(member).collect()).unwrap(),
        files,
        side.functions.iter().map(function).collect(),
        vec![],
    )
    .unwrap()
}

fn with(packages: &[(&'static str, &'static str)]) -> Side {
    Side {
        packages: packages.to_vec(),
        functions: vec![],
    }
}

/// The Steps in words, a line for each Step and one for each of its Files.
fn told(steps: &Steps) -> Vec<String> {
    let mut lines = vec![];
    for step in steps.as_slice() {
        let package = step.package().map_or("-", Package::name);
        let (number, key, title) = (step.number(), step.key(), step.title());
        lines.push(format!("{number} | {key} | {title} | {package}"));
        for file in step.files() {
            let mut line = format!("{} in {}", file.change().path(), file.package().name());
            for change in file.functions().changes() {
                line += &format!(", {} {:?}", change.id().name, change.edit());
            }
            lines.push(line);
        }
    }
    lines
}

fn modified(at: &str) -> FileChange {
    changed(at, FileStatus::Modified, Content::Text, &[TOP])
}

fn added(at: &str) -> FileChange {
    let all = (None, Some((1, 4)));
    changed(at, FileStatus::Added, Content::Text, &[all])
}

fn deleted(at: &str) -> FileChange {
    let all = (Some((1, 4)), None);
    changed(at, FileStatus::Deleted, Content::Text, &[all])
}

fn moved(from: &str, to: &str) -> FileChange {
    changed(to, renamed(from), Content::Text, &[TOP])
}

mod the_steps {
    use super::*;

    #[test]
    fn code_tests_and_paper_trail_are_three_steps_in_that_order() {
        let files = vec![
            modified("README.md"),
            added("tests/a.rs"),
            modified("src/a.rs"),
        ];
        let pull = Pull::of(files, &Side::default(), &Side::default());
        assert_eq!(
            pull.told(),
            [
                "1 | code: | What changed | (root)",
                "src/a.rs in (root)",
                "2 | tests | The proof | -",
                "tests/a.rs in (root)",
                "3 | paper-trail | The paper trail | -",
                "README.md in (root)",
            ]
        );
    }

    #[test]
    fn a_pull_request_with_one_kind_has_one_step_and_it_is_the_first() {
        for (at, step) in [
            ("a.md", "1 | paper-trail | The paper trail | -"),
            ("a_test.rs", "1 | tests | The proof | -"),
            ("a.rs", "1 | code: | What changed | (root)"),
        ] {
            let pull = Pull::of(vec![modified(at)], &Side::default(), &Side::default());
            assert_eq!(pull.told(), [step.to_owned(), format!("{at} in (root)")]);
        }
    }

    #[test]
    fn the_rules_it_is_given_say_what_kind_a_file_is() {
        let pull = Pull::of(vec![modified("a.sql")], &Side::default(), &Side::default());
        let pattern = Pattern::NameEnd(".sql".to_owned());
        let kind = Kind::PaperTrail;
        let rules = KindRules::new(vec![KindRule { pattern, kind }]);
        let steps = steps_of(&pull.base, &pull.head, &pull.diff, &rules).unwrap();
        assert_eq!(steps.as_slice()[0].key(), &StepKey::PaperTrail);
    }

    #[test]
    fn code_is_one_step_for_each_package_by_its_folder_and_names_it() {
        // By name the order would be the other way round, and by text `a-b` is before `a/c`.
        let packages = with(&[("a/c", "one"), ("a", "three"), ("a-b", "two")]);
        let files = [
            "z.rs", "a/z.rs", "a/c/z.rs", "a/c/y.rs", "a-b/z.rs", "a/d/z.rs",
        ];
        let pull = Pull::of(files.map(modified).into(), &packages, &packages);
        assert_eq!(
            pull.told(),
            [
                "1 | code: | What changed | (root)",
                "z.rs in (root)",
                "2 | code:a | What changed | three",
                "a/d/z.rs in three",
                "a/z.rs in three",
                "3 | code:a-b | What changed | two",
                "a-b/z.rs in two",
                "4 | code:a/c | What changed | one",
                "a/c/y.rs in one",
                "a/c/z.rs in one",
            ]
        );
    }

    #[test]
    fn tests_and_paper_trail_are_one_step_each_with_the_files_of_a_package_together() {
        let packages = with(&[("a", "outer"), ("a/m", "inner")]);
        // By path alone, those of `inner` would stand between the two of `outer`.
        let at = ["a/tests/z.rs", "a/a_test.rs", "a/m/x_test.rs", "tests/a.rs"];
        let notes = ["a/z.md", "a/b.md", "a/m/x.md", "z.md"];
        let files = at.into_iter().chain(notes).map(modified).collect();
        assert_eq!(
            Pull::of(files, &packages, &packages).told(),
            [
                "1 | tests | The proof | -",
                "tests/a.rs in (root)",
                "a/a_test.rs in outer",
                "a/tests/z.rs in outer",
                "a/m/x_test.rs in inner",
                "2 | paper-trail | The paper trail | -",
                "z.md in (root)",
                "a/b.md in outer",
                "a/z.md in outer",
                "a/m/x.md in inner",
            ]
        );
    }

    #[test]
    fn the_function_changes_of_a_file_come_with_it() {
        let body = |at: &str, name, first, last| (at.to_owned(), name, first, last);
        // `a.rs` loses line 3, so what follows moves up.
        let base = Side {
            packages: vec![],
            functions: vec![
                body("a.rs", "f", 1, 4),
                body("a.rs", "g", 6, 9),
                body("b_test.rs", "f", 6, 9),
            ],
        };
        let head = Side {
            packages: vec![],
            functions: vec![
                body("a.rs", "f", 1, 3),
                body("a.rs", "g", 5, 8),
                body("b_test.rs", "f", 5, 8),
                body("c.rs", "h", 1, 4),
            ],
        };
        let files = vec![added("c.rs"), modified("b_test.rs"), modified("a.rs")];
        let pull = Pull::of(files, &base, &head);
        assert_eq!(
            pull.told(),
            [
                "1 | code: | What changed | (root)",
                "a.rs in (root), f Body",
                "c.rs in (root), h Added",
                "2 | tests | The proof | -",
                "b_test.rs in (root)",
            ]
        );
    }

    #[test]
    fn a_file_with_no_hunks_is_in_the_step_of_its_kind() {
        let same = FileStatus::Modified;
        let files = vec![
            changed("a.png", same.clone(), Content::Binary, &[]),
            changed("b.rs", same.clone(), Content::TooLarge, &[]),
            changed("c", same.clone(), Content::Link, &[]),
            changed("d", same.clone(), Content::Submodule, &[]),
            changed("e.md", renamed("old.md"), Content::Text, &[]),
            changed("tests/f.sh", same, Content::Text, &[]),
        ];
        let pull = Pull::of(files, &Side::default(), &Side::default());
        assert_eq!(
            pull.told(),
            [
                "1 | code: | What changed | (root)",
                "a.png in (root)",
                "b.rs in (root)",
                "c in (root)",
                "d in (root)",
                "2 | tests | The proof | -",
                "tests/f.sh in (root)",
                "3 | paper-trail | The paper trail | -",
                "e.md in (root)",
            ]
        );
    }

    #[test]
    fn a_deleted_file_is_in_the_step_of_the_package_it_had_in_the_base() {
        let base = with(&[("a", "outer"), ("gone", "gone")]);
        let head = with(&[("a", "outer"), ("a/b", "new")]);
        // The head has a new Package at `a/b`, where the base had a folder of `outer`.
        let files = vec![deleted("gone/z.rs"), deleted("a/b/z.rs"), added("a/b/y.rs")];
        assert_eq!(
            Pull::of(files, &base, &head).told(),
            [
                "1 | code:a | What changed | outer",
                "a/b/z.rs in outer",
                "2 | code:a/b | What changed | new",
                "a/b/y.rs in new",
                "3 | code:gone | What changed | gone",
                "gone/z.rs in gone",
            ]
        );
    }

    #[test]
    fn a_package_that_was_renamed_in_its_folder_is_one_step_with_the_name_of_the_head() {
        let (base, head) = (with(&[("a", "old")]), with(&[("a", "new")]));
        let files = vec![
            deleted("a/1.rs"),
            modified("a/2.rs"),
            deleted("a/3.rs"),
            deleted("a/1_test.rs"),
            modified("a/2_test.rs"),
            deleted("a/3_test.rs"),
        ];
        assert_eq!(
            Pull::of(files, &base, &head).told(),
            [
                "1 | code:a | What changed | new",
                "a/1.rs in new",
                "a/2.rs in new",
                "a/3.rs in new",
                "2 | tests | The proof | -",
                "a/1_test.rs in new",
                "a/2_test.rs in new",
                "a/3_test.rs in new",
            ]
        );
    }

    #[test]
    fn a_renamed_file_is_in_the_step_of_its_new_path() {
        let packages = with(&[("a", "a"), ("b", "b")]);
        // One goes to another Package, one from code to tests, one from tests to code.
        let files = vec![
            moved("a/x.rs", "b/x.rs"),
            moved("a/y.rs", "a/tests/y.rs"),
            moved("a/tests/z.rs", "a/z.rs"),
        ];
        assert_eq!(
            Pull::of(files, &packages, &packages).told(),
            [
                "1 | code:a | What changed | a",
                "a/z.rs in a",
                "2 | code:b | What changed | b",
                "b/x.rs in b",
                "3 | tests | The proof | -",
                "a/tests/y.rs in a",
            ]
        );
    }

    #[test]
    fn a_step_is_found_by_the_path_a_file_has_in_the_diff() {
        // A new File stands at the old path of a renamed one, and another old path is free.
        let files = vec![
            moved("a.rs", "a.md"),
            added("a.rs"),
            moved("free.rs", "tests/b.rs"),
            deleted("gone.rs"),
        ];
        let pull = Pull::of(files, &Side::default(), &Side::default());
        let steps = pull.steps().unwrap();
        let holding = |at| steps.holding(&path(at)).map(|step| step.number().get());
        assert_eq!(holding("a.rs"), Some(1));
        assert_eq!(holding("gone.rs"), Some(1));
        assert_eq!(holding("tests/b.rs"), Some(2));
        assert_eq!(holding("a.md"), Some(3));
        assert_eq!(holding("free.rs"), None);
        assert_eq!(holding("other.rs"), None);
    }

    #[test]
    fn a_step_gives_what_is_stored_of_it() {
        let changes = vec![
            changed("a/z.rs", FileStatus::Modified, Content::Text, ALL),
            moved("old.rs", "z.rs"),
            changed("b.png", FileStatus::Modified, Content::Binary, &[]),
        ];
        // The Files of a Step stand by Package, and its contents by path.
        let packages = with(&[("a", "a")]);
        let tests = KindRules::new(vec![KindRule {
            pattern: Pattern::NameEnd(String::new()),
            kind: Kind::Tests,
        }]);
        let pull = Pull::of(changes, &packages, &packages);
        let steps = steps_of(&pull.base, &pull.head, &pull.diff, &tests).unwrap();
        let [step] = steps.as_slice() else {
            panic!("{steps:?}")
        };
        let order: Vec<_> = step
            .files()
            .iter()
            .map(|f| f.change().path().as_str())
            .collect();
        assert_eq!(order, ["b.png", "z.rs", "a/z.rs"]);

        let file = |at: &str, old: Option<&str>, hunks: &[(Ends, Ends)]| {
            let hunks = hunks.iter().copied().map(hunk).collect();
            StepFile::new(path(at), old.map(path), hunks).unwrap()
        };
        let expected = StepContents::new(vec![
            file("a/z.rs", None, ALL),
            file("b.png", None, &[]),
            file("z.rs", Some("old.rs"), &[TOP]),
        ]);
        assert_eq!(step.contents(), &expected.unwrap());
        // To read, the Hunks go down the File.
        let last = step.files().last().unwrap();
        assert_eq!(last.change().hunks(), [TOP, MIDDLE, LAST].map(hunk));
    }

    #[test]
    fn an_empty_diff_gives_no_steps_whatever_problems_it_has() {
        let nothing = Pull::of(vec![], &Side::default(), &Side::default());
        assert_eq!(nothing.steps(), Err(StepsError::EmptyChange));
        let problem = Problem {
            what: "the path is refused".to_owned(),
            place: "../a".to_owned(),
            count: std::num::NonZeroU32::MIN,
        };
        let ends = nothing.diff.pull_request().clone();
        let diff = Diff::new(ends, vec![], vec![problem]).unwrap();
        let pull = Pull { diff, ..nothing };
        assert_eq!(pull.steps(), Err(StepsError::EmptyChange));
    }

    #[test]
    fn a_wrong_snapshot_is_refused_and_before_an_empty_diff() {
        for files in [vec![modified("a.rs")], vec![]] {
            let pull = Pull::of(files, &Side::default(), &Side::default());
            let swapped = Pull {
                base: pull.head,
                head: pull.base,
                diff: pull.diff,
            };
            let expected = FunctionsError::OtherCommit {
                expected: commit('b'),
                found: commit('e'),
            };
            assert_eq!(swapped.steps(), Err(StepsError::Functions(expected)));
        }
    }

    #[test]
    fn a_file_that_its_snapshot_lacks_is_refused() {
        let nothing = || Pull::of(vec![], &Side::default(), &Side::default());
        let pull = || Pull::of(vec![modified("a.rs")], &Side::default(), &Side::default());
        let missing = || Err(FunctionsError::FileMissing(path("a.rs")).into());
        let base = nothing().base;
        assert_eq!(Pull { base, ..pull() }.steps(), missing());
        let head = nothing().head;
        assert_eq!(Pull { head, ..pull() }.steps(), missing());
    }
}

mod any_pull_request {
    use super::*;

    const FOLDERS: [&str; 5] = ["", "a/", "a/b/", "a-b/", "c/"];
    const NAMES: [&str; 5] = ["x.rs", "x_test.rs", "tests/x.md", "x.md", "x.png"];
    const PACKAGES: [&str; 4] = ["a", "a/b", "a-b", "c"];

    /// What happens to a File, which folder a renamed one comes from, and which Hunks it has.
    type What = (u8, usize, usize);

    /// The Files at these places, each with a Function over all its lines if it is text, and
    /// the Packages that each side has, with the name of that side.
    #[derive(Debug, Clone)]
    struct Drawn {
        files: Vec<FileChange>,
        base: Side,
        head: Side,
    }

    fn file(place: usize, (what, from, hunks): What) -> FileChange {
        let at = format!("{}{}", FOLDERS[place / 5], NAMES[place % 5]);
        let content = if at.ends_with(".png") {
            Content::Binary
        } else {
            Content::Text
        };
        let some: &[(Ends, Ends)] = [&[][..], &[TOP], &[MIDDLE], ALL][hunks];
        let (status, hunks) = match what {
            0 => (FileStatus::Added, &[(None, Some((1, 4)))][..]),
            1 => (FileStatus::Deleted, &[(Some((1, 4)), None)][..]),
            2 | 3 => (renamed(&format!("{}old{place}", FOLDERS[from])), some),
            _ => (FileStatus::Modified, some),
        };
        let hunks = if content == Content::Text { hunks } else { &[] };
        changed(&at, status, content, hunks)
    }

    fn drawn() -> impl Strategy<Value = Drawn> {
        let what = (0..7_u8, 0..FOLDERS.len(), 0..4_usize);
        let files = proptest::collection::btree_map(0..25_usize, what, 1..10);
        // Each Package: whether the base has it, whether the head does, and if it has a new name.
        let packages = proptest::array::uniform4((any::<bool>(), any::<bool>(), any::<bool>()));
        (files, packages).prop_map(|(files, packages)| {
            let files: Vec<_> = files.into_iter().map(|(at, what)| file(at, what)).collect();
            let (mut base, mut head) = (Side::default(), Side::default());
            for (folder, (in_base, in_head, is_renamed)) in PACKAGES.into_iter().zip(packages) {
                base.packages
                    .extend(in_base.then_some((folder, "old name")));
                let name = if is_renamed { "new name" } else { "old name" };
                head.packages.extend(in_head.then_some((folder, name)));
            }
            for file in files.iter().filter(|file| file.content() == Content::Text) {
                let (added, removed) = (file.added().get(), file.removed().get());
                let both = !matches!(file.status(), FileStatus::Added | FileStatus::Deleted);
                let old = if both { LINES } else { removed };
                let new = old + added - removed;
                for (side, at, lines) in [
                    (&mut base, file.base_path(), old),
                    (&mut head, Some(file.path()), new),
                ] {
                    if let (Some(at), Ok(last @ 1..)) = (at, u32::try_from(lines)) {
                        side.functions.push((at.to_string(), "f", 1, last));
                    }
                }
            }
            Drawn { files, base, head }
        })
    }

    /// The same Pull request, with every list in another order.
    fn shuffled(drawn: &Drawn, order: &[usize]) -> Drawn {
        fn mix<T: Clone>(list: &[T], order: &[usize]) -> Vec<T> {
            order
                .iter()
                .filter_map(|at| list.get(*at).cloned())
                .collect()
        }
        let side = |side: &Side| Side {
            packages: mix(&side.packages, order),
            functions: mix(&side.functions, order),
        };
        Drawn {
            files: mix(&drawn.files, order),
            base: side(&drawn.base),
            head: side(&drawn.head),
        }
    }

    /// The key a File's Step should have, and its Package's folder and name, worked out by
    /// looking at the text of its path.
    fn expected(file: &FileChange, drawn: &Drawn) -> (String, String, String) {
        let at = file.path().as_str();
        let own = match file.status() {
            FileStatus::Deleted => &drawn.base,
            _ => &drawn.head,
        };
        let holds = |folder: &&(&str, &str)| at.starts_with(&format!("{}/", folder.0));
        let deepest = own.packages.iter().filter(holds).max_by_key(|p| p.0.len());
        let (folder, name) = deepest.copied().unwrap_or(("", "(root)"));
        let in_head = drawn.head.packages.iter().find(|p| p.0 == folder);
        let name = in_head.map_or(name, |package| package.1);
        let key = if at.contains("tests/") || at.ends_with("_test.rs") {
            "tests".to_owned()
        } else if at.ends_with(".md") {
            "paper-trail".to_owned()
        } else {
            format!("code:{folder}")
        };
        (key, folder.to_owned(), name.to_owned())
    }

    /// Whether what stands in these places of a Step's Files goes up.
    fn is_in_order(step: &Step) -> bool {
        let place = |file: &ChangedFile| {
            let folder = file.package().root().to_string();
            (folder, file.change().path().to_string())
        };
        step.files()
            .is_sorted_by(|one, other| place(one) < place(other))
    }

    fn contents(steps: &Steps) -> Vec<StepContents> {
        steps
            .as_slice()
            .iter()
            .map(|step| step.contents().clone())
            .collect()
    }

    /// Takes each Hunk, and each File that has none, out of its Step, and then puts it into each
    /// other Step as well. Both have to be refused.
    fn each_part_missing_and_twice(
        diff: &Diff,
        whole: &[StepContents],
    ) -> Result<(), TestCaseError> {
        let rebuilt = |at: usize, files: Vec<StepFile>| {
            let mut steps = whole.to_vec();
            // A Step with no File can't be, so it goes with its last one.
            match StepContents::new(files) {
                Ok(step) => steps[at] = step,
                Err(_) => drop(steps.remove(at)),
            }
            steps
        };
        for (at, step) in whole.iter().enumerate() {
            for (place, file) in step.files().iter().enumerate() {
                let parts = file.hunks().iter().copied().map(Some);
                let itself = file.hunks().is_empty().then_some(None);
                for part in parts.chain(itself) {
                    let path = || file.path().clone();
                    let old = || file.old_path().cloned();

                    let mut left: Vec<_> = step.files().to_vec();
                    let rest = file
                        .hunks()
                        .iter()
                        .copied()
                        .filter(|hunk| Some(*hunk) != part);
                    let rest: Vec<_> = rest.collect();
                    if rest.is_empty() {
                        left.remove(place);
                    } else {
                        left[place] = StepFile::new(path(), old(), rest).unwrap();
                    }
                    let refused = Err(match part {
                        Some(hunk) => StepsError::HunkNotCovered { path: path(), hunk },
                        None => StepsError::FileNotCovered(path()),
                    });
                    prop_assert_eq!(refuse_unless_whole(diff, &rebuilt(at, left)), refused);

                    for other in (0..whole.len()).filter(|other| *other != at) {
                        let mut more = whole[other].files().to_vec();
                        let hunks = part.into_iter().collect();
                        more.push(StepFile::new(path(), old(), hunks).unwrap());
                        let refused = Err(match part {
                            Some(hunk) => StepsError::HunkRepeated { path: path(), hunk },
                            None => StepsError::FileRepeated(path()),
                        });
                        prop_assert_eq!(refuse_unless_whole(diff, &rebuilt(other, more)), refused);
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn everything_is_in_exactly_one_step_in_any_order_it_comes_in() {
        let seen = RefCell::new(BTreeSet::new());
        let check = |(drawn, order): (Drawn, Vec<usize>)| {
            let pull = Pull::of(drawn.files.clone(), &drawn.base, &drawn.head);
            let steps = pull.steps().unwrap();
            let functions = function_changes(&pull.base, &pull.head, &pull.diff).unwrap();

            for file in &drawn.files {
                let all = steps.as_slice().iter();
                let holding = all.flat_map(|step| step.files().iter().map(move |f| (step, f)));
                let holding: Vec<_> = holding
                    .filter(|(_, held)| held.change().path() == file.path())
                    .collect();
                let [(step, held)] = holding[..] else {
                    return Err(TestCaseError::fail("a File is not in exactly one Step"));
                };
                prop_assert_eq!(held.change(), file);
                prop_assert_eq!(steps.holding(file.path()), Some(step));
                let of_file = functions.iter().find(|f| f.path() == file.path());
                prop_assert_eq!(Some(held.functions()), of_file);

                let (key, folder, name) = expected(file, &drawn);
                prop_assert_eq!(step.key().to_string(), key);
                prop_assert_eq!(held.package().root().to_string(), folder);
                prop_assert_eq!(held.package().name(), &name);
                let is_code = step.key().kind() == Kind::Code;
                prop_assert_eq!(step.package(), is_code.then_some(held.package()));

                let status = format!("{:?}", file.status());
                let status = status.split(' ').next().unwrap().to_owned();
                seen.borrow_mut().insert(status);
                seen.borrow_mut().insert(format!("{:?}", step.key().kind()));
            }

            let numbers: Vec<_> = steps.as_slice().iter().map(|s| s.number().get()).collect();
            let count = u32::try_from(numbers.len()).unwrap();
            prop_assert_eq!(numbers, (1..=count).collect::<Vec<_>>());
            prop_assert!(
                steps
                    .as_slice()
                    .is_sorted_by(|one, other| one.key() < other.key())
            );
            prop_assert!(steps.as_slice().iter().all(is_in_order));
            if count > 3 {
                seen.borrow_mut().insert("two Packages or more".to_owned());
            }

            each_part_missing_and_twice(&pull.diff, &contents(&steps))?;

            let mixed = shuffled(&drawn, &order);
            let again = Pull::of(mixed.files, &mixed.base, &mixed.head);
            prop_assert_eq!(again.steps().unwrap(), steps);
            Ok(())
        };
        let config = ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::default()
        };
        // Longer than any list that is mixed.
        let order = Just((0..25).collect::<Vec<usize>>()).prop_shuffle();
        TestRunner::new(config)
            .run(&(drawn(), order), check)
            .unwrap();
        // If the generator made none of these, the test would say nothing about them.
        let all = [
            "Added",
            "Code",
            "Deleted",
            "Modified",
            "PaperTrail",
            "Renamed",
            "Tests",
            "two Packages or more",
        ];
        assert_eq!(seen.into_inner(), all.map(str::to_owned).into());
    }
}
