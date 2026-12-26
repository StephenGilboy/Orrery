//! What a press leads to.

use service::api::CommitId;

use super::diagnostics::Diagnostics;
use super::{AskShell, Asked, Focus, List, Picked, Press, Shell, Waiting, Wanted, words};

impl Shell {
    pub(super) fn press(&mut self, press: Press, ask: &mut dyn AskShell) {
        match press {
            Press::ChooseFolder => {
                if !self.is_choosing {
                    self.is_choosing = true;
                    self.refusal = None;
                    ask.choose_folder();
                }
            }
            Press::Open(picked) => self.open(picked, ask),
            Press::Find => {
                self.give_up(ask);
                let text = self.typed.trim().to_owned();
                let asked = self.wait(Wanted::Commit(text.clone()));
                ask.find(asked, &text);
            }
            Press::ToList => {
                self.give_up(ask);
                self.go_to_list(Focus::Main, ask);
            }
            Press::ToDiagnostics => {
                self.focus_due = Some(Focus::Main);
                self.diagnostics = Some(self.new_diagnostics(ask));
            }
            Press::CloseDiagnostics => self.close_diagnostics(),
            Press::ToPullRequest => {
                self.give_up(ask);
                self.go_to_pull_request();
            }
        }
    }

    /// Starts to open it. The service drops what was opening by itself (D-92).
    pub(super) fn open(&mut self, picked: Picked, ask: &mut dyn AskShell) {
        let head = picked.head.clone();
        let asked = self.wait(Wanted::PullRequest(picked));
        self.close_diagnostics();
        self.focus_due = Some(Focus::Main);
        ask.open_pull_request(asked, &head);
    }

    /// Asks for the last run, which is then waited for.
    pub(super) fn new_diagnostics(&mut self, ask: &mut dyn AskShell) -> Diagnostics {
        let asked = self.next();
        ask.last_run(asked);
        Diagnostics::new(asked)
    }

    /// Shows what is below the diagnostics again, if they are open. The focus goes to the button
    /// that opened them, unless it is due to something else there.
    pub(super) fn close_diagnostics(&mut self) {
        if self.diagnostics.take().is_some() && self.focus_due.is_none() {
            self.focus_due = Some(Focus::Diagnostics);
        }
    }

    /// From now on this is what is waited for, in place of what was.
    pub(super) fn wait(&mut self, wanted: Wanted) -> Asked {
        let asked = self.next();
        self.waiting = Some(Waiting { asked, wanted });
        asked
    }

    /// Waits for nothing any more, and calls off what was opening.
    fn give_up(&mut self, ask: &mut dyn AskShell) {
        let waiting = self.waiting.take();
        self.refusal = None;
        if waiting.is_some_and(|it| !matches!(it.wanted, Wanted::Commit(_))) {
            ask.call_off();
        }
    }

    /// Goes to the list, and reads the Commits again.
    pub(super) fn go_to_list(&mut self, focus: Focus, ask: &mut dyn AskShell) {
        self.is_on_list = true;
        self.focus_due = Some(focus);
        let asked = self.next();
        if let Some(open) = &mut self.repository {
            open.list_asked = asked;
            ask.history(asked);
        }
    }

    /// Goes to the Pull request that is open.
    pub(super) fn go_to_pull_request(&mut self) {
        self.is_on_list = false;
        if let Some(open) = &mut self.pull_request {
            open.window.panes.take_the_focus();
        }
    }

    /// The Pull request of this Commit, with what the list knows of it. This is what you typed.
    pub(super) fn picked(&self, head: CommitId, typed: &str) -> Picked {
        let list = self.repository.as_ref().map(|open| &open.list);
        let listed = match list {
            Some(List::Read { commits, .. }) => commits.iter().find(|it| it.id == head),
            _ => None,
        };
        let from = Focus::Main;
        match listed {
            Some(commit) => Picked::of(commit, from),
            None => Picked {
                name: if typed.starts_with('#') {
                    typed.to_owned()
                } else {
                    words::short(&head)
                },
                head,
                title: None,
                from,
            },
        }
    }
}

impl Picked {
    /// One on the list.
    pub(super) fn of(commit: &service::api::HistoryEntry, from: Focus) -> Self {
        Self {
            head: commit.id.clone(),
            name: words::name_of_pull_request(commit.number, &commit.id),
            title: Some(commit.title.as_str().to_owned()),
            from,
        }
    }
}
