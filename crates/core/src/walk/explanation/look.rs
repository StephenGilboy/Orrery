use super::explained::Version;
use super::word::is_named_in;
use super::{EntryError, ExplanationError, InputExplanation, RouteError, StepExplanation};
use crate::model::FunctionId;

/// The Functions of the version that is explained, for whoever takes an explanation of one.
pub trait Functions {
    /// Why an explanation isn't taken: something is wrong with it, or a text can't be read.
    type Error: From<ExplanationError>;

    /// Whether the version has this Function. The path can be any that a File can have.
    fn has(&self, function: &FunctionId) -> bool;

    /// The text of a Function from its signature to its end, without its doc comment. Only asked
    /// for one that the version has.
    fn text(&self, function: &FunctionId) -> Result<String, Self::Error>;
}

/// Looks at each part of an explanation whose form is right, before the next part is made.
pub(super) trait Look {
    type Error: From<ExplanationError>;

    fn step(&self, step: &StepExplanation) -> Result<(), EntryError>;

    fn input(&self, input: &InputExplanation) -> Result<(), EntryError>;

    /// At the next Function of the route.
    fn next(&mut self, function: &FunctionId) -> Result<Result<(), RouteError>, Self::Error>;

    /// At the explained one, behind a route.
    fn end(&self, function: &FunctionId) -> Result<(), RouteError>;
}

/// For whoever doesn't know the version.
pub(super) struct OnlyForm;

impl Look for OnlyForm {
    type Error = ExplanationError;

    fn step(&self, _: &StepExplanation) -> Result<(), EntryError> {
        Ok(())
    }

    fn input(&self, _: &InputExplanation) -> Result<(), EntryError> {
        Ok(())
    }

    fn next(&mut self, _: &FunctionId) -> Result<Result<(), RouteError>, ExplanationError> {
        Ok(Ok(()))
    }

    fn end(&self, _: &FunctionId) -> Result<(), RouteError> {
        Ok(())
    }
}

/// For whoever does.
pub(super) struct InVersion<'a, F> {
    pub version: Version<'a>,
    pub functions: &'a F,
    /// The texts of the route so far.
    pub texts: Vec<String>,
}

impl<F> InVersion<'_, F> {
    fn is_named(&self, function: &FunctionId) -> Result<(), RouteError> {
        let mut texts = self.texts.iter();
        let is_named = texts.any(|text| is_named_in(text, &function.name));
        is_named.then_some(()).ok_or(RouteError::NotNamed)
    }
}

impl<F: Functions> Look for InVersion<'_, F> {
    type Error = F::Error;

    fn step(&self, step: &StepExplanation) -> Result<(), EntryError> {
        self.version.step(step)?;
        let Some(called) = step.calls() else {
            return Ok(());
        };
        if self.version.knows_call_of(step.number()) {
            return Err(EntryError::CallIsKnown);
        }
        let is_there = self.functions.has(called);
        is_there.then_some(()).ok_or(EntryError::NoSuchFunction)
    }

    fn input(&self, input: &InputExplanation) -> Result<(), EntryError> {
        self.version.input(input)
    }

    fn next(&mut self, function: &FunctionId) -> Result<Result<(), RouteError>, F::Error> {
        if !self.functions.has(function) {
            return Ok(Err(RouteError::NoSuchFunction));
        }
        if !self.texts.is_empty()
            && let Err(why) = self.is_named(function)
        {
            return Ok(Err(why));
        }
        self.texts.push(self.functions.text(function)?);
        Ok(Ok(()))
    }

    fn end(&self, function: &FunctionId) -> Result<(), RouteError> {
        self.is_named(function)
    }
}
