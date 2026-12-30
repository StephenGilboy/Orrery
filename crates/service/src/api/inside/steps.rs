//! The steps of a Function for whoever asks over the socket (D-210).

use std::sync::Arc;
use std::time::Duration;

use core_rules::inside::{NotOpened, Sides};
use core_rules::map::BlockId;
use core_rules::model::{FunctionId, PullRequestId, Side};
use core_rules::walk::{Explained, FunctionExplanation};
use core_rules::world::{function_in_commits, named_function};

use super::{Open, OpenFunctionError, OpenedFunction, StepsError};
use crate::api::{KeptExplanation, PullRequestState, Service, lock};

/// How long one waits for another reading. The Claude app waits longer for an answer, and any
/// Function that isn't made for it is read in less.
const WAIT: Duration = Duration::from_secs(20);

/// A Function that was asked for by its path and its name.
#[derive(Debug, Clone, PartialEq)]
pub struct StepsOfFunction {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// What it is called in each Commit that has it itself. One that was moved is only in the head.
    pub function: Sides<FunctionId>,
    /// What came of opening it.
    pub opened: Arc<OpenedFunction>,
    /// What was said about its steps.
    pub explanation: Explaining,
}

/// What the Narrator said about the steps of a Function, if that can still be shown at them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Explaining {
    /// Nothing.
    Missing,
    /// Something that can't be read any more.
    Unreadable,
    /// Something whose place is gone, or whose Function can't be taken apart now.
    DoesNotFit,
    /// This.
    Fits(Arc<FunctionExplanation>),
}

impl PullRequestState {
    /// What was said about this version of a Function. It looks each step up that has a line, and
    /// reads no File.
    pub fn explanation_of(&self, explained: &Explained<'_>) -> Explaining {
        self.explanation_at(explained.id(), Some(explained))
    }

    /// The same for a Function that may not be taken apart in the explained version.
    fn explanation_at(&self, id: &FunctionId, explained: Option<&Explained<'_>>) -> Explaining {
        let whole = match self.explanations.get(id) {
            None => return Explaining::Missing,
            Some(KeptExplanation::Unreadable) => return Explaining::Unreadable,
            Some(KeptExplanation::Whole(whole)) => whole,
        };
        let fits = explained.is_some_and(|explained| {
            let snapshot = self.snapshot(explained.side());
            whole.fits(explained, |named| snapshot.function(named).is_some())
        });
        if fits {
            Explaining::Fits(Arc::clone(whole))
        } else {
            Explaining::DoesNotFit
        }
    }
}

impl StepsOfFunction {
    /// The version that is explained, or why it can't be taken apart. If the head has the Function
    /// and only the base can be, its steps are not those that an explanation would be about.
    pub fn explained(&self) -> Result<Explained<'_>, NotOpened> {
        let function = match &self.function {
            Sides::Base(id) => Sides::Base(id),
            Sides::Head(id) => Sides::Head(id),
            Sides::Both { base, head } => Sides::Both { base, head },
        };
        let explained = |inside| Explained { function, inside };
        match &*self.opened {
            OpenedFunction::Whole(inside) => Ok(explained(&inside.list)),
            OpenedFunction::InPart {
                missing: Side::Base,
                inside,
                ..
            } => Ok(explained(&inside.list)),
            OpenedFunction::InPart {
                missing: Side::Head,
                reason,
                ..
            } => Err(*reason),
            OpenedFunction::Refused(Sides::Base(why) | Sides::Head(why)) => Err(*why),
            OpenedFunction::Refused(Sides::Both { head, .. }) => Err(*head),
        }
    }

    /// The version that an explanation is about, and what the Function is called there.
    pub fn version(&self) -> (Side, &FunctionId) {
        match &self.function {
            Sides::Base(id) => (Side::Base, id),
            Sides::Head(id) | Sides::Both { head: id, .. } => (Side::Head, id),
        }
    }
}

impl Service {
    /// The Function that has this path and this name in the head, or in the base if the head lacks
    /// it, opened as [`Service::inside`] opens it.
    ///
    /// For one opening of a Pull request only one Function is read at a time here, whoever asks
    /// for it. The window asks [`Service::inside`], which waits for none of these.
    pub fn steps_of(&self, function: &FunctionId) -> Result<StepsOfFunction, StepsError> {
        let open = self.open().ok_or(OpenFunctionError::NotOpen)?;
        self.steps_in(&open, function)
    }

    /// The same for the Function whose map is open in the window, by its id there (D-211).
    pub fn steps_of_open_map(&self) -> Result<StepsOfFunction, StepsError> {
        let open = self.open().ok_or(OpenFunctionError::NotOpen)?;
        let map = lock(&self.0.map).clone();
        let map = map.filter(|(of, _)| of == open.state.id());
        let (_, id) = map.ok_or(StepsError::NoOpenMap)?;
        self.steps_at(&open, &id, WAIT)
    }

    /// The same for whoever has looked already at what is open.
    pub(in crate::api) fn steps_in(
        &self,
        open: &Open,
        function: &FunctionId,
    ) -> Result<StepsOfFunction, StepsError> {
        self.steps_within(open, function, WAIT)
    }

    /// The same for whoever waits no longer than this, so that a test need not either.
    fn steps_within(
        &self,
        open: &Open,
        function: &FunctionId,
        wait: Duration,
    ) -> Result<StepsOfFunction, StepsError> {
        let (base, head) = (&open.state.opened.base, &open.state.opened.head);
        let steps = &open.state.opened.steps;
        let id = named_function(function, base, head, steps).ok_or(StepsError::UnknownFunction)?;
        self.steps_at(open, &id, wait)
    }

    /// The same for the Function with this id on the map.
    fn steps_at(
        &self,
        open: &Open,
        id: &BlockId,
        wait: Duration,
    ) -> Result<StepsOfFunction, StepsError> {
        let (base, head) = (&open.state.opened.base, &open.state.opened.head);
        let in_commits = function_in_commits(id, base, head, &open.state.opened.steps);
        let in_commits = in_commits.ok_or(StepsError::UnknownFunction)?;
        let known = match open.kept.get(id) {
            Some(known) => known,
            None => {
                let _in = open.kept.gate.enter(wait).ok_or(StepsError::StillReading)?;
                // Whoever was in before may have read this very one.
                match open.kept.get(id) {
                    Some(known) => known,
                    None => self.read(open, id)?,
                }
            }
        };
        let mut steps = StepsOfFunction {
            pull_request: open.state.id().clone(),
            function: in_commits.map(|function| function.id.clone()),
            opened: known.function,
            explanation: Explaining::Missing,
        };
        // Something may have been said while this one was read or waited.
        let now = self.pull_request();
        let now = now.filter(|now| Arc::ptr_eq(&now.opened, &open.state.opened));
        let state = now.as_ref().unwrap_or(&open.state);
        let explained = steps.explained().ok();
        steps.explanation = state.explanation_at(steps.version().1, explained.as_ref());
        Ok(steps)
    }
}

/// From outside one would have to wait 20 seconds for each refusal.
#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::thread;
    use std::time::Instant;

    use core_rules::inside::{Inside, Opener};
    use core_rules::model::{CommitId, QualifiedName, RepoPath};
    use core_rules::walk::{ExplanationDraft, StepDraft};
    use git::fixtures::{Fixture, FixtureFile};

    use super::*;
    use crate::api::commands::ExplainError;
    use crate::api::inside::Openers;
    use crate::folder::DataFolder;
    use crate::socket::{Reason, Refusal};

    const LONG: Duration = Duration::from_secs(60);
    const SHORT: Duration = Duration::from_millis(50);

    /// What an Opener came to: the name of the Function, and a way to let it go on.
    type Came = (String, Sender<Go>);

    enum Go {
        On,
        Panic,
    }

    /// Opens as Orrery does, but tells of each Function whose name starts with `held` and waits
    /// until it is let go.
    struct Held {
        came: Mutex<Sender<Came>>,
        all: Arc<AtomicU32>,
    }

    impl Opener for Held {
        fn open(
            &self,
            path: &RepoPath,
            bytes: &[u8],
            name: &QualifiedName,
        ) -> Option<Result<Inside, NotOpened>> {
            self.all.fetch_add(1, Ordering::SeqCst);
            if name.as_str().starts_with("held") {
                let (go, goes) = channel();
                let came = (name.to_string(), go);
                self.came.lock().unwrap().send(came).unwrap();
                if matches!(goes.recv_timeout(LONG), Ok(Go::Panic)) {
                    panic!("as an Opener that has a mistake");
                }
            }
            Openers.open(path, bytes, name)
        }
    }

    struct World {
        service: Service,
        came: Receiver<Came>,
        /// How many Functions were taken apart.
        all: Arc<AtomicU32>,
        next: CommitId,
        folder: PathBuf,
        _repository: Fixture,
    }

    impl World {
        fn new() -> Self {
            let folder = new_folder();
            let mut repository = Fixture::new().unwrap();
            let text = "fn held() { a(); }\nfn held_too() {}\nfn free() {}\nfn more_free() {}\n";
            let file = |text| [FixtureFile::file("a.rs", text)];
            let base = repository.commit(&[], "base", &[]).unwrap();
            let head = repository.commit(&[&base], "head", &file(text)).unwrap();
            let more = format!("{text}fn more() {{}}\n");
            let next = repository.commit(&[&head], "next", &file(&more)).unwrap();
            let (send, came) = channel();
            let all = Arc::new(AtomicU32::new(0));
            let opener = Held {
                came: Mutex::new(send),
                all: Arc::clone(&all),
            };
            let data = DataFolder::at(&folder).unwrap();
            let service = Service::with_opener(data, || (), opener);
            service.open_repository(repository.folder()).unwrap();
            service.open_pull_request(&head).unwrap();
            Self {
                service,
                came,
                all,
                next,
                folder,
                _repository: repository,
            }
        }

        fn next_one(&self) -> Came {
            self.came.recv_timeout(LONG).unwrap()
        }

        fn count(&self) -> u32 {
            self.all.load(Ordering::SeqCst)
        }
    }

    fn new_folder() -> PathBuf {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        loop {
            let name = format!("orrery-gate{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return path;
                }
            }
        }
    }

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    fn ask(service: &Service, name: &str, wait: Duration) -> Result<StepsOfFunction, StepsError> {
        let open = service.open().unwrap();
        service.steps_within(&open, &function(name), wait)
    }

    fn function(name: &str) -> FunctionId {
        FunctionId {
            path: RepoPath::new("a.rs").unwrap(),
            name: QualifiedName::new(name).unwrap(),
        }
    }

    fn on_map(name: &str) -> BlockId {
        let FunctionId { path, name } = function(name);
        BlockId::function(&path, &name)
    }

    #[test]
    fn given_a_slow_function_asked_for_again_and_again_then_one_is_read_and_the_window_goes_past() {
        let world = World::new();
        let service = &world.service;
        thread::scope(|scope| {
            let first = scope.spawn(|| ask(service, "held", LONG));
            let (name, go) = world.next_one();
            assert_eq!(name, "held");
            // Those that ask for the same, for one that is slow too and for one that isn't.
            let others = ["held", "held", "held_too", "free"];
            let others = others.map(|name| scope.spawn(|| ask(service, name, LONG)));
            for name in ["held", "held_too", "free"] {
                assert_eq!(
                    ask(service, name, SHORT),
                    Err(StepsError::StillReading),
                    "{name}"
                );
            }
            assert_eq!(world.count(), 1);
            // The window isn't behind it, neither with another Function nor with the same.
            let since = Instant::now();
            world.service.inside(&on_map("free")).unwrap();
            assert!(since.elapsed() < Duration::from_secs(4));
            let window = scope.spawn(|| service.inside(&on_map("held")));
            let (_, windows_go) = world.next_one();
            windows_go.send(Go::On).unwrap();
            let shown = window.join().unwrap().unwrap();
            // What the window has read is there for everybody at once.
            assert_eq!(ask(service, "held", SHORT).unwrap().opened, shown.function);
            assert_eq!(world.count(), 3);

            go.send(Go::On).unwrap();
            assert!(first.join().unwrap().is_ok());
            let (name, go) = world.next_one();
            assert_eq!(name, "held_too");
            go.send(Go::On).unwrap();
            for other in others {
                assert!(other.join().unwrap().is_ok());
            }
            // The first, the window's two and the second slow one. All else was kept by then.
            assert_eq!(world.count(), 4);
        });
    }

    #[test]
    fn of_two_that_ask_for_the_same_one_reads_and_both_have_it() {
        let world = World::new();
        let service = &world.service;
        thread::scope(|scope| {
            let first = scope.spawn(|| ask(service, "held", LONG));
            let (_, go) = world.next_one();
            let second = scope.spawn(|| ask(service, "held", LONG));
            while Arc::strong_count(&world.service.0.shown.lock().unwrap().functions) < 3 {
                thread::yield_now();
            }
            // The second is woken, and doesn't wait for its time to be over.
            let since = Instant::now();
            go.send(Go::On).unwrap();
            let [first, second] = [first, second].map(|one| one.join().unwrap().unwrap());
            assert!(since.elapsed() < LONG / 2);
            assert!(Arc::ptr_eq(&first.opened, &second.opened));
            assert_eq!(world.count(), 1);
        });
    }

    #[test]
    fn a_reading_that_never_ends_keeps_nobody_out_of_the_next_pull_request() {
        let world = World::new();
        let service = &world.service;
        let open = |name| ask(service, name, SHORT);
        thread::scope(|scope| {
            let hanging = scope.spawn(|| ask(service, "held", LONG));
            let (_, go) = world.next_one();
            assert_eq!(open("free"), Err(StepsError::StillReading));
            let old = world.service.pull_request().unwrap().id().clone();
            world.service.open_pull_request(&world.next).unwrap();
            assert_eq!(open("free").unwrap().pull_request.head, world.next);
            go.send(Go::On).unwrap();
            // It is of the one in which it was asked for.
            assert_eq!(hanging.join().unwrap().unwrap().pull_request, old);
        });
    }

    /// What the Narrator says comes in at any time, also while a Function is read.
    #[test]
    fn what_was_said_while_a_function_was_read_comes_with_its_steps() {
        let world = World::new();
        let service = &world.service;
        let say = || {
            let said = [(function("held"), KeptExplanation::Unreadable)];
            let mut shown = service.shown();
            shown.pull_request.as_mut().unwrap().explanations = Arc::new(said.into());
        };
        thread::scope(|scope| {
            let first = scope.spawn(|| ask(service, "held", LONG));
            let (_, go) = world.next_one();
            say();
            go.send(Go::On).unwrap();
            let steps = first.join().unwrap().unwrap();
            assert_eq!(steps.explanation, Explaining::Unreadable);
        });
        // What is said of a Pull request that was opened meanwhile is not of this one.
        let head = service.pull_request().unwrap().id().head.clone();
        service.open_pull_request(&head).unwrap();
        thread::scope(|scope| {
            let first = scope.spawn(|| ask(service, "held", LONG));
            let (_, go) = world.next_one();
            service.open_pull_request(&world.next).unwrap();
            say();
            go.send(Go::On).unwrap();
            let steps = first.join().unwrap().unwrap();
            assert_eq!(steps.pull_request.head, head);
            assert_eq!(steps.explanation, Explaining::Missing);
        });
    }

    /// As a command holds it while it waits for the disk (D-92, D-211).
    #[test]
    fn given_a_map_opened_and_closed_while_a_command_waits_then_none_is_open_and_nobody_waited() {
        let world = World::new();
        let service = &world.service;
        let id = service.pull_request().unwrap().id().clone();
        thread::scope(|scope| {
            // In here, so that whoever waits goes on if this fails.
            let _turn = service.turn();
            let (done, is_done) = channel();
            scope.spawn(move || {
                let of_map = |name| {
                    service.show_map(Some((&id, &on_map(name))));
                    service.steps_of_open_map().unwrap().function
                };
                let maps = [of_map("free"), of_map("more_free")];
                service.show_map(None);
                done.send((maps, service.steps_of_open_map())).unwrap();
            });
            let (maps, closed) = is_done.recv_timeout(LONG / 6).unwrap();
            let expected = ["free", "more_free"].map(|name| Sides::Head(function(name)));
            assert_eq!(maps, expected);
            assert_eq!(closed, Err(StepsError::NoOpenMap));
        });
    }

    /// The window tells it in a frame, so it isn't behind who copies or swaps what is open either.
    #[test]
    fn a_map_is_told_while_somebody_holds_what_is_open() {
        let world = World::new();
        let service = &world.service;
        let id = service.pull_request().unwrap().id().clone();
        thread::scope(|scope| {
            // In here, so that whoever waits goes on if this fails.
            let _shown = service.shown();
            let (done, is_done) = channel();
            scope.spawn(move || {
                service.show_map(Some((&id, &on_map("free"))));
                done.send(()).unwrap();
            });
            is_done.recv_timeout(LONG / 6).unwrap();
        });
        assert!(service.steps_of_open_map().is_ok());
    }

    /// Asked for as the open one it goes through the same gate, and is read once.
    #[test]
    fn the_open_map_is_read_behind_the_others() {
        let world = World::new();
        let service = &world.service;
        let id = service.pull_request().unwrap().id().clone();
        service.show_map(Some((&id, &on_map("held"))));
        thread::scope(|scope| {
            let first = scope.spawn(|| ask(service, "held", LONG));
            let (_, go) = world.next_one();
            let open = scope.spawn(|| service.steps_of_open_map());
            while Arc::strong_count(&service.0.shown.lock().unwrap().functions) < 3 {
                thread::yield_now();
            }
            // Whatever map is opened now, that is the one it was asked for.
            service.show_map(Some((&id, &on_map("free"))));
            go.send(Go::On).unwrap();
            let [first, open] = [first, open].map(|one| one.join().unwrap().unwrap());
            assert_eq!(first, open);
            assert_eq!(world.count(), 1);
        });
    }

    /// An explanation reads the Function too, and your marks don't wait for that.
    #[test]
    fn nothing_is_locked_while_a_function_is_read_for_its_explanation() {
        let world = World::new();
        let service = &world.service;
        let id = service.pull_request().unwrap().id().clone();
        let steps = vec![StepDraft {
            number: 1,
            name: "a".to_owned(),
            line: "Starts.".to_owned(),
            ends: None,
            holds: None,
            calls: None,
        }];
        let draft = ExplanationDraft {
            steps,
            ..ExplanationDraft::default()
        };
        thread::scope(|scope| {
            let said =
                scope.spawn(|| service.explain_function(&id, &function("held"), draft, "Claude"));
            let (_, go) = world.next_one();
            let free = service.0.turn.try_lock().is_ok();
            go.send(Go::On).unwrap();
            assert!(said.join().unwrap().is_ok());
            assert!(free);
        });
    }

    #[test]
    fn whoever_fails_lets_the_next_one_in() {
        let world = World::new();
        let service = &world.service;
        thread::scope(|scope| {
            let panicking = scope.spawn(|| ask(service, "held", LONG));
            world.next_one().1.send(Go::Panic).unwrap();
            assert!(panicking.join().is_err());
        });
        assert!(ask(service, "free", SHORT).is_ok());
        let gone = world.service.shown().repository.clone().unwrap().checkout;
        let aside = world.folder.join("aside");
        fs::rename(gone.join(".git"), &aside).unwrap();
        for _ in 0..2 {
            let error = ask(service, "held_too", SHORT).unwrap_err();
            assert!(
                matches!(error, StepsError::Open(OpenFunctionError::Repo(_))),
                "{error}"
            );
        }
        fs::rename(&aside, gone.join(".git")).unwrap();
    }

    #[test]
    fn whoever_waited_is_told_to_ask_again() {
        let refusal = Refusal::from(StepsError::StillReading);
        let words = "another Function is still being read";
        assert_eq!(refusal, Refusal::new(Reason::StillReading, words));
        let explaining = ExplainError::Steps(StepsError::StillReading);
        assert_eq!(Refusal::from(explaining), refusal);
        assert_eq!(
            serde_json::to_string(&Reason::StillReading).unwrap(),
            "\"still_reading\""
        );
        assert_eq!(WAIT, Duration::from_secs(20));
    }
}
