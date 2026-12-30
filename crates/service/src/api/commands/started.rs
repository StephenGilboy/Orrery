//! An open in two halves (D-104). The start takes its place in the order of what you asked for,
//! and the run does the work, on whichever thread.

use std::mem;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use store::state::Recent;

use super::{OpenPullRequestError, OpenRepositoryError, now, resume};
use crate::api::queries::LastRun;
use crate::api::{CommitId, OpenRepository, PullRequestState, Service, Turn};

/// A Repository that has started to open. If it is never run, nothing happens.
#[must_use = "it opens only when it is run"]
pub struct StartedRepository {
    service: Service,
    number: u64,
    /// Before it waited for its turn.
    pub(super) since: Instant,
    checkout: PathBuf,
}

/// A Pull request that has started to open. If it is never run it isn't opened, but what started
/// before it is dropped all the same.
#[must_use = "it opens only when it is run"]
pub struct StartedPullRequest {
    service: Service,
    number: u64,
    /// Before it waited for its turn.
    pub(super) since: Instant,
    /// The one that was open at the start.
    repository: OpenRepository,
    head: CommitId,
}

impl Service {
    /// Takes the place of this open in the order, and looks at nothing yet.
    ///
    /// It can wait up to five seconds for the disk, while something else is stored.
    pub fn start_repository(&self, checkout: &Path) -> StartedRepository {
        let since = Instant::now();
        StartedRepository {
            service: self.clone(),
            number: self.turn().start(),
            since,
            checkout: checkout.to_owned(),
        }
    }

    /// The same for a Pull request of the Repository that is open now. Every open that started
    /// before it is dropped. With no Repository open it is refused, and drops nothing.
    pub fn start_pull_request(
        &self,
        head: &CommitId,
    ) -> Result<StartedPullRequest, OpenPullRequestError> {
        let since = Instant::now();
        let started = self.turn().start_in_open_repository(self);
        match started {
            Ok((number, repository)) => Ok(StartedPullRequest {
                service: self.clone(),
                number,
                since,
                repository,
                head: head.clone(),
            }),
            Err(error) => self.end("open_pull_request", since, "done", Err(error)),
        }
    }
}

impl StartedRepository {
    /// Opens it. The Pull request that was open is closed.
    ///
    /// It is dropped if something newer has taken its place before it is done: another
    /// Repository that has opened, or a Pull request that has started. If it fails, nothing
    /// changes.
    pub fn run(self) -> Result<(), OpenRepositoryError> {
        self.run_with(|| ())
    }

    /// The same with something to do before it is done, so that a test can hold it back.
    pub(super) fn run_with(self, meanwhile: impl FnOnce()) -> Result<(), OpenRepositoryError> {
        let done = self.open(meanwhile);
        self.service
            .end("open_repository", self.since, "done", done)
    }

    fn open(&self, meanwhile: impl FnOnce()) -> Result<(), OpenRepositoryError> {
        let service = &self.service;
        // No lock is held, because a pipe in place of a file in it can block for good.
        let opened = service.look_at(&self.checkout);
        meanwhile();
        let mut turn = service.turn();
        if turn.is_dropped(self.number) {
            return Err(OpenRepositoryError::CalledOff);
        }
        let opened = opened?;
        turn.dropped = self.number;
        let last = Recent::read(service.0.data.path());
        if last.is_none_or(|last| last.repository != opened.checkout) {
            service.remember(&opened, None);
        }
        turn.kept = None;
        // What was open can be large. It is let go after the lock, which readers wait for.
        let _before = {
            let mut shown = service.shown();
            shown.repository = Some(opened);
            let functions = mem::take(&mut shown.functions);
            (shown.pull_request.take(), functions)
        };
        Ok(())
    }
}

impl StartedPullRequest {
    /// Opens it. You are where you left it, if its Steps are the same as then.
    ///
    /// It can take seconds, and nothing waits for it. If it fails, the Pull request that was
    /// open still is.
    pub fn run(self) -> Result<PullRequestState, OpenPullRequestError> {
        let done = self.open();
        self.service
            .end("open_pull_request", self.since, "done", done)
    }

    fn open(&self) -> Result<PullRequestState, OpenPullRequestError> {
        let (service, repository) = (&self.service, &self.repository);
        let opened = (service.0.opening)(&repository.checkout, &self.head, &repository.data);
        let mut turn = service.turn();
        if turn.is_dropped(self.number) {
            return Err(OpenPullRequestError::CalledOff);
        }
        let mut opened = opened?;
        let (resumed, kept) = resume::resume(repository, &mut opened, now());
        service.remember(repository, Some(&opened));
        let state = PullRequestState {
            opened: Arc::new(opened),
            walkthrough: resumed.walkthrough,
            explanations: Arc::new(resumed.explanations),
        };
        turn.kept = Some(kept);
        // Let go after the lock too.
        let last_run = Arc::new(LastRun::of(&state.opened, &repository.checkout));
        let _before = {
            let mut shown = service.shown();
            let run = shown.last_run.replace(last_run);
            let functions = mem::take(&mut shown.functions);
            (shown.pull_request.replace(state.clone()), functions, run)
        };
        Ok(state)
    }
}

impl Turn {
    /// The number of an open that starts now.
    fn start(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    /// The number of a Pull request that starts now, and the Repository that it opens in. Every
    /// open before it is dropped. All in one hold of the lock, or another Repository could open
    /// in between and stay open beside it.
    fn start_in_open_repository(
        &mut self,
        service: &Service,
    ) -> Result<(u64, OpenRepository), OpenPullRequestError> {
        let repository = service.shown().repository.clone();
        let repository = repository.ok_or(OpenPullRequestError::NoRepository)?;
        self.dropped = self.last;
        Ok((self.start(), repository))
    }
}
