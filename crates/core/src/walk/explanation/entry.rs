use serde::{Deserialize, Serialize};

use super::{EntryError, ExplanationText};
use crate::inside::{InnerNumber, InputNumber};
use crate::model::{FunctionId, QualifiedName, RepoPath};
use crate::walk::narration::characters_of;

/// A Function as somebody names it, with nothing checked. It is the JSON of one in a stored
/// explanation too. That of a [`FunctionId`] is the same, but its errors quote what was handed in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionDraft {
    /// The path of its File in the version that is explained.
    pub path: String,
    /// Its name in that File, with what it stands in.
    pub name: String,
}

impl FunctionDraft {
    /// None if no Function can be called that.
    pub(super) fn id(self) -> Option<FunctionId> {
        let (path, name) = (
            RepoPath::try_from(self.path),
            QualifiedName::try_from(self.name),
        );
        Some(FunctionId {
            path: path.ok()?,
            name: name.ok()?,
        })
    }
}

impl From<FunctionId> for FunctionDraft {
    fn from(FunctionId { path, name }: FunctionId) -> Self {
        Self {
            path: path.into(),
            name: name.into(),
        }
    }
}

/// What an explanation says of one step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepExplanation {
    number: InnerNumber,
    name: String,
    line: String,
    ends: Option<String>,
    holds: Option<String>,
    calls: Option<FunctionId>,
}

/// The same as somebody hands it in, with nothing checked. It is its JSON in the state file too,
/// which is stored and never rebuilt (D-201).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepDraft {
    /// The number of the step in the version that is explained.
    pub number: u32,
    /// The name of the step, or its first 100 characters if it is longer. So a slip in the number
    /// is noticed. See [`name_to_repeat`](super::name_to_repeat).
    pub name: String,
    /// What the step does, or the question that a decision asks.
    pub line: String,
    /// For a decision with a way that ends the call: what that means for who called.
    // Named, so that serde refuses one that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub ends: Option<String>,
    /// For a step whose value has a name: what that is.
    #[serde(deserialize_with = "Option::deserialize")]
    pub holds: Option<String>,
    /// For a step that calls something, if Orrery doesn't know where that is: the Function.
    #[serde(deserialize_with = "Option::deserialize")]
    pub calls: Option<FunctionDraft>,
}

/// What an explanation says of one input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputExplanation {
    number: InputNumber,
    name: String,
    holds: String,
}

/// The same as somebody hands it in, and as it is stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputDraft {
    /// The number of the input in the version that is explained.
    pub number: u32,
    /// Its name, as that of a step.
    pub name: String,
    /// What it is.
    pub holds: String,
}

impl StepExplanation {
    /// Looks at all that can be seen without the version.
    pub(super) fn new(draft: StepDraft) -> Result<Self, EntryError> {
        ExplanationText::Line.check(&draft.line)?;
        if let Some(ends) = &draft.ends {
            ExplanationText::Ends.check(ends)?;
        }
        if let Some(holds) = &draft.holds {
            ExplanationText::Holds.check(holds)?;
        }
        let calls = draft
            .calls
            .map(|calls| calls.id().ok_or(EntryError::NotAFunction));
        let calls = calls.transpose()?;
        Ok(Self {
            number: InnerNumber::new(draft.number).ok_or(EntryError::NoSuchNumber)?,
            name: draft.name,
            line: draft.line,
            ends: draft.ends,
            holds: draft.holds,
            calls,
        })
    }

    /// The number of the step in the version that is explained.
    pub fn number(&self) -> InnerNumber {
        self.number
    }

    /// The name that was given for the step.
    pub(super) fn name(&self) -> &str {
        &self.name
    }

    /// What the step does, or the question that a decision asks.
    pub fn line(&self) -> &str {
        &self.line
    }

    /// What it means for who called if the call ends here.
    pub fn ends(&self) -> Option<&str> {
        self.ends.as_deref()
    }

    /// What the value of the step is.
    pub fn holds(&self) -> Option<&str> {
        self.holds.as_deref()
    }

    /// The Function that the step calls. It is there, but only the writer says that this is the
    /// one. Where Orrery knows it by now, its own answer goes first (D-201).
    pub fn calls(&self) -> Option<&FunctionId> {
        self.calls.as_ref()
    }
}

impl From<StepExplanation> for StepDraft {
    fn from(step: StepExplanation) -> Self {
        Self {
            number: step.number.get(),
            name: step.name,
            line: step.line,
            ends: step.ends,
            holds: step.holds,
            calls: step.calls.map(Into::into),
        }
    }
}

impl InputExplanation {
    /// Looks at all that can be seen without the version.
    pub(super) fn new(draft: InputDraft) -> Result<Self, EntryError> {
        ExplanationText::Holds.check(&draft.holds)?;
        Ok(Self {
            number: InputNumber::new(draft.number).ok_or(EntryError::NoSuchNumber)?,
            name: draft.name,
            holds: draft.holds,
        })
    }

    /// The number of the input in the version that is explained, in the order of the code.
    pub fn number(&self) -> InputNumber {
        self.number
    }

    /// The name that was given for the input.
    pub(super) fn name(&self) -> &str {
        &self.name
    }

    /// What it is.
    pub fn holds(&self) -> &str {
        &self.holds
    }
}

impl From<InputExplanation> for InputDraft {
    fn from(input: InputExplanation) -> Self {
        Self {
            number: input.number.get(),
            name: input.name,
            holds: input.holds,
        }
    }
}

impl ExplanationText {
    /// Refuses one of nothing but white space and control characters, and one over the limit.
    fn check(self, text: &str) -> Result<(), EntryError> {
        let characters = characters_of(text).ok_or(EntryError::Empty { text: self })?;
        if characters > self.limit() {
            let text = self;
            return Err(EntryError::TooLong { text, characters });
        }
        Ok(())
    }
}
