//! What changes something. Each command writes one line to the log, and is told to the listener
//! if it was accepted.

mod error;
mod explain;
mod resume;
mod started;

use std::convert::Infallible;
use std::fmt::Display;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use core_rules::walk::EventTime;
use git::repo::Repository;

use super::{
    Command, CommitId, OpenRepository, PullRequestId, PullRequestState, Recent, RepoError, Service,
    Turn,
};
use crate::open::ms;

pub use error::{CommandError, OpenPullRequestError, OpenRepositoryError};
pub use explain::{ExplainError, Explanation};
pub use started::{StartedPullRequest, StartedRepository};

impl Service {
    /// Opens the checkout in this folder: [`Service::start_repository`] and its run in one call.
    pub fn open_repository(&self, checkout: &Path) -> Result<(), OpenRepositoryError> {
        self.open_repository_with(checkout, || ())
    }

    /// The same with something to do before it is done, so that a test can hold it back.
    fn open_repository_with(
        &self,
        checkout: &Path,
        meanwhile: impl FnOnce(),
    ) -> Result<(), OpenRepositoryError> {
        self.start_repository(checkout).run_with(meanwhile)
    }

    /// Opens the Pull request that was merged as this Commit, in the open Repository:
    /// [`Service::start_pull_request`] and its run in one call.
    pub fn open_pull_request(
        &self,
        head: &CommitId,
    ) -> Result<PullRequestState, OpenPullRequestError> {
        self.start_pull_request(head)?.run()
    }

    fn look_at(&self, checkout: &Path) -> Result<OpenRepository, OpenRepositoryError> {
        Repository::open(checkout)?;
        let real = checkout.canonicalize();
        let real = real.map_err(|_| RepoError::NotARepository(checkout.to_owned()))?;
        let data = self.0.data.of_repository(&real)?;
        let checkout = real;
        Ok(OpenRepository { checkout, data })
    }

    /// Moves the Marker, sets or clears Understood, or sets Narration, on the Pull request with
    /// this id. Gives the new state. A Tour is refused until SVC-0011.
    ///
    /// The Files that Annotations name are read before anything is locked.
    ///
    /// If it can't be stored it is refused, but for a move of the Marker, whose place is then
    /// forgotten at the end.
    pub fn walk(
        &self,
        of: &PullRequestId,
        command: Command,
    ) -> Result<PullRequestState, CommandError> {
        self.walk_with(of, command, || ())
    }

    /// The same with something to do before each File is read, so that a test can hold it back.
    fn walk_with(
        &self,
        of: &PullRequestId,
        command: Command,
        reading: impl Fn(),
    ) -> Result<PullRequestState, CommandError> {
        self.run(name_of(&command), |outcome| {
            if matches!(command, Command::SetTour { .. }) {
                return Err(CommandError::NoToursYet);
            }
            self.check_annotations(of, &command, reading)?;
            let mut turn = self.turn();
            let state = self.pull_request().filter(|state| state.id() == of);
            let mut state = state.ok_or(CommandError::NotOpen)?;
            let event = state.walkthrough.command(command, now())?;
            let stored = match &mut turn.kept {
                Some(Ok(file)) => file.add(of, [&event]),
                Some(Err(error)) => Err(error.clone()),
                None => return Err(CommandError::NotOpen),
            };
            if let Err(error) = stored {
                if !event.may_go_unkept() {
                    return Err(CommandError::NotKept(error));
                }
                *outcome = "not kept";
            }
            state.walkthrough = state.walkthrough.with(&event);
            let _before = self.shown().pull_request.replace(state.clone());
            Ok(state)
        })
    }

    /// Drops every open that has started and isn't done, of a Repository too. What is open stays.
    pub fn call_off(&self) {
        let Ok(()) = self.run("call_off", |_| {
            let mut turn = self.turn();
            turn.dropped = turn.last;
            Ok::<_, Infallible>(())
        });
    }

    /// What was open when Orrery last ran. None if nothing was, or if the checkout can't be
    /// opened any more. Like opening it, this can block for good on a pipe in its `.git`.
    pub fn last_opened(&self) -> Option<Recent> {
        let last = Recent::read(self.0.data.path())?;
        Repository::open(&last.repository).ok()?;
        Some(last)
    }

    /// Only for the next start, so nothing fails without it.
    fn remember(
        &self,
        repository: &OpenRepository,
        opened: Option<&crate::open::OpenedPullRequest>,
    ) {
        let recent = Recent {
            repository: repository.checkout.clone(),
            pull_request: opened.map(|opened| opened.summary.id.clone()),
        };
        if let Err(error) = recent.write(self.0.data.path()) {
            let reason = error.to_string();
            log::warn!(reason:?; "what was opened last can't be kept");
        }
    }

    /// Does the work of a command, writes its line and tells the listener. The work can put
    /// another word for how it went than `done`.
    fn run<T, E: Display>(
        &self,
        command: &str,
        work: impl FnOnce(&mut &'static str) -> Result<T, E>,
    ) -> Result<T, E> {
        let since = Instant::now();
        let mut outcome = "done";
        let done = work(&mut outcome);
        self.end(command, since, outcome, done)
    }

    /// Writes the line of a command that has done its work, and tells the listener. No lock is
    /// held here.
    fn end<T, E: Display>(
        &self,
        command: &str,
        since: Instant,
        outcome: &str,
        done: Result<T, E>,
    ) -> Result<T, E> {
        let ms = ms(since.elapsed());
        match &done {
            Ok(_) => {
                log::info!(command, ms, outcome; "a command");
                (self.0.listener)();
            }
            Err(error) => {
                // It is quoted, so that a path with a line break in it stays on the one line.
                let reason = error.to_string();
                log::info!(command, ms, outcome = "refused", reason:?; "a command");
            }
        }
        done
    }
}

impl Turn {
    fn is_dropped(&self, number: u64) -> bool {
        number <= self.dropped
    }
}

/// As it stands in the log.
fn name_of(command: &Command) -> &'static str {
    match command {
        Command::MoveMarker(_) => "move_marker",
        Command::SetUnderstood(_) => "set_understood",
        Command::ClearUnderstood(_) => "clear_understood",
        Command::SetNarration { .. } => "set_narration",
        Command::SetTour { .. } => "set_tour",
    }
}

/// A clock set before 1970 gives 1970. Nothing goes by the time but whoever reads it.
fn now() -> EventTime {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = since.unwrap_or_default().as_millis();
    EventTime::from_millis(i64::try_from(millis).unwrap_or(i64::MAX))
}

/// Repositories that are held back. No test can make a real one wait: that takes a pipe, and a
/// pipe takes a process.
#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests {
    use std::cell::Cell;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use core_rules::model::Side;

    use super::*;
    use crate::api::{AnnotationDraft, StepNumber};
    use crate::fixtures::{PullRequestFixture, files_of_head};
    use crate::folder::DataFolder;
    use crate::open::open_pull_request;

    /// One thread waits here for another. A test that would wait for good fails instead.
    struct Signal(Mutex<Sender<()>>, Mutex<Receiver<()>>);

    impl Signal {
        fn new() -> Self {
            let (sender, receiver) = channel();
            Self(Mutex::new(sender), Mutex::new(receiver))
        }

        fn give(&self) {
            self.0.lock().unwrap().send(()).unwrap();
        }

        fn wait(&self) {
            let receiver = self.1.lock().unwrap();
            receiver.recv_timeout(LIMIT).unwrap();
        }
    }

    const LIMIT: Duration = Duration::from_secs(20);

    /// Two Repositories, and a service with a data folder of its own.
    struct World {
        data: PathBuf,
        service: Service,
        one: PullRequestFixture,
        other: PullRequestFixture,
    }

    impl World {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let data = loop {
                let name = format!("orrery-held{}", NEXT.fetch_add(1, Ordering::Relaxed));
                let path = std::env::temp_dir().join(name);
                match fs::create_dir(&path) {
                    // An earlier run that was stopped may have left this one.
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    made => {
                        made.unwrap();
                        break path;
                    }
                }
            };
            Self {
                service: Service::new(DataFolder::at(&data).unwrap(), || ()),
                data,
                one: PullRequestFixture::new().unwrap(),
                other: PullRequestFixture::new().unwrap(),
            }
        }

        /// Opens the first Repository, and does this before it is done.
        fn open_one(&self, meanwhile: impl FnOnce()) -> Result<(), OpenRepositoryError> {
            let checkout = self.one.repository.folder();
            self.service.open_repository_with(checkout, meanwhile)
        }

        fn open_other(&self) {
            let checkout = self.other.repository.folder();
            self.service.open_repository(checkout).unwrap();
        }
    }

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.data);
        }
    }

    /// The checkout that is open, and the one that a restart gives back.
    fn open(service: &Service) -> [PathBuf; 2] {
        let open = service.shown().repository.clone().unwrap().checkout;
        [open, service.last_opened().unwrap().repository]
    }

    fn both(fixture: &PullRequestFixture) -> [PathBuf; 2] {
        let real = fixture.repository.folder().canonicalize().unwrap();
        [real.clone(), real]
    }

    #[test]
    fn one_that_is_done_after_a_later_one_is_dropped_and_closes_nothing() {
        let world = World::new();
        let mut state = None;
        let given = world.open_one(|| {
            world.open_other();
            let head = &world.other.head;
            state = Some(world.service.open_pull_request(head).unwrap());
        });
        assert_eq!(given, Err(OpenRepositoryError::CalledOff));
        assert_eq!(open(&world.service), both(&world.other));
        assert!(state.is_some());
        assert_eq!(world.service.pull_request(), state);
    }

    /// Both were asked for, so the later one is open in the end.
    #[test]
    fn one_that_is_done_before_a_later_one_is_opened_and_so_is_the_later_one() {
        let world = World::new();
        let (reached, done) = (&Signal::new(), &Signal::new());
        // A fixture isn't for two threads, so the second has what it needs of its own.
        let (service, one) = (world.service.clone(), both(&world.one));
        let later = world.other.repository.folder().to_owned();
        thread::scope(|scope| {
            let given = world.open_one(|| {
                scope.spawn(move || {
                    let given = service.open_repository_with(&later, || {
                        reached.give();
                        done.wait();
                        assert_eq!(open(&service), one);
                    });
                    assert_eq!(given, Ok(()));
                });
                reached.wait();
            });
            assert_eq!(given, Ok(()));
            done.give();
        });
        assert_eq!(open(&world.service), both(&world.other));
    }

    #[test]
    fn one_is_dropped_by_a_pull_request_that_starts_and_by_a_call_off() {
        let world = World::new();
        world.open_other();
        let head = &world.other.head;
        let given = world.open_one(|| {
            world.service.open_pull_request(head).unwrap();
        });
        assert_eq!(given, Err(OpenRepositoryError::CalledOff));
        let given = world.open_one(|| world.service.call_off());
        assert_eq!(given, Err(OpenRepositoryError::CalledOff));
        // It says so too if it couldn't have been opened.
        let nowhere = world.data.join("nowhere");
        let called_off = || world.service.call_off();
        let given = world.service.open_repository_with(&nowhere, called_off);
        assert_eq!(given, Err(OpenRepositoryError::CalledOff));
        assert_eq!(open(&world.service), both(&world.other));
        assert!(world.service.pull_request().is_some());
    }

    #[test]
    fn one_goes_on_after_a_later_one_failed_and_after_a_pull_request_that_was_asked_too_early() {
        let world = World::new();
        let given = world.open_one(|| {
            let nowhere = world.data.join("nowhere");
            world.service.open_repository(&nowhere).unwrap_err();
            let early = world.service.open_pull_request(&world.one.head);
            assert_eq!(early, Err(OpenPullRequestError::NoRepository));
        });
        assert_eq!(given, Ok(()));
        assert_eq!(open(&world.service), both(&world.one));
    }
    #[test]
    fn a_call_off_drops_nothing_that_starts_after_it() {
        let world = World::new();
        world.service.call_off();
        world.open_other();
        assert_eq!(open(&world.service), both(&world.other));
    }

    /// The folder's lock stands for a disk that is slow.
    #[test]
    fn while_an_open_is_stored_what_is_open_can_be_read_and_a_call_off_waits_for_the_end_of_it() {
        let world = World::new();
        let (opened, go_on) = (Arc::new(Signal::new()), Arc::new(Signal::new()));
        let service = Service::with_opening(DataFolder::at(&world.data).unwrap(), || (), {
            let (opened, go_on) = (opened.clone(), go_on.clone());
            move |checkout, head, data| {
                let given = open_pull_request(checkout, head, data);
                opened.give();
                go_on.wait();
                given
            }
        });
        let checkout = world.one.repository.folder();
        service.open_repository(checkout).unwrap();
        let files = DataFolder::at(&world.data).unwrap().of_repository(checkout);
        let folder = fs::File::open(files.unwrap()).unwrap();
        let (service, head) = (&service, &world.one.head.clone());
        thread::scope(|scope| {
            // Its lock goes if this fails, so that the other threads can end.
            let folder = folder;
            let running = scope.spawn(move || service.open_pull_request(head));
            opened.wait();
            folder.lock().unwrap();
            go_on.give();
            let start = Instant::now();
            while service.0.turn.try_lock().is_ok() {
                assert!(start.elapsed() < LIMIT);
                thread::yield_now();
            }
            assert_eq!(service.pull_request(), None);
            let called_off = scope.spawn(move || {
                service.call_off();
                service.pull_request()
            });
            thread::sleep(Duration::from_millis(50));
            assert!(!called_off.is_finished());
            folder.unlock().unwrap();
            let state = running.join().unwrap().unwrap();
            assert_eq!(called_off.join().unwrap(), Some(state));
        });
    }

    /// The one who holds the turn stands for a disk that is slow.
    #[test]
    fn the_time_that_a_start_waits_for_its_turn_counts() {
        let world = World::new();
        world.open_other();
        let (service, head) = (&world.service, &world.other.head.clone());
        let checkout = world.one.repository.folder();
        let (asked, wait) = (&Signal::new(), Duration::from_millis(200));
        thread::scope(|scope| {
            let turn = service.turn();
            let repository = scope.spawn(move || {
                asked.give();
                service.start_repository(checkout).since
            });
            let pull_request = scope.spawn(move || {
                asked.give();
                let started = service.start_pull_request(head);
                started.map(|started| started.since).unwrap()
            });
            asked.wait();
            asked.wait();
            thread::sleep(wait);
            let end = Instant::now();
            drop(turn);
            assert!(repository.join().unwrap() < end);
            assert!(pull_request.join().unwrap() < end);
        });
    }

    /// Eight Annotations on both sides of one File, and this before each time it is read.
    fn annotated(world: &World, reading: impl Fn()) -> Result<PullRequestState, CommandError> {
        let sides = [Side::Base, Side::Head, Side::Head, Side::Base];
        let one = |side| AnnotationDraft {
            side,
            path: "crates/lending/src/loans.rs".to_owned(),
            first: 1,
            last: 1,
            part: None,
            words: "Why.".to_owned(),
        };
        let command = Command::SetNarration {
            step: StepNumber::FIRST,
            text: "What for.".to_owned(),
            annotations: sides.into_iter().cycle().take(8).map(one).collect(),
            by: "n".to_owned(),
        };
        let id = PullRequestId {
            base: world.other.base.clone(),
            head: world.other.head.clone(),
        };
        world.service.walk_with(&id, command, reading)
    }

    #[test]
    fn each_side_of_a_file_is_read_once_for_its_annotations_and_nothing_is_locked_meanwhile() {
        let world = World::new();
        world.open_other();
        let before = world.service.open_pull_request(&world.other.head).unwrap();
        let reads = Cell::new(0);
        let after = annotated(&world, || {
            reads.set(reads.get() + 1);
            assert!(world.service.0.turn.try_lock().is_ok());
            assert!(world.service.0.shown.try_lock().is_ok());
            assert_eq!(world.service.pull_request().as_ref(), Some(&before));
        });
        assert_eq!(reads.get(), 2);
        let after = after.unwrap();
        assert_ne!(after, before);
        assert_eq!(world.service.pull_request(), Some(after));
    }

    #[test]
    fn if_another_repository_is_opened_while_a_file_is_read_the_narration_is_refused() {
        let world = World::new();
        world.open_other();
        let open = || world.service.open_pull_request(&world.other.head).unwrap();
        open();
        let given = annotated(&world, || world.open_one(|| ()).unwrap());
        assert_eq!(given, Err(CommandError::NotOpen));
        assert_eq!(world.service.pull_request(), None);
        world.open_other();
        assert_eq!(open().walkthrough.steps()[0].narration(), None);
    }

    #[test]
    fn if_another_pull_request_is_opened_while_a_file_is_read_it_gets_nothing_of_the_narration() {
        let mut world = World::new();
        let base = [&world.other.base];
        let commits = &mut world.other.repository;
        let beside = commits.commit(&base, "beside", &files_of_head()).unwrap();
        world.open_other();
        world.service.open_pull_request(&world.other.head).unwrap();
        let open_beside = || world.service.open_pull_request(&beside).unwrap();
        let given = annotated(&world, || drop(open_beside()));
        assert_eq!(given, Err(CommandError::NotOpen));
        let open = world.service.pull_request().unwrap();
        assert_eq!(open.id().head, beside);
        assert_eq!(open.walkthrough.steps()[0].narration(), None);
        // Nothing of it was stored for either of them.
        for head in [&world.other.head, &beside] {
            let state = world.service.open_pull_request(head).unwrap();
            assert_eq!(state.walkthrough.steps()[0].narration(), None);
        }
    }

    #[test]
    fn a_thread_that_panics_with_both_locks_leaves_a_service_that_still_works() {
        let world = World::new();
        world.open_other();
        let service = world.service.clone();
        let end = thread::spawn(move || {
            let (_turn, _shown) = (service.turn(), service.shown());
            unreachable!("on purpose")
        });
        assert!(end.join().is_err());
        let state = world.service.open_pull_request(&world.other.head).unwrap();
        assert_eq!(world.service.pull_request(), Some(state));
    }
}
