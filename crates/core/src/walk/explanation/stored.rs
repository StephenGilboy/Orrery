use serde::{Deserialize, Serialize};

use super::{ExplanationDraft, ExplanationError, FunctionExplanation, InputDraft, StepDraft};
use crate::model::{FunctionId, QualifiedName, RepoPath, Side};
use crate::walk::NarratorName;

/// The JSON of an explanation in the state file. It is stored and never rebuilt (D-201).
#[derive(Serialize, Deserialize)]
pub(super) struct StoredExplanation {
    function: StoredFunction,
    side: Side,
    steps: Vec<StepDraft>,
    inputs: Vec<InputDraft>,
    // Named, so that serde refuses a name that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    by: Option<NarratorName>,
    generated: bool,
}

/// A Function by names that nobody checked. The errors of a [`FunctionId`] quote them.
#[derive(Serialize, Deserialize)]
struct StoredFunction {
    path: String,
    name: String,
}

impl TryFrom<StoredFunction> for FunctionId {
    type Error = ExplanationError;

    fn try_from(StoredFunction { path, name }: StoredFunction) -> Result<Self, ExplanationError> {
        match (RepoPath::try_from(path), QualifiedName::try_from(name)) {
            (Ok(path), Ok(name)) => Ok(Self { path, name }),
            _ => Err(ExplanationError::NotAFunction),
        }
    }
}

impl TryFrom<StoredExplanation> for FunctionExplanation {
    type Error = ExplanationError;

    /// Refuses all that can be seen without the version. For the rest there is
    /// [`FunctionExplanation::fits`].
    fn try_from(stored: StoredExplanation) -> Result<Self, ExplanationError> {
        if !stored.generated {
            return Err(ExplanationError::NotGenerated);
        }
        let draft = ExplanationDraft {
            steps: stored.steps,
            inputs: stored.inputs,
        };
        let function = stored.function.try_into()?;
        Self::written(draft, function, stored.side, stored.by, |_| Ok(()))
    }
}

impl From<FunctionExplanation> for StoredExplanation {
    fn from(explanation: FunctionExplanation) -> Self {
        let FunctionId { path, name } = explanation.function;
        Self {
            function: StoredFunction {
                path: path.into(),
                name: name.into(),
            },
            side: explanation.side,
            steps: explanation.steps.into_iter().map(Into::into).collect(),
            inputs: explanation.inputs.into_iter().map(Into::into).collect(),
            by: explanation.by,
            generated: true,
        }
    }
}
