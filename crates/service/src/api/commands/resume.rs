//! The state file, once a Pull request is opened.

use core_rules::walk::{EventTime, OpenedSteps, Walkthrough};
use store::state::{Opened, State, StateError};

use crate::api::OpenRepository;
use crate::open::{OpenWarning, OpenedPullRequest};

/// Where you left this Pull request. An Opened event is stored if its Steps are not the same as
/// then.
///
/// The opening had a handle of its own on the state file, and can have set the file aside
/// (FU-0054), so it is opened anew. If it can't be used that is one more warning, and what is
/// known of the Walkthrough comes back.
pub(super) fn resume(
    repository: &OpenRepository,
    opened: &mut OpenedPullRequest,
    at: EventTime,
) -> Walkthrough {
    let steps = OpenedSteps::from(&opened.steps);
    let (walkthrough, fault) = match State::open(&repository.data, &repository.checkout) {
        Ok(Opened { state, set_aside }) => {
            let told = set_aside.into_iter().map(OpenWarning::StateSetAside);
            for warning in told {
                if !opened.warnings.contains(&warning) {
                    opened.warnings.push(warning);
                }
            }
            read(state, opened, &steps, at)
        }
        Err(error) => (new(&steps, at), Some(error)),
    };
    if let Some(error) = fault {
        let reason = error.to_string();
        log::warn!(reason:?; "the marks of a Pull request can't be kept");
        let told = |warning: &OpenWarning| matches!(warning, OpenWarning::StateUnusable(_));
        if !opened.warnings.iter().any(told) {
            opened.warnings.push(OpenWarning::StateUnusable(error));
        }
    }
    walkthrough
}

fn read(
    mut state: State,
    opened: &OpenedPullRequest,
    steps: &OpenedSteps,
    at: EventTime,
) -> (Walkthrough, Option<StateError>) {
    let id = &opened.summary.id;
    let stored = match state.events(id) {
        Ok(stored) => stored,
        Err(error) => return (new(steps, at), Some(error)),
    };
    let (walkthrough, event) = Walkthrough::open(&stored.events, steps, at);
    let kept = event.map_or(Ok(()), |event| state.add(id, [&event]));
    (walkthrough, kept.err())
}

fn new(steps: &OpenedSteps, at: EventTime) -> Walkthrough {
    Walkthrough::open([], steps, at).0
}
