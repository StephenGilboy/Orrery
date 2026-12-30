use std::cell::OnceCell;
use std::path::Path;
use std::sync::Arc;

use core_rules::inside::NotOpened;
use core_rules::model::{FunctionId, PullRequestId, Snapshot};
use core_rules::walk::{ExplanationDraft, ExplanationError, FunctionExplanation, Functions};
use git::repo::{RepoError, Repository};
use store::state::{ExplanationNotKept, KeptExplanation, StateError};
use thiserror::Error;

use crate::api::Service;
use crate::api::inside::StepsError;
use crate::api::queries::{bytes_of, code_of};

/// What is there now of an explanation that was taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    /// Of which Pull request its Function is.
    pub pull_request: PullRequestId,
    /// All that it says.
    pub said: Arc<FunctionExplanation>,
}

/// Why an explanation of a Function is refused. Nothing changed. It never holds a text that was
/// handed in, or the path or the name of a Function, because it is logged.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ExplainError {
    /// It names another Pull request than the open one, or none is open.
    #[error("that Pull request is not the open one")]
    NotOpen,
    /// The Function isn't there, or its steps can't be read this time.
    #[error(transparent)]
    Steps(#[from] StepsError),
    /// The Function has no steps in the version that an explanation is about.
    #[error("{0}")]
    NoSteps(NotOpened),
    /// Something in it is missing, too much or has no place in the Function.
    #[error(transparent)]
    Refused(#[from] ExplanationError),
    /// A Function of its route can't be read.
    #[error(transparent)]
    Unread(#[from] RepoError),
    /// It is for one Function more than a Pull request can have explanations of.
    #[error("{}", ExplanationNotKept::TooMany)]
    TooMany,
    /// It can't be stored, so it would be gone after a restart. If the state file can't be used,
    /// that stays so until the Pull request is opened again.
    #[error("it can't be kept: {0}")]
    NotKept(StateError),
}

impl From<ExplanationNotKept> for ExplainError {
    fn from(error: ExplanationNotKept) -> Self {
        match error {
            ExplanationNotKept::TooMany => Self::TooMany,
            ExplanationNotKept::State(error) => Self::NotKept(error),
        }
    }
}

impl Service {
    /// Takes what the Narrator says about the steps of a Function, in the place of what it said
    /// before. All of it is taken, or nothing.
    ///
    /// The Function is found and read as [`Service::steps_of`] does, so this can take as long. The
    /// Functions of the route are read too. Nothing is locked meanwhile, but that of the Functions
    /// that the socket asks for one is taken apart at a time.
    pub fn explain_function(
        &self,
        of: &PullRequestId,
        function: &FunctionId,
        draft: ExplanationDraft,
        by: &str,
    ) -> Result<Explanation, ExplainError> {
        self.explain_with(of, function, draft, by, &|_| ())
    }

    /// The same with something to do before each File of the route is read and before it is stored,
    /// so that a test can hold it back.
    fn explain_with(
        &self,
        of: &PullRequestId,
        function: &FunctionId,
        draft: ExplanationDraft,
        by: &str,
        before: &dyn Fn(Before),
    ) -> Result<Explanation, ExplainError> {
        self.run("explain_function", |_| {
            let open = self.open().filter(|open| open.state.id() == of);
            let open = open.ok_or(ExplainError::NotOpen)?;
            let steps = self.steps_in(&open, function)?;
            let explained = steps.explained().map_err(ExplainError::NoSteps)?;
            let version = Version {
                snapshot: open.state.snapshot(explained.side()),
                checkout: &open.checkout,
                repository: OnceCell::new(),
                before,
            };
            let said = FunctionExplanation::new(draft, by, &explained, &version)?;
            before(Before::Storing);
            self.keep(of, Arc::new(said))
        })
    }

    fn keep(
        &self,
        of: &PullRequestId,
        said: Arc<FunctionExplanation>,
    ) -> Result<Explanation, ExplainError> {
        let mut turn = self.turn();
        let state = self.pull_request().filter(|state| state.id() == of);
        let mut state = state.ok_or(ExplainError::NotOpen)?;
        match &mut turn.kept {
            Some(Ok(file)) => file.keep_explanation(of, &said)?,
            Some(Err(error)) => return Err(ExplainError::NotKept(error.clone())),
            None => return Err(ExplainError::NotOpen),
        }
        let kept = KeptExplanation::Whole(Arc::clone(&said));
        Arc::make_mut(&mut state.explanations).insert(said.function().clone(), kept);
        let _before = self.shown().pull_request.replace(state);
        Ok(Explanation {
            pull_request: of.clone(),
            said,
        })
    }
}

/// What comes next, for a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Before {
    Reading,
    Storing,
}

/// The Functions of the version that is explained. A text is only read if there is a route, and
/// only of a File that the Commit has.
struct Version<'a> {
    snapshot: &'a Snapshot,
    checkout: &'a Path,
    repository: OnceCell<Repository>,
    before: &'a dyn Fn(Before),
}

impl Version<'_> {
    fn repository(&self) -> Result<&Repository, RepoError> {
        if let Some(open) = self.repository.get() {
            return Ok(open);
        }
        let opened = Repository::open(self.checkout)?;
        Ok(self.repository.get_or_init(|| opened))
    }
}

impl Functions for Version<'_> {
    type Error = ExplainError;

    fn has(&self, function: &FunctionId) -> bool {
        self.snapshot.function(function).is_some()
    }

    fn text(&self, function: &FunctionId) -> Result<String, ExplainError> {
        // Only asked for one that is there.
        let Some(found) = self.snapshot.function(function) else {
            return Ok(String::new());
        };
        (self.before)(Before::Reading);
        let bytes = bytes_of(self.repository()?, self.snapshot, &function.path)?;
        Ok(String::from_utf8_lossy(code_of(&bytes, found.lines)).into_owned())
    }
}

/// Nobody outside can open something else between the look at an explanation and its storing.
#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::path::PathBuf;

    use core_rules::model::{CommitId, QualifiedName, RepoPath};
    use core_rules::steps::StepNumber;
    use core_rules::walk::{Command, FunctionDraft};
    use git::fixtures::{Fixture, FixtureFile};

    use super::*;
    use crate::folder::DataFolder;

    struct World {
        service: Service,
        next: CommitId,
        /// On the same base as the open one.
        beside: CommitId,
        folder: PathBuf,
        _repository: Fixture,
    }

    impl World {
        fn new(folder: &str) -> Self {
            let folder = std::env::temp_dir().join(folder);
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir(&folder).unwrap();
            let mut repository = Fixture::new().unwrap();
            let file = |text| [FixtureFile::file("a.rs", text)];
            let base = repository.commit(&[], "base", &[]).unwrap();
            let text = "fn f() {}\nfn g() { f(); }\n";
            let head = repository.commit(&[&base], "head", &file(text)).unwrap();
            let more = file("fn f() {}\nfn g() { f(); }\nfn h() {}\n");
            let next = repository.commit(&[&head], "next", &more).unwrap();
            let other = file("fn f() {}\nfn g() { f(); f(); }\n");
            let beside = repository.commit(&[&base], "beside", &other).unwrap();
            let service = Service::new(DataFolder::at(&folder).unwrap(), || ());
            service.open_repository(repository.folder()).unwrap();
            service.open_pull_request(&head).unwrap();
            Self {
                service,
                next,
                beside,
                folder,
                _repository: repository,
            }
        }

        fn explain(&self, before: &dyn Fn(Before)) -> Result<Explanation, ExplainError> {
            let id = self.service.pull_request().unwrap().id().clone();
            let f = FunctionId {
                path: RepoPath::new("a.rs").unwrap(),
                name: QualifiedName::new("f").unwrap(),
            };
            let route = vec![FunctionDraft {
                path: "a.rs".to_owned(),
                name: "g".to_owned(),
            }];
            let draft = ExplanationDraft {
                route,
                ..ExplanationDraft::default()
            };
            self.service.explain_with(&id, &f, draft, "Claude", before)
        }
    }

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    #[test]
    fn given_another_pull_request_that_was_opened_meanwhile_then_it_is_refused_and_not_in_that() {
        let world = World::new("orrery-explain-other");
        let first = world.service.pull_request().unwrap().id().head.clone();
        for other in [&world.next, &world.beside] {
            let open = |before| {
                if before == Before::Storing {
                    world.service.open_pull_request(other).unwrap();
                }
            };
            assert_eq!(world.explain(&open), Err(ExplainError::NotOpen));
            let state = world.service.pull_request().unwrap();
            assert_eq!(state.id().head, *other);
            assert!(state.explanations.is_empty());
            // Nor is it stored for the first one.
            let state = world.service.open_pull_request(&first).unwrap();
            assert!(state.explanations.is_empty());
        }
    }

    /// Whoever holds the lock keeps your marks waiting. That it is free while the Function itself is
    /// read is in `inside/steps.rs`.
    #[test]
    fn nothing_is_locked_while_a_file_of_the_route_is_read() {
        let world = World::new("orrery-explain-lock");
        let seen = RefCell::new(vec![]);
        let look = |before| {
            let free = world.service.0.turn.try_lock().is_ok();
            seen.borrow_mut().push((before, free));
        };
        world.explain(&look).unwrap();
        let free = [(Before::Reading, true), (Before::Storing, true)];
        assert_eq!(seen.into_inner(), free);
    }

    #[test]
    fn what_was_marked_meanwhile_stays() {
        let world = World::new("orrery-explain-mark");
        let mark = |before| {
            if before == Before::Reading {
                return;
            }
            let id = world.service.pull_request().unwrap().id().clone();
            let mark = Command::SetUnderstood(StepNumber::FIRST);
            world.service.walk(&id, mark).unwrap();
        };
        world.explain(&mark).unwrap();
        let state = world.service.pull_request().unwrap();
        assert!(state.walkthrough.steps()[0].understood());
        assert_eq!(state.explanations.len(), 1);
    }
}
