//! What the diagnostics panel shows.

use core_rules::model::{Problem, PullRequestId};

use crate::api::Service;
use crate::open::{OpenRun, OpenedPullRequest};

/// What the last opening that succeeded took, and what it found wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastRun {
    /// Which Pull request it opened. It may not be open any more.
    pub pull_request: PullRequestId,
    /// How long each stage took and what it counted, as the log has it.
    pub run: OpenRun,
    /// The problems that are in the summary of that Pull request.
    pub problems: Vec<Problem>,
}

impl LastRun {
    pub(in crate::api) fn of(opened: &OpenedPullRequest) -> Self {
        Self {
            pull_request: opened.summary.id.clone(),
            run: opened.run,
            problems: opened.summary.problems.clone(),
        }
    }
}

impl Service {
    /// The run of the last opening that succeeded, also once another Repository is open. None
    /// if there was none since Orrery started.
    pub fn last_run(&self) -> Option<LastRun> {
        let last = self.shown().last_run.clone();
        last.map(|last| (*last).clone())
    }
}
