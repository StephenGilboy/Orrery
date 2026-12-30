use serde::{Deserialize, Serialize};

use super::look::OnlyForm;
use super::{
    ExplanationDraft, ExplanationError, FunctionDraft, FunctionExplanation, InputDraft, StepDraft,
};
use crate::model::Side;
use crate::walk::NarratorName;

/// The JSON of an explanation in the state file. It is stored and never rebuilt (D-201).
#[derive(Serialize, Deserialize)]
pub(super) struct StoredExplanation {
    function: FunctionDraft,
    side: Side,
    steps: Vec<StepDraft>,
    inputs: Vec<InputDraft>,
    route: Vec<FunctionDraft>,
    // Named, so that serde refuses a name that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    by: Option<NarratorName>,
    generated: bool,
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
            route: stored.route,
        };
        let function = stored.function.id();
        let function = function.ok_or(ExplanationError::NotAFunction)?;
        Self::written(draft, function, stored.side, stored.by, &mut OnlyForm)
    }
}

impl From<FunctionExplanation> for StoredExplanation {
    fn from(explanation: FunctionExplanation) -> Self {
        Self {
            function: explanation.function.into(),
            side: explanation.side,
            steps: explanation.steps.into_iter().map(Into::into).collect(),
            inputs: explanation.inputs.into_iter().map(Into::into).collect(),
            route: explanation.route.into_iter().map(Into::into).collect(),
            by: explanation.by,
            generated: true,
        }
    }
}
