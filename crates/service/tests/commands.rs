//! What each command does to the state that the window and the Narrator share.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, Once};
use std::thread::{self, ThreadId};
use std::time::Duration;

use core_rules::model::{Indexer, IndexerTag, ParsedFile, RepoPath, StepContents, StepFile};
use core_rules::walk::{Event, EventKind, EventTime, OpenedStep, OpenedSteps};
use git::fixtures::{Fixture, FixtureFile};
use index::functions::rust::RustIndexer;
use index::functions::typescript::TypeScriptIndexer;
use service::api::commands::{OpenPullRequestError, OpenRepositoryError};
use service::api::{
    CommitId, Narration, Progress, PullRequestId, PullRequestState, Recent, RepoError, Service,
    StepNumber, Walkthrough,
};
use service::fixtures::{PullRequestFixture, files_of_head};
use service::folder::DataFolder;
use service::open::{OpenError, OpenWarning, open_pull_request, open_pull_request_with};
use service::snapshot::Limits;
use store::state::{State, StateError};

/// A folder of the test's own, removed with it. Its path has no link in it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-c{}", NEXT.fetch_add(1, Ordering::Relaxed));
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

/// An Indexer that stops in the middle of an opening until it is let go.
#[derive(Default)]
struct Hold {
    /// Whether it was reached, and whether it was let go.
    now: Mutex<(bool, bool)>,
    changed: Condvar,
}

impl Hold {
    fn wait_until(&self, reached: impl Fn(&(bool, bool)) -> bool) {
        let limit = Duration::from_secs(60);
        let now = self.now.lock().unwrap();
        let waited = self
            .changed
            .wait_timeout_while(now, limit, |now| !reached(now));
        assert!(!waited.unwrap().1.timed_out());
    }

    fn let_go(&self) {
        self.now.lock().unwrap().1 = true;
        self.changed.notify_all();
    }
}

impl Indexer for Hold {
    fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
        RustIndexer.tag(path)
    }

    fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
        self.now.lock().unwrap().0 = true;
        self.changed.notify_all();
        self.wait_until(|now| now.1);
        RustIndexer.parse(path, bytes)
    }
}

/// The fixture, a folder for the data and a service on both.
struct World {
    fixture: PullRequestFixture,
    folder: Folder,
    service: Service,
    /// How often the listener was told.
    told: Arc<AtomicUsize>,
}

impl World {
    fn new() -> Self {
        Self::with(vec![])
    }

    /// The opening of the Pull request of each of these messages is held back. It has three
    /// Steps, as that of the fixture, and one more File of code.
    fn holding(messages: &[&str]) -> (Self, Vec<(CommitId, Arc<Hold>)>) {
        let mut fixture = PullRequestFixture::new().unwrap();
        let held: Vec<_> = messages
            .iter()
            .map(|message| (one_more(&mut fixture, message), Arc::<Hold>::default()))
            .collect();
        let world = Self::of(fixture, held.clone());
        (world, held)
    }

    fn with(held: Vec<(CommitId, Arc<Hold>)>) -> Self {
        Self::of(PullRequestFixture::new().unwrap(), held)
    }

    fn of(fixture: PullRequestFixture, held: Vec<(CommitId, Arc<Hold>)>) -> Self {
        let folder = Folder::new();
        let told = Arc::<AtomicUsize>::default();
        let count = told.clone();
        let listener = move || {
            count.fetch_add(1, Ordering::SeqCst);
        };
        let data = DataFolder::at(&folder.0).unwrap();
        let service = Service::with_opening(data, listener, move |checkout, head, data| {
            let Some((_, hold)) = held.iter().find(|(held, _)| held == head) else {
                return open_pull_request(checkout, head, data);
            };
            let indexers: [&(dyn Indexer + Sync); 2] = [&**hold, &TypeScriptIndexer];
            open_pull_request_with(checkout, head, data, &indexers, Limits::default())
        });
        Self {
            fixture,
            folder,
            service,
            told,
        }
    }

    fn checkout(&self) -> &Path {
        self.fixture.repository.folder()
    }

    /// With the Repository open.
    fn ready(self) -> Self {
        self.service.open_repository(self.checkout()).unwrap();
        self
    }

    /// The Pull request of the fixture, opened.
    fn open(&self) -> PullRequestState {
        self.service.open_pull_request(&self.fixture.head).unwrap()
    }

    /// As after a restart.
    fn restarted(&self) -> Service {
        Service::new(self.data(), || ())
    }

    fn data(&self) -> DataFolder {
        DataFolder::at(&self.folder.0).unwrap()
    }

    /// The folder of the fixture's files.
    fn files(&self) -> PathBuf {
        self.data().of_repository(self.checkout()).unwrap()
    }

    fn state(&self) -> State {
        State::open(&self.files(), self.checkout()).unwrap().state
    }

    /// What is stored of the Pull request with this head.
    fn events(&self, head: &CommitId) -> Vec<Event> {
        self.state().events(&self.id(head)).unwrap().events
    }

    fn id(&self, head: &CommitId) -> PullRequestId {
        PullRequestId {
            base: self.fixture.base.clone(),
            head: head.clone(),
        }
    }

    fn told(&self) -> usize {
        self.told.load(Ordering::SeqCst)
    }

    fn recent(&self) -> Option<Recent> {
        Recent::read(&self.folder.0)
    }
}

/// A Commit on the base with one File of code that no other has, so that it isn't in the cache.
fn one_more(fixture: &mut PullRequestFixture, message: &str) -> CommitId {
    let text = format!("fn more() {{}} // {message}\n");
    let file = FixtureFile::file("crates/lending/src/more.rs", text);
    let files = [files_of_head(), vec![file]].concat();
    let base = [&fixture.base];
    fixture.repository.commit(&base, message, &files).unwrap()
}

fn number(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}

fn event(kind: EventKind) -> Event {
    let at = EventTime::from_millis(1);
    Event { at, kind }
}

/// The Marker, and then for each Step whether it is Understood and its Narration.
fn told(walk: &Walkthrough) -> (u32, Vec<(bool, Option<&str>)>) {
    let steps = walk.steps().iter();
    let steps = steps.map(|step| (step.understood(), step.narration().map(Narration::text)));
    (walk.marker().get(), steps.collect())
}

/// Step 1 is understood and explained, Step 2 too, and the Marker is on Step 2.
fn marks(steps: &OpenedSteps) -> Vec<Event> {
    let [one, two, _] = steps.as_slice() else {
        unreachable!("{steps:?}");
    };
    let explained = |step: &OpenedStep, text: &str| EventKind::NarrationSet {
        key: step.key.clone(),
        narration: Narration::new(text.to_owned(), "n").unwrap(),
    };
    [
        EventKind::UnderstoodSet(one.key.clone()),
        explained(one, "first"),
        EventKind::UnderstoodSet(two.key.clone()),
        explained(two, "second"),
        EventKind::MarkerMoved(two.key.clone()),
    ]
    .map(event)
    .to_vec()
}

mod security {
    use super::*;

    #[test]
    fn given_a_link_in_place_of_the_folder_of_a_repository_then_it_isnt_opened() {
        let world = World::new();
        let (behind, link) = (Folder::new(), world.files());
        fs::remove_dir(&link).unwrap();
        std::os::unix::fs::symlink(&behind.0, &link).unwrap();
        let error = world.service.open_repository(world.checkout()).unwrap_err();
        assert!(matches!(error, OpenRepositoryError::Folder(_)), "{error}");
        assert_eq!(fs::read_dir(&behind.0).unwrap().count(), 0);
        let error = world.service.open_pull_request(&world.fixture.head);
        assert_eq!(error.unwrap_err(), OpenPullRequestError::NoRepository);
    }

    #[test]
    fn given_every_open_accepted_and_refused_then_nothing_in_the_repository_has_changed() {
        let world = World::new();
        let before = world.fixture.repository.contents().unwrap();
        let world = world.ready();
        world.open();
        let base = &world.fixture.base;
        world.service.open_pull_request(base).unwrap_err();
        world.service.call_off();
        assert!(world.fixture.repository.contents().unwrap() == before);
    }
}

mod opening {
    use super::*;

    #[test]
    fn a_repository_and_then_a_pull_request_make_it_the_open_one_at_step_1_with_0_of_3() {
        let world = World::new();
        assert_eq!(world.service.pull_request(), None);
        world.service.open_repository(world.checkout()).unwrap();
        assert_eq!(world.service.pull_request(), None);
        let state = world.open();
        assert_eq!(state.id(), &world.id(&world.fixture.head));
        assert_eq!(state.walkthrough.marker(), number(1));
        let progress = Progress {
            understood: 0,
            steps: 3,
        };
        assert_eq!(state.walkthrough.progress(), progress);
        assert_eq!(told(&state.walkthrough), (1, vec![(false, None); 3]));
        assert_eq!(state.opened.warnings, []);
        assert_eq!(world.service.pull_request(), Some(state));
    }

    #[test]
    fn without_a_repository_there_is_nothing_to_open_a_pull_request_from() {
        let world = World::new();
        let error = world.service.open_pull_request(&world.fixture.head);
        let error = error.unwrap_err();
        assert_eq!(error, OpenPullRequestError::NoRepository);
        assert_eq!(error.to_string(), "no Repository is open");
        assert_eq!(world.told(), 0);
    }

    #[test]
    fn an_open_that_fails_gives_its_error_and_leaves_everything_as_it_was() {
        let world = World::new().ready();
        let before = world.open();
        let recent = world.recent();
        let base = &world.fixture.base;
        let error = world.service.open_pull_request(base).unwrap_err();
        let expected = OpenError::NoParent(base.clone());
        assert_eq!(error, OpenPullRequestError::Open(expected));
        let nowhere = world.folder.0.join("nowhere");
        let error = world.service.open_repository(&nowhere).unwrap_err();
        let expected = RepoError::NotARepository(nowhere);
        assert_eq!(error, OpenRepositoryError::Repo(expected));
        assert_eq!(world.service.pull_request(), Some(before));
        assert_eq!(world.recent(), recent);
        // The Repository is still open too.
        world.open();
    }

    #[test]
    fn another_repository_closes_the_pull_request_and_pull_requests_are_then_its_own() {
        let world = World::new().ready();
        world.open();
        let mut other = Fixture::new().unwrap();
        let file = |text: &str| [FixtureFile::file("a.md", text)];
        let base = other.commit(&[], "base", &file("one\n")).unwrap();
        let head = other.commit(&[&base], "head", &file("two\n")).unwrap();
        world.service.open_repository(other.folder()).unwrap();
        assert_eq!(world.service.pull_request(), None);
        let state = world.service.open_pull_request(&head).unwrap();
        assert_eq!(state.id().head, head);
        let error = world.service.open_pull_request(&world.fixture.head);
        let unknown = RepoError::UnknownCommit(world.fixture.head.to_string());
        let expected = OpenPullRequestError::Open(OpenError::Repo(unknown));
        assert_eq!(error.unwrap_err(), expected);
    }

    #[test]
    fn a_copy_of_the_service_is_the_same_one() {
        let world = World::new().ready();
        let copy = world.service.clone();
        let state = thread::spawn({
            let head = world.fixture.head.clone();
            move || copy.open_pull_request(&head).unwrap()
        });
        let state = state.join().unwrap();
        assert_eq!(world.service.pull_request(), Some(state));
    }
}

mod opening_again {
    use super::*;

    fn count(events: &[Event]) -> usize {
        let opened = |event: &&Event| matches!(event.kind, EventKind::Opened(_));
        events.iter().filter(opened).count()
    }

    #[test]
    fn it_gives_what_was_left_and_adds_no_opened_event() {
        let world = World::new().ready();
        let before = now();
        let steps = OpenedSteps::from(&world.open().opened.steps);
        let head = &world.fixture.head;
        let stored = world.events(head);
        let [Event { at, kind }] = stored.as_slice() else {
            unreachable!("{stored:?}");
        };
        assert_eq!(kind, &EventKind::Opened(steps.clone()));
        assert!(before <= *at && *at <= now());
        let id = world.id(head);
        world.state().add(&id, &marks(&steps)).unwrap();
        let expected = vec![(true, Some("first")), (true, Some("second")), (false, None)];
        assert_eq!(told(&world.open().walkthrough), (2, expected.clone()));

        let service = world.restarted();
        assert_eq!(service.pull_request(), None);
        service.open_repository(world.checkout()).unwrap();
        let state = service.open_pull_request(head).unwrap();
        assert_eq!(told(&state.walkthrough), (2, expected));
        assert_eq!(service.pull_request(), Some(state));
        assert_eq!(count(&world.events(head)), 1);
        assert_eq!(world.events(head).len(), 6);
    }

    fn now() -> EventTime {
        let since = std::time::UNIX_EPOCH.elapsed().unwrap();
        EventTime::from_millis(i64::try_from(since.as_millis()).unwrap())
    }

    /// Step 2 held another File when it was marked.
    #[test]
    fn a_step_that_held_something_else_loses_its_mark_and_one_opened_event_is_added() {
        let world = World::new().ready();
        let other = Folder::new();
        let head = &world.fixture.head;
        let opened = open_pull_request(world.checkout(), head, &other.0).unwrap();
        let now = OpenedSteps::from(&opened.steps);
        let mut then = now.as_slice().to_vec();
        let path = RepoPath::new("tests/another.rs").unwrap();
        let file = StepFile::new(path, None, vec![]).unwrap();
        then[1].contents = StepContents::new(vec![file]).unwrap();
        let then = OpenedSteps::new(then).unwrap();
        let mut planted = vec![event(EventKind::Opened(then.clone()))];
        planted.extend(marks(&then));
        world.state().add(&world.id(head), &planted).unwrap();

        let state = world.open();
        let expected = vec![(true, Some("first")), (false, None), (false, None)];
        assert_eq!(told(&state.walkthrough), (2, expected));
        let stored = world.events(head);
        assert_eq!(stored.len(), planted.len() + 1);
        assert_eq!(stored[planted.len()].kind, EventKind::Opened(now));
        world.open();
        assert_eq!(world.events(head), stored);
    }
}

mod dropping {
    use super::*;

    /// Opens the held Pull request on a thread of its own, does this once the opening is in the
    /// middle, and lets it go. Gives its error.
    fn meanwhile(
        world: &World,
        (head, hold): &(CommitId, Arc<Hold>),
        act: impl FnOnce(),
    ) -> OpenPullRequestError {
        let service = world.service.clone();
        let running = {
            let head = head.clone();
            thread::spawn(move || service.open_pull_request(&head))
        };
        hold.wait_until(|now| now.0);
        act();
        hold.let_go();
        running.join().unwrap().unwrap_err()
    }

    #[test]
    fn when_a_second_open_is_done_first_then_the_first_is_dropped() {
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let mut second = None;
        let error = meanwhile(&world, &held[0], || second = Some(world.open()));
        assert_eq!(error, OpenPullRequestError::CalledOff);
        let words = "it was called off, or something else was opened since";
        assert_eq!(error.to_string(), words);
        assert_eq!(world.service.pull_request(), second);
        assert_eq!(world.events(&held[0].0), []);
        assert_eq!(world.events(&world.fixture.head).len(), 1);
        let recent = world.recent().unwrap().pull_request;
        assert_eq!(recent, Some(world.id(&world.fixture.head)));
        // Once for the Repository and once for the second.
        assert_eq!(world.told(), 2);
    }

    #[test]
    fn when_the_first_is_done_while_the_second_runs_then_the_first_is_dropped_too() {
        let (world, held) = World::holding(&["first", "second"]);
        let world = world.ready();
        let (second, hold) = held[1].clone();
        let service = world.service.clone();
        let mut running = None;
        let error = meanwhile(&world, &held[0], || {
            running = Some(thread::spawn(move || service.open_pull_request(&second)));
            hold.wait_until(|now| now.0);
        });
        assert_eq!(error, OpenPullRequestError::CalledOff);
        assert_eq!(world.service.pull_request(), None);
        held[1].1.let_go();
        let second = running.unwrap().join().unwrap().unwrap();
        assert_eq!(second.id().head, held[1].0);
        assert_eq!(world.service.pull_request(), Some(second));
        assert_eq!(world.events(&held[0].0), []);
    }

    #[test]
    fn one_that_is_called_off_is_dropped_and_the_open_one_stays_and_answers_all_the_while() {
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let before = world.open();
        let error = meanwhile(&world, &held[0], || {
            assert_eq!(world.service.pull_request(), Some(before.clone()));
            world.service.call_off();
            assert_eq!(world.service.pull_request(), Some(before.clone()));
        });
        assert_eq!(error, OpenPullRequestError::CalledOff);
        assert_eq!(world.service.pull_request(), Some(before));
        assert_eq!(world.events(&held[0].0), []);
        assert_eq!(world.told(), 3);
        // A call off is only for what has started.
        world.service.call_off();
        world.service.open_pull_request(&held[0].0).unwrap();
    }

    #[test]
    fn one_is_dropped_by_another_repository_and_not_by_one_that_cant_be_opened() {
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let other = PullRequestFixture::new().unwrap();
        let error = meanwhile(&world, &held[0], || {
            world
                .service
                .open_repository(other.repository.folder())
                .unwrap();
        });
        assert_eq!(error, OpenPullRequestError::CalledOff);
        assert_eq!(world.service.pull_request(), None);
        assert_eq!(world.events(&held[0].0), []);

        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let (head, hold) = &held[0];
        thread::scope(|scope| {
            let running = scope.spawn(|| world.service.open_pull_request(head));
            hold.wait_until(|now| now.0);
            let nowhere = world.folder.0.join("nowhere");
            world.service.open_repository(&nowhere).unwrap_err();
            hold.let_go();
            let state = running.join().unwrap().unwrap();
            assert_eq!(world.service.pull_request(), Some(state));
        });
    }

    /// One that is dropped says so, whatever else is wrong with it.
    #[test]
    fn one_that_fails_after_it_was_dropped_is_called_off() {
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let error = meanwhile(&world, &held[0], || {
            world.service.call_off();
            fs::remove_dir_all(world.checkout().join(".git/objects")).unwrap();
        });
        assert_eq!(error, OpenPullRequestError::CalledOff);
    }

    /// It fails before it has done anything, and it dropped the first when it started.
    #[test]
    fn a_second_open_that_fails_drops_the_first_too() {
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let before = world.open();
        let error = meanwhile(&world, &held[0], || {
            let base = &world.fixture.base;
            world.service.open_pull_request(base).unwrap_err();
        });
        assert_eq!(error, OpenPullRequestError::CalledOff);
        assert_eq!(world.service.pull_request(), Some(before));
    }
}

mod last_opened {
    use super::*;

    fn recent(checkout: &Path, pull_request: Option<PullRequestId>) -> Option<Recent> {
        let repository = checkout.canonicalize().unwrap();
        Some(Recent {
            repository,
            pull_request,
        })
    }

    #[test]
    fn a_restart_gives_nothing_then_the_repository_and_then_the_pull_request_too() {
        let world = World::new();
        let last = || world.restarted().last_opened();
        assert_eq!(last(), None);
        world.service.open_repository(world.checkout()).unwrap();
        assert_eq!(last(), recent(world.checkout(), None));
        world.open();
        let id = world.id(&world.fixture.head);
        assert_eq!(last(), recent(world.checkout(), Some(id)));
    }

    /// Orrery opens the Repository first and then the Pull request, and can be ended in between.
    #[test]
    fn the_same_repository_opened_again_keeps_the_pull_request_and_another_doesnt() {
        let world = World::new().ready();
        world.open();
        let service = world.restarted();
        let link = world.folder.0.join("link");
        std::os::unix::fs::symlink(world.checkout(), &link).unwrap();
        service.open_repository(&link).unwrap();
        assert_eq!(service.pull_request(), None);
        let id = world.id(&world.fixture.head);
        assert_eq!(service.last_opened(), recent(world.checkout(), Some(id)));
        let other = Fixture::new().unwrap();
        service.open_repository(other.folder()).unwrap();
        assert_eq!(service.last_opened(), recent(other.folder(), None));
    }

    #[test]
    fn a_repository_that_is_no_longer_there_gives_nothing() {
        let world = World::new().ready();
        world.open();
        fs::rename(world.checkout().join(".git"), world.checkout().join("gone")).unwrap();
        assert_eq!(world.restarted().last_opened(), None);
        fs::rename(world.checkout().join("gone"), world.checkout().join(".git")).unwrap();
        assert!(world.restarted().last_opened().is_some());
    }

    #[test]
    fn if_it_cant_be_kept_everything_opens_and_a_line_says_so() {
        listen();
        let world = World::new();
        fs::create_dir(world.folder.0.join("recent.json")).unwrap();
        let world = world.ready();
        world.open();
        assert_eq!(world.service.last_opened(), None);
        let lines = lines().into_iter();
        let warnings = lines.filter(|line| line.contains("what was opened last can't be kept"));
        assert_eq!(warnings.count(), 2);
    }
}

mod state_file {
    use super::*;

    #[test]
    fn if_it_cant_be_used_the_pull_request_opens_with_one_warning() {
        listen();
        let world = World::new().ready();
        fs::create_dir(world.files().join("state.sqlite")).unwrap();
        let state = world.open();
        assert_eq!(told(&state.walkthrough), (1, vec![(false, None); 3]));
        let warnings = &state.opened.warnings;
        assert!(
            matches!(
                warnings.as_slice(),
                [OpenWarning::StateUnusable(StateError::Unavailable { .. })]
            ),
            "{warnings:?}"
        );
        let line = "the marks of a Pull request can't be kept";
        assert_eq!(lines().iter().filter(|l| l.contains(line)).count(), 1);
        assert_eq!(world.service.pull_request(), Some(state));
    }

    /// The opening could still use it, so it has no warning of its own.
    #[test]
    fn if_it_cant_be_used_any_more_right_after_the_opening_there_is_one_warning_too() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let data = DataFolder::at(&folder.0).unwrap();
        let service = Service::with_opening(
            data,
            || (),
            |checkout, head, data| {
                let opened = open_pull_request(checkout, head, data);
                let file = data.join("state.sqlite");
                fs::remove_file(&file).unwrap();
                fs::create_dir(&file).unwrap();
                opened
            },
        );
        let checkout = fixture.repository.folder();
        service.open_repository(checkout).unwrap();
        let state = service.open_pull_request(&fixture.head).unwrap();
        let warnings = &state.opened.warnings;
        assert!(
            matches!(warnings.as_slice(), [OpenWarning::StateUnusable(_)]),
            "{warnings:?}"
        );
        assert_eq!(told(&state.walkthrough), (1, vec![(false, None); 3]));
    }

    /// The opening finds it sound, or sets it aside itself, and names it once either way.
    #[test]
    fn a_damaged_one_is_told_once_whoever_sets_it_aside() {
        for during in [false, true] {
            let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
            let data = DataFolder::at(&folder.0).unwrap();
            let files = data.of_repository(fixture.repository.folder()).unwrap();
            let file = files.join("state.sqlite");
            let service = Service::with_opening(data, || (), {
                let file = file.clone();
                move |checkout, head, data| {
                    if !during {
                        fs::write(&file, "no database").unwrap();
                    }
                    let opened = open_pull_request(checkout, head, data);
                    if during {
                        fs::write(&file, "no database").unwrap();
                    }
                    opened
                }
            });
            service
                .open_repository(fixture.repository.folder())
                .unwrap();
            let state = service.open_pull_request(&fixture.head).unwrap();
            let aside = files.join("state.damaged-1.sqlite");
            let warnings = &state.opened.warnings;
            assert_eq!(warnings, &[OpenWarning::StateSetAside(aside)], "{during}");
            assert_eq!(state.walkthrough.progress().steps, 3);
        }
    }
}

mod listener {
    use super::*;

    #[test]
    fn it_is_told_once_after_each_accepted_command_and_never_after_a_refused_one() {
        let world = World::new();
        let head = &world.fixture.head;
        world.service.open_pull_request(head).unwrap_err();
        world.service.open_repository(&world.folder.0).unwrap_err();
        assert_eq!(world.told(), 0);
        world.service.open_repository(world.checkout()).unwrap();
        assert_eq!(world.told(), 1);
        world.open();
        assert_eq!(world.told(), 2);
        world.service.clone().call_off();
        assert_eq!(world.told(), 3);
        world
            .service
            .open_pull_request(&world.fixture.base)
            .unwrap_err();
        world.service.pull_request();
        world.service.last_opened();
        assert_eq!(world.told(), 3);
    }

    /// It asks from inside, which would never end if a lock was held.
    #[test]
    fn it_can_ask_what_is_open_and_finds_the_new_state() {
        let fixture = PullRequestFixture::new().unwrap();
        let folder = Folder::new();
        let seen = Arc::new(Mutex::new((None::<Service>, vec![])));
        let service = Service::new(DataFolder::at(&folder.0).unwrap(), {
            let seen = seen.clone();
            move || {
                let mut seen = seen.lock().unwrap();
                let state = seen.0.as_ref().unwrap().pull_request();
                seen.1.push(state.map(|state| state.id().head.clone()));
            }
        });
        seen.lock().unwrap().0 = Some(service.clone());
        service
            .open_repository(fixture.repository.folder())
            .unwrap();
        service.open_pull_request(&fixture.head).unwrap();
        let seen = std::mem::take(&mut *seen.lock().unwrap());
        assert_eq!(seen.1, [None, Some(fixture.head)]);
    }

    #[test]
    fn one_that_panics_leaves_a_service_that_still_works() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let data = DataFolder::at(&folder.0).unwrap();
        let service = Service::new(data, || unreachable!("on purpose"));
        for _ in 0..2 {
            let copy = service.clone();
            let checkout = fixture.repository.folder().to_owned();
            let end = thread::spawn(move || copy.open_repository(&checkout));
            assert!(end.join().is_err());
        }
        assert!(service.last_opened().is_some());
        assert_eq!(service.pull_request(), None);
    }
}

mod log_lines {
    use super::*;

    /// The lines of the commands themselves, without how long they took.
    fn commands() -> Vec<String> {
        let own = lines().into_iter();
        let own = own.filter(|line| line.contains(" a command "));
        let short = own.map(|line| {
            let (start, rest) = line.split_once(" ms=").unwrap();
            let (ms, rest) = rest.split_once(' ').unwrap();
            ms.parse::<u64>().unwrap();
            format!("{start} {rest}")
        });
        short.collect()
    }

    #[test]
    fn each_command_writes_one_line_with_its_name_its_duration_and_its_outcome() {
        listen();
        let world = World::new();
        let nowhere = world.folder.0.join("no\nwhere");
        world.service.open_repository(&nowhere).unwrap_err();
        let world = world.ready();
        world.open();
        world
            .service
            .open_pull_request(&world.fixture.base)
            .unwrap_err();
        world.service.call_off();
        let line = |command: &str, outcome: &str| {
            format!("INFO a command command={command} outcome={outcome}")
        };
        let reason = |text: String| format!("refused reason={text:?}");
        let no_checkout = reason(format!("{} is not a git checkout", nowhere.display()));
        let base = &world.fixture.base;
        let no_parent = reason(format!(
            "the Commit {base} has no parent to compare it with"
        ));
        assert_eq!(
            commands(),
            [
                line("open_repository", &no_checkout),
                line("open_repository", "done"),
                line("open_pull_request", "done"),
                line("open_pull_request", &no_parent),
                line("call_off", "done"),
            ]
        );
    }

    #[test]
    fn the_duration_is_that_of_the_whole_command() {
        listen();
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let (head, hold) = &held[0];
        thread::scope(|scope| {
            scope.spawn(|| {
                hold.wait_until(|now| now.0);
                thread::sleep(Duration::from_millis(50));
                hold.let_go();
            });
            world.service.open_pull_request(head).unwrap();
        });
        let line = lines().pop().unwrap();
        let ms = line.split(" ms=").nth(1).unwrap().split(' ').next();
        assert!(ms.unwrap().parse::<u64>().unwrap() >= 50, "{line}");
    }
}

/// Keeps every log line of this run with the thread that wrote it, on one line as a logger would.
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

/// Has to be called before the first command.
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
