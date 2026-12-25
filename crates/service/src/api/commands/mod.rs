//! What changes something. Each command writes one line to the log, and is told to the listener
//! if it was accepted.

mod error;
mod resume;

use std::convert::Infallible;
use std::fmt::Display;
use std::path::Path;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use core_rules::walk::EventTime;
use git::repo::Repository;

use super::{
    Command, CommitId, OpenRepository, PullRequestId, PullRequestState, Recent, RepoError, Service,
    Turn,
};
use crate::api::queries::LastRun;
use crate::open::ms;

pub use error::{CommandError, OpenPullRequestError, OpenRepositoryError};

impl Service {
    /// Opens the checkout in this folder. The Pull request that was open is closed.
    ///
    /// It is dropped if something newer takes its place before it is done: another Repository
    /// that has opened, or a Pull request that starts to open. If it fails, nothing changes.
    pub fn open_repository(&self, checkout: &Path) -> Result<(), OpenRepositoryError> {
        self.open_repository_with(checkout, || ())
    }

    /// The same with something to do before it is done, so that a test can hold it back.
    fn open_repository_with(
        &self,
        checkout: &Path,
        meanwhile: impl FnOnce(),
    ) -> Result<(), OpenRepositoryError> {
        self.run("open_repository", |_| {
            let number = self.turn().start();
            // No lock is held, because a pipe in place of a file in it can block for good.
            let opened = self.look_at(checkout);
            meanwhile();
            let mut turn = self.turn();
            if turn.is_dropped(number) {
                return Err(OpenRepositoryError::CalledOff);
            }
            let opened = opened?;
            turn.dropped = number;
            let last = Recent::read(self.0.data.path());
            if last.is_none_or(|last| last.repository != opened.checkout) {
                self.remember(&opened, None);
            }
            turn.kept = None;
            // What was open can be large. It is let go after the lock, which readers wait for.
            let _before = {
                let mut shown = self.shown();
                shown.repository = Some(opened);
                shown.pull_request.take()
            };
            Ok(())
        })
    }

    fn look_at(&self, checkout: &Path) -> Result<OpenRepository, OpenRepositoryError> {
        Repository::open(checkout)?;
        let real = checkout.canonicalize();
        let real = real.map_err(|_| RepoError::NotARepository(checkout.to_owned()))?;
        let data = self.0.data.of_repository(&real)?;
        let checkout = real;
        Ok(OpenRepository { checkout, data })
    }

    /// Opens the Pull request that was merged as this Commit, in the open Repository. You are
    /// where you left it, if its Steps are the same as then.
    ///
    /// It can take seconds, and nothing waits for it. Every open that started before it is
    /// dropped. If it fails, the Pull request that was open still is.
    pub fn open_pull_request(
        &self,
        head: &CommitId,
    ) -> Result<PullRequestState, OpenPullRequestError> {
        self.run("open_pull_request", |_| {
            let (number, repository) = {
                let mut turn = self.turn();
                let repository = self.shown().repository.clone();
                let repository = repository.ok_or(OpenPullRequestError::NoRepository)?;
                turn.dropped = turn.last;
                (turn.start(), repository)
            };
            let opened = (self.0.opening)(&repository.checkout, head, &repository.data);
            let mut turn = self.turn();
            if turn.is_dropped(number) {
                return Err(OpenPullRequestError::CalledOff);
            }
            let mut opened = opened?;
            let (walkthrough, kept) = resume::resume(&repository, &mut opened, now());
            self.remember(&repository, Some(&opened));
            let state = PullRequestState {
                opened: Arc::new(opened),
                walkthrough,
            };
            turn.kept = Some(kept);
            // Let go after the lock too.
            let last_run = Arc::new(LastRun::of(&state.opened));
            let _before = {
                let mut shown = self.shown();
                let run = shown.last_run.replace(last_run);
                (shown.pull_request.replace(state.clone()), run)
            };
            Ok(state)
        })
    }

    /// Moves the Marker, sets or clears Understood, or sets Narration, on the Pull request with
    /// this id. Gives the new state.
    ///
    /// If it can't be stored it is refused, but for a move of the Marker, whose place is then
    /// forgotten at the end.
    pub fn walk(
        &self,
        of: &PullRequestId,
        command: Command,
    ) -> Result<PullRequestState, CommandError> {
        self.run(name_of(&command), |outcome| {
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

    /// Does the work of a command, writes its line and tells the listener. No lock is held then.
    /// The work can put another word for how it went than `done`.
    fn run<T, E: Display>(
        &self,
        command: &str,
        work: impl FnOnce(&mut &'static str) -> Result<T, E>,
    ) -> Result<T, E> {
        let start = Instant::now();
        let mut outcome = "done";
        let done = work(&mut outcome);
        let ms = ms(start.elapsed());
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
    /// The number of an open that starts now.
    fn start(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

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
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::fixtures::PullRequestFixture;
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
