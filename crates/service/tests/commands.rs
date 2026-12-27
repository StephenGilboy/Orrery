//! What each command does to the state that the window and the Narrator share.
#![cfg(test)]
#![cfg(feature = "fixtures")]

#[path = "commands/annotations.rs"]
mod annotations;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, Once};
use std::thread::{self, ThreadId};
use std::time::Duration;

use core_rules::model::{Indexer, IndexerTag, ParsedFile, RepoPath, Side, StepContents, StepFile};
use core_rules::walk::{
    Event, EventKind, EventTime, LitUp, MapPlace, OpenedStep, OpenedSteps, View,
};
use git::fixtures::{Fixture, FixtureFile};
use index::functions::rust::RustIndexer;
use index::functions::typescript::TypeScriptIndexer;
use rusqlite::Connection;
use service::api::commands::{CommandError, OpenPullRequestError, OpenRepositoryError};
use service::api::{
    Command, CommitId, Narration, Progress, PullRequestId, PullRequestState, Recent, RepoError,
    Service, StepNumber, WalkError, Walkthrough,
};
use service::fixtures::{PullRequestFixture, files_of_base, files_of_head};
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

    /// Those that the condition names can't be read any more.
    fn break_events(&self, which: &str) {
        let sqlite = Connection::open(self.files().join("state.sqlite")).unwrap();
        let sql = format!("UPDATE events SET event = 'x' WHERE {which}");
        sqlite.execute(&sql, []).unwrap();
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

    /// A command on the Pull request of the fixture.
    fn walk(&self, command: Command) -> Result<PullRequestState, CommandError> {
        self.service.walk(&self.id(&self.fixture.head), command)
    }

    /// The Pull request of the fixture, as a restart gives it back.
    fn after_restart(&self) -> PullRequestState {
        let service = self.restarted();
        let last = service.last_opened().unwrap();
        service.open_repository(&last.repository).unwrap();
        let head = last.pull_request.unwrap().head;
        service.open_pull_request(&head).unwrap()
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

fn narrate(step: u32, text: &str) -> Command {
    Command::SetNarration {
        step: number(step),
        text: text.to_owned(),
        annotations: vec![],
        by: "secretname".to_owned(),
    }
}

/// A Tour of one View, with a secret in each of its texts.
fn set_tour() -> Command {
    let place = |text: &str| MapPlace::parse(text).unwrap();
    let label = Some("secretlabel".to_owned());
    let lit = LitUp::new(place("function:secretfile//secretname"), label).unwrap();
    let words = "secretwords".to_owned();
    let view = View::new(place("file:secretfile"), Side::Head, vec![lit], words);
    Command::SetTour {
        views: vec![view.unwrap()],
        by: "secretwriter".to_owned(),
    }
}

/// One command of each sort that is accepted, and what `told` says after each.
type Told = (u32, Vec<(bool, Option<&'static str>)>);

fn accepted() -> Vec<(Command, Told)> {
    let nothing = (false, None);
    vec![
        (Command::MoveMarker(number(2)), (2, vec![nothing; 3])),
        (
            Command::SetUnderstood(number(3)),
            (2, vec![nothing, nothing, (true, None)]),
        ),
        (
            narrate(1, "why"),
            (2, vec![(false, Some("why")), nothing, (true, None)]),
        ),
        (
            Command::ClearUnderstood(number(3)),
            (2, vec![(false, Some("why")), nothing, nothing]),
        ),
    ]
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
        for (command, _) in accepted() {
            world.walk(command).unwrap();
        }
        world.walk(narrate(4, "why")).unwrap_err();
        assert!(world.fixture.repository.contents().unwrap() == before);
    }

    /// The words are in the title, a File, the Narration and the name of who wrote it.
    #[test]
    fn given_words_in_narration_and_source_then_no_line_of_a_command_holds_one_of_them() {
        listen();
        let mut fixture = PullRequestFixture::new().unwrap();
        let head = one_more(&mut fixture, "secretsource");
        let world = World::of(fixture, vec![]).ready();
        world.service.open_pull_request(&head).unwrap();
        let id = world.id(&head);
        let start = commands().len();
        let walk = |command| world.service.walk(&id, command);
        walk(narrate(1, "secretwhy")).unwrap();
        walk(narrate(4, "secretwhy")).unwrap_err();
        walk(narrate(1, &"secretwhy ".repeat(401))).unwrap_err();
        world.walk(narrate(1, "secretwhy")).unwrap_err();
        fs::remove_file(world.files().join("state.sqlite")).unwrap();
        let error = walk(narrate(1, "secretwhy")).unwrap_err();
        assert!(matches!(error, CommandError::NotKept(_)), "{error}");
        let lines = lines();
        let own: Vec<_> = lines
            .iter()
            .filter(|l| l.contains("=set_narration "))
            .collect();
        assert_eq!((own.len(), commands().len()), (5, start + 5));
        for line in &lines {
            assert!(!line.contains("secret") && !line.contains('\n'), "{line}");
        }
    }

    #[test]
    fn given_a_hundred_narrations_for_one_step_then_one_is_stored() {
        let world = World::new().ready();
        world.open();
        for n in 0..100 {
            world.walk(narrate(2, &format!("why {n}"))).unwrap();
        }
        assert_eq!(world.events(&world.fixture.head).len(), 2);
        let last = world.after_restart().walkthrough;
        let nothing = (false, None);
        assert_eq!(
            told(&last),
            (1, vec![nothing, (false, Some("why 99")), nothing])
        );
    }
}

mod tours {
    use super::*;

    #[test]
    fn until_svc_0011_setting_one_is_refused_and_nothing_is_stored_or_changed_or_logged_of_it() {
        listen();
        let world = World::new().ready();
        world.open();
        let before = world.walk(narrate(1, "why")).unwrap();
        let (events, told) = (world.events(&world.fixture.head), world.told());
        let error = world.walk(set_tour()).unwrap_err();
        assert_eq!(error, CommandError::NoToursYet);
        assert_eq!(error.to_string(), "a Tour can't be kept yet");
        assert_eq!(world.service.pull_request(), Some(before));
        assert_eq!(world.events(&world.fixture.head), events);
        assert_eq!(world.told(), told);
        let line = commands().pop().unwrap();
        for word in ["=set_tour ", "=refused "] {
            assert!(line.contains(word), "{line}");
        }
        assert!(!lines().iter().any(|line| line.contains("secret")));
    }

    #[test]
    fn with_nothing_open_it_is_refused_the_same() {
        let error = World::new().walk(set_tour()).unwrap_err();
        assert_eq!(error, CommandError::NoToursYet);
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

mod walking {
    use super::*;

    #[test]
    fn each_command_gives_the_new_state_and_a_restart_gives_it_back() {
        let world = World::new().ready();
        let opened = world.open().opened;
        for (command, expected) in accepted() {
            let before = millis();
            let state = world.walk(command).unwrap();
            assert_eq!(told(&state.walkthrough), expected);
            assert!(Arc::ptr_eq(&state.opened, &opened));
            let last = world.events(&world.fixture.head).pop().unwrap();
            assert!((before..=millis()).contains(&last.at.millis()));
            let again = world.after_restart();
            assert_eq!(again.walkthrough, state.walkthrough);
            assert_eq!(world.service.pull_request(), Some(state));
        }
        let state = world.service.pull_request().unwrap();
        let step = &state.walkthrough.steps()[0];
        let by = step.narration().unwrap().by().unwrap();
        assert_eq!(by.as_str(), "secretname");
    }

    fn millis() -> i64 {
        let since = std::time::UNIX_EPOCH.elapsed().unwrap();
        i64::try_from(since.as_millis()).unwrap()
    }

    /// Does this, which is refused with this error, and sees that nothing changed.
    fn refused(world: &World, of: &PullRequestId, command: Command, expected: &CommandError) {
        let everything = || {
            let events = world.events(&world.fixture.head);
            (world.service.pull_request(), events, world.told())
        };
        let before = everything();
        let error = world.service.walk(of, command).unwrap_err();
        assert_eq!(&error, expected);
        assert_eq!(everything(), before);
    }

    #[test]
    fn a_step_that_isnt_there_and_a_narration_of_the_wrong_length_are_refused_by_the_core() {
        let world = World::new().ready();
        world.open();
        world.walk(Command::SetUnderstood(number(1))).unwrap();
        let id = world.id(&world.fixture.head);
        let four = number(4);
        for command in [
            Command::MoveMarker(four),
            Command::SetUnderstood(four),
            Command::ClearUnderstood(four),
            narrate(4, "why"),
        ] {
            let expected = CommandError::Refused(WalkError::UnknownStep(four));
            refused(&world, &id, command, &expected);
        }
        let characters = 4001;
        for (text, expected) in [
            ("x".repeat(4001), WalkError::NarrationTooLong { characters }),
            (" ".to_owned(), WalkError::EmptyNarration),
        ] {
            refused(&world, &id, narrate(1, &text), &expected.into());
        }
        world.walk(narrate(1, &"x".repeat(4000))).unwrap();
    }

    #[test]
    fn another_pull_request_than_the_open_one_and_any_when_none_is_open_are_not_open() {
        let world = World::new();
        let id = world.id(&world.fixture.head);
        let all = || accepted().into_iter().map(|(command, _)| command);
        let not_open = CommandError::NotOpen;
        let words = "that Pull request is not the open one";
        assert_eq!(not_open.to_string(), words);
        for command in all() {
            assert_eq!(world.service.walk(&id, command).unwrap_err(), not_open);
        }
        let world = world.ready();
        for command in all() {
            refused(&world, &id, command, &not_open);
        }
        world.open();
        let other_base = PullRequestId {
            base: id.head.clone(),
            head: id.head.clone(),
        };
        for other in [world.id(&id.base), other_base] {
            for command in all() {
                refused(&world, &other, command, &not_open);
            }
        }
        // It was open, and another Repository is now.
        world.service.open_repository(world.checkout()).unwrap();
        for command in all() {
            refused(&world, &id, command, &not_open);
        }
    }

    #[test]
    fn while_an_open_is_held_back_every_command_on_the_open_one_answers() {
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        world.open();
        let (head, hold) = &held[0];
        thread::scope(|scope| {
            let running = scope.spawn(|| world.service.open_pull_request(head));
            hold.wait_until(|now| now.0);
            let commands = accepted().into_iter().map(|(command, expected)| {
                let state = world.walk(command);
                (
                    state.map(|state| told(&state.walkthrough) == expected),
                    Ok(true),
                )
            });
            let given: Vec<_> = commands.collect();
            hold.let_go();
            running.join().unwrap().unwrap();
            for (given, expected) in given {
                assert_eq!(given, expected);
            }
        });
        assert_eq!(world.service.pull_request().unwrap().id().head, *head);
        let last = accepted().pop().unwrap().1;
        assert_eq!(told(&world.open().walkthrough), last);
    }

    /// The window and the Narrator, both at once. Each thread has a Step of its own, so whatever
    /// the order is, what each of them did last has to be there.
    #[test]
    fn commands_from_several_threads_dont_undo_each_other() {
        for _ in 0..5 {
            let world = World::new().ready();
            world.open();
            let (service, id) = (&world.service, &world.id(&world.fixture.head));
            thread::scope(|scope| {
                for step in 1..=3 {
                    scope.spawn(move || {
                        for n in 1..=15 {
                            let state = service.walk(id, narrate(step, &format!("why {n}")));
                            let mark = Command::SetUnderstood(number(step));
                            let marked = service.walk(id, mark).unwrap();
                            for walk in [state.unwrap(), marked].map(|state| state.walkthrough) {
                                let own = &walk.steps()[step as usize - 1];
                                let text = own.narration().map(Narration::text);
                                assert_eq!(text, Some(format!("why {n}").as_str()));
                            }
                        }
                    });
                }
            });
            let shown = world.service.pull_request().unwrap().walkthrough;
            assert_eq!(told(&shown), (1, vec![(true, Some("why 15")); 3]));
            assert_eq!(world.after_restart().walkthrough, shown);
        }
    }

    /// Each Pull request has marks of its own.
    #[test]
    fn marks_stay_with_their_pull_request_when_another_is_opened() {
        let mut fixture = PullRequestFixture::new().unwrap();
        let other = one_more(&mut fixture, "other");
        let world = World::of(fixture, vec![]).ready();
        world.open();
        let one = world.walk(Command::SetUnderstood(number(1))).unwrap();
        let state = world.service.open_pull_request(&other).unwrap();
        assert_eq!(told(&state.walkthrough), (1, vec![(false, None); 3]));
        let on_other = world.id(&other);
        let command = Command::MoveMarker(number(3));
        world.service.walk(&on_other, command).unwrap();
        assert_eq!(world.open().walkthrough, one.walkthrough);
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

/// An open in two halves: its start, and its run later or on another thread.
mod starting {
    use super::*;

    const CALLED_OFF: OpenPullRequestError = OpenPullRequestError::CalledOff;

    /// A Repository whose one Pull request no other has.
    fn another() -> (Fixture, CommitId) {
        let mut other = Fixture::new().unwrap();
        let file = |text: &str| [FixtureFile::file("a.md", text)];
        let base = other.commit(&[], "base", &file("one\n")).unwrap();
        let head = other.commit(&[&base], "head", &file("two\n")).unwrap();
        (other, head)
    }

    /// This Repository is the open one with no Pull request, also for a restart, and this Pull
    /// request can be opened in it.
    fn only_repository(service: &Service, checkout: &Path, head: &CommitId) {
        assert_eq!(service.pull_request(), None);
        let repository = checkout.canonicalize().unwrap();
        let expected = Recent {
            repository,
            pull_request: None,
        };
        assert_eq!(service.last_opened(), Some(expected));
        let state = service.open_pull_request(head).unwrap();
        assert_eq!(state.id().head, *head);
    }

    /// The Pull request of the fixture is open, also for a restart, and so is its Repository.
    fn only_the_fixture(world: &World, state: &PullRequestState) {
        let id = world.id(&world.fixture.head);
        assert_eq!(state.id(), &id);
        assert_eq!(world.service.pull_request().as_ref(), Some(state));
        let expected = Recent {
            repository: world.checkout().canonicalize().unwrap(),
            pull_request: Some(id),
        };
        assert_eq!(world.recent(), Some(expected));
        world.open();
    }

    /// It is a checkout only after the start.
    #[test]
    fn a_repository_isnt_looked_at_until_it_is_run_and_then_opens_on_another_thread() {
        let world = World::new();
        let (git, gone) = (world.checkout().join(".git"), world.folder.0.join("gone"));
        fs::rename(&git, &gone).unwrap();
        let started = world.service.start_repository(world.checkout());
        fs::rename(&gone, &git).unwrap();
        let given = thread::spawn(move || started.run()).join().unwrap();
        assert_eq!(given, Ok(()));
        only_repository(&world.service, world.checkout(), &world.fixture.head);
    }

    #[test]
    fn a_pull_request_isnt_read_until_it_is_run_and_then_opens_on_another_thread() {
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let (head, hold) = &held[0];
        let started = world.service.start_pull_request(head).unwrap();
        assert!(!hold.now.lock().unwrap().0);
        assert_eq!(world.service.pull_request(), None);
        let running = thread::spawn(move || started.run());
        hold.wait_until(|now| now.0);
        hold.let_go();
        let state = running.join().unwrap().unwrap();
        assert_eq!(state.id(), &world.id(head));
        assert_eq!(state.walkthrough.progress().steps, 3);
        assert_eq!(world.service.pull_request(), Some(state));
        assert_eq!(world.events(head).len(), 1);
    }

    #[test]
    fn what_cant_be_opened_says_so_when_it_is_run() {
        let world = World::new().ready();
        let before = world.open();
        let nowhere = world.folder.0.join("nowhere");
        let error = world.service.start_repository(&nowhere).run();
        let expected = RepoError::NotARepository(nowhere);
        assert_eq!(error, Err(OpenRepositoryError::Repo(expected)));
        let base = &world.fixture.base;
        let started = world.service.start_pull_request(base).unwrap();
        let expected = OpenError::NoParent(base.clone());
        assert_eq!(started.run(), Err(OpenPullRequestError::Open(expected)));
        only_the_fixture(&world, &before);
    }

    #[test]
    fn of_two_repositories_the_one_that_started_last_is_open_whichever_is_run_first() {
        for in_order in [true, false] {
            let (world, (other, head)) = (World::new(), another());
            let first = world.service.start_repository(world.checkout());
            let second = world.service.start_repository(other.folder());
            if in_order {
                assert_eq!((first.run(), second.run()), (Ok(()), Ok(())));
            } else {
                assert_eq!(second.run(), Ok(()));
                assert_eq!(first.run(), Err(OpenRepositoryError::CalledOff));
            }
            only_repository(&world.service, other.folder(), &head);
        }
    }

    #[test]
    fn of_two_pull_requests_the_one_that_started_last_is_open_whichever_is_run_first() {
        for in_order in [true, false] {
            let mut fixture = PullRequestFixture::new().unwrap();
            let one = one_more(&mut fixture, "one");
            let world = World::of(fixture, vec![]).ready();
            let first = world.service.start_pull_request(&one).unwrap();
            let last = &world.fixture.head;
            let second = world.service.start_pull_request(last).unwrap();
            let (first, second) = if in_order {
                (first.run(), second.run())
            } else {
                let second = second.run();
                (first.run(), second)
            };
            assert_eq!(first, Err(CALLED_OFF));
            assert_eq!(world.events(&one), []);
            only_the_fixture(&world, &second.unwrap());
        }
    }

    #[test]
    fn a_pull_request_that_starts_after_a_repository_opens_in_the_one_that_was_open() {
        for in_order in [true, false] {
            let world = World::new().ready();
            let (other, _) = another();
            let repository = world.service.start_repository(other.folder());
            let head = &world.fixture.head;
            let pull_request = world.service.start_pull_request(head).unwrap();
            let (repository, state) = if in_order {
                (repository.run(), pull_request.run())
            } else {
                let state = pull_request.run();
                (repository.run(), state)
            };
            assert_eq!(repository, Err(OpenRepositoryError::CalledOff));
            only_the_fixture(&world, &state.unwrap());
        }
    }

    #[test]
    fn a_repository_that_starts_after_a_pull_request_is_open_in_the_end_either_way() {
        for in_order in [true, false] {
            let world = World::new().ready();
            let (other, other_head) = another();
            let head = &world.fixture.head;
            let pull_request = world.service.start_pull_request(head).unwrap();
            let repository = world.service.start_repository(other.folder());
            if in_order {
                only_the_fixture_was_opened(&world, &pull_request.run().unwrap());
                assert_eq!(repository.run(), Ok(()));
            } else {
                assert_eq!(repository.run(), Ok(()));
                assert_eq!(pull_request.run(), Err(CALLED_OFF));
                assert_eq!(world.events(head), []);
            }
            only_repository(&world.service, other.folder(), &other_head);
        }
    }

    /// Without opening it again, which would drop what has started.
    fn only_the_fixture_was_opened(world: &World, state: &PullRequestState) {
        assert_eq!(state.id(), &world.id(&world.fixture.head));
        assert_eq!(world.service.pull_request().as_ref(), Some(state));
    }

    #[test]
    fn without_a_repository_a_pull_request_is_refused_at_its_start_and_drops_nothing() {
        listen();
        let world = World::new();
        let repository = world.service.start_repository(world.checkout());
        let early = world.service.start_pull_request(&world.fixture.head);
        assert_eq!(early.err(), Some(OpenPullRequestError::NoRepository));
        let refused = "outcome=refused reason=\"no Repository is open\"";
        let line = format!("INFO a command command=open_pull_request {refused}");
        assert_eq!(commands(), [line]);
        assert_eq!(world.told(), 0);
        assert_eq!(repository.run(), Ok(()));
        only_repository(&world.service, world.checkout(), &world.fixture.head);
    }

    #[test]
    fn a_call_off_drops_what_has_started_and_isnt_run_yet_and_nothing_that_starts_later() {
        let world = World::new().ready();
        let before = world.open();
        let (other, other_head) = another();
        let repository = world.service.start_repository(other.folder());
        world.service.call_off();
        assert_eq!(repository.run(), Err(OpenRepositoryError::CalledOff));
        let head = &world.fixture.head;
        let pull_request = world.service.start_pull_request(head).unwrap();
        world.service.call_off();
        assert_eq!(pull_request.run(), Err(CALLED_OFF));
        assert_eq!(world.service.pull_request(), Some(before));

        let pull_request = world.service.start_pull_request(head).unwrap();
        only_the_fixture(&world, &pull_request.run().unwrap());
        world.service.call_off();
        let repository = world.service.start_repository(other.folder());
        assert_eq!(repository.run(), Ok(()));
        only_repository(&world.service, other.folder(), &other_head);
    }

    /// As one does that is dropped in the middle. The folder for its files is there after it.
    #[test]
    fn what_was_dropped_before_its_run_does_its_work_all_the_same() {
        let (world, held) = World::holding(&["held"]);
        let world = world.ready();
        let (head, hold) = &held[0];
        let pull_request = world.service.start_pull_request(head).unwrap();
        world.service.call_off();
        hold.let_go();
        assert_eq!(pull_request.run(), Err(CALLED_OFF));
        assert!(hold.now.lock().unwrap().0);
        let all = world.files().parent().unwrap().to_owned();
        let folders = || fs::read_dir(&all).unwrap().count();
        let (other, before) = (another().0, folders());
        let repository = world.service.start_repository(other.folder());
        world.service.call_off();
        assert_eq!(folders(), before);
        assert_eq!(repository.run(), Err(OpenRepositoryError::CalledOff));
        assert_eq!(folders(), before + 1);
    }

    #[test]
    fn what_is_never_run_leaves_no_trace_and_the_next_open_works() {
        listen();
        let mut fixture = PullRequestFixture::new().unwrap();
        let one = one_more(&mut fixture, "one");
        let world = World::of(fixture, vec![]).ready();
        world.open();
        let (other, other_head) = another();
        let everything = || {
            let mut files: Vec<_> = fs::read_dir(world.files().parent().unwrap())
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .collect();
            files.sort();
            let shown = (world.service.pull_request(), world.recent(), files);
            (shown, world.events(&one), lines(), world.told())
        };
        let before = everything();
        drop(world.service.start_repository(other.folder()));
        drop(world.service.start_pull_request(&one).unwrap());
        assert!(everything() == before);
        assert_eq!(world.service.open_repository(other.folder()), Ok(()));
        only_repository(&world.service, other.folder(), &other_head);
    }

    #[test]
    fn a_pull_request_that_is_never_run_drops_what_started_before_it_and_a_repository_doesnt() {
        let world = World::new().ready();
        let head = &world.fixture.head;
        let (other, _) = another();
        let first = world.service.start_pull_request(head).unwrap();
        drop(world.service.start_repository(other.folder()));
        only_the_fixture_was_opened(&world, &first.run().unwrap());

        let first = world.service.start_pull_request(head).unwrap();
        let repository = world.service.start_repository(other.folder());
        drop(world.service.start_pull_request(head).unwrap());
        assert_eq!(first.run(), Err(CALLED_OFF));
        assert_eq!(repository.run(), Err(OpenRepositoryError::CalledOff));
        world.open();
    }

    #[test]
    fn each_that_is_run_writes_one_line_and_tells_the_listener_once_if_it_was_accepted() {
        listen();
        let world = World::new();
        let line = |command: &str, outcome: &str| {
            format!("INFO a command command={command} outcome={outcome}")
        };
        let dropped = "refused reason=\"it was called off, or something else was opened since\"";
        let first = world.service.start_repository(world.checkout());
        let second = world.service.start_repository(world.checkout());
        assert_eq!((commands(), world.told()), (vec![], 0));
        second.run().unwrap();
        assert_eq!(world.told(), 1);
        first.run().unwrap_err();
        assert_eq!(world.told(), 1);
        let head = &world.fixture.head;
        let first = world.service.start_pull_request(head).unwrap();
        let second = world.service.start_pull_request(head).unwrap();
        assert_eq!((commands().len(), world.told()), (2, 1));
        second.run().unwrap();
        assert_eq!(world.told(), 2);
        first.run().unwrap_err();
        assert_eq!(world.told(), 2);
        let expected = [
            line("open_repository", "done"),
            line("open_repository", dropped),
            line("open_pull_request", "done"),
            line("open_pull_request", dropped),
        ];
        assert_eq!(commands(), expected);
    }

    /// The opening of the Pull request is refused at once, so what takes long is the wait.
    #[test]
    fn the_duration_counts_from_the_start() {
        listen();
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        let refuse = |_: &Path, head: &CommitId, _: &Path| Err(OpenError::NoParent(head.clone()));
        let service = Service::with_opening(data, || (), refuse);
        let (other, head) = another();
        let wait = Duration::from_millis(50);
        let repository = service.start_repository(other.folder());
        thread::sleep(wait);
        repository.run().unwrap();
        assert!(last_duration() >= wait);
        let pull_request = service.start_pull_request(&head).unwrap();
        thread::sleep(wait);
        pull_request.run().unwrap_err();
        assert!(last_duration() >= wait);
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

    /// The Marker moves, and the other three are refused and change nothing.
    fn nothing_but_the_marker_is_accepted(world: &World) {
        for command in [
            Command::SetUnderstood(number(1)),
            Command::ClearUnderstood(number(1)),
            narrate(1, "why"),
        ] {
            let before = (world.service.pull_request(), world.told());
            let error = world.walk(command).unwrap_err();
            assert!(matches!(error, CommandError::NotKept(_)), "{error}");
            assert!(
                error.to_string().starts_with("it can't be kept: "),
                "{error}"
            );
            assert_eq!((world.service.pull_request(), world.told()), before);
        }
        let told = world.told();
        let state = world.walk(Command::MoveMarker(number(3))).unwrap();
        assert_eq!(state.walkthrough.marker(), number(3));
        assert_eq!(world.service.pull_request(), Some(state));
        assert_eq!(world.told(), told + 1);
        let line = commands().pop().unwrap();
        assert_eq!(line, "INFO a command command=move_marker outcome=not kept");
    }

    #[test]
    fn given_a_file_of_a_newer_orrery_then_only_the_marker_moves_and_the_file_stays_as_it_was() {
        listen();
        let world = World::new().ready();
        world.open();
        let file = world.files().join("state.sqlite");
        let mut bytes = fs::read(&file).unwrap();
        // Where SQLite keeps the version that its user gives.
        bytes[60..64].copy_from_slice(&99_u32.to_be_bytes());
        fs::write(&file, &bytes).unwrap();
        let state = world.open();
        let warnings = &state.opened.warnings;
        let [OpenWarning::StateUnusable(StateError::NewerSchema { version: 99, .. })] =
            warnings.as_slice()
        else {
            unreachable!("{warnings:?}");
        };
        nothing_but_the_marker_is_accepted(&world);
        assert!(fs::read(&file).unwrap() == bytes);
        assert_eq!(world.after_restart().walkthrough.marker(), number(1));
    }

    /// Another opening does that if the file is damaged, also one that is dropped then.
    #[test]
    fn given_a_file_that_is_set_aside_in_between_then_it_is_the_same_until_it_is_opened_again() {
        listen();
        let world = World::new().ready();
        world.open();
        world.walk(Command::SetUnderstood(number(2))).unwrap();
        let file = world.files().join("state.sqlite");
        fs::remove_file(&file).unwrap();
        fs::write(&file, "no database").unwrap();
        world.state();
        nothing_but_the_marker_is_accepted(&world);
        assert_eq!(world.events(&world.fixture.head), []);

        let state = world.open();
        assert_eq!(told(&state.walkthrough), (1, vec![(false, None); 3]));
        let state = world.walk(Command::SetUnderstood(number(1))).unwrap();
        assert_eq!(world.after_restart().walkthrough, state.walkthrough);
    }

    /// Somebody else reads for more than five seconds, which is as long as a write waits.
    #[test]
    fn if_one_write_fails_for_a_while_then_the_next_mark_is_kept_again() {
        let world = World::new().ready();
        let before = world.open();
        let reader = Connection::open(world.files().join("state.sqlite")).unwrap();
        reader.execute_batch("BEGIN; SELECT * FROM events").unwrap();
        let mark = || world.walk(Command::SetUnderstood(number(1)));
        let error = mark().unwrap_err();
        assert!(matches!(error, CommandError::NotKept(_)), "{error}");
        assert_eq!(world.service.pull_request(), Some(before));
        drop(reader);
        let state = mark().unwrap();
        assert_eq!(state.walkthrough.progress().understood, 1);
        assert_eq!(world.after_restart().walkthrough, state.walkthrough);
    }

    #[test]
    fn events_that_cant_be_read_are_told_with_their_counts_at_each_opening() {
        let world = World::new().ready();
        world.open();
        for (command, _) in accepted() {
            world.walk(command).unwrap();
        }
        world.break_events("subject = 'marker' OR subject LIKE 'narration:%'");
        let told_of = |opened, others| [OpenWarning::EventsUnreadable { opened, others }];
        for _ in 0..2 {
            let state = world.open();
            assert_eq!(state.opened.warnings, told_of(0, 2));
            assert_eq!(told(&state.walkthrough), (1, vec![(false, None); 3]));
        }
        // Without the Opened, what came before the new one counts for nothing.
        world.break_events("subject IS NULL");
        for _ in 0..2 {
            assert_eq!(world.open().opened.warnings, told_of(1, 2));
        }
        world.walk(Command::SetUnderstood(number(1))).unwrap();
        world.walk(Command::MoveMarker(number(2))).unwrap();
        let state = world.after_restart();
        assert_eq!(state.opened.warnings, told_of(1, 1));
        assert_eq!(state.walkthrough.progress().understood, 1);
    }

    #[test]
    fn an_opened_that_cant_be_read_is_told_also_when_all_else_can_be() {
        let world = World::new().ready();
        world.open();
        world.break_events("subject IS NULL");
        let (opened, others) = (1, 0);
        let told = [OpenWarning::EventsUnreadable { opened, others }];
        assert_eq!(world.open().opened.warnings, told);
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
        for (command, _) in accepted() {
            let before = world.told();
            world.walk(command).unwrap();
            assert_eq!(world.told(), before + 1);
        }
        world.walk(narrate(4, "why")).unwrap_err();
        world
            .service
            .open_pull_request(&world.fixture.base)
            .unwrap_err();
        world.service.pull_request();
        world.service.last_opened();
        assert_eq!(world.told(), 7);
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
        for (command, _) in accepted() {
            world.walk(command).unwrap();
        }
        world.walk(Command::MoveMarker(number(4))).unwrap_err();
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
                line("move_marker", "done"),
                line("set_understood", "done"),
                line("set_narration", "done"),
                line("clear_understood", "done"),
                line("move_marker", &reason("there is no Step 4".to_owned())),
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

/// How long the last command took, as its line says.
fn last_duration() -> Duration {
    let line = lines().pop().unwrap();
    let ms = line.split(" ms=").nth(1).unwrap().split(' ').next();
    Duration::from_millis(ms.unwrap().parse().unwrap())
}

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
