use core_rules::model::{FunctionId, PullRequestId, QualifiedName, RepoPath};
use core_rules::steps::StepNumber;
use core_rules::walk::AnnotationDraft;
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
    /// The steps of a Function, as an explanation of them goes by them.
    FunctionSteps {
        /// Which one, by what it is called in the head, or in the base if the head lacks it.
        function: NamedFunction,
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
        /// What to say about a few lines at a time, in the order in which to read it. The list
        /// can be empty, but it has to be there.
        annotations: Vec<NewAnnotation>,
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

/// A Function, by the path of its File and its name there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedFunction {
    /// The File it is in.
    pub path: RepoPath,
    /// Its name in that File.
    pub name: QualifiedName,
}

impl From<NamedFunction> for FunctionId {
    fn from(NamedFunction { path, name }: NamedFunction) -> Self {
        Self { path, name }
    }
}

impl From<&FunctionId> for NamedFunction {
    fn from(FunctionId { path, name }: &FunctionId) -> Self {
        Self {
            path: path.clone(),
            name: name.clone(),
        }
    }
}

/// A few lines of a File of the Step with what to say about them. The values are taken as they come
/// and looked at by the command, so that a refusal can name the first that is wrong (D-159).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewAnnotation {
    /// In which of the two Commits the lines are.
    #[serde(with = "wire::SideName")]
    pub side: Side,
    /// The path of their File there.
    pub path: String,
    /// The number of the first line.
    pub first: u32,
    /// The number of the last line, which can be the first.
    pub last: u32,
    /// The text of a part of the line, if only that is meant.
    // Named, so that serde refuses a part that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub part: Option<String>,
    /// What to say.
    pub words: String,
}

impl From<NewAnnotation> for AnnotationDraft {
    fn from(new: NewAnnotation) -> Self {
        let NewAnnotation {
            side,
            path,
            first,
            last,
            part,
            words,
        } = new;
        Self {
            side,
            path,
            first,
            last,
            part,
            words,
        }
    }
}
