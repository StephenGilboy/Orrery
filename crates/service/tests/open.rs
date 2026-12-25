//! What a Commit is opened as, what it takes, and what is said when it can't be opened.
//!
//! Every total and name is written here, and not in the fixture.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, Once};

use core_rules::model::{CommitId, Hunk, LineRange};
use core_rules::steps::Step;
use git::commits::{CommitError, Heading};
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use git::repo::RepoError;
use service::fixtures::{PullRequestFixture, files_of_base, files_of_head};
use service::open::{OpenError, OpenedPullRequest, Summary, Totals, open_pull_request};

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
        assert_eq!(all_numbers(&summary), [[1, 3, 6], [5, 18, 6], [4, 10, 4]]);
        assert_eq!(problems(&summary.problems), [""; 0]);
    }

    /// The Kinds with no File are there too, and a File with no lines counts.
    #[test]
    fn a_kind_without_files_has_zeros_and_a_binary_file_has_no_lines() {
        let note = FixtureFile::file("note.md", "one\ntwo\n");
        let opened = open_two(&[], &[note.clone()]);
        assert_eq!(
            all_numbers(&opened.summary),
            [[0, 0, 0], [0, 0, 0], [1, 2, 0]]
        );
        let image = FixtureFile::file("a.png", b"\x89PNG\n\0\n");
        let opened = open_two(&[note], &[image]);
        assert_eq!(
            all_numbers(&opened.summary),
            [[1, 0, 0], [0, 0, 0], [1, 0, 2]]
        );
    }

    #[test]
    fn three_steps_come_back_and_step_1_has_exactly_the_hunks_of_the_code_file() {
        let fixture = PullRequestFixture::new().unwrap();
        let opened = open(&fixture.repository, &fixture.head).unwrap();
        let [code, tests, paper_trail] = opened.steps.as_slice() else {
            unreachable!("{:?}", opened.steps);
        };
        assert_eq!(files(code), ["crates/lending/src/loans.rs"]);
        let lines = |first: u32, last: u32| {
            let line = |line: u32| line.try_into().unwrap();
            Some(LineRange::new(line(first), line(last)).unwrap())
        };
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

    /// Both sides are too much to look for renamed Files, and no Snapshot knows of that.
    #[test]
    fn a_problem_of_the_diff_alone_is_told() {
        let files = |folder: &str| -> Vec<_> {
            let file = |n: u32| {
                let text = format!("{folder}{n}").repeat(480_000);
                FixtureFile::file(&format!("{folder}/{n}.txt"), text)
            };
            (10..30).map(file).collect()
        };
        let summary = open_two(&files("a"), &files("b")).summary;
        assert_eq!(all_numbers(&summary)[0], [40, 20, 20]);
        let [problem] = summary.problems.as_slice() else {
            unreachable!("{:?}", summary.problems);
        };
        assert_eq!(problem.place, ".");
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
        // Of the base the 9 Rust and TypeScript Files, and of the head the 6 that changed.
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
        assert_eq!((git.files.get(), git.hunks), (10, 16));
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
                line("git", ms[0], "files=10 hunks=16"),
                line("index", ms[1], "parsed=16 cached=15"),
                line("core", ms[2], "steps=3 functions=8"),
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
            assert!(last[0].ends_with(&format!(" reason={:?}", expected.to_string())));
        }
    }

    /// Both Commits have an entry that is refused. It could be what changed.
    #[test]
    fn a_commit_that_changes_nothing_is_an_empty_change_with_the_problems() {
        listen();
        let mut repository = Fixture::new().unwrap();
        let blob = repository.object(ObjectKind::Blob, b"fn f() {}\n)\n");
        let blob = blob.unwrap();
        let tree = repository
            .tree(&[("100644", b"..", &blob), ("100644", b"a.rs", &blob)])
            .unwrap();
        let base = repository.commit_of(&tree, &[], "base").unwrap();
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
        assert!(lines[2].contains(" stage=core "), "{}", lines[2]);
        assert!(lines[2].starts_with("WARN "));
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
