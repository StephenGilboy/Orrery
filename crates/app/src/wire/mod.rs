//! What joins the window to `service` and to the Narrator's socket (D-106).
//!
//! The window never waits. What it asks for is done on other threads, and what comes back is
//! given to the [`Shell`] before the next frame.

mod newest;
mod running;
mod threads;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{Context, Theme};
use service::api::inside::{InsideAnswer, SaidOfFunction};
use service::api::queries::{ReadError, Side, StepDiff};
use service::api::{
    Command, CommitId, Extent, FunctionId, PullRequestId, PullRequestState, Service, StepNumber,
};
use service::world::BlockId;

use crate::panels::{Ask, AskedLines, CommandNumber, DiffAsk};
use crate::shell::{AskShell, Asked, NoChooser, SaidNumber, Shell, SourceNumber};
use crate::zoom::ReadInside;
use crate::{look, zoom};
use newest::Newest;
use threads::{Job, aside};

pub use running::Running;

/// How large the window is at first.
pub const WINDOW: [f32; 2] = [1440.0, 900.0];
/// How small it can be made. Every button is whole then.
pub const SMALLEST: [f32; 2] = [820.0, 600.0];

/// Makes the window ready, once, before the first frame.
pub fn set_up(context: &Context) {
    context.set_fonts(look::fonts());
    // egui draws letters a little thinner under its other theme, and would follow the system's.
    context.set_theme(Theme::Dark);
    // Its Cmd and + would make every button larger, and too large for the smallest window.
    context.options_mut(|options| options.zoom_with_keyboard = false);
}

/// What the [`Service`] calls after each command.
pub type Listener = Box<dyn Fn() + Send + Sync>;

/// Lets you choose a folder, and returns once you have.
pub type Choose = Box<dyn Fn() -> Result<Option<PathBuf>, NoChooser> + Send + Sync>;

/// What came back, given to the Shell.
type Answer = Box<dyn FnOnce(&mut Shell, &mut dyn AskShell) + Send>;

/// Takes what the window asks for, and has the answers.
pub struct Wire {
    /// To the thread that takes the asks in turn.
    asks: Sender<Job>,
    diffs: Arc<Newest<DiffAsk>>,
    /// The Function that is wanted now.
    insides: Arc<Newest<(PullRequestId, BlockId)>>,
    /// The code of a Function that is wanted now, with its number.
    sources: Arc<Newest<(SourceNumber, SourceAsk)>>,
    choose: Arc<Choose>,
    service: Service,
    back: Back,
    answers: Receiver<Answer>,
    /// Whether the open Pull request may be another than it was, or its Walkthrough.
    is_changed: Arc<AtomicBool>,
    /// How many commands there were.
    commands: u64,
    /// How often it was asked what is said of a Function.
    saids: u64,
    /// How often the code of a Function was asked for.
    asked_sources: u64,
}

/// Which code: of which Pull request, in which of its Commits, and which Function.
type SourceAsk = (PullRequestId, Side, FunctionId);

/// The way back to the window, from any thread.
#[derive(Clone)]
struct Back {
    answers: Sender<Answer>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl Back {
    fn give(&self, answer: impl FnOnce(&mut Shell, &mut dyn AskShell) + Send + 'static) {
        // If the window is gone, nobody waits for it.
        let _ = self.answers.send(Box::new(answer));
        (self.wake)();
    }
}

impl Wire {
    /// Joins the service that is made with this listener. `wake` has the next frame drawn, from
    /// any thread. It fails if the system gives no threads.
    pub fn new(
        service: impl FnOnce(Listener) -> Service,
        choose: Choose,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(wake);
        let is_changed = Arc::<AtomicBool>::default();
        let (changed, woken) = (is_changed.clone(), wake.clone());
        let service = service(Box::new(move || {
            changed.store(true, Ordering::SeqCst);
            woken();
        }));
        let (answers, answered) = channel();
        let wire = Self {
            asks: threads::in_turn("asks")?,
            diffs: Arc::default(),
            insides: Arc::default(),
            sources: Arc::default(),
            choose: Arc::new(choose),
            service,
            back: Back { answers, wake },
            answers: answered,
            is_changed,
            commands: 0,
            saids: 0,
            asked_sources: 0,
        };
        wire.reader().start()?;
        Ok(wire)
    }

    /// Opens what was open last, if anything was.
    pub fn reopen(&self) {
        let (service, back) = self.both();
        self.ask_aside(move || {
            if let Some(last) = service.last_opened() {
                let head = last.pull_request.map(|id| id.head);
                back.give(move |shell, ask| shell.reopen(&last.repository, head, ask));
            }
        });
    }

    /// Gives the Shell all that has come, and then the state as it is now, which can be newer than
    /// that of a Pull request that has opened. This has to be called before each frame, and
    /// whenever `wake` was.
    pub fn deliver(&mut self, shell: &mut Shell) {
        let answers: Vec<_> = self.answers.try_iter().collect();
        let is_changed = self.is_changed.swap(false, Ordering::SeqCst);
        if !is_changed && answers.is_empty() {
            return;
        }
        for answer in answers {
            answer(shell, self);
        }
        if let Some(state) = self.service.pull_request() {
            shell.update(state);
        }
    }

    fn both(&self) -> (Service, Back) {
        (self.service.clone(), self.back.clone())
    }

    /// Does this in its turn. It has to be over in a few seconds.
    fn ask(&self, job: impl FnOnce() + Send + 'static) {
        // The thread is there as long as the wire is, unless something panicked on it.
        let _ = self.asks.send(Box::new(job));
    }

    /// Does this on a thread of its own, since a checkout can block for good.
    fn ask_aside(&self, job: impl FnOnce() + Send + 'static) {
        self.ask(|| aside(job));
    }

    fn reader(&self) -> Reader {
        let (service, back) = self.both();
        Reader {
            diffs: self.diffs.clone(),
            insides: self.insides.clone(),
            sources: self.sources.clone(),
            service,
            back,
        }
    }
}

impl Drop for Wire {
    fn drop(&mut self) {
        self.diffs.close();
        self.insides.close();
        self.sources.close();
    }
}

impl Ask for Wire {
    fn walk(&mut self, of: &PullRequestId, command: Command) -> CommandNumber {
        let ((service, back), of) = (self.both(), of.clone());
        self.commands += 1;
        let number = CommandNumber(self.commands);
        self.ask(move || {
            let answer = service.walk(&of, command).map(|_| ());
            back.give(move |shell, _| shell.answered(number, answer));
        });
        number
    }

    fn diff(&mut self, wanted: &DiffAsk) {
        self.diffs.put(wanted.clone());
    }

    fn free(&mut self, diff: StepDiff) {
        aside(move || drop(diff));
    }
}

impl AskShell for Wire {
    fn choose_folder(&mut self) {
        let (choose, back) = (self.choose.clone(), self.back.clone());
        self.ask_aside(move || {
            let folder = choose();
            back.give(|shell, ask| shell.chosen(folder, ask));
        });
    }

    fn open_repository(&mut self, asked: Asked, checkout: &Path) {
        let ((service, back), reader) = (self.both(), self.reader());
        let checkout = checkout.to_owned();
        self.ask(move || {
            let started = service.start_repository(&checkout);
            aside(move || {
                let answer = started.run();
                if answer.is_ok() {
                    // The one there is may wait for the checkout before. If the system gives no
                    // other, it stays.
                    let _ = reader.start();
                }
                back.give(move |shell, ask| shell.repository_opened(asked, &checkout, answer, ask));
            });
        });
    }

    fn history(&mut self, asked: Asked) {
        let (service, back) = self.both();
        self.ask_aside(move || {
            let answer = service.history(None);
            back.give(move |shell, _| shell.listed(asked, answer));
        });
    }

    fn find(&mut self, asked: Asked, text: &str) {
        let ((service, back), text) = (self.both(), text.to_owned());
        self.ask_aside(move || {
            let answer = service.find_commit(&text);
            back.give(move |shell, ask| shell.found(asked, answer, ask));
        });
    }

    fn open_pull_request(&mut self, asked: Asked, head: &CommitId) {
        let ((service, back), head) = (self.both(), head.clone());
        self.ask(move || match service.start_pull_request(&head) {
            Ok(started) => aside(move || {
                let answer = started.run();
                back.give(move |shell, ask| shell.pull_request_opened(asked, answer, ask));
            }),
            Err(error) => {
                back.give(move |shell, ask| shell.pull_request_opened(asked, Err(error), ask));
            }
        });
    }

    fn last_run(&mut self, asked: Asked) {
        let (service, back) = self.both();
        self.ask_aside(move || {
            let run = service.last_run();
            back.give(move |shell, _| shell.last_run(asked, run));
        });
    }

    fn call_off(&mut self) {
        let service = self.service.clone();
        self.ask(move || service.call_off());
    }

    fn inside(&mut self, of: &PullRequestId, function: &BlockId) {
        self.insides.put((of.clone(), function.clone()));
    }

    fn show_map(&mut self, map: Option<(&PullRequestId, &BlockId)>) {
        self.service.show_map(map);
    }

    /// Not by the thread for the asks, since a command on it can wait for a disk.
    fn said(
        &mut self,
        function: &BlockId,
        old: &Arc<SaidOfFunction>,
        now: &PullRequestState,
    ) -> SaidNumber {
        self.saids += 1;
        let number = SaidNumber(self.saids);
        let (function, old, now) = (function.clone(), old.clone(), now.clone());
        let back = self.back.clone();
        aside(move || {
            let said = old.again(&now);
            back.give(move |shell, _| shell.said(number, now.id(), &function, said));
        });
        number
    }

    fn source(&mut self, of: &PullRequestId, side: Side, function: &FunctionId) -> SourceNumber {
        self.asked_sources += 1;
        let number = SourceNumber(self.asked_sources);
        let wanted = (of.clone(), side, function.clone());
        self.sources.put((number, wanted));
        number
    }

    fn wants_less_motion(&self) -> bool {
        zoom::wants_less_motion()
    }
}

/// Reads the diffs, one at a time, because one can take hundreds of megabytes (D-94), and beside
/// them what is inside Functions, one at a time too, because one can take ten seconds (D-176). The
/// code of a single Function has a thread of its own, so that it waits for neither.
#[derive(Clone)]
struct Reader {
    diffs: Arc<Newest<DiffAsk>>,
    insides: Arc<Newest<(PullRequestId, BlockId)>>,
    sources: Arc<Newest<(SourceNumber, SourceAsk)>>,
    service: Service,
    back: Back,
}

impl Reader {
    /// Reads from now on, in place of the one before.
    fn start(self) -> io::Result<()> {
        let reader = self.clone();
        threads::start("diff", move || {
            reader.diffs.take_each(|wanted| reader.read(wanted));
        })?;
        let reader = self.clone();
        threads::start("source", move || {
            reader
                .sources
                .take_each(|(number, wanted)| reader.source(number, wanted));
        })?;
        threads::start("inside", move || {
            self.insides
                .take_each(|(of, function)| self.open(of, function));
        })
    }

    /// Reads the code of a Function.
    fn source(&self, number: SourceNumber, (of, side, function): SourceAsk) {
        let answer = self.service.function_source(side, &function);
        let read = answer.as_ref().ok().map(|source| &source.pull_request);
        if self.is_of(&of, read) {
            self.back.give(move |shell, _| shell.source(number, answer));
        }
    }

    /// Whether an answer is of this Pull request. If another one is open by now, the window is
    /// about to have that one. `read` is of which an answer says that it is.
    fn is_of(&self, of: &PullRequestId, read: Option<&PullRequestId>) -> bool {
        read.map_or_else(
            || {
                let open = self.service.pull_request();
                open.is_some_and(|state| state.id() == of)
            },
            |read| read == of,
        )
    }

    /// Reads what is inside this Function.
    fn open(&self, of: PullRequestId, function: BlockId) {
        let answer = self.service.inside(&function);
        let read = |answer: InsideAnswer| {
            let read = ReadInside::of(function.clone(), answer.function)
                .with_origin(answer.compared_with)
                .with_said(answer.said);
            // Without its code the steps are shown all the same.
            let sources = self.service.function_sources(&function);
            let read = match sources {
                Ok(sources) => read.with_sources(&answer.pull_request, sources),
                Err(_) => read,
            };
            (answer.pull_request, read)
        };
        let answer = answer.map(read);
        self.back
            .give(move |shell, _| shell.inside(&of, &function, answer));
    }

    fn read(&self, wanted: DiffAsk) {
        let DiffAsk { of, step, lines } = &wanted;
        let answer = self.answer(*step, lines);
        let read = answer.as_ref().ok().map(|diff| &diff.pull_request);
        if self.is_of(of, read) {
            self.back.give(move |shell, _| {
                if let Some(old) = shell.read(&wanted, answer) {
                    aside(move || drop(old));
                }
            });
        }
    }

    fn answer(&self, step: StepNumber, lines: &AskedLines) -> Result<StepDiff, ReadError> {
        match lines {
            AskedLines::ByChange { annotated } => self.service.diff_by_change(step, annotated),
            AskedLines::WholeFile { folded, annotated } => {
                // Only by change it is known where they stand. Those lines go before the others
                // are read.
                let places = if annotated.is_empty() {
                    Vec::new()
                } else {
                    self.service.diff_by_change(step, annotated)?.annotated
                };
                let whole = self.service.diff(step, folded, Extent::WholeFile)?;
                Ok(StepDiff {
                    annotated: places,
                    ..whole
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::sync::Mutex;
    use std::sync::atomic::AtomicU32;
    use std::thread;
    use std::time::{Duration, Instant};

    use service::api::inside::StepsError;
    use service::api::{LineRange, Lines};
    use service::fixtures::PullRequestFixture;
    use service::folder::DataFolder;

    use super::*;

    const LIMIT: Duration = Duration::from_secs(60);

    /// A wire to a service with nothing open, and how often it woke. Unlike in a window, nothing
    /// else is going on.
    fn joined(name: &str, check: impl FnOnce(Wire, Service, &PullRequestFixture, &AtomicU32)) {
        let fixture = PullRequestFixture::new().unwrap();
        let folder = std::env::temp_dir().canonicalize().unwrap().join(name);
        // An earlier run that was stopped may have left it.
        let _ = std::fs::remove_dir_all(&folder);
        let data = DataFolder::at(&folder).unwrap();
        let made = RefCell::new(None);
        let woken = Arc::<AtomicU32>::default();
        let count = woken.clone();
        let wire = Wire::new(
            |listener| {
                let service = Service::new(data, listener);
                made.replace(Some(service.clone()));
                service
            },
            Box::new(|| Err(NoChooser)),
            move || {
                count.fetch_add(1, Ordering::SeqCst);
            },
        );
        let service = made.take().unwrap();
        check(wire.unwrap(), service, &fixture, &woken);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// The same with the Pull request of the fixture open.
    fn quiet(name: &str, check: impl FnOnce(Wire, Service, &PullRequestId, &AtomicU32)) {
        joined(name, |wire, service, fixture, woken| {
            let folder = fixture.repository.folder();
            service.open_repository(folder).unwrap();
            let state = service.open_pull_request(&fixture.head).unwrap();
            check(wire, service, state.id(), woken);
        });
    }

    fn step(number: u32) -> StepNumber {
        StepNumber::new(number).unwrap()
    }

    /// While one is read, only the newest of those that were asked for since waits.
    #[test]
    fn functions_are_read_one_at_a_time() {
        quiet("orrery-wire9", |mut wire, _, id, _| {
            let (told, tells) = channel();
            let (let_go, held) = channel::<()>();
            let insides = wire.insides.clone();
            // In place of the thread that has the service.
            threads::start("test", move || {
                insides.take_each(|(of, function)| {
                    told.send((of, function)).unwrap();
                    let _ = held.recv();
                });
            })
            .unwrap();
            let function = |number| BlockId::parse(&format!("function:a.rs//f{number}")).unwrap();
            // Until it has the turn, the one with the service answers.
            let first = loop {
                wire.inside(id, &function(0));
                if let Ok(first) = tells.recv_timeout(Duration::from_millis(50)) {
                    break first;
                }
            };
            assert_eq!(first, (id.clone(), function(0)));
            for number in 1..=9 {
                wire.inside(id, &function(number));
            }
            assert!(tells.recv_timeout(Duration::from_millis(50)).is_err());
            drop(let_go);
            assert_eq!(
                tells.recv_timeout(LIMIT).unwrap(),
                (id.clone(), function(9))
            );
            assert!(tells.recv_timeout(Duration::from_millis(50)).is_err());
        });
    }

    #[test]
    fn a_function_that_is_asked_for_is_answered() {
        quiet("orrery-wire10", |mut wire, _, id, _| {
            wire.inside(id, &BlockId::parse("function:a.rs//f").unwrap());
            drop(wire.answers.recv_timeout(LIMIT).unwrap());
        });
    }

    /// Neither the steps nor another code that is being read holds up more than one.
    #[test]
    fn codes_are_read_one_at_a_time_with_the_number_of_their_ask() {
        quiet("orrery-wire14", |mut wire, _, id, _| {
            let (told, tells) = channel();
            let (let_go, held) = channel::<()>();
            let sources = wire.sources.clone();
            threads::start("test", move || {
                sources.take_each(|(number, wanted)| {
                    told.send((number, wanted)).unwrap();
                    let _ = held.recv();
                });
            })
            .unwrap();
            let named = |name: &str| FunctionId {
                path: service::api::RepoPath::new("a.rs").unwrap(),
                name: service::api::QualifiedName::new(name).unwrap(),
            };
            let (number, first) = loop {
                let number = wire.source(id, Side::Base, &named("f"));
                if let Ok(first) = tells.recv_timeout(Duration::from_millis(50)) {
                    break (number, first);
                }
            };
            assert_eq!(first, (number, (id.clone(), Side::Base, named("f"))));
            let numbers = ["g", "h", "i"].map(|name| wire.source(id, Side::Head, &named(name)));
            assert!(numbers.iter().all(|it| *it != number) && numbers[1] != numbers[2]);
            assert!(tells.recv_timeout(Duration::from_millis(50)).is_err());
            drop(let_go);
            let last = tells.recv_timeout(LIMIT).unwrap();
            assert_eq!(last, (numbers[2], (id.clone(), Side::Head, named("i"))));
            assert!(tells.recv_timeout(Duration::from_millis(50)).is_err());
        });
    }

    /// Whether it can be read or not. One of another Pull request is for nobody.
    #[test]
    fn a_code_is_answered_if_it_is_of_the_open_pull_request() {
        quiet("orrery-wire15", |mut wire, _, id, _| {
            let fee = FunctionId {
                path: service::api::RepoPath::new("crates/lending/src/loans.rs").unwrap(),
                name: service::api::QualifiedName::new("fee").unwrap(),
            };
            let mut nobody = fee.clone();
            nobody.name = service::api::QualifiedName::new("nobody").unwrap();
            for function in [&fee, &nobody] {
                wire.source(id, Side::Head, function);
                drop(wire.answers.recv_timeout(LIMIT).unwrap());
            }
            let mut other = id.clone();
            std::mem::swap(&mut other.base, &mut other.head);
            for function in [&fee, &nobody] {
                wire.source(&other, Side::Head, function);
                let answer = wire.answers.recv_timeout(Duration::from_millis(200));
                assert!(answer.is_err());
            }
        });
    }

    /// It isn't sent to a thread, where it could come after a later question of the Narrator.
    #[test]
    fn whose_map_is_open_is_known_once_it_is_told() {
        quiet("orrery-wire12", |mut wire, service, id, _| {
            let function = BlockId::parse("function:crates/lending/src/loans.rs//fee").unwrap();
            for _ in 0..50 {
                wire.show_map(Some((id, &function)));
                let open = service.steps_of_open_map().unwrap();
                assert_eq!(open.version().1.name.as_str(), "fee");
                wire.show_map(None);
                assert_eq!(service.steps_of_open_map(), Err(StepsError::NoOpenMap));
            }
        });
    }

    /// It can take longer than a frame, and its number says which ask an answer is to.
    #[test]
    fn what_is_said_is_made_again_beside_the_window_and_each_time_with_another_number() {
        quiet("orrery-wire13", |mut wire, service, _, _| {
            let function = BlockId::parse("function:crates/lending/src/loans.rs//fee").unwrap();
            let old = service.inside(&function).unwrap().said;
            let now = service.pull_request().unwrap();
            let (tell, told) = channel();
            // Whoever has the answer wakes the window.
            wire.back.wake = Arc::new(move || tell.send(thread::current().id()).unwrap());
            let first = wire.said(&function, &old, &now);
            assert_ne!(wire.said(&function, &old, &now), first);
            for _ in 0..2 {
                assert_ne!(told.recv_timeout(LIMIT).unwrap(), thread::current().id());
            }
        });
    }

    #[test]
    fn each_command_has_a_number_of_its_own() {
        quiet("orrery-wire11", |mut wire, _, id, _| {
            let numbers = [2, 2, 1].map(|number| wire.walk(id, Command::MoveMarker(step(number))));
            for (at, number) in numbers.iter().enumerate() {
                assert!(!numbers[..at].contains(number), "{numbers:?}");
                drop(wire.answers.recv_timeout(LIMIT).unwrap());
            }
        });
    }

    #[test]
    fn whatever_the_narrator_does_wakes_the_window() {
        quiet("orrery-wire1", |_wire, service, id, woken| {
            let before = woken.load(Ordering::SeqCst);
            service.walk(id, Command::MoveMarker(step(2))).unwrap();
            assert_eq!(woken.load(Ordering::SeqCst), before + 1);
        });
    }

    #[test]
    fn a_diff_of_a_pull_request_that_is_not_open_any_more_is_dropped() {
        quiet("orrery-wire2", |wire, _, id, _| {
            let other = PullRequestId {
                base: id.head.clone(),
                head: id.base.clone(),
            };
            // One that can be read, and one that can't.
            for number in [1, 9] {
                for (of, count) in [(&other, 0), (id, 1)] {
                    wire.reader().read(DiffAsk {
                        of: of.clone(),
                        step: step(number),
                        lines: AskedLines::ByChange { annotated: vec![] },
                    });
                    assert_eq!(wire.answers.try_iter().count(), count, "Step {number}");
                }
            }
        });
    }

    /// The window leaves out folded lines by itself, so a wrong question would hardly show there.
    #[test]
    fn lines_are_asked_for_by_change_or_with_the_folded_ones_marked_as_unchanged() {
        quiet("orrery-wire6", |wire, service, _, _| {
            let near = |step| {
                service
                    .diff(step, &BTreeSet::new(), Extent::Context)
                    .unwrap()
            };
            // One in which a line stands under two changes, or they aren't in the order of the File.
            let mut steps = [1, 2, 3].map(step).into_iter();
            let own = steps.find(|step| service.diff_by_change(*step, &[]).unwrap() != near(*step));
            let first = own.unwrap();
            let read = |lines: &AskedLines| wire.reader().answer(first, lines).unwrap();
            let by_change = service.diff_by_change(first, &[]).unwrap();
            assert_eq!(read(&AskedLines::ByChange { annotated: vec![] }), by_change);
            let changes = by_change.files.iter().flat_map(|file| &file.changes);
            let folded: BTreeSet<_> = changes.take(1).map(|change| change.id.clone()).collect();
            let whole = |folded| service.diff(first, folded, Extent::WholeFile).unwrap();
            let in_whole = whole(&folded);
            assert_ne!(in_whole, whole(&BTreeSet::new()));
            // Line 1 is far from any change, and each of them counts.
            let line = |number| Lines {
                side: Side::Head,
                path: by_change.files[0].path.clone(),
                range: LineRange::new(number, number).unwrap(),
            };
            let annotated = vec![line(1), line(2)];
            let expected = service.diff_by_change(first, &annotated).unwrap();
            assert_eq!(expected.annotated.len(), 2);
            assert!(expected.annotated.iter().all(|one| one.change.is_some()));
            let by_change = AskedLines::ByChange {
                annotated: annotated.clone(),
            };
            assert_eq!(read(&by_change), expected);
            // The whole File has the same places, and else what it has without them.
            let whole = |annotated| {
                let folded = folded.clone();
                read(&AskedLines::WholeFile { folded, annotated })
            };
            assert_eq!(whole(vec![]), in_whole);
            let with = whole(annotated);
            assert_eq!(with.annotated, expected.annotated);
            assert_eq!(with.files, in_whole.files);
        });
    }

    #[test]
    fn openings_and_what_calls_them_off_start_in_the_order_they_are_asked_for() {
        joined("orrery-wire4", |mut wire, service, fixture, _| {
            let folder = fixture.repository.folder();
            service.open_repository(folder).unwrap();
            let both = |wire: &Wire| {
                for _ in 0..2 {
                    // It would go to the Shell, which isn't what this is about.
                    drop(wire.answers.recv_timeout(LIMIT).unwrap());
                }
            };
            for round in 0..60 {
                wire.open_repository(Asked(1), folder);
                if round % 2 == 0 {
                    wire.call_off();
                }
                wire.open_pull_request(Asked(2), &fixture.head);
                both(&wire);
                assert!(service.pull_request().is_some(), "round {round}");

                wire.open_pull_request(Asked(3), &fixture.head);
                wire.call_off();
                wire.open_repository(Asked(4), folder);
                both(&wire);
                assert!(service.pull_request().is_none(), "round {round}");
            }
        });
    }

    #[test]
    fn nothing_is_done_on_the_thread_that_asks() {
        quiet("orrery-wire5", |mut wire, _, id, _| {
            let (tell, told) = channel();
            let aside = tell.clone();
            wire.ask(move || tell.send(thread::current().id()).unwrap());
            wire.ask_aside(move || aside.send(thread::current().id()).unwrap());
            for _ in 0..2 {
                assert_ne!(told.recv_timeout(LIMIT).unwrap(), thread::current().id());
            }
            // A command waits for what was asked before it, and whoever asks doesn't.
            let (let_go, held) = channel::<()>();
            wire.ask(move || held.recv_timeout(LIMIT).unwrap());
            wire.walk(id, Command::MoveMarker(step(2)));
            assert_eq!(wire.answers.try_iter().count(), 0);
            let_go.send(()).unwrap();
            drop(wire.answers.recv_timeout(LIMIT).unwrap());
        });
        joined("orrery-wire7", |mut wire, service, fixture, _| {
            service
                .open_repository(fixture.repository.folder())
                .unwrap();
            let (let_go, held) = channel::<()>();
            wire.ask(move || held.recv_timeout(LIMIT).unwrap());
            // What calls it off waits too, or this would open.
            wire.open_pull_request(Asked(1), &fixture.head);
            wire.call_off();
            let_go.send(()).unwrap();
            drop(wire.answers.recv_timeout(LIMIT).unwrap());
            assert!(service.pull_request().is_none());
        });
    }

    #[test]
    fn all_that_has_come_is_given_at_once() {
        quiet("orrery-wire8", |mut wire, _, _, _| {
            let given = Arc::<AtomicU32>::default();
            for _ in 0..3 {
                let given = given.clone();
                wire.back.give(move |_, _| {
                    given.fetch_add(1, Ordering::SeqCst);
                });
            }
            wire.deliver(&mut Shell::new());
            assert_eq!(given.load(Ordering::SeqCst), 3);
        });
    }

    #[test]
    fn a_pull_request_that_cannot_even_start_is_answered() {
        joined("orrery-wire6", |mut wire, _, fixture, _| {
            wire.open_pull_request(Asked(1), &fixture.head);
            drop(wire.answers.recv_timeout(LIMIT).unwrap());
        });
    }

    #[test]
    fn its_threads_end_with_it() {
        quiet("orrery-wire3", |wire, _, _, _| {
            // The thread for the diffs has the one, that for the insides another, and that for the
            // asks the last.
            let diffs = Arc::downgrade(&wire.diffs);
            let insides = Arc::downgrade(&wire.insides);
            let mark = Arc::<Mutex<()>>::default();
            let asks = Arc::downgrade(&mark);
            wire.ask(move || drop(mark));
            drop(wire);
            let since = Instant::now();
            while [
                diffs.strong_count(),
                insides.strong_count(),
                asks.strong_count(),
            ] != [0; 3]
            {
                assert!(since.elapsed() < LIMIT);
                thread::yield_now();
            }
        });
    }
}
