//! The map, and which Step each File on it is in.

use std::collections::BTreeMap;

use core_rules::map::{BlockId, Scene};
use core_rules::model::PullRequestId;
use core_rules::steps::StepNumber;

use crate::api::Service;

/// The map of a Pull request.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// What is drawn.
    pub scene: Scene,
    /// The number of the Step that holds it, for each Files Block.
    pub step_of: BTreeMap<BlockId, StepNumber>,
}

impl Service {
    /// The map of the open Pull request. None if none is open.
    pub fn scene(&self) -> Option<SceneAnswer> {
        let state = self.pull_request()?;
        let steps = state.opened.steps.as_slice().iter();
        let step_of = steps.flat_map(|step| {
            let files = step.files().iter();
            files.map(|file| (BlockId::file(file.change().path()), step.number()))
        });
        Some(SceneAnswer {
            pull_request: state.id().clone(),
            scene: state.opened.scene.clone(),
            step_of: step_of.collect(),
        })
    }
}
