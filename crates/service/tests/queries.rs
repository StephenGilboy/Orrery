//! What the window and the Narrator read from the open Repository and Pull request.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, Once};
use std::thread::{self, ThreadId};
use std::time::Duration;

use core_rules::map::{BlockId, PlateName};
use git::fixtures::{Fixture, FixtureFile, ObjectKind};
use service::api::commands::OpenPullRequestError;
use service::api::queries::{CommitsError, LastRun, ReadError, Side};
use service::api::{
    Command, CommitError, CommitId, FunctionId, Heading, Message, Narration, Progress,
    PullRequestId, PullRequestNumber, PullRequestState, QualifiedName, RepoError, RepoPath,
    Service, StepNumber,
};
use service::fixtures::{PullRequestFixture, files_of_base};
use service::folder::DataFolder;
use service::open::{Totals, open_pull_request};
use service::snapshot::FileCount;

/// A folder of the test's own, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-q{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return Self(path.canonicalize().unwrap());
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

/// A service with a data folder of its own.
struct World {
    service: Service,
    _folder: Folder,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        Self {
            service: Service::new(data, || ()),
            _folder: folder,
        }
    }

    /// With this Repository open.
    fn on(repository: &Fixture) -> Self {
        let world = Self::new();
        world.service.open_repository(repository.folder()).unwrap();
        world
    }

    /// With this Pull request open.
    fn at(repository: &Fixture, head: &CommitId) -> Self {
        let world = Self::on(repository);
        world.service.open_pull_request(head).unwrap();
        world
    }

    /// The text of a Function.
    fn text(&self, side: Side, path: &str, name: &str) -> Result<String, ReadError> {
        let source = self.service.function_source(side, &function(path, name));
        source.map(|source| source.text)
    }

    /// The title and the number of each Commit on a page of the history.
    fn page(&self, after: Option<&CommitId>) -> Vec<(String, Option<u64>)> {
        let page = self.service.history(after).unwrap();
        let entries = page.iter().map(|entry| {
            let number = entry.number.map(PullRequestNumber::get);
            (entry.title.as_str().to_owned(), number)
        });
        entries.collect()
    }
}

/// A history of this many Commits, `c1 (#1)` and on, and their ids, the oldest first.
fn line_of(count: u64) -> (Fixture, Vec<CommitId>) {
    let mut fixture = Fixture::new().unwrap();
    let mut ids: Vec<CommitId> = Vec::new();
    for at in 1..=count {
        let parents: Vec<_> = ids.last().into_iter().collect();
        let id = fixture.commit(&parents, format!("c{at} (#{at})"), &[]);
        ids.push(id.unwrap());
    }
    (fixture, ids)
}

fn function(path: &str, name: &str) -> FunctionId {
    FunctionId {
        path: RepoPath::new(path).unwrap(),
        name: QualifiedName::new(name).unwrap(),
    }
}

fn unknown(side: Side, path: &str, name: &str) -> ReadError {
    let function = function(path, name);
    ReadError::UnknownFunction { side, function }
}

fn step(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}

/// A Pull request that turns the one list of Files into the other.
fn change(base: &[FixtureFile], head: &[FixtureFile]) -> (Fixture, PullRequestId) {
    let mut fixture = Fixture::new().unwrap();
    let base = fixture.commit(&[], "base", base).unwrap();
    let head = fixture.commit(&[&base], "head", head).unwrap();
    (fixture, PullRequestId { base, head })
}

/// Bytes as a loose object is kept, stored and not made smaller.
fn stored(bytes: &[u8]) -> Vec<u8> {
    let length = u16::try_from(bytes.len()).unwrap();
    let (start, not) = ([0x78, 0x01, 0x01], !length);
    let parts = [&start[..], &length.to_le_bytes(), &not.to_le_bytes(), bytes];
    parts.concat()
}

/// Does this while the opening of the head is held back in the middle, and lets it end. Gives how
/// it ended.
fn while_held_back(
    fixture: &PullRequestFixture,
    held: &CommitId,
    look: impl FnOnce(&Service),
) -> (World, Result<PullRequestState, OpenPullRequestError>) {
    const LIMIT: Duration = Duration::from_secs(60);
    let folder = Folder::new();
    let (reached, is_reached) = channel();
    let (let_go, is_let_go) = channel();
    let is_let_go = Mutex::new(is_let_go);
    let wanted = held.clone();
    let service = Service::with_opening(
        DataFolder::at(&folder.0).unwrap(),
        || (),
        move |checkout, head, data| {
            if *head == wanted {
                reached.send(()).unwrap();
                is_let_go.lock().unwrap().recv_timeout(LIMIT).unwrap();
            }
            open_pull_request(checkout, head, data)
        },
    );
    service
        .open_repository(fixture.repository.folder())
        .unwrap();
    service.open_pull_request(&fixture.head).unwrap();
    let ended = thread::scope(|scope| {
        // Dropped if `look` fails, so that the other thread ends.
        let let_go: Sender<()> = let_go;
        let running = scope.spawn(|| service.open_pull_request(held));
        is_reached.recv_timeout(LIMIT).unwrap();
        look(&service);
        assert!(!running.is_finished());
        let_go.send(()).unwrap();
        running.join().unwrap()
    });
    let _folder = folder;
    (World { service, _folder }, ended)
}

mod security {
    use super::*;

    #[test]
    fn given_every_query_answered_and_refused_then_nothing_in_the_repository_has_changed() {
        let (fixture, ids) = line_of(3);
        let before = fixture.contents().unwrap();
        let world = World::on(&fixture);
        world.service.history(None).unwrap();
        world.service.history(Some(&ids[1])).unwrap();
        for text in [ids[0].as_str(), "#2"] {
            world.service.find_commit(text).unwrap();
        }
        for text in ["#9", "#x", "12"] {
            world.service.find_commit(text).unwrap_err();
        }
        assert!(fixture.contents().unwrap() == before);

        let PullRequestFixture {
            repository, head, ..
        } = PullRequestFixture::new().unwrap();
        let before = repository.contents().unwrap();
        let world = World::at(&repository, &head);
        world.service.scene().unwrap();
        world.service.last_run().unwrap();
        world.text(Side::Head, LOANS, "fee").unwrap();
        world.text(Side::Head, LOANS, "tax").unwrap_err();
        assert!(repository.contents().unwrap() == before);
    }

    #[test]
    fn given_a_function_or_a_path_in_neither_snapshot_then_its_source_is_refused() {
        let one = "fn one() {}\n";
        let (mut fixture, ends) = change(&[], &[FixtureFile::file("one.rs", one)]);
        // These are in the checkout, and in another Commit. The Pull request has neither.
        for path in ["checkout.rs", ".git/hook.rs"] {
            fs::write(fixture.folder().join(path), one).unwrap();
        }
        // This one the Pull request has, and it was edited since.
        fs::write(fixture.folder().join("one.rs"), "fn one() { edited() }\n").unwrap();
        let other = FixtureFile::file("later.rs", one);
        fixture.commit(&[&ends.head], "later", &[other]).unwrap();
        let world = World::at(&fixture, &ends.head);
        assert_eq!(world.text(Side::Head, "one.rs", "one").unwrap(), one);
        for (path, name) in [
            ("checkout.rs", "one"),
            (".git/hook.rs", "one"),
            ("later.rs", "one"),
            ("one.rs", "two"),
            ("one.rs", "on"),
            ("one.rs", "ne"),
            ("one", "one"),
        ] {
            for side in [Side::Base, Side::Head] {
                let refused = world.text(side, path, name);
                assert_eq!(refused, Err(unknown(side, path, name)));
            }
        }
    }

    #[test]
    fn given_words_in_source_then_no_line_of_a_query_holds_one_of_them() {
        listen();
        let text = "/// secret\nfn one() { secret() }\n";
        let (fixture, ends) = change(&[], &[FixtureFile::file("one.rs", text)]);
        let world = World::at(&fixture, &ends.head);
        let before = lines().len();
        assert!(before > 0);
        world.service.history(None).unwrap();
        world.service.find_commit(ends.head.as_str()).unwrap();
        world.service.find_commit("#5").unwrap_err();
        world.service.scene().unwrap();
        world.service.last_run().unwrap();
        assert_eq!(world.text(Side::Head, "one.rs", "one").unwrap(), text);
        world.text(Side::Base, "one.rs", "one").unwrap_err();
        assert_eq!(lines()[before..], [] as [String; 0]);
    }
}

/// The File of code that the fixture changes.
const LOANS: &str = "crates/lending/src/loans.rs";

mod state {
    use super::*;

    #[test]
    fn it_gives_the_summary_the_steps_the_marker_progress_and_narration() {
        let fixture = PullRequestFixture::new().unwrap();
        let world = World::on(&fixture.repository);
        assert_eq!(world.service.pull_request(), None);
        world.service.open_pull_request(&fixture.head).unwrap();
        let id = PullRequestId {
            base: fixture.base.clone(),
            head: fixture.head.clone(),
        };
        let narrate = Command::SetNarration {
            step: step(1),
            text: "Weeks count from their start.".to_owned(),
            by: "Claude".to_owned(),
        };
        for command in [
            narrate,
            Command::SetUnderstood(step(1)),
            Command::MoveMarker(step(2)),
        ] {
            world.service.walk(&id, command).unwrap();
        }

        let state = world.service.pull_request().unwrap();
        assert_eq!(state.id(), &id);
        let summary = &state.opened.summary;
        assert_eq!(summary.message.title.as_str(), "Charge for a started week");
        assert_eq!(summary.message.number.map(PullRequestNumber::get), Some(12));
        let totals = [summary.code, summary.tests, summary.paper_trail];
        let told = |totals: Totals| {
            let files = totals.files.get();
            (files, totals.added.get(), totals.removed.get())
        };
        assert_eq!(totals.map(told), [(1, 3, 6), (5, 17, 6), (4, 9, 3)]);
        assert_eq!(summary.problems, []);
        let steps = state.opened.steps.as_slice().iter();
        let steps: Vec<_> = steps
            .map(|step| (step.number().get(), step.title(), step.files().len()))
            .collect();
        let expected = [
            (1, "What changed", 1),
            (2, "The proof", 5),
            (3, "The paper trail", 4),
        ];
        assert_eq!(steps, expected);
        let walk = &state.walkthrough;
        assert_eq!(walk.marker(), step(2));
        let progress = Progress {
            understood: 1,
            steps: 3,
        };
        assert_eq!(walk.progress(), progress);
        let marks: Vec<_> = walk
            .steps()
            .iter()
            .map(|step| {
                let told = step.narration().map(Narration::text);
                (step.number().get(), step.understood(), told)
            })
            .collect();
        let expected = [
            (1, true, Some("Weeks count from their start.")),
            (2, false, None),
            (3, false, None),
        ];
        assert_eq!(marks, expected);
    }

    /// The window's tests need a state with a title of their own.
    #[test]
    fn a_message_can_be_made_from_its_text() {
        let message = Message::read(b"A title (#3)\n\nWhy\nBecause.\n");
        assert_eq!(message.title.as_str(), "A title");
        assert_eq!(message.number.map(PullRequestNumber::get), Some(3));
        let [why] = &*message.sections else {
            unreachable!("{message:?}");
        };
        assert_eq!(
            (why.heading(), why.text()),
            (Some(Heading::Why), "Because.\n")
        );
    }
}

mod scene {
    use super::*;

    #[test]
    fn it_gives_the_scene_and_the_number_of_the_step_that_holds_each_files_block() {
        let fixture = PullRequestFixture::new().unwrap();
        let world = World::on(&fixture.repository);
        assert_eq!(world.service.scene(), None);
        let state = world.service.open_pull_request(&fixture.head).unwrap();
        let answer = world.service.scene().unwrap();
        assert_eq!(&answer.pull_request, state.id());
        assert_eq!(answer.scene, state.opened.scene);
        let expected = [
            ("GLOSSARY.md", 3),
            ("crates/lending-wasm/tests/entry_points.rs", 2),
            (LOANS, 1),
            ("crates/lending/tests/loans_behaviour.rs", 2),
            ("docs/follow-ups/late-fee.md", 3),
            ("docs/notes/started-weeks.md", 3),
            ("docs/risks.md", 3),
            ("web/packages/lending/test/acceptance.test.ts", 2),
            ("web/packages/lending/test/policy.test.ts", 2),
            ("web/packages/lending/test/security.test.ts", 2),
        ];
        let expected = expected.map(|(path, number)| {
            let path = RepoPath::new(path).unwrap();
            (BlockId::file(&path), step(number))
        });
        assert_eq!(answer.step_of, BTreeMap::from(expected));
        let blocks = answer.scene.blocks.iter();
        let files = blocks.filter(|block| block.plate == PlateName::Files);
        let mut files: Vec<_> = files.map(|block| &block.id).collect();
        files.sort();
        assert_eq!(files, answer.step_of.keys().collect::<Vec<_>>());
    }
}

mod diagnostics {
    use super::*;

    /// The lines that the stages of an opening wrote, without how long they took, and that.
    fn stages(from: usize) -> Vec<(String, u64)> {
        let lines = lines().into_iter().skip(from);
        let lines = lines.filter(|line| line.contains(" stage="));
        let apart = lines.map(|line| {
            let (start, rest) = line.split_once(" ms=").unwrap();
            let (ms, rest) = rest.split_once(' ').unwrap();
            (format!("{start} {rest}"), ms.parse().unwrap())
        });
        apart.collect()
    }

    /// What the log should say of a run.
    fn told(LastRun { run, .. }: &LastRun, head: &CommitId) -> Vec<(String, u64)> {
        let (git, index, core) = (run.git, run.index, run.core);
        let sum = |one: FileCount, other: FileCount| one.get() + other.get();
        let counts = [
            (
                "git",
                git.duration,
                format!("files={} hunks={}", git.files.get(), git.hunks),
            ),
            (
                "index",
                index.duration,
                format!(
                    "parsed={} cached={}",
                    sum(index.base.parsed, index.head.parsed),
                    sum(index.base.cached, index.head.cached)
                ),
            ),
            (
                "core",
                core.duration,
                format!(
                    "steps={} functions={} blocks={}",
                    core.steps, core.functions, core.blocks
                ),
            ),
        ];
        let lines = counts.map(|(stage, duration, counts)| {
            let line = format!("INFO opening a Pull request commit={head} stage={stage} {counts}");
            (line, u64::try_from(duration.as_millis()).unwrap())
        });
        lines.to_vec()
    }

    #[test]
    fn it_gives_the_last_run_as_the_log_has_it_and_none_before_the_first() {
        listen();
        let mut fixture = PullRequestFixture::new().unwrap();
        // Its config makes no sense, which is a problem.
        let odd = FixtureFile::file("web/pnpm-workspace.yaml", "packages: {\n");
        let mut files = files_of_base();
        files.retain(|file| !format!("{file:?}").contains("pnpm-workspace"));
        files.push(odd);
        let base = [&fixture.head];
        let second = fixture.repository.commit(&base, "odd", &files).unwrap();
        let world = World::on(&fixture.repository);
        assert_eq!(world.service.last_run(), None);
        world.service.open_pull_request(&fixture.base).unwrap_err();
        assert_eq!(world.service.last_run(), None);

        let from = lines().len();
        world.service.open_pull_request(&fixture.head).unwrap();
        let first = world.service.last_run().unwrap();
        assert_eq!(first.pull_request.head, fixture.head);
        assert_eq!(first.problems, []);
        assert_eq!(first.run.git.hunks, 13);
        assert_eq!(told(&first, &fixture.head), stages(from));

        let from = lines().len();
        let state = world.service.open_pull_request(&second).unwrap();
        let last = world.service.last_run().unwrap();
        assert_eq!(&last.pull_request, state.id());
        assert_eq!(told(&last, &second), stages(from));
        assert_eq!(last.run, state.opened.run);
        assert_eq!(last.problems, state.opened.summary.problems);
        assert_eq!(last.problems.len(), 1, "{:?}", last.problems);

        // It stays after an opening that fails, and when the Pull request is closed.
        world.service.open_pull_request(&fixture.base).unwrap_err();
        assert_eq!(world.service.last_run().as_ref(), Some(&last));
        let other = Fixture::new().unwrap();
        world.service.open_repository(other.folder()).unwrap();
        assert_eq!(world.service.pull_request(), None);
        assert_eq!(world.service.scene(), None);
        assert_eq!(world.service.last_run(), Some(last));
    }
}

mod source {
    use super::*;

    #[test]
    fn a_function_is_given_as_each_side_has_it_with_its_doc_comment() {
        let fixture = PullRequestFixture::new().unwrap();
        let world = World::at(&fixture.repository, &fixture.head);
        let base = "/// What a book costs that comes back late, in cents.
pub fn fee(days_late: u32) -> u32 {
    if days_late < 7 {
        return 0;
    }
    let weeks = days_late / 7;
    weeks * 50
}
";
        let head = "/// What a book costs that comes back late, in cents.
pub fn fee(days_late: u32) -> u32 {
    days_late.div_ceil(7) * 50
}
";
        let id = function(LOANS, "fee");
        for (side, text, lines) in [(Side::Base, base, (21, 28)), (Side::Head, head, (22, 25))] {
            let source = world.service.function_source(side, &id).unwrap();
            assert_eq!(source.text, text);
            assert_eq!(source.side, side);
            assert_eq!(source.pull_request.base, fixture.base);
            assert_eq!(source.pull_request.head, fixture.head);
            assert_eq!(source.function.id, id);
            let own = source.function.lines;
            assert_eq!((own.first().get(), own.last().get()), lines);
            assert_eq!(own.doc().unwrap().count().get(), 1);
        }
        // One that didn't change, in a File that didn't.
        let text = "/// How many there are.
pub fn count(books: &[String]) -> usize {
    books.len()
}
";
        let path = "crates/catalog/src/lib.rs";
        assert_eq!(world.text(Side::Base, path, "count").unwrap(), text);
        let text = "    /// Whether the reader may take one more book.
    /// Nobody may have more than five,
    /// whatever their age.
    pub fn may_borrow(&self) -> bool {
        self.books.len() < 5
    }
";
        let given = world.text(Side::Head, LOANS, "Loans::may_borrow");
        assert_eq!(given.unwrap(), text);
    }

    #[test]
    fn a_function_that_only_the_other_side_has_is_unknown() {
        let fixture = PullRequestFixture::new().unwrap();
        let world = World::at(&fixture.repository, &fixture.head);
        let path = "crates/lending/tests/loans_behaviour.rs";
        let gone = "a_book_that_is_a_day_late_costs_nothing";
        let new = "a_week_that_has_started_counts_in_full";
        for (has, lacks, name) in [
            (Side::Base, Side::Head, gone),
            (Side::Head, Side::Base, new),
        ] {
            assert!(world.text(has, path, name).unwrap().contains(name));
            assert_eq!(
                world.text(lacks, path, name),
                Err(unknown(lacks, path, name))
            );
        }
        let told = unknown(Side::Base, "a\nb.rs", "x").to_string();
        assert_eq!(told, "the base has no Function \"x\" in \"a\\nb.rs\"");
        assert!(
            unknown(Side::Head, "a", "x")
                .to_string()
                .starts_with("the head has")
        );
    }

    #[test]
    fn a_file_that_was_renamed_has_its_old_path_in_the_base() {
        let rest = "fn other() {\n    let a = 1;\n    let b = 2;\n    let c = a + b;\n}\n";
        let text = |own: &str| format!("{rest}\nfn own() {{\n    {own}\n}}\n");
        let base = FixtureFile::file("old.rs", text("one()"));
        let head = FixtureFile::file("new.rs", text("two()"));
        let (fixture, ends) = change(&[base], &[head]);
        let world = World::at(&fixture, &ends.head);
        let own = |side, path| world.text(side, path, "own");
        assert_eq!(
            own(Side::Base, "old.rs").unwrap(),
            "fn own() {\n    one()\n}\n"
        );
        assert_eq!(
            own(Side::Head, "new.rs").unwrap(),
            "fn own() {\n    two()\n}\n"
        );
        for (side, path) in [(Side::Base, "new.rs"), (Side::Head, "old.rs")] {
            assert_eq!(own(side, path), Err(unknown(side, path, "own")));
        }
    }

    #[test]
    fn a_last_line_with_no_newline_a_carriage_return_and_odd_bytes_are_given_as_they_are() {
        let bytes = b"fn one() {} // caf\xe9\r\nfn two() {}";
        let (fixture, ends) = change(&[], &[FixtureFile::file("odd.rs", bytes)]);
        let world = World::at(&fixture, &ends.head);
        let text = |name| world.text(Side::Head, "odd.rs", name).unwrap();
        assert_eq!(text("one"), "fn one() {} // caf\u{fffd}\r\n");
        assert_eq!(text("two"), "fn two() {}");
    }

    #[test]
    fn with_no_pull_request_open_there_is_no_source() {
        let fixture = PullRequestFixture::new().unwrap();
        let world = World::new();
        assert_eq!(
            world.text(Side::Head, LOANS, "fee"),
            Err(ReadError::NotOpen)
        );
        let checkout = fixture.repository.folder();
        world.service.open_repository(checkout).unwrap();
        assert_eq!(
            world.text(Side::Head, LOANS, "fee"),
            Err(ReadError::NotOpen)
        );
        assert_eq!(ReadError::NotOpen.to_string(), "no Pull request is open");
    }

    #[test]
    fn what_has_gone_from_the_repository_since_is_the_error_of_git() {
        let text = "fn one() {}\n";
        let (fixture, ends) = change(&[], &[FixtureFile::file("one.rs", text)]);
        let world = World::at(&fixture, &ends.head);
        let blob = fixture.object(ObjectKind::Blob, text.as_bytes()).unwrap();
        let one = || world.text(Side::Head, "one.rs", "one");
        assert_eq!(one().unwrap(), text);
        fixture.remove(&blob).unwrap();
        let missing = RepoError::MissingObject(blob.as_str().to_owned());
        assert_eq!(one(), Err(ReadError::Repo(missing)));
        // It says that it is too large to be read, which it wasn't.
        let (folder, name) = blob.as_str().split_at(2);
        let path = format!("objects/{folder}/{name}");
        fixture.raw(&path, &stored(b"blob 2000001\0")).unwrap();
        let damaged = RepoError::Damaged(blob.as_str().to_owned());
        assert_eq!(one(), Err(ReadError::Repo(damaged)));
    }
}

mod history {
    use super::*;

    #[test]
    fn commits_are_listed_thirty_at_a_time_newest_first_with_titles_and_numbers() {
        let (fixture, ids) = line_of(31);
        let world = World::on(&fixture);
        let expected = |at: u64| (format!("c{at}"), Some(at));
        let newest: Vec<_> = (2..=31).rev().map(expected).collect();
        assert_eq!(world.page(None), newest);
        let entries = world.service.history(None).unwrap();
        let listed: Vec<_> = entries.iter().map(|entry| &entry.id).collect();
        assert_eq!(listed, ids[1..].iter().rev().collect::<Vec<_>>());
        assert_eq!(world.page(Some(&ids[1])), [expected(1)]);
        assert_eq!(world.page(Some(&ids[0])), []);
    }

    #[test]
    fn a_repository_with_no_commit_gives_an_empty_list() {
        let fixture = Fixture::new().unwrap();
        let world = World::on(&fixture);
        assert_eq!(world.service.history(None), Ok(vec![]));
    }

    #[test]
    fn the_commits_are_those_of_the_repository_that_is_open_now() {
        let (one, mut other) = (line_of(2), Fixture::new().unwrap());
        let only = other.commit(&[], "other", &[]).unwrap();
        let world = World::on(&one.0);
        assert_eq!(world.page(None).len(), 2);
        world.service.open_repository(other.folder()).unwrap();
        assert_eq!(world.page(None), [("other".to_owned(), None)]);
        assert_eq!(world.service.find_commit(only.as_str()), Ok(only));
        let unknown = CommitError::Repo(RepoError::UnknownCommit(one.1[0].to_string()));
        let unknown = CommitsError::Commit(unknown);
        assert_eq!(world.service.history(Some(&one.1[0])), Err(unknown.clone()));
        assert_eq!(world.service.find_commit(one.1[0].as_str()), Err(unknown));
    }

    #[test]
    fn with_no_repository_open_there_is_nothing_to_list_or_to_find() {
        let world = World::new();
        let none = CommitsError::NoRepository;
        assert_eq!(none.to_string(), "no Repository is open");
        assert_eq!(world.service.history(None), Err(none.clone()));
        for text in ["#1", "#", "ca2db3", ""] {
            assert_eq!(world.service.find_commit(text), Err(none.clone()));
        }
    }

    #[test]
    fn a_repository_that_has_gone_since_is_the_error_of_git() {
        let fixture = Fixture::new().unwrap();
        let world = World::on(&fixture);
        let real = fixture.folder().canonicalize().unwrap();
        drop(fixture);
        let gone = CommitError::Repo(RepoError::NotARepository(real));
        let gone = CommitsError::Commit(gone);
        assert_eq!(world.service.history(None), Err(gone.clone()));
        assert_eq!(world.service.find_commit("#1"), Err(gone));
    }
}

mod finding {
    use super::*;

    #[test]
    fn a_commit_is_found_by_its_whole_id_a_short_one_and_its_number() {
        let (fixture, ids) = line_of(12);
        let world = World::on(&fixture);
        let whole = ids[11].as_str();
        let capitals = whole[..7].to_uppercase();
        for text in [whole, &whole[..7], &capitals, "#12", " #12\n", " \t#12 "] {
            assert_eq!(
                world.service.find_commit(text).as_ref(),
                Ok(&ids[11]),
                "{text}"
            );
        }
        assert_eq!(world.service.find_commit("#1").as_ref(), Ok(&ids[0]));
    }

    #[test]
    fn a_text_that_finds_none_gives_the_error_of_git() {
        let mut fixture = Fixture::new().unwrap();
        // Their ids both begin with ca2d.
        let one = fixture.commit(&[], "one", &[]).unwrap();
        let two = fixture.commit(&[], "119109", &[]).unwrap();
        let world = World::on(&fixture);
        let find = |text: &str| world.service.find_commit(text);
        let repo = |error| Err(CommitsError::Commit(CommitError::Repo(error)));
        assert_eq!(find("ca2db3"), Ok(one.clone()));
        let ambiguous = RepoError::AmbiguousId {
            id: "ca2d".to_owned(),
            candidates: vec![two, one],
        };
        assert_eq!(find("ca2d"), repo(ambiguous));
        // A number without its sign is the start of an id.
        assert_eq!(find(" 12 "), repo(RepoError::TooShort("12".to_owned())));
        assert_eq!(find(""), repo(RepoError::TooShort(String::new())));
        assert_eq!(
            find("1234"),
            repo(RepoError::UnknownCommit("1234".to_owned()))
        );
        let nowhere = "1".repeat(40);
        assert_eq!(
            find(&nowhere),
            repo(RepoError::UnknownCommit(nowhere.clone()))
        );
        let nine = PullRequestNumber::new(NonZeroU64::new(9).unwrap());
        let unknown = CommitError::UnknownPullRequest(nine);
        assert_eq!(find("#9"), Err(CommitsError::Commit(unknown)));
    }

    #[test]
    fn a_number_that_is_none_is_refused() {
        let (fixture, _) = line_of(12);
        let world = World::on(&fixture);
        let bad = [
            "#",
            "##12",
            "#0",
            "#+1",
            "#-1",
            "#x",
            "#012",
            "# 12",
            "#12x",
            "#1 2",
            "#१२",
            "#99999999999999999999",
        ];
        for text in bad {
            let refused = world.service.find_commit(&format!(" {text} "));
            let expected = CommitsError::NotANumber(text.to_owned());
            assert_eq!(refused, Err(expected));
        }
        let told = CommitsError::NotANumber("#0".to_owned()).to_string();
        assert_eq!(told, "\"#0\" is not # and the number of a pull request");
    }
}

mod at_the_same_time {
    use super::*;

    #[test]
    fn while_an_open_is_held_back_each_query_answers_for_what_is_open() {
        let mut fixture = PullRequestFixture::new().unwrap();
        let base = [&fixture.base];
        let held = fixture.repository.commit(&base, "held (#13)", &[]).unwrap();
        let (_, ended) = while_held_back(&fixture, &held, |service| {
            assert_eq!(service.history(None).unwrap().len(), 2);
            assert_eq!(service.find_commit("#13").as_ref(), Ok(&held));
            let open = &fixture.head;
            assert_eq!(&service.pull_request().unwrap().id().head, open);
            assert_eq!(&service.scene().unwrap().pull_request.head, open);
            assert_eq!(&service.last_run().unwrap().pull_request.head, open);
            let fee = service.function_source(Side::Head, &function(LOANS, "fee"));
            assert_eq!(&fee.unwrap().pull_request.head, open);
        });
        assert_eq!(ended.unwrap().id().head, held);
    }

    #[test]
    fn an_open_that_is_called_off_leaves_the_last_run_as_it_was() {
        let mut fixture = PullRequestFixture::new().unwrap();
        let base = [&fixture.base];
        let held = fixture.repository.commit(&base, "held (#13)", &[]).unwrap();
        let mut before = None;
        let (world, ended) = while_held_back(&fixture, &held, |service| {
            before = service.last_run();
            service.call_off();
        });
        assert_eq!(ended, Err(OpenPullRequestError::CalledOff));
        assert_eq!(before.as_ref().unwrap().pull_request.head, fixture.head);
        assert_eq!(world.service.last_run(), before);
    }
}

/// Keeps every log line of this run, written on one line as a logger would, and who wrote it.
struct Lines(Mutex<Vec<(ThreadId, String)>>);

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
        let line = (thread::current().id(), line.0);
        self.0.lock().unwrap().push(line);
    }

    fn flush(&self) {}
}

/// Has to be called before what is to be heard.
fn listen() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::set_logger(&LINES).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// What this very test has written. Each test has a thread of its own.
fn lines() -> Vec<String> {
    let (all, own) = (LINES.0.lock().unwrap(), thread::current().id());
    let own = all.iter().filter(|(thread, _)| *thread == own);
    own.map(|(_, line)| line.clone()).collect()
}
