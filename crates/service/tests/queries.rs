//! What the window and the Narrator read from the open Repository and Pull request.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, Once};
use std::thread::{self, ThreadId};
use std::time::Duration;

use core_rules::map::{BlockId, PlateName};
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use service::api::commands::OpenPullRequestError;
use service::api::queries::{
    CommitsError, FileDiff, FileLines, LastRun, ReadError, Side, StepDiff,
};
use service::api::{
    ByteCount, Command, CommitError, CommitId, DiffGaps, DiffLine, Extent, FileStatus, FunctionId,
    Heading, LineMark, LineNumber, LineRun, Message, Narration, NoHunks, Progress, PullRequestId,
    PullRequestNumber, PullRequestState, QualifiedName, RepoError, RepoPath, Service, StepNumber,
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

    /// The diff of a Step, with these changes hidden.
    fn diff(&self, number: u32, hidden: &[&str], extent: Extent) -> Result<StepDiff, ReadError> {
        self.service.diff(step(number), &ids(hidden), extent)
    }

    /// The Files of a Step with nothing hidden, three lines of context and this limit.
    fn within(&self, number: u32, limit: u64, hidden: &[&str]) -> Vec<FileLines> {
        let (hidden, limit) = (ids(hidden), ByteCount::new(limit));
        let service = &self.service;
        let diff = service.diff_within(step(number), &hidden, Extent::Context, limit);
        diff.unwrap()
            .files
            .into_iter()
            .map(|file| file.lines)
            .collect()
    }

    /// The id of a File of the head.
    fn blob(&self, path: &str) -> ObjectId {
        let state = self.service.pull_request().unwrap();
        let file = state.opened.head.file(&RepoPath::new(path).unwrap());
        ObjectId::new(file.unwrap().blob().as_str())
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

/// Ids of Blocks, from their text.
fn ids(texts: &[&str]) -> BTreeSet<BlockId> {
    let ids = texts.iter().map(|text| BlockId::parse(text).unwrap());
    ids.collect()
}

/// The path of each File, and its lines as `tell` has them.
fn told(diff: &StepDiff) -> Vec<(&str, Vec<String>)> {
    let files = diff.files.iter();
    files
        .map(|file| (file.path.as_str(), tell(&file.lines)))
        .collect()
}

/// One line a row: the number in the base, the number in the head, a dot where there is none,
/// then the sign and the text. `~` stands between two runs. A reason stands alone.
fn tell(lines: &FileLines) -> Vec<String> {
    match lines {
        FileLines::Runs(runs) => {
            let runs = runs
                .iter()
                .map(|run| run.lines.iter().map(tell_line).collect());
            runs.collect::<Vec<Vec<_>>>().join(&"~".to_owned())
        }
        other => vec![format!("{other:?}")],
    }
}

fn tell_line(line: &DiffLine) -> String {
    let number = |n: Option<LineNumber>| n.map_or(".".to_owned(), |n| n.get().to_string());
    let sign = match line.mark {
        LineMark::Added { .. } => '+',
        LineMark::Removed { .. } => '-',
        LineMark::Context { .. } => ' ',
    };
    let (old, new) = (number(line.mark.old_line()), number(line.mark.new_line()));
    format!("{old} {new} {sign}{}", line.text)
}

/// The id of each change of a File, with its lines.
fn changes(file: &FileDiff) -> Vec<(String, u64, u64)> {
    let changes = file.changes.iter();
    let changes = changes.map(|c| (c.id.to_string(), c.added().get(), c.removed().get()));
    changes.collect()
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

    /// The words of a problem and of the window, as names of Files.
    #[test]
    fn given_a_name_with_our_own_words_then_only_what_was_read_says_whether_it_was_read_in_full() {
        let names = [
            "Orrery couldn't read all of this file's code, so a function may be missing on the map..rs",
            "places in it could not be parsed.rs",
            "plain.rs",
        ];
        for is_broken in [false, true] {
            let more = if is_broken { ")\n" } else { "" };
            let files = |own: &str| {
                names.map(|name| FixtureFile::file(name, format!("fn {own}() {{}}\n{more}")))
            };
            let (fixture, ends) = change(&files("one"), &files("two"));
            let diff = World::at(&fixture, &ends.head).diff(1, &[], Extent::Context);
            let files = diff.unwrap().files;
            let given = files
                .iter()
                .map(|it| (it.path.as_str(), it.is_read_in_full));
            assert_eq!(
                given.collect::<Vec<_>>(),
                names.map(|name| (name, !is_broken))
            );
        }
    }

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
        world.service.world().unwrap();
        world.service.last_run().unwrap();
        world.text(Side::Head, LOANS, "fee").unwrap();
        world.text(Side::Head, LOANS, "tax").unwrap_err();
        world.diff(1, &[], Extent::Context).unwrap();
        world.diff(2, &[], Extent::WholeFile).unwrap();
        world.diff(1, &["file:a"], Extent::Context).unwrap_err();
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
        world.service.world().unwrap();
        world.service.last_run().unwrap();
        assert_eq!(world.text(Side::Head, "one.rs", "one").unwrap(), text);
        world.text(Side::Base, "one.rs", "one").unwrap_err();
        let diff = world.diff(1, &[], Extent::Context).unwrap();
        assert_eq!(diff.files[0].changes.len(), 1);
        world
            .diff(1, &["file:secret"], Extent::Context)
            .unwrap_err();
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
            annotations: vec![],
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
        let mut last = last;
        last.elsewhere = Some(fixture.repository.folder().canonicalize().unwrap());
        assert_eq!(world.service.last_run().as_ref(), Some(&last));
    }

    /// Also once another Repository is open.
    #[test]
    fn it_says_what_may_be_missing_from_the_diff_of_the_last_run() {
        let mut fixture = Fixture::new().unwrap();
        let [one, two] =
            [b"1\n", b"2\n"].map(|text| fixture.object(ObjectKind::Blob, text).unwrap());
        let mut parent = None;
        // The refused name is there from the second on, and changes no more.
        let commits = [(&one, None), (&two, Some(&one)), (&one, Some(&one))].map(|(blob, odd)| {
            let odd = odd.map(|odd| ("100644", &b"odd/"[..], odd));
            let file = ("100644", &b"a.md"[..], blob);
            let entries: Vec<_> = [Some(file), odd].into_iter().flatten().collect();
            let tree = fixture.tree(&entries).unwrap();
            let parents: Vec<_> = parent.iter().collect();
            let commit = fixture.commit_of(&tree, &parents, "one").unwrap();
            parent = Some(commit.clone());
            commit
        });
        let world = World::on(&fixture);
        for (commit, refused_changed) in [(&commits[2], false), (&commits[1], true)] {
            let state = world.service.open_pull_request(commit).unwrap();
            let last = world.service.last_run().unwrap();
            let gaps = DiffGaps {
                refused_changed,
                renames_cut_short: false,
            };
            assert_eq!((last.gaps, state.opened.summary.gaps), (gaps, gaps));
            assert_eq!(last.problems.len(), 1);
        }
        let other = Fixture::new().unwrap();
        world.service.open_repository(other.folder()).unwrap();
        assert!(world.service.last_run().unwrap().gaps.refused_changed);
    }

    #[test]
    fn it_says_in_which_checkout_the_last_run_was_only_if_that_is_not_the_open_one() {
        let fixture = PullRequestFixture::new().unwrap();
        let other = PullRequestFixture::new().unwrap();
        let world = World::on(&fixture.repository);
        world.service.open_pull_request(&fixture.head).unwrap();
        let elsewhere = || world.service.last_run().unwrap().elsewhere;
        assert_eq!(elsewhere(), None);

        let first = fixture.repository.folder().canonicalize().unwrap();
        world
            .service
            .open_repository(other.repository.folder())
            .unwrap();
        assert_eq!(elsewhere(), Some(first.clone()));
        // The same checkout by another path is the same one.
        let link = other.repository.folder().join("link");
        std::os::unix::fs::symlink(&first, &link).unwrap();
        world.service.open_repository(&link).unwrap();
        assert_eq!(elsewhere(), None);

        world
            .service
            .open_repository(other.repository.folder())
            .unwrap();
        world.service.open_pull_request(&other.head).unwrap();
        assert_eq!(elsewhere(), None);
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
            assert_eq!(&service.world().unwrap().pull_request.head, open);
            assert_eq!(&service.last_run().unwrap().pull_request.head, open);
            let fee = service.function_source(Side::Head, &function(LOANS, "fee"));
            assert_eq!(&fee.unwrap().pull_request.head, open);
            let diff = service.diff(step(1), &BTreeSet::new(), Extent::Context);
            assert_eq!(&diff.unwrap().pull_request.head, open);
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

mod diff {
    use super::*;

    const MAY_BORROW: &str = "function:crates/lending/src/loans.rs//Loans::may_borrow";
    const FEE: &str = "function:crates/lending/src/loans.rs//fee";
    const DOC: [&str; 9] = [
        "12 12      }",
        "13 13  ",
        "14 14      /// Whether the reader may take one more book.",
        "15 . -    /// Nobody may have more than a few.",
        ". 15 +    /// Nobody may have more than five,",
        ". 16 +    /// whatever their age.",
        "16 17      pub fn may_borrow(&self) -> bool {",
        "17 18          self.books.len() < 5",
        "18 19      }",
    ];
    const BODY: [&str; 10] = [
        "20 21  ",
        "21 22  /// What a book costs that comes back late, in cents.",
        "22 23  pub fn fee(days_late: u32) -> u32 {",
        "23 . -    if days_late < 7 {",
        "24 . -        return 0;",
        "25 . -    }",
        "26 . -    let weeks = days_late / 7;",
        "27 . -    weeks * 50",
        ". 24 +    days_late.div_ceil(7) * 50",
        "28 25  }",
    ];

    fn fixture() -> (PullRequestFixture, World) {
        let fixture = PullRequestFixture::new().unwrap();
        let world = World::at(&fixture.repository, &fixture.head);
        (fixture, world)
    }

    #[test]
    fn a_step_gives_the_changes_and_the_lines_of_each_of_its_files() {
        let (fixture, world) = fixture();
        let diff = world.diff(1, &[], Extent::Context).unwrap();
        assert_eq!(diff.pull_request.base, fixture.base);
        assert_eq!(diff.pull_request.head, fixture.head);
        assert_eq!(diff.step, step(1));
        let all = [&DOC[..], &["~"], &BODY[..]].concat();
        assert_eq!(
            told(&diff),
            [(LOANS, all.iter().map(|&l| l.to_owned()).collect())]
        );
        let file = &diff.files[0];
        assert_eq!(file.status, FileStatus::Modified);
        let expected = [(MAY_BORROW.to_owned(), 2, 1), (FEE.to_owned(), 1, 5)];
        assert_eq!(changes(file), expected);

        // The Step has them by Package and then by path.
        let paths = |number| {
            let diff = world.diff(number, &[], Extent::Context).unwrap();
            assert_eq!(diff.step, step(number));
            let paths = diff.files.iter().map(|file| file.path.as_str().to_owned());
            paths.collect::<Vec<_>>()
        };
        let expected = [
            "GLOSSARY.md",
            "docs/follow-ups/late-fee.md",
            "docs/notes/started-weeks.md",
            "docs/risks.md",
        ];
        assert_eq!(paths(3), expected);
        assert_eq!(paths(2).len(), 5);
    }

    #[test]
    fn a_hidden_change_has_no_lines_and_is_still_among_the_changes() {
        let (_fixture, world) = fixture();
        for (hidden, lines) in [
            (&[MAY_BORROW][..], &BODY[..]),
            (&[FEE], &DOC),
            (&[MAY_BORROW, FEE], &[]),
        ] {
            let diff = world.diff(1, hidden, Extent::Context).unwrap();
            assert_eq!(tell(&diff.files[0].lines), lines);
            assert_eq!(diff.files[0].changes.len(), 2);
        }
        // Nothing of it is kept.
        let diff = world.diff(1, &[], Extent::Context).unwrap();
        assert_eq!(tell(&diff.files[0].lines).len(), 20);
    }

    #[test]
    fn the_whole_file_is_every_line_of_the_head_and_the_removed_ones() {
        let (_fixture, world) = fixture();
        let lines = |hidden: &[&str]| {
            let diff = world.diff(1, hidden, Extent::WholeFile).unwrap();
            tell(&diff.files[0].lines)
        };
        let all = lines(&[]);
        assert_eq!(all.len(), 25 + 6);
        assert_eq!(all[0], "1 1  //! Who may borrow what.");
        assert_eq!(all[30], "28 25  }");
        assert_eq!(lines(&[FEE]).len(), 25 + 1);
        assert_eq!(lines(&[FEE, MAY_BORROW]), [""; 0]);
    }

    /// FU-0045. Each side can be told from the other, also where they are equally long.
    #[test]
    fn each_side_gives_its_own_lines() {
        let moved = |last: &str| format!("one\ntwo\nthree\nfour\nfive\n{last}\n");
        let base = [
            FixtureFile::file("a.md", "same\nof the base\n"),
            FixtureFile::file("b.md", "only in the base\n"),
            FixtureFile::file("old.md", moved("old")),
        ];
        let head = [
            FixtureFile::file("a.md", "same\nof the head\n"),
            FixtureFile::file("c.md", "only in the head"),
            FixtureFile::file("new.md", moved("new")),
        ];
        let (fixture, ends) = change(&base, &head);
        // The checkout has other texts by now.
        for path in ["a.md", "b.md", "c.md", "old.md", "new.md"] {
            fs::write(fixture.folder().join(path), "edited\n").unwrap();
        }
        let world = World::at(&fixture, &ends.head);
        let diff = world.diff(1, &[], Extent::Context).unwrap();
        let lines = |lines: &[&str]| lines.iter().map(|&line| line.to_owned()).collect();
        let expected = [
            (
                "a.md",
                lines(&["1 1  same", "2 . -of the base", ". 2 +of the head"]),
            ),
            ("b.md", lines(&["1 . -only in the base"])),
            ("c.md", lines(&[". 1 +only in the head"])),
            (
                "new.md",
                lines(&[
                    "3 3  three",
                    "4 4  four",
                    "5 5  five",
                    "6 . -old",
                    ". 6 +new",
                ]),
            ),
        ];
        assert_eq!(told(&diff), expected);
        let from = RepoPath::new("old.md").unwrap();
        let expected = [
            FileStatus::Modified,
            FileStatus::Deleted,
            FileStatus::Added,
            FileStatus::Renamed { from },
        ];
        let statuses: Vec<_> = diff.files.into_iter().map(|file| file.status).collect();
        assert_eq!(statuses, expected);
    }

    #[test]
    fn a_change_that_the_step_doesnt_have_is_refused_before_a_text_is_read() {
        let (fixture, world) = fixture();
        let blob = world.blob(LOANS);
        fixture.repository.remove(&blob).unwrap();
        let unread = world.diff(1, &[], Extent::Context);
        assert!(matches!(unread, Err(ReadError::Repo(_))), "{unread:?}");
        let glossary = "file:GLOSSARY.md";
        for unknown in [
            glossary,
            "file:crates/lending/src/loans.rs",
            "package:web",
            "function:crates/lending/src/loans.rs//fe",
            "function:crates/lending/src/loans.rs//fees",
        ] {
            let refused = world.diff(1, &[FEE, unknown], Extent::Context);
            let id = BlockId::parse(unknown).unwrap();
            assert_eq!(refused, Err(ReadError::UnknownChange(id)));
        }
        let id = BlockId::parse(glossary).unwrap();
        let told = ReadError::UnknownChange(id).to_string();
        assert_eq!(told, "file:GLOSSARY.md is no change of the Step");
    }

    /// Two Files of one Step, with a change hidden in each.
    #[test]
    fn each_file_loses_its_own_hidden_changes_only() {
        let (_fixture, world) = fixture();
        let hidden = ["file:GLOSSARY.md", "file:docs/risks.md"];
        let diff = world.diff(3, &hidden, Extent::Context).unwrap();
        let empty: Vec<_> = told(&diff)
            .iter()
            .map(|(_, lines)| lines.is_empty())
            .collect();
        assert_eq!(empty, [true, false, false, true]);
    }

    #[test]
    fn a_step_that_isnt_there_and_a_pull_request_that_isnt_open_are_refused() {
        let (fixture, world) = fixture();
        let unknown = ReadError::UnknownStep(step(4));
        assert_eq!(unknown.to_string(), "there is no Step 4");
        assert_eq!(world.diff(4, &[], Extent::Context), Err(unknown.clone()));
        assert_eq!(world.diff(4, &[FEE], Extent::Context), Err(unknown));
        let checkout = fixture.repository.folder();
        world.service.open_repository(checkout).unwrap();
        for number in [1, 4] {
            let refused = world.diff(number, &[], Extent::Context);
            assert_eq!(refused, Err(ReadError::NotOpen));
        }
    }

    #[test]
    fn a_file_with_no_hunks_has_its_reason_and_the_others_have_their_lines() {
        let big = |byte: u8| vec![byte; 2_000_001];
        let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
        let base = [
            FixtureFile::file("binary.md", b"a\0"),
            FixtureFile::file("large.md", big(b'a')),
            FixtureFile::link("link.md", "one"),
            FixtureFile::file("mode.md", "mode\n"),
            FixtureFile::file("moved.md", "moved\n"),
            FixtureFile::submodule("sub.md", &commit("1")),
            FixtureFile::file("text.md", "one\n"),
        ];
        let head = [
            FixtureFile::file("binary.md", b"b\0"),
            FixtureFile::file("empty.md", ""),
            FixtureFile::file("large.md", big(b'b')),
            FixtureFile::link("link.md", "two"),
            FixtureFile::executable("mode.md", "mode\n"),
            FixtureFile::file("moved-on.md", "moved\n"),
            FixtureFile::submodule("sub.md", &commit("2")),
            FixtureFile::file("text.md", "two\n"),
        ];
        let (fixture, ends) = change(&base, &head);
        let world = World::at(&fixture, &ends.head);
        let expected = |last: FileLines| {
            [
                FileLines::NoHunks(NoHunks::Binary),
                FileLines::NoHunks(NoHunks::Empty),
                FileLines::NoHunks(NoHunks::TooLarge),
                FileLines::NoHunks(NoHunks::Link),
                FileLines::NoHunks(NoHunks::Mode),
                FileLines::NoHunks(NoHunks::Renamed),
                FileLines::NoHunks(NoHunks::Submodule),
                last,
            ]
        };
        let diff = world.diff(1, &[], Extent::Context).unwrap();
        let files: Vec<_> = diff.files.iter().map(|file| file.lines.clone()).collect();
        assert_eq!(files[..7], expected(FileLines::TooMuch)[..7]);
        assert_eq!(tell(&files[7]), ["1 . -one", ". 1 +two"]);
        assert!(diff.files[..7].iter().all(|file| file.changes.is_empty()));
        // The limit takes no reason away.
        assert_eq!(world.within(1, 0, &[]), expected(FileLines::TooMuch));

        // By change it is the same.
        let lines =
            |diff: StepDiff| -> Vec<_> { diff.files.into_iter().map(|file| file.lines).collect() };
        let by_change = world.service.diff_by_change(step(1)).unwrap();
        assert_eq!(lines(by_change), files);
        let without = world
            .service
            .diff_by_change_within(step(1), ByteCount::new(0))
            .unwrap();
        assert_eq!(lines(without), expected(FileLines::TooMuch));
    }

    /// Which Files of the Step were read in full. The hidden ones and those beyond the limit say so
    /// too, and one that was moved says it at its new path, whichever side it is about.
    #[test]
    fn each_file_says_whether_its_code_was_read_in_full() {
        let long = "// The same in both, so that a moved File is seen as one.\n".repeat(9);
        let broken = format!("fn c() {{}}\n)\n{long}");
        let sound = format!("fn c() {{}}\n{long}");
        let base = [
            FixtureFile::file("a.rs", "fn a() {}\n"),
            FixtureFile::file("b.rs", "fn b() {}\n)\n"),
            FixtureFile::file("old.rs", &broken),
        ];
        let head = [
            FixtureFile::file("a.rs", "fn a2() {}\n"),
            FixtureFile::file("b.rs", "fn b2() {}\n"),
            FixtureFile::file("moved.rs", &sound),
        ];
        let (fixture, ends) = change(&base, &head);
        let world = World::at(&fixture, &ends.head);
        let read = |hidden: &[&str], limit| {
            let limit = ByteCount::new(limit);
            let service = &world.service;
            let diff = service.diff_within(step(1), &ids(hidden), Extent::Context, limit);
            let files = diff.unwrap().files.into_iter();
            let files = files.map(|file| (file.path.to_string(), file.is_read_in_full));
            files.collect::<Vec<_>>()
        };
        let expected = [("a.rs", true), ("b.rs", false), ("moved.rs", false)];
        let expected = expected.map(|(path, is_in_full)| (path.to_owned(), is_in_full));
        assert_eq!(read(&[], u64::MAX), expected);
        assert_eq!(read(&[], 0), expected);
        let diff = world.diff(1, &[], Extent::Context).unwrap();
        let all: Vec<_> = diff.files[1]
            .changes
            .iter()
            .map(|it| it.id.to_string())
            .collect();
        let all: Vec<_> = all.iter().map(String::as_str).collect();
        assert_eq!(read(&all, u64::MAX), expected);
    }

    /// The lines of each File by its changes.
    #[test]
    fn by_change_each_change_has_its_own_lines_and_all_else_is_as_before() {
        let (fixture, world) = fixture();
        for number in [1, 2, 3] {
            let by_change = world.service.diff_by_change(step(number)).unwrap();
            let mut before = world.diff(number, &[], Extent::Context).unwrap();
            for (file, other) in by_change.files.iter().zip(&mut before.files) {
                let FileLines::Runs(runs) = &file.lines else {
                    panic!("{:?}", file.lines);
                };
                let own = |run: &LineRun| run.change().cloned();
                let mut given: Vec<_> = runs.iter().filter_map(own).collect();
                given.dedup();
                let listed: Vec<_> = file.changes.iter().map(|its| its.id.clone()).collect();
                assert_eq!(given, listed);
                other.lines = file.lines.clone();
            }
            assert_eq!(by_change, before);
        }
        let diff = world.service.diff_by_change(step(1)).unwrap();
        let all = [&DOC[..], &["~"], &BODY[..]].concat();
        assert_eq!(tell(&diff.files[0].lines), all);

        let service = &world.service;
        let unknown = ReadError::UnknownStep(step(4));
        assert_eq!(service.diff_by_change(step(4)), Err(unknown));
        service
            .open_repository(fixture.repository.folder())
            .unwrap();
        assert_eq!(service.diff_by_change(step(1)), Err(ReadError::NotOpen));
    }

    #[test]
    fn an_object_that_has_gone_since_is_the_error_of_git() {
        let one = FixtureFile::file("a.md", "one\n");
        let two = FixtureFile::file("a.md", "two\n");
        for (text, both) in [("one\n", true), ("two\n", true), ("two\n", false)] {
            let base = if both { &[one.clone()][..] } else { &[] };
            let (fixture, ends) = change(base, std::slice::from_ref(&two));
            let world = World::at(&fixture, &ends.head);
            let blob = fixture.object(ObjectKind::Blob, text.as_bytes()).unwrap();
            fixture.remove(&blob).unwrap();
            let missing = RepoError::MissingObject(blob.as_str().to_owned());
            let refused = world.diff(1, &[], Extent::Context);
            assert_eq!(refused, Err(ReadError::Repo(missing)));
        }
    }
}

mod limit {
    use super::*;

    /// Five Files of one Step. Each has one line of three letters, but for the second.
    fn five() -> (Fixture, World) {
        let texts = [
            ("a", "one"),
            ("b", "ten letter"),
            ("c", "two"),
            ("d", ""),
            ("e", "six"),
        ];
        let files = texts.map(|(name, text)| FixtureFile::file(&format!("{name}.md"), text));
        let (fixture, ends) = change(&[], &files);
        let world = World::at(&fixture, &ends.head);
        (fixture, world)
    }

    /// The first letter of the reason, or of the lines.
    fn short(files: &[FileLines]) -> String {
        let letters = files.iter().map(|file| match file {
            FileLines::Runs(runs) if runs.is_empty() => '0',
            FileLines::Runs(_) => 'L',
            FileLines::NoHunks(_) => 'N',
            FileLines::TooMuch => 'T',
        });
        letters.collect()
    }

    #[test]
    fn the_first_file_that_doesnt_fit_and_those_after_it_have_no_lines() {
        let (_fixture, world) = five();
        let line = size_of::<DiffLine>() as u64;
        for (limit, expected) in [
            (0, "TTTNT"),
            (line + 2, "TTTNT"),
            (line + 3, "LTTNT"),
            (2 * line + 12, "LTTNT"),
            (2 * line + 13, "LLTNT"),
            (4 * line + 18, "LLLNT"),
            (4 * line + 19, "LLLNL"),
        ] {
            assert_eq!(short(&world.within(1, limit, &[])), expected, "{limit}");
        }
    }

    #[test]
    fn every_line_counts_also_those_that_didnt_change() {
        let fixture = PullRequestFixture::new().unwrap();
        let world = World::at(&fixture.repository, &fixture.head);
        // Two runs, of 9 and 10 lines, with 439 bytes of text.
        let size = 19 * size_of::<DiffLine>() as u64 + 439;
        assert_eq!(short(&world.within(1, size, &[])), "L");
        assert_eq!(short(&world.within(1, size - 1, &[])), "T");
    }

    /// Security. Both changes have the one unchanged line, so it counts twice, and the File is
    /// beyond a limit that it would keep to otherwise.
    #[test]
    fn a_line_under_two_changes_counts_twice() {
        let base = FixtureFile::file("a.rs", "fn a() {}\n// kept\nfn b() {}\n");
        let head = FixtureFile::file("a.rs", "fn a() {1}\n// kept\nfn b() {2}\n");
        let last = FixtureFile::file("b.rs", "one");
        let (fixture, ends) = change(&[base], &[head, last]);
        let world = World::at(&fixture, &ends.head);
        let within = |limit| {
            let limit = ByteCount::new(limit);
            let diff = world.service.diff_by_change_within(step(1), limit).unwrap();
            let files = diff.files.into_iter().map(|file| file.lines);
            files.collect::<Vec<_>>()
        };
        let line = size_of::<DiffLine>() as u64;
        // Two lines of 9 letters, two of 10 and one of 7, that one twice.
        let size = 6 * line + 52;
        let all = within(size);
        assert_eq!(short(&all), "LT");
        let lines = [
            "1 . -fn a() {}",
            ". 1 +fn a() {1}",
            "2 2  // kept",
            "~",
            "2 2  // kept",
            "3 . -fn b() {}",
            ". 3 +fn b() {2}",
        ];
        assert_eq!(tell(&all[0]), lines);
        assert_eq!(short(&within(size - 1)), "TT");
        assert_eq!(short(&within(size + line + 3)), "LL");
        assert_eq!(short(&world.within(1, size - 1, &[])), "LL");
    }

    #[test]
    fn by_change_the_usual_limit_is_the_same() {
        let (_fixture, world) = five();
        let usual = world.service.diff_by_change(step(1));
        let within = world
            .service
            .diff_by_change_within(step(1), StepDiff::USUAL);
        assert_eq!(usual, within);
        assert_eq!(short(&[usual.unwrap().files[1].lines.clone()]), "L");
    }

    #[test]
    fn the_usual_limit_is_that_of_d_94() {
        assert_eq!(StepDiff::USUAL, ByteCount::new(500_000_000));
    }

    #[test]
    fn hiding_makes_room_and_a_file_with_all_hidden_is_never_too_much() {
        let (_fixture, world) = five();
        let limit = size_of::<DiffLine>() as u64 + 10;
        for (hidden, expected) in [
            (&["file:a.md"][..], "0LTNT"),
            (&["file:c.md"], "LT0NT"),
            (&["file:a.md", "file:b.md"], "00LNT"),
            (&["file:e.md"], "LTTN0"),
        ] {
            assert_eq!(short(&world.within(1, limit, hidden)), expected);
        }
    }

    #[test]
    fn a_file_without_lines_still_has_its_path_and_its_changes() {
        let (_fixture, world) = five();
        let (none, zero) = (BTreeSet::new(), ByteCount::new(0));
        let diff = world
            .service
            .diff_within(step(1), &none, Extent::Context, zero);
        let diff = diff.unwrap();
        assert_eq!(diff.files[1].path.as_str(), "b.md");
        assert_eq!(changes(&diff.files[1]), [("file:b.md".to_owned(), 1, 0)]);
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
