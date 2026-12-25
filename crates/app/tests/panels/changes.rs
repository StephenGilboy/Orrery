//! What the service would answer about a Pull request that is open.

use std::collections::BTreeSet;
use std::sync::Arc;

use core_rules::change::lines::{Extent, changes_in, diff_lines, why_no_hunks};
use core_rules::steps::StepNumber;
use core_rules::walk::{Command, EventTime};
use service::api::PullRequestState;
use service::api::queries::{FileDiff, FileLines, StepDiff};

use super::answers::{Making, path};

impl Making {
    /// What the service reads for a Step of this, with nothing hidden and three lines around
    /// each change.
    pub fn diff(&self, step: u32) -> StepDiff {
        let state = self.state();
        let steps = state.opened.steps.as_slice();
        let step = &steps[step as usize - 1];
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
                    let hidden = BTreeSet::new();
                    let (base, head) = (base.as_bytes(), head.as_bytes());
                    let runs = diff_lines(file, base, head, &hidden, Extent::Context);
                    FileLines::Runs(runs.unwrap())
                }
            };
            FileDiff {
                path: change.path().clone(),
                status: change.status().clone(),
                changes: changes_in(file),
                lines,
            }
        });
        StepDiff {
            pull_request: state.id().clone(),
            step: step.number(),
            files: files.collect(),
        }
    }
}

/// The state after this command.
pub fn after(state: &PullRequestState, command: Command) -> PullRequestState {
    let walk = &state.walkthrough;
    let event = walk.command(command, EventTime::from_millis(0)).unwrap();
    PullRequestState {
        opened: Arc::clone(&state.opened),
        walkthrough: walk.with(&event),
    }
}

pub fn step(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}
