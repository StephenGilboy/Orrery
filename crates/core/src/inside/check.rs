use std::collections::BTreeSet;

use super::order::in_order;
use super::{
    Call, Called, CodeText, InnerStep, Inside, InsideError, InsideParts, Place, Source, Symbol,
};
use crate::model::{LineNumber, LineRange};

/// Refuses the first thing that is wrong: in the steps in their order, then in the calls that
/// were left out, and then in what goes in and out.
pub(super) fn check(function: LineRange, parts: &InsideParts) -> Result<(), InsideError> {
    let mut calls = BTreeSet::new();
    let mut uses = 0;
    for ((level, step), expected) in in_order(&parts.steps).zip(1..) {
        if expected as usize > Inside::MOST_STEPS {
            return Err(InsideError::TooManySteps);
        }
        if level > Inside::DEEPEST {
            let line = step.lines.first();
            return Err(InsideError::TooDeep { line });
        }
        uses += step.uses.len();
        if uses > Inside::MOST_USES {
            return Err(InsideError::TooMuchUsed);
        }
        check_step(step, expected, parts.takes.len())?;
        refuse_outside(function, step.lines)?;
        check_calls(function, &step.calls, &mut calls)?;
    }
    check_calls(function, &parts.left_out, &mut calls)?;
    let inputs = parts.takes.iter();
    let texts = inputs.flat_map(|input| [Some(&input.name), input.written_type.as_ref()]);
    refuse_empty(function.first(), texts.flatten().chain(&parts.gives))
}

fn check_step(step: &InnerStep, expected: u32, inputs: usize) -> Result<(), InsideError> {
    let line = step.lines.first();
    if step.number.get() != expected {
        return Err(InsideError::NumberOutOfOrder {
            line,
            number: step.number,
            expected,
        });
    }
    let answers = step.ways.iter().map(|way| &way.answer);
    refuse_empty(
        line,
        [&step.name]
            .into_iter()
            .chain(&step.bound_to)
            .chain(answers),
    )?;
    match (step.symbol, step.ways.is_empty()) {
        (Symbol::Diamond, true) => return Err(InsideError::DiamondWithoutWays { line }),
        (Symbol::Diamond, false) | (_, true) => {}
        (_, false) => return Err(InsideError::WaysWithoutDiamond { line }),
    }
    let is_above = |source: &Source| match source {
        Source::Input(input) => input.get() as usize <= inputs,
        Source::Step(other) => *other < step.number,
    };
    if let Some(&used) = step.uses.iter().find(|source| !is_above(source)) {
        return Err(InsideError::UsesWhatIsNotAbove { line, used });
    }
    if let Some(&used) = step.only_in_closures.difference(&step.uses).next() {
        return Err(InsideError::NotUsedInAClosure { line, used });
    }
    match can_have(step) {
        true => Ok(()),
        false => Err(InsideError::WrongAboutCalls { line }),
    }
}

/// Whether what the step says of where its calls lead fits it. It may always say nothing.
fn can_have(step: &InnerStep) -> bool {
    let Some(called) = &step.called else {
        return true;
    };
    let is_known = |called: &Called| *called != Called::NotKnown;
    let fits = match &step.calls[..] {
        [] => false,
        [call] => !is_known(called) || !is_known(&call.called) || *called == call.called,
        _ => !is_known(called),
    };
    fits && step.symbol == Symbol::Cube
}

/// `seen` has the places of the calls so far.
fn check_calls(
    function: LineRange,
    calls: &[Call],
    seen: &mut BTreeSet<Place>,
) -> Result<(), InsideError> {
    for Call { place, name, .. } in calls {
        refuse_empty(place.line, [name])?;
        if !function.contains(place.line) {
            return Err(InsideError::OutsideFunction { line: place.line });
        }
        if !seen.insert(*place) {
            return Err(InsideError::CallTwice { place: *place });
        }
    }
    Ok(())
}

fn refuse_outside(function: LineRange, lines: LineRange) -> Result<(), InsideError> {
    if function.contains(lines.first()) && function.contains(lines.last()) {
        return Ok(());
    }
    let line = lines.first();
    Err(InsideError::OutsideFunction { line })
}

fn refuse_empty<'a>(
    line: LineNumber,
    texts: impl IntoIterator<Item = &'a CodeText>,
) -> Result<(), InsideError> {
    if texts.into_iter().any(|text| text.as_str().is_empty()) {
        return Err(InsideError::EmptyText { line });
    }
    Ok(())
}
