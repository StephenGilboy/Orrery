//! What the service would answer about a Pull request that is open.

use std::sync::Arc;

use app::panels::{AskedLines, DiffAsk};
use core_rules::change::lines::{
    Extent, changes_in, diff_lines, diff_lines_by_change, why_no_hunks,
};
use core_rules::steps::StepNumber;
use core_rules::walk::{Command, EventTime};
use service::api::queries::{FileDiff, FileLines, LinesPlace, StepDiff};
use service::api::{PullRequestId, PullRequestState};

use super::answers::{Making, path};

impl Making {
    /// What the service reads for a Step of this, with the lines of each change by themselves.
    pub fn diff(&self, number: u32) -> StepDiff {
        self.answer(&wanted(self.state().id(), number))
    }

    /// What the service reads when this is asked for.
    pub fn answer(&self, wanted: &DiffAsk) -> StepDiff {
        let state = self.state();
        assert_eq!(state.id(), &wanted.of);
        let steps = state.opened.steps.as_slice();
        let step = &steps[wanted.step.get() as usize - 1];
        let (AskedLines::ByChange { annotated } | AskedLines::WholeFile { annotated, .. }) =
            &wanted.lines;
        let mut places: Vec<_> = annotated
            .iter()
            .map(|lines| LinesPlace {
                file: lines.file_in(step.files()),
                change: None,
            })
            .collect();
        let files = step.files().iter().map(|file| {
            let change = file.change();
            let made = self
                .files
                .iter()
                .find(|made| path(&made.path) == *change.path());
            let lines = match why_no_hunks(change) {
                Some(reason) => FileLines::NoHunks(reason),
                None => {
                    let text = |without| {
                        let lines = made.unwrap().side(without).into_iter();
                        lines.map(|line| format!("{line}\n")).collect::<String>()
                    };
                    let (base, head) = (text('+'), text('-'));
                    let (base, head) = (base.as_bytes(), head.as_bytes());
                    let by = diff_lines_by_change(file, base, head, annotated).unwrap();
                    for (place, under) in places.iter_mut().zip(by.under) {
                        place.change = place.change.take().or(under);
                    }
                    let runs = match &wanted.lines {
                        AskedLines::ByChange { .. } => Ok(by.runs),
                        AskedLines::WholeFile { folded, .. } => {
                            let changes = changes_in(file).into_iter().map(|change| change.id);
                            let own = changes.filter(|id| folded.contains(id)).collect();
                            diff_lines(file, base, head, &own, Extent::WholeFile)
                        }
                    };
                    FileLines::Runs(runs.unwrap())
                }
            };
            FileDiff {
                path: change.path().clone(),
                status: change.status().clone(),
                changes: changes_in(file),
                is_read_in_full: !made.is_some_and(|made| made.is_in_part),
                lines,
            }
        });
        let files = files.collect();
        StepDiff {
            pull_request: state.id().clone(),
            step: step.number(),
            files,
            annotated: places,
        }
    }
}

/// What is asked for when a Step is shown first.
pub fn wanted(of: &PullRequestId, number: u32) -> DiffAsk {
    DiffAsk {
        of: of.clone(),
        step: step(number),
        lines: AskedLines::ByChange { annotated: vec![] },
    }
}

/// The state after this command.
pub fn after(state: &PullRequestState, command: Command) -> PullRequestState {
    let walk = &state.walkthrough;
    let event = walk.command(command, EventTime::from_millis(0)).unwrap();
    PullRequestState {
        opened: Arc::clone(&state.opened),
        walkthrough: walk.with(&event),
        explanations: Arc::clone(&state.explanations),
    }
}

pub fn step(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}
