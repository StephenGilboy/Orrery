use core_rules::model::{PullRequestId, QualifiedName, RepoPath};
use core_rules::steps::StepNumber;
use serde::{Deserialize, Serialize};

use super::wire;
use crate::api::queries::Side;

/// All that the Narrator can ask. A message with any other name or field is refused.
///
/// None marks a Step Understood or opens anything, and none is to be added: your marks are worth
/// something because only the window can set them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "message", rename_all = "snake_case", deny_unknown_fields)]
pub enum Message {
    /// What the open Pull request is.
    PullRequest {},
    /// Its Steps, with their Files.
    Steps {},
    /// One Step, with its diff.
    Step {
        /// Which one.
        #[serde(with = "wire::step_number")]
        step: StepNumber,
    },
    /// The text of a Function, whether it changed or not.
    FunctionSource {
        /// From which of the two Commits.
        #[serde(with = "wire::SideName")]
        side: Side,
        /// The File it is in.
        path: RepoPath,
        /// Its name in that File.
        name: QualifiedName,
    },
    /// Explains a Step, in place of what was said about it before.
    SetNarration {
        /// The Pull request that is meant (D-53).
        #[serde(with = "wire::Id")]
        pull_request: PullRequestId,
        /// The Step.
        #[serde(with = "wire::step_number")]
        step: StepNumber,
        /// What to say.
        text: String,
        /// What the writer calls itself.
        by: String,
    },
    /// Puts the Marker on a Step.
    MoveMarker {
        /// The Pull request that is meant (D-53).
        #[serde(with = "wire::Id")]
        pull_request: PullRequestId,
        /// The Step.
        #[serde(with = "wire::step_number")]
        step: StepNumber,
    },
}
