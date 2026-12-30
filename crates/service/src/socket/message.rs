use core_rules::model::{FunctionId, PullRequestId, QualifiedName, RepoPath};
use core_rules::steps::StepNumber;
use core_rules::walk::{AnnotationDraft, ExplanationDraft, FunctionDraft, InputDraft, StepDraft};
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
        /// Which one, by what it is called in the head, or in the base if the head lacks it. None
        /// for the one whose map is open in the window (D-211).
        // Named, so that serde refuses one that is missing and doesn't read it as none.
        #[serde(deserialize_with = "Option::deserialize")]
        function: Option<NamedFunction>,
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
    /// Explains the steps of a Function, in place of what was said about them before.
    ExplainFunction {
        /// The Pull request that is meant (D-53).
        #[serde(with = "wire::Id")]
        pull_request: PullRequestId,
        /// The Function, as in `function_steps`.
        function: NamedFunction,
        /// What to say about some steps. Each of the three lists can be empty, but it has to be
        /// there.
        steps: Vec<NewStepLine>,
        /// What some inputs are.
        inputs: Vec<NewInputLine>,
        /// How a call gets to the Function: from where it enters to the last before this one.
        route: Vec<AnyFunction>,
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

/// A line about a step of a Function. As with a [`NewAnnotation`] the values are taken as they come,
/// and the command names the first that is wrong (D-201).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewStepLine {
    /// The number of the step in `function_steps`.
    pub number: u32,
    /// Its name as it is there.
    pub name: String,
    /// What the step does, or the question that a decision asks.
    pub line: String,
    /// What it means for who called that the call ends there.
    // Named, so that serde refuses one that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub ends: Option<String>,
    /// What its value is.
    #[serde(deserialize_with = "Option::deserialize")]
    pub holds: Option<String>,
    /// The Function that it calls, where Orrery doesn't know it.
    #[serde(deserialize_with = "Option::deserialize")]
    pub calls: Option<AnyFunction>,
}

/// What an input of a Function is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewInputLine {
    /// The number of the input in `function_steps`.
    pub number: u32,
    /// Its name as it is there.
    pub name: String,
    /// What it is.
    pub holds: String,
}

/// A path and a name that may be no Function's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnyFunction {
    /// The File it is in.
    pub path: String,
    /// Its name in that File.
    pub name: String,
}

impl From<AnyFunction> for FunctionDraft {
    fn from(AnyFunction { path, name }: AnyFunction) -> Self {
        Self { path, name }
    }
}

impl From<NewStepLine> for StepDraft {
    fn from(new: NewStepLine) -> Self {
        let NewStepLine {
            number,
            name,
            line,
            ends,
            holds,
            calls,
        } = new;
        Self {
            number,
            name,
            line,
            ends,
            holds,
            calls: calls.map(Into::into),
        }
    }
}

impl From<NewInputLine> for InputDraft {
    fn from(
        NewInputLine {
            number,
            name,
            holds,
        }: NewInputLine,
    ) -> Self {
        Self {
            number,
            name,
            holds,
        }
    }
}

/// The three lists of an explanation as the Core takes them.
pub(super) fn explanation(
    steps: Vec<NewStepLine>,
    inputs: Vec<NewInputLine>,
    route: Vec<AnyFunction>,
) -> ExplanationDraft {
    ExplanationDraft {
        steps: steps.into_iter().map(Into::into).collect(),
        inputs: inputs.into_iter().map(Into::into).collect(),
        route: route.into_iter().map(Into::into).collect(),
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
