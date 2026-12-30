//! What an answer leads to, which can come after you asked for something else (D-97).

use std::path::{Path, PathBuf};

use service::api::commands::{CommandError, OpenPullRequestError, OpenRepositoryError};
use service::api::inside::{OpenFunctionError, SaidOfFunction};
use service::api::queries::{CommitsError, FunctionSource, LastRun, ReadError, StepDiff};
use service::api::{CommitId, HistoryEntry, PullRequestId, PullRequestState};
use service::socket::SocketError;
use service::world::BlockId;

use super::window::Window;
use super::{
    AskShell, Asked, Focus, List, NoChooser, OpenPullRequest, OpenRepository, Place, SaidNumber,
    Shell, SourceNumber, Wanted, words,
};
use crate::panels::{CommandNumber, DiffAsk};
use crate::zoom::ReadInside;

impl Shell {
    /// Opens what was open when Orrery ended last: this Repository, and then the Pull request
    /// that was merged as this Commit. Nothing happens once you have asked for anything.
    pub fn reopen(&mut self, checkout: &Path, head: Option<CommitId>, ask: &mut dyn AskShell) {
        if self.is_choosing || self.last > Asked(0) {
            return;
        }
        let asked = self.wait(Wanted::Repository {
            name: words::path(checkout),
            then: head,
        });
        ask.open_repository(asked, checkout);
    }

    /// Says above an open Pull request that Claude can't connect, and why, until you dismiss it.
    pub fn claude_cannot_connect(&mut self, why: &SocketError) {
        self.claude = Some(words::claude_cannot_connect(why));
    }

    /// Takes the folder that you chose, or none if you closed the chooser.
    pub fn chosen(&mut self, folder: Result<Option<PathBuf>, NoChooser>, ask: &mut dyn AskShell) {
        self.is_choosing = false;
        match folder {
            Ok(None) => {}
            Ok(Some(folder)) => {
                self.close_diagnostics();
                // Only the list has a place that says what is opening.
                let is_elsewhere = self.is_opening() || !self.is_on_list;
                if is_elsewhere && self.repository.is_some() {
                    self.go_to_list(Focus::Main, ask);
                }
                let asked = self.wait(Wanted::Repository {
                    name: words::path(&folder),
                    then: None,
                });
                ask.open_repository(asked, &folder);
            }
            Err(error) => self.refusal = Some(error.to_string()),
        }
    }

    /// Takes the answer to [`AskShell::open_repository`]. One that opened is what the service has
    /// open now, so it is shown unless a newer one opened, whatever is waited for.
    pub fn repository_opened(
        &mut self,
        asked: Asked,
        checkout: &Path,
        answer: Result<(), OpenRepositoryError>,
        ask: &mut dyn AskShell,
    ) {
        if let Err(error) = answer {
            if self.take_wanted(asked).is_some() {
                self.refusal = Some(words::repository_not_opened(checkout, &error));
            }
            return;
        }
        let before = self.repository.as_ref().map(|open| open.asked);
        if before.is_some_and(|before| before > asked) {
            return;
        }
        let wanted = self.take_wanted(asked);
        if self.is_finding() {
            self.waiting = None;
        }
        self.refusal = None;
        // One that was asked for later is in this Repository, or it would have been dropped.
        self.pull_request.take_if(|open| open.asked < asked);
        let list_asked = self.next();
        self.repository = Some(OpenRepository {
            asked,
            checkout: checkout.to_owned(),
            name: words::name_of(checkout),
            list_asked,
            list: List::Reading,
        });
        self.close_diagnostics();
        if let (Some(repository), Some(open)) = (&self.repository, &self.pull_request) {
            // What was dismissed since it is open was dismissed in this Repository.
            self.dismissed.move_to(&repository.checkout, open.asked);
        }
        self.join();
        // The next frame can come late, such as with a window that is hidden.
        self.tell_map(ask);
        if self.pull_request.is_none() {
            self.is_on_list = true;
            self.focus_due = Some(Focus::Main);
        }
        ask.history(list_asked);
        if let Some(Wanted::Repository {
            then: Some(head), ..
        }) = wanted
        {
            self.open(self.picked(head, ""), ask);
        }
    }

    /// Takes the answer to [`AskShell::history`]. Only the list that was asked for last counts.
    /// The selection stays on the same Commit.
    pub fn listed(&mut self, asked: Asked, answer: Result<Vec<HistoryEntry>, CommitsError>) {
        let Some(open) = self.repository.as_mut() else {
            return;
        };
        if open.list_asked != asked {
            return;
        }
        let commits = match answer {
            Ok(commits) => commits,
            Err(error) => {
                open.list = List::Failed(words::not_listed(&error));
                return;
            }
        };
        let selected = match &open.list {
            List::Read { commits, place } => commits.get(place.selected).map(|it| &it.id),
            _ => None,
        };
        let selected = commits
            .iter()
            .position(|commit| Some(&commit.id) == selected);
        let place = Place {
            selected: selected.unwrap_or(0),
            height: 0.0,
            is_in_view: true,
        };
        open.list = List::Read { commits, place };
    }

    /// Takes the answer to [`AskShell::find`]. It counts if it is still waited for, and what was
    /// found is opened.
    pub fn found(
        &mut self,
        asked: Asked,
        answer: Result<CommitId, CommitsError>,
        ask: &mut dyn AskShell,
    ) {
        let Some(Wanted::Commit(text)) = self.take_wanted(asked) else {
            return;
        };
        match answer {
            Ok(head) => self.open(self.picked(head, &text), ask),
            Err(error) => self.refusal = Some(words::not_found(&text, &error)),
        }
    }

    /// Takes the answer to [`AskShell::open_pull_request`]. One that opened is what the service
    /// has open now, unless anything newer opened. It is shown if it is waited for, or if you are
    /// on the one that it takes the place of.
    pub fn pull_request_opened(
        &mut self,
        asked: Asked,
        answer: Result<PullRequestState, OpenPullRequestError>,
        ask: &mut dyn AskShell,
    ) {
        let state = match answer {
            Ok(state) => state,
            Err(error) => {
                if let Some(Wanted::PullRequest(picked)) = self.take_wanted(asked) {
                    self.refusal = Some(words::pull_request_not_opened(&picked.name, &error));
                    self.go_to_list(picked.from, ask);
                }
                return;
            }
        };
        let repository = self.repository.as_ref().map(|open| open.asked);
        let before = self.pull_request.as_ref().map(|open| open.asked);
        if repository.max(before) > Some(asked) {
            return;
        }
        let summary = &state.opened.summary;
        let name = words::name_of_pull_request(summary.message.number, &summary.id.head);
        let mut window = Window::new(state, self.is_whole_file);
        window.map.reduce_motion(ask.wants_less_motion());
        self.pull_request = Some(OpenPullRequest {
            asked,
            name,
            window,
        });
        self.join();
        self.tell_map(ask);
        if self.diagnostics.is_some() {
            self.diagnostics = Some(self.new_diagnostics(ask));
            // The problems may have the focus, and they are gone until the answer is there.
            self.focus_due = Some(Focus::Main);
        }
        if self.take_wanted(asked).is_some() {
            self.typed.clear();
            self.go_to_pull_request();
        }
    }

    /// Takes the answer to [`AskShell::last_run`]. Only what was asked for last counts.
    pub fn last_run(&mut self, asked: Asked, run: Option<LastRun>) {
        if let Some(diagnostics) = &mut self.diagnostics {
            diagnostics.ran(asked, run);
        }
    }

    /// Brings what was dismissed up to date with the Pull request that has opened, and names the
    /// System on its map. Its answer can come before that of its Repository, so either calls this.
    fn join(&mut self) {
        if let (Some(repository), Some(open)) = (&self.repository, &mut self.pull_request) {
            let Window { id, warnings, .. } = &open.window;
            self.dismissed.update(&repository.checkout, id, warnings);
        }
    }

    /// Shows the open Pull request as it is now, whoever changed it. One that isn't open here is
    /// dropped, so this has to be called with the newest state after [`Self::pull_request_opened`]
    /// too.
    pub fn update(&mut self, state: PullRequestState) {
        if let Some(open) = &mut self.pull_request {
            open.window.update(state);
        }
    }

    /// Takes the answer to a command, as [`Panes::answered`](crate::panels::Panes::answered) does.
    pub fn answered(&mut self, number: CommandNumber, answer: Result<(), CommandError>) {
        if let Some(open) = &mut self.pull_request {
            open.window.panes.answered(number, answer);
        }
    }

    /// Takes the diff of a Step, as [`Panes::read`](crate::panels::Panes::read) does.
    pub fn read(
        &mut self,
        wanted: &DiffAsk,
        answer: Result<StepDiff, ReadError>,
    ) -> Option<StepDiff> {
        match &mut self.pull_request {
            Some(open) => open.window.panes.read(wanted, answer),
            None => answer.ok(),
        }
    }

    /// Takes the answer to [`AskShell::inside`]. It counts if it is of the open Pull request and you
    /// went into no other Function since. It comes with the Pull request that was open when it was
    /// read.
    pub fn inside(
        &mut self,
        of: &PullRequestId,
        function: &BlockId,
        answer: Result<(PullRequestId, ReadInside), OpenFunctionError>,
    ) {
        let open = self.pull_request.as_mut();
        if let Some(open) = open.filter(|open| open.window.id == *of) {
            open.window.inside(function, answer);
        }
    }

    /// Takes what is said of a Function of this Pull request now, or none if it was asked for with a
    /// state of another one. Only the answer to the last ask ends the waiting.
    pub fn said(
        &mut self,
        number: SaidNumber,
        of: &PullRequestId,
        function: &BlockId,
        said: Option<SaidOfFunction>,
    ) {
        let open = self.pull_request.as_mut();
        if let Some(open) = open.filter(|open| open.window.id == *of) {
            open.window.said(number, function, said);
        }
    }

    /// Takes the code of a Function. One that isn't waited for any more is dropped.
    pub fn source(&mut self, number: SourceNumber, answer: Result<FunctionSource, ReadError>) {
        if let Some(open) = &mut self.pull_request {
            open.window.beside.take(number, answer);
        }
    }

    /// What was asked for with this number, which is waited for no more. None if it wasn't.
    fn take_wanted(&mut self, asked: Asked) -> Option<Wanted> {
        let waiting = self.waiting.take_if(|waiting| waiting.asked == asked)?;
        Some(waiting.wanted)
    }

    fn is_finding(&self) -> bool {
        let wanted = self.waiting.as_ref().map(|waiting| &waiting.wanted);
        matches!(wanted, Some(Wanted::Commit(_)))
    }
}
