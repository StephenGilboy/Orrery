//! What the diagnostics panel shows.

use std::path::{Path, PathBuf};

use core_rules::model::{DiffGaps, Problem, PullRequestId};

use crate::api::Service;
use crate::open::{OpenRun, OpenedPullRequest};

/// What the last opening that succeeded took, and what it found wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastRun {
    /// Which Pull request it opened. It may not be open any more.
    pub pull_request: PullRequestId,
    /// The real path of the checkout it was in, if that isn't the one that is open now.
    pub elsewhere: Option<PathBuf>,
    /// How long each stage took and what it counted, as the log has it.
    pub run: OpenRun,
    /// The problems that are in the summary of that Pull request.
    pub problems: Vec<Problem>,
    /// What may be missing from its Diff.
    pub gaps: DiffGaps,
}

impl LastRun {
    pub(in crate::api) fn of(opened: &OpenedPullRequest, checkout: &Path) -> Self {
        Self {
            pull_request: opened.summary.id.clone(),
            // Whether that is the open one is known when it is asked for.
            elsewhere: Some(checkout.to_owned()),
            run: opened.run,
            problems: opened.summary.problems.clone(),
            gaps: opened.summary.gaps,
        }
    }
}

impl Service {
    /// The run of the last opening that succeeded, also once another Repository is open. None
    /// if there was none since Orrery started.
    pub fn last_run(&self) -> Option<LastRun> {
        let (last, open) = {
            let shown = self.shown();
            let open = shown.repository.as_ref().map(|open| open.checkout.clone());
            (shown.last_run.clone()?, open)
        };
        let mut last = (*last).clone();
        last.elsewhere = last.elsewhere.filter(|it| Some(it) != open.as_ref());
        Some(last)
    }
}
