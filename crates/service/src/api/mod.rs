//! What the window and the Narrator may ask.
//!
//! Both hold one [`Service`], and change things only through its commands (D-92). `app` and `mcp`
//! know no other crate than this one, so every type that a call names is passed on here.

pub mod commands;
pub mod inside;
mod places;
pub mod queries;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use core_rules::inside::Opener;
use core_rules::map::BlockId;
use core_rules::model::{Side, Snapshot};
use store::state::State;

use crate::folder::DataFolder;
use crate::open::{OpenError, OpenedPullRequest, open_pull_request};
use inside::{Kept, Openers};
use queries::LastRun;

pub use core_rules::change::lines::{
    ChangeInFile, ChangedPart, DiffLine, Extent, LineMark, LineRun, LinesError, NoHunks, changes_in,
};
pub use core_rules::model::{
    CommitId, DiffGaps, FileStatus, Function, FunctionChange, FunctionId, FunctionLines, LineCount,
    LineNumber, LineRange, ModelError, Package, PackageKind, PackageRoot, Problem, PullRequestId,
    QualifiedName, RepoPath,
};
pub use core_rules::steps::StepNumber;
pub use core_rules::walk::{
    Annotation, AnnotationDraft, AnnotationError, Command, EntryError, ExplanationDraft,
    ExplanationError, FunctionDraft, FunctionExplanation, InputDraft, InputExplanation, Lines,
    Narration, NarratorName, Progress, RouteError, StepDraft, StepExplanation, WalkError, WalkStep,
    Walkthrough,
};
pub use git::commits::{
    CommitError, Heading, HistoryEntry, Message, PullRequestNumber, Section, Title,
};
pub use git::repo::{ByteCount, RepoError};
pub use store::state::{KeptExplanation, KeptExplanations, Recent, StateError};

/// The one handle on what is open. A copy of it is the same handle, for another thread.
#[derive(Clone)]
pub struct Service(Arc<Shared>);

struct Shared {
    data: DataFolder,
    listener: Box<dyn Fn() + Send + Sync>,
    opening: Box<Opening>,
    /// Takes a Function apart.
    opener: Box<dyn Opener + Send + Sync>,
    /// Taken before `shown`, by whoever changes something.
    turn: Mutex<Turn>,
    /// Only written by who has `turn`, and only held to copy or swap.
    shown: Mutex<Shown>,
    /// The Function whose map is open in the window, and of which Pull request. It is only held to
    /// copy or swap, and with none of the others (D-211).
    map: Mutex<Option<(PullRequestId, BlockId)>>,
}

/// Opens a Pull request, from the checkout, the head and the Repository's folder.
type Opening =
    dyn Fn(&Path, &CommitId, &Path) -> Result<OpenedPullRequest, OpenError> + Send + Sync;

struct Turn {
    /// The number of the open that started last.
    last: u64,
    /// The result of every open up to this number is dropped.
    dropped: u64,
    /// The state file of the open Repository, as it was after the open Pull request was opened,
    /// or why it can't be used. None if no Pull request is open.
    kept: Option<Result<State, StateError>>,
}

#[derive(Default)]
struct Shown {
    repository: Option<OpenRepository>,
    pull_request: Option<PullRequestState>,
    /// The Functions of that Pull request that were opened. The next one gets a list of its own, so
    /// whoever is still opening a Function of this one can't put it there (D-165).
    functions: Arc<Kept>,
    /// It stays when another Repository opens (D-94).
    last_run: Option<Arc<LastRun>>,
}

#[derive(Clone)]
struct OpenRepository {
    /// Its real path, with no link in it.
    checkout: PathBuf,
    /// The folder for the files that are kept of it.
    data: PathBuf,
}

/// The Pull request that is open, and where you are in it. A copy is cheap, and doesn't change.
///
/// Its id is in the summary (D-53).
#[derive(Debug, Clone, PartialEq)]
pub struct PullRequestState {
    /// All that is shown of it.
    pub opened: Arc<OpenedPullRequest>,
    /// Its Marker, its marks and its Narration.
    pub walkthrough: Walkthrough,
    /// What the Narrator said about the steps of Functions, by the path and the name that each has
    /// in the version that is explained. [`Self::explanation_of`] says whether one still fits.
    pub explanations: Arc<KeptExplanations>,
}

impl PullRequestState {
    /// The two Commits that tell it apart.
    pub fn id(&self) -> &PullRequestId {
        &self.opened.summary.id
    }

    fn snapshot(&self, side: Side) -> &Snapshot {
        match side {
            Side::Base => &self.opened.base,
            Side::Head => &self.opened.head,
        }
    }
}

impl Service {
    /// Keeps everything in this folder. The listener is called once after each command that was
    /// accepted, whoever sent it, on the thread that sent it. It may ask the service.
    pub fn new(data: DataFolder, listener: impl Fn() + Send + Sync + 'static) -> Self {
        Self::made_of(data, listener, open_pull_request, Openers)
    }

    /// The same with another Opener than those of the languages, so that a test can hold it back
    /// or count what it is given.
    pub fn with_opener(
        data: DataFolder,
        listener: impl Fn() + Send + Sync + 'static,
        opener: impl Opener + Send + Sync + 'static,
    ) -> Self {
        Self::made_of(data, listener, open_pull_request, opener)
    }

    /// The same with something around the opening of a Pull request, so that a test can hold it
    /// back.
    pub fn with_opening(
        data: DataFolder,
        listener: impl Fn() + Send + Sync + 'static,
        opening: impl Fn(&Path, &CommitId, &Path) -> Result<OpenedPullRequest, OpenError>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self::made_of(data, listener, opening, Openers)
    }

    fn made_of(
        data: DataFolder,
        listener: impl Fn() + Send + Sync + 'static,
        opening: impl Fn(&Path, &CommitId, &Path) -> Result<OpenedPullRequest, OpenError>
        + Send
        + Sync
        + 'static,
        opener: impl Opener + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(Shared {
            data,
            listener: Box::new(listener),
            opening: Box::new(opening),
            opener: Box::new(opener),
            turn: Mutex::new(Turn {
                last: 0,
                dropped: 0,
                kept: None,
            }),
            shown: Mutex::default(),
            map: Mutex::default(),
        }))
    }

    /// The Pull request that is open. It never waits for one that is being opened, nor for a disk.
    pub fn pull_request(&self) -> Option<PullRequestState> {
        self.shown().pull_request.clone()
    }

    /// Tells whose map is open in the window, or that none is (D-211). It is only kept in memory,
    /// and never waits for a command or a disk. The listener isn't called.
    pub fn show_map(&self, map: Option<(&PullRequestId, &BlockId)>) {
        let map = map.map(|(of, function)| (of.clone(), function.clone()));
        let _before = std::mem::replace(&mut *lock(&self.0.map), map);
    }

    fn turn(&self) -> MutexGuard<'_, Turn> {
        lock(&self.0.turn)
    }

    fn shown(&self) -> MutexGuard<'_, Shown> {
        lock(&self.0.shown)
    }
}

/// What a thread that panicked leaves behind is whole, because nothing that sets it can panic
/// halfway.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
