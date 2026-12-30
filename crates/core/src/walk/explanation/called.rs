use super::FunctionExplanation;
use crate::inside::{Called, ComparedStep};
use crate::model::{FunctionId, QualifiedName, RepoPath, Side};

/// The Function that a step calls, by what it is called in the same Commit as the step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalledFunction<'a> {
    /// The File it is in.
    pub path: &'a RepoPath,
    /// Its name in that File.
    pub name: &'a QualifiedName,
    /// Who says so.
    pub by: ToldBy,
}

/// Who says which Function a step calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToldBy {
    /// The code says it for certain (D-198).
    Orrery,
    /// The Narrator, who can be wrong.
    Narrator,
}

/// Which Function a step calls in this Commit, if anybody says so. `of` is the Function that the
/// step is in, as this Commit has it, and `said` an explanation that fits it.
///
/// Orrery's own answer goes before the Narrator's (D-201), and what the Narrator says is for the
/// explained version alone. None too for a call of what is in the Function itself, and for a step
/// that this Commit lacks.
pub fn called_function<'a>(
    step: &'a ComparedStep,
    side: Side,
    of: &'a FunctionId,
    said: Option<&'a FunctionExplanation>,
) -> Option<CalledFunction<'a>> {
    let own = step.step.sides().on(side)?;
    let (path, name, by) = match &own.called {
        Some(Called::InFunction) => return None,
        Some(Called::InFile(name)) => (&of.path, name, ToldBy::Orrery),
        Some(Called::Imported | Called::NotKnown) | None => {
            let said = said.filter(|said| said.side() == side)?;
            let mut steps = said.steps().iter();
            let step = steps.find(|step| step.number() == own.number)?;
            let FunctionId { path, name } = step.calls()?;
            (path, name, ToldBy::Narrator)
        }
    };
    Some(CalledFunction { path, name, by })
}
