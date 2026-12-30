//! The state file, once a Pull request is opened.

use core_rules::walk::{EventTime, OpenedSteps, Walkthrough};
use store::state::{KeptExplanations, Opened, State, StateError};

use crate::api::OpenRepository;
use crate::open::{OpenWarning, OpenedPullRequest};

/// What is known of a Pull request from before.
pub(super) struct Resumed {
    pub(super) walkthrough: Walkthrough,
    pub(super) explanations: KeptExplanations,
}

/// Where you left this Pull request, and the state file for what comes next. An Opened event is
/// stored if its Steps are not the same as then.
///
/// The opening had a handle of its own on the state file, and can have set the file aside
/// (FU-0054), so it is opened anew. If it can't be used that is one more warning, and what is
/// known of the Walkthrough comes back.
///
/// If only the Opened event can't be stored, the file isn't used either. A mark that is stored
/// without it counts for nothing after a restart.
pub(super) fn resume(
    repository: &OpenRepository,
    opened: &mut OpenedPullRequest,
    at: EventTime,
) -> (Resumed, Result<State, StateError>) {
    let (resumed, state) = match State::open(&repository.data, &repository.checkout) {
        Ok(Opened { state, set_aside }) => {
            for warning in set_aside.into_iter().map(OpenWarning::StateSetAside) {
                if !opened.warnings.contains(&warning) {
                    opened.warnings.push(warning);
                }
            }
            read(state, opened, at)
        }
        Err(error) => (new(opened, at), Err(error)),
    };
    if let Err(error) = &state {
        let reason = error.to_string();
        log::warn!(reason:?; "the marks of a Pull request can't be kept");
        let told = |warning: &OpenWarning| matches!(warning, OpenWarning::StateUnusable(_));
        if !opened.warnings.iter().any(told) {
            let warning = OpenWarning::StateUnusable(error.clone());
            opened.warnings.push(warning);
        }
    }
    (resumed, state)
}

fn read(
    mut state: State,
    opened: &mut OpenedPullRequest,
    at: EventTime,
) -> (Resumed, Result<State, StateError>) {
    let id = &opened.summary.id;
    let read = state.events(id);
    let read = read.and_then(|stored| Ok((stored, state.explanations(id)?)));
    let (stored, explanations) = match read {
        Ok(read) => read,
        Err(error) => return (new(opened, at), Err(error)),
    };
    let steps = OpenedSteps::from(&opened.steps);
    let (walkthrough, event) = Walkthrough::open(&stored.events, &steps, at);
    let kept = event.map_or(Ok(()), |event| state.add(id, [&event]));
    let (opened_events, others) = (stored.unreadable_opened, stored.unreadable_others);
    if opened_events + others > 0 {
        opened.warnings.push(OpenWarning::EventsUnreadable {
            opened: opened_events,
            others,
        });
    }
    let resumed = Resumed {
        walkthrough,
        explanations,
    };
    (resumed, kept.map(|()| state))
}

/// As it is when it was never opened before.
fn new(opened: &OpenedPullRequest, at: EventTime) -> Resumed {
    let (walkthrough, _) = Walkthrough::open([], &OpenedSteps::from(&opened.steps), at);
    Resumed {
        walkthrough,
        explanations: KeptExplanations::new(),
    }
}

/// What happens between the opening of the file and the first use of it.
#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    use core_rules::steps::StepNumber;
    use core_rules::walk::{Event, EventKind, FunctionExplanation};
    use git::fixtures::FixtureFile;
    use rusqlite::Connection;
    use store::state::KeptExplanation;

    use super::*;
    use crate::fixtures::{PullRequestFixture, files_of_head};
    use crate::open::open_pull_request;

    const AT: EventTime = EventTime::from_millis(1);

    struct World {
        /// Of the test's own, and removed with it.
        data: PathBuf,
        opened: OpenedPullRequest,
    }

    impl World {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let data = loop {
                let name = format!("orrery-resume{}", NEXT.fetch_add(1, Ordering::Relaxed));
                let path = std::env::temp_dir().join(name);
                match fs::create_dir(&path) {
                    // An earlier run that was stopped, or another one now, may have this one.
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    made => {
                        made.unwrap();
                        break path;
                    }
                }
            };
            let fixture = PullRequestFixture::new().unwrap();
            let checkout = fixture.repository.folder();
            let opened = open_pull_request(checkout, &fixture.head, &data).unwrap();
            Self { data, opened }
        }

        fn file(&self) -> PathBuf {
            self.data.join("state.sqlite")
        }

        fn open(&self) -> State {
            let opened = State::open(&self.data, "the checkout".as_ref()).unwrap();
            opened.state
        }

        fn stored(&self) -> Vec<Event> {
            self.open().events(&self.opened.summary.id).unwrap().events
        }
    }

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.data);
        }
    }

    /// Somebody else reads for more than five seconds, which is as long as a write waits. Later
    /// writes would work, but marks without this event would be gone after a restart.
    #[test]
    fn given_an_opened_event_that_cant_be_stored_then_the_marks_are_there_and_the_file_isnt_used() {
        let mut world = World::new();
        let mut other = world.opened.clone();
        let (state, id) = (world.open(), world.opened.summary.id.clone());
        let (_, state) = read(state, &mut other, AT);
        let key = world.opened.steps.as_slice()[0].key().clone();
        let mark = Event {
            at: AT,
            kind: EventKind::UnderstoodSet(key),
        };
        let mut state = state.unwrap();
        state.add(&id, [&mark]).unwrap();
        let said = r#"{"function": {"path": "a.rs", "name": "f"}, "side": "head", "steps": [],
            "inputs": [{"number": 1, "name": "a", "holds": "A book."}], "route": [],
            "by": null, "generated": true}"#;
        let said: FunctionExplanation = serde_json::from_str(said).unwrap();
        state.keep_explanation(&id, &said).unwrap();
        drop(state);
        // This one has a note too, so its last Step isn't the one that is stored.
        let mut fixture = PullRequestFixture::new().unwrap();
        let note = FixtureFile::file("note.md", "one\n");
        let files = [files_of_head(), vec![note]].concat();
        let base = [&fixture.base];
        let head = fixture.repository.commit(&base, "a note", &files).unwrap();
        let checkout = fixture.repository.folder();
        let paper = open_pull_request(checkout, &head, &world.data).unwrap();
        world.opened.steps = paper.steps;

        let before = world.stored();
        let state = world.open();
        let reader = Connection::open(world.file()).unwrap();
        reader.execute_batch("BEGIN; SELECT * FROM events").unwrap();
        let (resumed, state) = read(state, &mut world.opened, AT);
        let walkthrough = resumed.walkthrough;
        assert_eq!(walkthrough.steps().len(), 3);
        assert!(walkthrough.steps()[0].understood());
        assert_eq!(walkthrough.progress().understood, 1);
        let whole = KeptExplanation::Whole(Arc::new(said));
        assert_eq!(
            resumed.explanations.into_values().collect::<Vec<_>>(),
            [whole]
        );
        assert!(matches!(state, Err(StateError::Unavailable { .. })));
        drop(reader);
        assert_eq!(world.stored(), before);
    }

    #[test]
    fn given_a_file_that_is_gone_before_it_is_read_then_it_is_a_new_walkthrough_with_the_error() {
        let mut world = World::new();
        let state = world.open();
        fs::remove_file(world.file()).unwrap();
        let (resumed, state) = read(state, &mut world.opened, AT);
        let walkthrough = resumed.walkthrough;
        assert_eq!(walkthrough.steps().len(), 3);
        assert_eq!(walkthrough.marker(), StepNumber::FIRST);
        assert!(matches!(state, Err(StateError::Unavailable { .. })));
        assert_eq!(world.stored(), []);
    }

    /// Those of another file could be there, and `none` would be a wrong answer.
    #[test]
    fn given_events_that_can_be_read_and_explanations_that_cannot_then_the_file_is_not_used() {
        let mut world = World::new();
        let state = world.open();
        let other = Connection::open(world.file()).unwrap();
        other.execute_batch("DROP TABLE explanations").unwrap();
        assert!(state.events(&world.opened.summary.id).is_ok());
        let (resumed, state) = read(state, &mut world.opened, AT);
        assert!(matches!(state, Err(StateError::Unavailable { .. })));
        assert_eq!(resumed.walkthrough.marker(), StepNumber::FIRST);
        assert!(resumed.explanations.is_empty());
    }
}
