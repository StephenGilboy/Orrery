use super::order::in_order;
use super::{Call, CodeText, InnerStep, InsideError, InsideParts, Source, Symbol};
use crate::model::{LineNumber, LineRange};

/// Refuses the first thing that is wrong: in the steps in their order, then in the calls that
/// were left out, and then in what goes in and out.
pub(super) fn check(function: LineRange, parts: &InsideParts) -> Result<(), InsideError> {
    for (step, expected) in in_order(&parts.steps).zip(1..) {
        check_step(step, expected, parts.takes.len())?;
    }
    check_calls(&parts.left_out)?;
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
    check_calls(&step.calls)?;
    let is_above = |source: &Source| match source {
        Source::Input(input) => input.get() as usize <= inputs,
        Source::Step(other) => *other < step.number,
    };
    match step.uses.iter().find(|source| !is_above(source)) {
        Some(source) => Err(InsideError::UsesWhatIsNotAbove {
            line,
            used: *source,
        }),
        None => Ok(()),
    }
}

fn check_calls(calls: &[Call]) -> Result<(), InsideError> {
    calls
        .iter()
        .try_for_each(|call| refuse_empty(call.place.line, [&call.name]))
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
