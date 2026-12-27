//! What a Commit is opened as, what it takes, and what is said when it can't be opened.
//!
//! Every total and name is written here, and not in the fixture.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, Once};

use core_rules::map::{BlockState, PackageState, PlateName, Scene};
use core_rules::model::{
    CommitId, DiffGaps, FunctionEdit, Hunk, Indexer, IndexerTag, Kind, LineRange, ParsedFile,
    RepoPath,
};
use core_rules::steps::Step;
use core_rules::world::{Changed, Presence};
use git::commits::{CommitError, Heading};
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use git::repo::{ByteCount, RepoError};
use index::functions::rust::RustIndexer;
use service::fixtures::{PullRequestFixture, files_of_base, files_of_head};
use service::open::{
    OpenError, OpenWarning, OpenedPullRequest, Summary, Totals, open_pull_request,
    open_pull_request_with,
};
use service::snapshot::Limits;
use store::state::{State, StateError};

/// A folder of the test's own for the files of the store, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-o{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return Self(path);
                }
            }
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn open(repository: &Fixture, head: &CommitId) -> Result<OpenedPullRequest, OpenError> {
    open_pull_request(repository.folder(), head, &Folder::new().0)
}

/// A base with these Files and a head with those, opened.
fn open_two(base: &[FixtureFile], head: &[FixtureFile]) -> OpenedPullRequest {
    let (repository, head) = two(base, head);
    open(&repository, &head).unwrap()
}

fn two(base: &[FixtureFile], head: &[FixtureFile]) -> (Fixture, CommitId) {
    let mut repository = Fixture::new().unwrap();
    let base = repository.commit(&[], "base", base).unwrap();
    let head = repository.commit(&[&base], "head", head).unwrap();
    (repository, head)
}

/// The slots that are stored, by the id of the Package or the group.
fn slots(folder: &Folder) -> Vec<(String, u32)> {
    let state = State::open(&folder.0, Path::new("the checkout"))
        .unwrap()
        .state;
    let slots = state.slots().unwrap();
    slots
        .entries()
        .map(|entry| (entry.child.to_string(), entry.slot.get()))
        .collect()
}

/// Files, lines added, lines removed.
fn numbers(totals: Totals) -> [u64; 3] {
    let Totals {
        files,
        added,
        removed,
    } = totals;
    [files.get(), added.get(), removed.get()]
}

/// Of code, tests and the paper trail.
fn all_numbers(summary: &Summary) -> [[u64; 3]; 3] {
    [summary.code, summary.tests, summary.paper_trail].map(numbers)
}

fn problems(problems: &[core_rules::model::Problem]) -> Vec<String> {
    let problems = problems.iter();
    problems
        .map(|problem| format!("{}: {} ({})", problem.place, problem.what, problem.count))
        .collect()
}

fn files(step: &Step) -> Vec<&str> {
    let files = step.files().iter();
    files.map(|file| file.change().path().as_str()).collect()
}

/// `name edit +added -removed` of each Function change.
fn functions(step: &Step) -> Vec<String> {
    let files = step.files().iter();
    files
        .flat_map(|file| file.functions().changes())
        .map(|change| {
            let (added, removed) = (change.added().get(), change.removed().get());
            format!(
                "{} {:?} +{added} -{removed}",
                change.id().name,
                change.edit()
            )
        })
        .collect()
}

mod security {
    use super::*;

    #[test]
    fn given_a_repository_when_it_is_opened_or_cant_be_then_nothing_in_its_folder_has_changed() {
        let fixture = PullRequestFixture::new().unwrap();
        let before = fixture.repository.contents().unwrap();
        open(&fixture.repository, &fixture.head).unwrap();
        assert!(fixture.repository.contents().unwrap() == before);
        open(&fixture.repository, &fixture.base).unwrap_err();
        assert!(fixture.repository.contents().unwrap() == before);
    }

    #[test]
    fn given_words_of_a_repository_then_no_log_line_holds_them_and_each_is_one_line() {
        listen();
        let mut repository = Fixture::new().unwrap();
        let of = |text: &str| FixtureFile::file("a\nb.rs", format!("fn f() {{}} // {text}\n"));
        let base = repository.commit(&[], "secretbase", &[of("secretold")]);
        let base = base.unwrap();
        let message = "secrettitle\n\nIntent\nsecretintent\n";
        let head = repository
            .commit(&[&base], message, &[of("secretnew")])
            .unwrap();
        let same = repository.commit(&[&head], message, &[of("secretnew")]);
        let same = same.unwrap();

        open(&repository, &head).unwrap();
        open(&repository, &base).unwrap_err();
        open(&repository, &same).unwrap_err();
        // Its error names the folder.
        let nowhere = repository.folder().join("no\nwhere");
        open_pull_request(&nowhere, &head, &Folder::new().0).unwrap_err();

        assert_eq!(lines_about(&head).len(), 4);
        assert_eq!(lines_about(&base).len(), 1);
        assert_eq!(lines_about(&same).len(), 3);
        let all = LINES.0.lock().unwrap();
        for line in all.iter() {
            assert!(!line.contains("secret") && !line.contains('\n'), "{line}");
        }
    }
}

mod answer {
    use super::*;

    #[test]
    fn the_summary_gives_the_two_commits_the_title_the_number_and_the_sections() {
        let fixture = PullRequestFixture::new().unwrap();
        let summary = open(&fixture.repository, &fixture.head).unwrap().summary;
        assert_eq!(summary.id.base, fixture.base);
        assert_eq!(summary.id.head, fixture.head);
        let message = &summary.message;
        assert_eq!(message.title.as_str(), "Charge for a started week");
        assert_eq!(message.number.map(|number| number.get()), Some(12));
        let sections = message.sections.iter();
        let sections: Vec<_> = sections.map(|s| (s.heading(), s.text())).collect();
        let what_changed = "\
- The fee counts a week as soon as it starts.
- The library says how many books are allowed.

";
        assert_eq!(
            sections,
            [
                (
                    Some(Heading::Intent),
                    "A book that is late costs something from the first day on.\n\n"
                ),
                (Some(Heading::WhatChanged), what_changed),
                (
                    Some(Heading::Why),
                    "A fee that starts after a week reminds nobody.\n\n"
                ),
                (Some(Heading::Tests), "A day, a week and a day more.\n"),
            ]
        );
    }

    #[test]
    fn the_summary_gives_files_and_lines_for_each_kind_and_no_problem() {
        let fixture = PullRequestFixture::new().unwrap();
        let summary = open(&fixture.repository, &fixture.head).unwrap().summary;
        assert_eq!(all_numbers(&summary), [[1, 3, 6], [5, 17, 6], [4, 9, 3]]);
        assert_eq!(problems(&summary.problems), [""; 0]);
    }

    /// The Kinds with no File are there too, and a File with no lines counts.
    #[test]
    fn a_kind_without_files_has_zeros_and_a_binary_file_has_no_lines() {
        let note = [FixtureFile::file("note.md", "one\ntwo\n")];
        let opened = open_two(&[], &note);
        assert_eq!(
            all_numbers(&opened.summary),
            [[0, 0, 0], [0, 0, 0], [1, 2, 0]]
        );
        let image = FixtureFile::file("a.png", b"\x89PNG\n\0\n");
        let opened = open_two(&note, &[image]);
        assert_eq!(
            all_numbers(&opened.summary),
            [[1, 0, 0], [0, 0, 0], [1, 0, 2]]
        );
    }

    /// From code to tests. Its texts are alike enough to be one File.
    #[test]
    fn a_renamed_file_counts_once_and_under_the_kind_of_its_new_path() {
        let text = |last: &str| format!("{}{last}\n", "the same line\n".repeat(9));
        let base = [FixtureFile::file("src/a.rs", text("one"))];
        let head = [FixtureFile::file("tests/a.rs", text("two\nthree"))];
        let summary = open_two(&base, &head).summary;
        assert_eq!(all_numbers(&summary), [[0, 0, 0], [1, 2, 1], [0, 0, 0]]);
    }

    #[test]
    fn three_steps_come_back_and_step_1_has_exactly_the_hunks_of_the_code_file() {
        let fixture = PullRequestFixture::new().unwrap();
        let opened = open(&fixture.repository, &fixture.head).unwrap();
        let [code, tests, paper_trail] = opened.steps.as_slice() else {
            unreachable!("{:?}", opened.steps);
        };
        assert_eq!(files(code), ["crates/lending/src/loans.rs"]);
        let lines = |first: u32, last: u32| Some(LineRange::new(first, last).unwrap());
        let hunks = [
            Hunk::new(lines(15, 15), lines(15, 16)).unwrap(),
            Hunk::new(lines(23, 27), lines(24, 24)).unwrap(),
        ];
        assert_eq!(code.files()[0].change().hunks(), hunks);
        assert_eq!(code.package().unwrap().name(), "lending");
        assert_eq!(
            files(tests),
            [
                "crates/lending/tests/loans_behaviour.rs",
                "crates/lending-wasm/tests/entry_points.rs",
                "web/packages/lending/test/acceptance.test.ts",
                "web/packages/lending/test/policy.test.ts",
                "web/packages/lending/test/security.test.ts",
            ]
        );
        assert_eq!(
            files(paper_trail),
            [
                "GLOSSARY.md",
                "docs/follow-ups/late-fee.md",
                "docs/notes/started-weeks.md",
                "docs/risks.md",
            ]
        );
    }

    #[test]
    fn step_1_has_one_body_and_one_doc_only_and_step_2_one_body_three_added_and_two_removed() {
        let fixture = PullRequestFixture::new().unwrap();
        let opened = open(&fixture.repository, &fixture.head).unwrap();
        let steps = opened.steps.as_slice();
        assert_eq!(
            functions(&steps[0]),
            ["Loans::may_borrow DocOnly +2 -1", "fee Body +1 -5"]
        );
        assert_eq!(
            functions(&steps[1]),
            [
                "a_book_that_is_a_day_late_costs_nothing Removed +0 -1",
                "a_book_that_is_on_time_costs_nothing Added +1 -0",
                "a_book_that_is_a_week_late_has_a_fee Removed +0 -1",
                "a_book_that_is_late_costs_by_the_week Added +1 -0",
                "a_week_that_has_started_counts_in_full Added +5 -0",
                "the_page_gets_the_fee_in_cents Body +2 -1",
            ]
        );
        assert_eq!(functions(&steps[2]), [""; 0]);
    }

    #[test]
    fn both_snapshots_come_with_it_the_base_as_base() {
        let fixture = PullRequestFixture::new().unwrap();
        let opened = open(&fixture.repository, &fixture.head).unwrap();
        assert_eq!(opened.base.commit(), &fixture.base);
        assert_eq!(opened.head.commit(), &fixture.head);
        let counts = [&opened.base, &opened.head].map(|snapshot| snapshot.files().len());
        assert_eq!(counts, [files_of_base().len(), files_of_head().len()]);
        assert_eq!(counts, [20, 21]);
    }

    /// The first is in both Commits, and the second has more of the same in the head.
    #[test]
    fn a_problem_that_both_commits_have_alike_is_told_once() {
        let broken = |path: &str, times| FixtureFile::file(path, "fn f() {}\n)\n".repeat(times));
        let base = [broken("same.rs", 1), broken("worse.rs", 1)];
        let head = [broken("same.rs", 1), broken("worse.rs", 2)];
        let summary = open_two(&base, &head).summary;
        assert_eq!(
            problems(&summary.problems),
            [
                "same.rs: places in it could not be parsed (1)",
                "worse.rs: places in it could not be parsed (1)",
                "worse.rs: places in it could not be parsed (2)",
            ]
        );
    }

    /// What may be missing from the Diff is told apart from what only the map lacks: in the head
    /// are a place that can't be parsed and a manifest that isn't understood.
    #[test]
    fn a_summary_says_what_may_be_missing_from_the_diff() {
        // No link is moved. With 1,000 on one side and 1,001 on the other there are too many pairs
        // to look at.
        for (refused_changed, renames_cut_short) in
            [(false, false), (true, false), (false, true), (true, true)]
        {
            let mut repository = Fixture::new().unwrap();
            let blob = |text: &str| {
                repository
                    .object(ObjectKind::Blob, text.as_bytes())
                    .unwrap()
            };
            let count = if renames_cut_short { 1_001 } else { 1 };
            let links = |side: &str| -> Vec<_> {
                let names = (0..count).map(|at| format!("{side}{at:04}"));
                names.map(|name| (blob(&name), name)).collect()
            };
            let sides = [links("old"), links("new")];
            let refused = [
                blob("1\n"),
                blob(if refused_changed { "2\n" } else { "1\n" }),
            ];
            let broken = [
                ("Cargo.toml", blob("[workspace\n")),
                ("a.rs", blob("fn f() {}\n)\n")),
            ];
            let trees = [0, 1].map(|side| {
                let links = sides[side].iter();
                let mut entries: Vec<_> = links
                    .map(|(blob, name)| ("120000", name.as_bytes(), blob))
                    .collect();
                entries.push(("100644", b"odd/", &refused[side]));
                let broken = broken.iter().take(side * 2);
                entries.extend(broken.map(|(name, blob)| ("100644", name.as_bytes(), blob)));
                repository.tree(&entries).unwrap()
            });
            let base = repository.commit_of(&trees[0], &[], "base").unwrap();
            let head = repository.commit_of(&trees[1], &[&base], "head").unwrap();
            let opened = open(&repository, &head).unwrap();
            let gaps = DiffGaps {
                refused_changed,
                renames_cut_short,
            };
            assert_eq!(opened.summary.gaps, gaps);
            let problems = 3 + usize::from(renames_cut_short);
            assert_eq!(opened.summary.problems.len(), problems);
        }
    }

    /// In the base alone, in the head alone, in both, and moved with one of each.
    #[test]
    fn a_file_of_the_diff_is_read_in_part_if_one_of_its_sides_was() {
        let long = "// The same in both, so that a moved File is seen as one.\n".repeat(9);
        let sound = |path, own: &str| FixtureFile::file(path, format!("fn {own}() {{}}\n{long}"));
        let broken =
            |path, own: &str| FixtureFile::file(path, format!("fn {own}() {{}}\n)\n{long}"));
        let base = [
            broken("base.rs", "a"),
            broken("both.rs", "b"),
            broken("gone.rs", "gone"),
            sound("head.rs", "c"),
            broken("moved-1.rs", "d"),
            sound("moved-2.rs", "e"),
            sound("sound.rs", "f"),
            broken("untouched.rs", "g"),
        ];
        let head = [
            sound("base.rs", "a2"),
            broken("both.rs", "b2"),
            broken("head.rs", "c2"),
            sound("moved-to-1.rs", "d"),
            broken("moved-to-2.rs", "e"),
            FixtureFile::file("new.rs", "fn new() {}\n)\n"),
            sound("sound.rs", "f2"),
            broken("untouched.rs", "g"),
        ];
        let (repository, head) = two(&base, &head);
        let folder = Folder::new();
        for _ in 0..2 {
            let opened = open_pull_request(repository.folder(), &head, &folder.0).unwrap();
            let steps = opened.steps.as_slice().iter();
            let all: Vec<_> = steps.flat_map(files).collect();
            assert_eq!(all.len(), 8, "{all:?}");
            let expected = [
                "base.rs",
                "both.rs",
                "gone.rs",
                "head.rs",
                "moved-to-1.rs",
                "moved-to-2.rs",
                "new.rs",
            ];
            let given = opened.read_in_part.iter().map(RepoPath::as_str);
            assert_eq!(given.collect::<Vec<_>>(), expected);
        }
    }

    #[test]
    fn given_no_cache_then_the_answer_is_complete_and_has_one_problem() {
        let fixture = PullRequestFixture::new().unwrap();
        let folder = Folder::new();
        let nowhere = folder.0.join("nowhere");
        let given = open_pull_request(fixture.repository.folder(), &fixture.head, &nowhere);
        let given = given.unwrap();
        let usual = open(&fixture.repository, &fixture.head).unwrap();
        assert_eq!(given.steps, usual.steps);
        let [problem] = given.summary.problems.as_slice() else {
            unreachable!("{:?}", given.summary.problems);
        };
        assert_eq!(problem.place, nowhere.display().to_string());
    }
}

mod run {
    use super::*;

    #[test]
    fn opening_the_same_pull_request_again_parses_nothing_and_gives_the_same() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let open = || open_pull_request(fixture.repository.folder(), &fixture.head, &folder.0);
        let (first, second) = (open().unwrap(), open().unwrap());
        // Of the base the 10 Rust and TypeScript Files, and of the head the 6 that changed.
        let parsed = |opened: &OpenedPullRequest| {
            let index = opened.run.index;
            [index.base.parsed.get(), index.head.parsed.get()]
        };
        assert_eq!(parsed(&first), [10, 6]);
        assert_eq!(parsed(&second), [0, 0]);
        assert_eq!(second.summary, first.summary);
        assert_eq!(second.steps, first.steps);
        assert_eq!(second.base, first.base);
        assert_eq!(second.head, first.head);
        assert_eq!(second.scene, first.scene);
        assert_eq!(second.world, first.world);
    }

    /// Of the base 20 contents come from the cache, and of the head 21.
    #[test]
    fn the_line_of_a_second_opening_counts_what_came_from_the_cache_for_both_commits() {
        listen();
        let (mut fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let head = fixture
            .repository
            .commit(&[&fixture.base], "twice", &files_of_head());
        let head = head.unwrap();
        for _ in 0..2 {
            open_pull_request(fixture.repository.folder(), &head, &folder.0).unwrap();
        }
        let line = &lines_about(&head)[4];
        assert!(
            line.contains(" stage=index ") && line.ends_with(" parsed=0 cached=41"),
            "{line}"
        );
    }

    #[test]
    fn each_stage_writes_one_line_with_the_numbers_that_come_back() {
        listen();
        let mut fixture = PullRequestFixture::new().unwrap();
        // A Commit of its own, which no other test names.
        let head = fixture
            .repository
            .commit(&[&fixture.base], "for the log", &files_of_head());
        let head = head.unwrap();
        let run = open(&fixture.repository, &head).unwrap().run;
        let (git, index, core) = (run.git, run.index, run.core);
        assert_eq!((git.files.get(), git.hunks), (10, 13));
        assert_eq!((core.steps, core.functions), (3, 8));
        assert_eq!(index.base.files.get(), 20);
        let ms = [git.duration, index.duration, core.duration].map(|time| time.as_millis());
        assert!(index.duration >= index.base.duration + index.head.duration);
        assert!(!git.duration.is_zero() && !core.duration.is_zero());
        let line = |stage, ms, counts| {
            format!("INFO opening a Pull request commit={head} stage={stage} ms={ms} {counts}")
        };
        assert_eq!(
            lines_about(&head),
            [
                line("git", ms[0], "files=10 hunks=13"),
                line("index", ms[1], "parsed=16 cached=11"),
                line("core", ms[2], "steps=3 functions=8 blocks=23"),
            ]
        );
    }
}

mod errors {
    use super::*;

    #[test]
    fn a_folder_that_is_no_checkout_is_not_a_repository() {
        let folder = Folder::new();
        let commit = CommitId::new(&"1".repeat(40)).unwrap();
        let error = open_pull_request(&folder.0, &commit, &folder.0).unwrap_err();
        let expected = RepoError::NotARepository(folder.0.clone());
        assert_eq!(error, OpenError::Repo(expected));
    }

    #[test]
    fn a_commit_that_isnt_there_is_unknown() {
        let fixture = PullRequestFixture::new().unwrap();
        let commit = CommitId::new(&"1".repeat(40)).unwrap();
        let expected = RepoError::UnknownCommit(commit.to_string());
        let error = open(&fixture.repository, &commit).unwrap_err();
        assert_eq!(error, OpenError::Repo(expected));
    }

    #[test]
    fn the_first_commit_has_no_parent() {
        let fixture = PullRequestFixture::new().unwrap();
        let error = open(&fixture.repository, &fixture.base).unwrap_err();
        let words = format!(
            "the Commit {} has no parent to compare it with",
            fixture.base
        );
        assert_eq!(error.to_string(), words);
        assert_eq!(error, OpenError::NoParent(fixture.base));
    }

    #[test]
    fn a_commit_that_is_too_large_is_an_error_of_its_own() {
        let mut fixture = PullRequestFixture::new().unwrap();
        let message = "x".repeat(2_000_001);
        let head = fixture
            .repository
            .commit(&[&fixture.base], message, &files_of_head())
            .unwrap();
        let error = open(&fixture.repository, &head).unwrap_err();
        assert_eq!(error, OpenError::Commit(CommitError::TooManyBytes));
    }

    /// As in a shallow clone. The message is there, and what it is compared with is not.
    #[test]
    fn a_base_a_changed_file_and_an_unchanged_one_that_are_not_there_are_missing_objects() {
        let blob = |fixture: &PullRequestFixture, text: &str| {
            fixture.repository.object(ObjectKind::Blob, text.as_bytes())
        };
        let base = |fixture: &PullRequestFixture| ObjectId::from(&fixture.base);
        let head_file = |fixture: &PullRequestFixture| {
            blob(fixture, "# The fee starts too late\n\nStatus: done\n").unwrap()
        };
        let same_file = |fixture: &PullRequestFixture| {
            blob(fixture, "[package]\nname = \"catalog\"\n").unwrap()
        };
        listen();
        for (gone, stage) in [
            (&base as &dyn Fn(&PullRequestFixture) -> ObjectId, "git"),
            (&head_file, "git"),
            (&same_file, "index"),
        ] {
            let fixture = PullRequestFixture::new().unwrap();
            let id = gone(&fixture);
            fixture.repository.raw("shallow", b"").unwrap();
            fixture.repository.remove(&id).unwrap();
            let error = open(&fixture.repository, &fixture.head).unwrap_err();
            let expected = RepoError::MissingObject(id.to_string());
            assert_eq!(error, OpenError::Repo(expected.clone()));
            let last = warnings_about(&id);
            assert_eq!(last.len(), 1);
            let start = format!(
                "WARN a Pull request can't be opened commit={} stage={stage} ms=",
                fixture.head
            );
            assert!(last[0].starts_with(&start), "{}", last[0]);
            // The index stage has made the cache's file by then, which takes its time.
            assert!(stage != "index" || !last[0].contains(" ms=0 "));
            assert!(last[0].ends_with(&format!(" reason={:?}", expected.to_string())));
        }
    }

    /// The base alone has an entry that is refused. That it went away could be what changed.
    #[test]
    fn a_commit_that_changes_nothing_is_an_empty_change_with_the_problems_of_both() {
        listen();
        let mut repository = Fixture::new().unwrap();
        let blob = repository.object(ObjectKind::Blob, b"fn f() {}\n)\n");
        let blob = blob.unwrap();
        let file = ("100644", &b"a.rs"[..], &blob);
        let odd = repository.tree(&[("100644", b"..", &blob), file]);
        let base = repository.commit_of(&odd.unwrap(), &[], "base").unwrap();
        let tree = repository.tree(&[file]).unwrap();
        let head = repository.commit_of(&tree, &[&base], "head").unwrap();
        let error = open(&repository, &head).unwrap_err();
        let OpenError::EmptyChange { problems: given } = error else {
            unreachable!("{error:?}");
        };
        assert_eq!(
            problems(&given),
            [
                "..: left out: it is not one path inside the Repository (1)",
                "a.rs: places in it could not be parsed (1)",
            ]
        );
        let lines = lines_about(&head);
        assert_eq!(lines.len(), 3);
        assert!(lines[2].starts_with("WARN "));
        assert!(lines[2].contains(" stage=core "), "{}", lines[2]);
        let reason = " reason=\"nothing changed that can be shown\"";
        assert!(lines[2].ends_with(reason), "{}", lines[2]);
    }

    #[test]
    fn a_commit_that_changes_nothing_and_has_no_problem_is_an_empty_change() {
        let (repository, head) = two(&files_of_base(), &files_of_base());
        let problems = vec![];
        let error = open(&repository, &head).unwrap_err();
        assert_eq!(error, OpenError::EmptyChange { problems });
    }

    #[test]
    fn after_each_error_the_slots_are_as_they_were() {
        let (mut fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let checkout = fixture.repository.folder().to_owned();
        open_pull_request(&checkout, &fixture.head, &folder.0).unwrap();
        let before = slots(&folder);
        // Five Packages and three groups.
        assert_eq!(before.len(), 8);

        // Each of these has a Package and a group that no slot is for.
        let package = |name: &str| {
            FixtureFile::file(
                &format!("crates/{name}/Cargo.toml"),
                "[package]\nname = \"x-core\"\n",
            )
        };
        let with = |name: &str| [files_of_head(), vec![package(name)]].concat();
        let repository = &mut fixture.repository;
        let first = repository.commit(&[], "no parent", &with("a")).unwrap();
        let empty = repository.commit(&[&first], "empty", &with("a")).unwrap();
        let only_here = FixtureFile::file("crates/b/only-here.txt", "only here\n");
        let with_one_more = [with("b"), vec![only_here]].concat();
        let lacks = repository
            .commit(&[&first], "lacks", &with_one_more)
            .unwrap();
        let blob = repository.object(ObjectKind::Blob, b"only here\n").unwrap();
        repository.remove(&blob).unwrap();
        let unknown = CommitId::new(&"1".repeat(40)).unwrap();
        let gives = |checkout: &Path, head: &CommitId, expected: OpenError| {
            let error = open_pull_request(checkout, head, &folder.0).unwrap_err();
            assert_eq!(error, expected);
            assert_eq!(slots(&folder), before);
        };
        gives(&checkout, &first, OpenError::NoParent(first.clone()));
        let problems = vec![];
        gives(&checkout, &empty, OpenError::EmptyChange { problems });
        let missing = RepoError::MissingObject(blob.to_string());
        gives(&checkout, &lacks, OpenError::Repo(missing));
        let not_known = RepoError::UnknownCommit(unknown.to_string());
        gives(&checkout, &unknown, OpenError::Repo(not_known));
        let no_checkout = RepoError::NotARepository(folder.0.clone());
        gives(&folder.0, &empty, OpenError::Repo(no_checkout));
        // The Commits do have both to give a slot to.
        let later = [with("a"), vec![FixtureFile::file("new.md", "new\n")]].concat();
        let later = fixture.repository.commit(&[&empty], "later", &later);
        open_pull_request(&checkout, &later.unwrap(), &folder.0).unwrap();
        assert_eq!(slots(&folder).len(), 10);
    }
}

mod map {
    use super::*;

    /// The Blocks of a Plate, by id, with what a function says of each.
    fn blocks(scene: &Scene, plate: PlateName) -> Vec<(String, BlockState)> {
        let blocks = scene.blocks.iter().filter(|block| block.plate == plate);
        blocks.map(|b| (b.id.to_string(), b.state)).collect()
    }

    /// Where each Package stands.
    fn places(scene: &Scene) -> BTreeMap<String, (f64, f64)> {
        let blocks = scene.blocks.iter();
        let packages = blocks.filter(|block| block.plate == PlateName::Packages);
        packages.map(|b| (b.id.to_string(), (b.x, b.y))).collect()
    }

    #[test]
    fn the_scene_has_eight_functions_ten_files_and_four_of_five_packages_changed() {
        let fixture = PullRequestFixture::new().unwrap();
        let opened = open(&fixture.repository, &fixture.head).unwrap();
        let scene = &opened.scene;
        let edits = blocks(scene, PlateName::Functions).into_iter();
        let edits: Vec<_> = edits
            .map(|(id, state)| match state {
                BlockState::Function { edit, is_test } => (id, edit, is_test),
                other => unreachable!("{other:?}"),
            })
            .collect();
        let count = |wanted| edits.iter().filter(|(_, edit, _)| *edit == wanted).count();
        assert_eq!(edits.len(), 8);
        assert_eq!(count(FunctionEdit::Body), 2);
        assert_eq!(count(FunctionEdit::DocOnly), 1);
        assert_eq!(count(FunctionEdit::Added), 3);
        assert_eq!(count(FunctionEdit::Removed), 2);
        assert_eq!(edits.iter().filter(|(.., is_test)| *is_test).count(), 6);
        assert_eq!(
            edits[0],
            (
                "function:crates/lending/src/loans.rs//Loans::may_borrow".to_owned(),
                FunctionEdit::DocOnly,
                false
            )
        );
        assert_eq!(blocks(scene, PlateName::Files).len(), 10);
        let packages = blocks(scene, PlateName::Packages).into_iter();
        let packages: Vec<_> = packages
            .map(|(id, state)| match state {
                BlockState::Package(PackageState::Changed(kinds)) => (id, Some(kinds.first())),
                BlockState::Package(PackageState::Untouched) => (id, None),
                other => unreachable!("{other:?}"),
            })
            .collect();
        assert_eq!(
            packages,
            [
                ("package:".to_owned(), Some(Kind::PaperTrail)),
                ("package:crates/catalog".to_owned(), None),
                ("package:crates/lending".to_owned(), Some(Kind::Code)),
                ("package:crates/lending-wasm".to_owned(), Some(Kind::Tests)),
                ("package:web/packages/lending".to_owned(), Some(Kind::Tests)),
            ]
        );
        assert_eq!(opened.run.core.blocks, 23);
        assert_eq!(opened.warnings, []);
    }

    /// By id it would stand right after the root.
    #[test]
    fn a_package_first_seen_later_takes_a_free_slot_and_the_others_stay() {
        let (mut fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let archive = "[package]\nname = \"archive\"\n";
        let archive = FixtureFile::file("crates/archive/Cargo.toml", archive);
        let files = [files_of_head(), vec![archive]].concat();
        let later = fixture.repository.commit(&[&fixture.head], "later", &files);
        let later = later.unwrap();
        let open = |head| open_pull_request(fixture.repository.folder(), head, &folder.0).unwrap();

        let first = places(&open(&fixture.head).scene);
        assert_eq!(slots(&folder).len(), 8);
        let mut second = places(&open(&later).scene);
        assert!(second.remove("package:crates/archive").is_some());
        assert_eq!(second, first);
        let stored = slots(&folder);
        assert_eq!(stored.len(), 9);
        assert!(stored.contains(&("package:crates/archive".to_owned(), 5)));

        // Without the stored slots they would have moved.
        let anew = open_pull_request(fixture.repository.folder(), &later, &Folder::new().0);
        assert_ne!(
            places(&anew.unwrap().scene)["package:crates/catalog"],
            first["package:crates/catalog"]
        );
    }

    #[test]
    fn given_a_damaged_state_file_then_each_opening_warns_of_it_until_it_is_moved_away() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let usual = open(&fixture.repository, &fixture.head).unwrap();
        fs::write(folder.0.join("state.sqlite"), "no database").unwrap();
        let open =
            || open_pull_request(fixture.repository.folder(), &fixture.head, &folder.0).unwrap();
        // The store gives its real path. On macOS a temporary folder is behind a link.
        let aside = folder
            .0
            .canonicalize()
            .unwrap()
            .join("state.damaged-1.sqlite");
        for _ in 0..2 {
            let given = open();
            assert_eq!(given.warnings, [OpenWarning::StateSetAside(aside.clone())]);
            assert_eq!(given.summary, usual.summary);
            assert_eq!(given.steps, usual.steps);
            assert_eq!(given.scene, usual.scene);
            assert_eq!(given.world, usual.world);
        }
        assert_eq!(fs::read(&aside).unwrap(), b"no database");
        assert_eq!(slots(&folder).len(), 8);

        fs::write(folder.0.join("state.sqlite"), "nor this").unwrap();
        let second = aside.with_file_name("state.damaged-2.sqlite");
        let both = [aside.clone(), second.clone()].map(OpenWarning::StateSetAside);
        assert_eq!(open().warnings, both);
        fs::remove_file(&aside).unwrap();
        fs::remove_file(&second).unwrap();
        assert_eq!(open().warnings, []);
    }

    #[test]
    fn given_a_state_file_of_a_newer_orrery_then_the_answer_is_complete_and_the_file_as_it_was() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let open =
            || open_pull_request(fixture.repository.folder(), &fixture.head, &folder.0).unwrap();
        let usual = open();
        let file = folder.0.canonicalize().unwrap().join("state.sqlite");
        let mut bytes = fs::read(&file).unwrap();
        // Where SQLite keeps the version that its user gives.
        bytes[60..64].copy_from_slice(&99_u32.to_be_bytes());
        fs::write(&file, &bytes).unwrap();
        let given = open();
        let newer = StateError::NewerSchema {
            file: file.clone(),
            version: 99,
        };
        assert_eq!(given.warnings, [OpenWarning::StateUnusable(newer)]);
        assert_eq!(given.scene, usual.scene);
        assert_eq!(given.world, usual.world);
        assert_eq!(given.steps, usual.steps);
        assert!(fs::read(&file).unwrap() == bytes);
    }

    #[test]
    fn given_no_state_file_that_can_be_used_then_the_answer_is_complete_and_one_line_says_why() {
        listen();
        let mut fixture = PullRequestFixture::new().unwrap();
        let head = fixture
            .repository
            .commit(&[&fixture.base], "no state", &files_of_head());
        let head = head.unwrap();
        let usual = open(&fixture.repository, &head).unwrap();
        assert_eq!(lines_about(&head).len(), 3);
        let folder = Folder::new();
        let nowhere = folder.0.join("nowhere");
        let given = open_pull_request(fixture.repository.folder(), &head, &nowhere).unwrap();
        assert_eq!(given.scene, usual.scene);
        assert_eq!(given.world, usual.world);
        assert_eq!(given.steps, usual.steps);
        let [OpenWarning::StateUnusable(error)] = given.warnings.as_slice() else {
            unreachable!("{:?}", given.warnings);
        };
        assert!(matches!(error, StateError::Unavailable { folder, .. } if *folder == nowhere));
        let lines = lines_about(&head);
        assert_eq!(lines.len(), 7);
        let reason = format!("{:?}", error.to_string());
        let line = format!(
            "WARN the slots of the Packages and the groups can't be kept commit={head} reason={reason}"
        );
        assert_eq!(lines[6], line);
    }
}

/// Files whose Functions one of the two Snapshots lacks though there are some.
mod missing_functions {
    use super::*;

    /// The Rust Indexer, but it has no answer for a text that holds this word.
    struct NoAnswerFor(&'static str);

    impl Indexer for NoAnswerFor {
        fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
            RustIndexer.tag(path)
        }

        fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
            let has_word = String::from_utf8_lossy(bytes).contains(self.0);
            (!has_word).then(|| RustIndexer.parse(path, bytes))?
        }
    }

    fn text(word: &str) -> String {
        let same = "// The same in both, so that a renamed File is seen as one.\n".repeat(9);
        format!("fn f() {{\n    {word}();\n}}\n{same}")
    }

    /// The Function changes and the problems, for a File `f.rs` beside one that is always read.
    fn given(new_path: &str, unread: &'static str, limits: Limits) -> (Vec<String>, Vec<String>) {
        let other =
            |word: &str| FixtureFile::file("other.rs", format!("fn g() {{\n    {word}();\n}}\n"));
        let base = [FixtureFile::file("f.rs", text("old")), other("one")];
        let head = [FixtureFile::file(new_path, text("new")), other("two")];
        let (repository, head) = two(&base, &head);
        let data = Folder::new();
        let indexer = NoAnswerFor(unread);
        let opened =
            open_pull_request_with(repository.folder(), &head, &data.0, &[&indexer], limits);
        let opened = opened.unwrap();
        assert_eq!(numbers(opened.summary.code), [2, 2, 2]);
        let functions = functions(&opened.steps.as_slice()[0]);
        assert_eq!(opened.run.core.functions, functions.len());
        // Both Snapshots have just the Functions that could be compared.
        let compared: Vec<_> = functions
            .iter()
            .filter_map(|f| f.split(' ').next())
            .collect();
        let snapshots = [&opened.base, &opened.head];
        for snapshot in snapshots {
            let names = snapshot.functions().iter().map(|f| f.id.name.as_str());
            assert_eq!(names.collect::<Vec<_>>(), compared);
        }
        // Nor does the World say of any that it is only in one Commit, or changed.
        let files = opened.world.groups.iter().flat_map(|group| &group.files);
        let drawn = files.map(|file| {
            let functions = file.functions.iter();
            let functions = functions.map(|f| (f.name.as_str(), f.thing.presence, f.thing.changed));
            (file.path.as_str(), functions.collect::<Vec<_>>())
        });
        let functions_of = |name| match compared.contains(&name) {
            true => vec![(name, Presence::InBoth, Changed::Code)],
            false => vec![],
        };
        let mut expected = [
            (new_path, functions_of("f")),
            ("other.rs", functions_of("g")),
        ];
        expected.sort_by_key(|(path, _)| *path);
        assert_eq!(drawn.collect::<Vec<_>>(), expected);
        // The File is told by its path in the head, whichever side lacks them.
        let in_part = opened.read_in_part.iter().map(RepoPath::as_str);
        let expected = (functions.len() == 1).then_some(new_path);
        assert_eq!(in_part.collect::<Vec<_>>(), expected.as_slice());
        // Their problems stay with them.
        let told = snapshots
            .into_iter()
            .flat_map(|snapshot| snapshot.problems());
        assert!(told.eq(&opened.summary.problems));
        (functions, problems(&opened.summary.problems))
    }

    #[test]
    fn given_no_answer_for_one_side_then_the_file_has_no_function_changes_and_a_problem_says_why() {
        let both = ["f Body +1 -1", "g Body +1 -1"];
        for new_path in ["f.rs", "moved.rs"] {
            let (functions, told) = given(new_path, "nothing", Limits::default());
            assert_eq!(functions, both);
            assert_eq!(told, [""; 0]);
            for (unread, path) in [("old", "f.rs"), ("new", new_path)] {
                let (functions, told) = given(new_path, unread, Limits::default());
                assert_eq!(functions, ["g Body +1 -1"], "{new_path} {unread}");
                let why = "its Functions are missing: there was no thread to parse it on";
                assert_eq!(told, [format!("{path}: {why} (1)")]);
            }
        }
    }

    /// The base takes 214 bytes. In the head the File's long path alone takes it past 250.
    #[test]
    fn given_no_room_for_the_functions_of_one_side_then_it_is_the_same() {
        let long = format!("{}.rs", "m".repeat(150));
        let limits = Limits {
            functions: ByteCount::new(250),
            ..Limits::default()
        };
        let (functions, told) = given(&long, "nothing", limits);
        assert_eq!(functions, ["g Body +1 -1"]);
        let why = "Files are without their Functions: those of all Files take too much memory";
        assert_eq!(told, [format!(".: {why} (1)")]);
    }
}

/// Keeps every log line of this run, written on one line as a logger would.
struct Lines(Mutex<Vec<String>>);

static LINES: Lines = Lines(Mutex::new(Vec::new()));

impl log::Log for Lines {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        struct Fields(String);
        impl<'a> log::kv::VisitSource<'a> for Fields {
            fn visit_pair(
                &mut self,
                key: log::kv::Key<'a>,
                value: log::kv::Value<'a>,
            ) -> Result<(), log::kv::Error> {
                self.0 += &format!(" {key}={value}");
                Ok(())
            }
        }
        let mut line = Fields(format!("{} {}", record.level(), record.args()));
        record.key_values().visit(&mut line).unwrap();
        self.0.lock().unwrap().push(line.0);
    }

    fn flush(&self) {}
}

/// Has to be called before the Pull request is opened.
fn listen() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::set_logger(&LINES).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// The lines of the opening itself, without those of the Snapshots. Commits with other Files or
/// another message have other ids.
fn lines_about(commit: &CommitId) -> Vec<String> {
    let lines = LINES.0.lock().unwrap();
    let about = lines.iter().filter(|line| {
        line.contains(&format!("commit={commit}")) && !line.contains("read a Snapshot")
    });
    about.cloned().collect()
}

/// The warnings that name this object.
fn warnings_about(id: &ObjectId) -> Vec<String> {
    let lines = LINES.0.lock().unwrap();
    let about = lines
        .iter()
        .filter(|line| line.starts_with("WARN") && line.contains(&format!("object {id}")));
    about.cloned().collect()
}
