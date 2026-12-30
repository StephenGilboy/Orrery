//! Whether an answer or a refusal is one that Orrery can have given. Something else may listen at
//! its socket, and what that says must not pass for Orrery's (D-162).

use std::collections::BTreeSet;

use serde_json::json;
use service::api::inside::{Inside, Leaves};
use service::api::queries::Side;
use service::api::{Annotation, AnnotationDraft, FunctionExplanation, Narration};
use service::socket::{
    AnnotationInStep, Answer, CutText, ExplanationInSteps, ExplanationOrWhy, FunctionSourceAnswer,
    FunctionSteps, FunctionStepsAnswer, InputOfFunction, Message, NamedFunction, PartOfLine,
    Reason, Refusal, SaidOfStep, StepAnswer, StepOfFunction, StepState, StepsOrWhy, UsedByStep,
    WhatItCalls, WhatItDoes, WithinStep,
};

use crate::explaining::wrong;

/// Any that a File can have. The path of an Annotation isn't in an answer, so it isn't looked at.
const SOME_PATH: &str = "file";

/// The most that is listed of one kind (D-210).
const MOST_LISTED: usize = 100;

/// The most characters of a name that Claude has to give back (D-201).
const LONGEST_NAME: usize = 100;

/// The most characters of any other text that is cut (D-210).
const LONGEST_TEXT: usize = 200;

/// The most Functions that an explanation can name: one for each step, and those of a route.
const MOST_NAMED: usize = FunctionExplanation::MOST_STEPS + FunctionExplanation::LONGEST_ROUTE;

/// Whether this can be the answer to that.
pub(crate) fn fits(message: &Message, answer: &Answer) -> bool {
    match (message, answer) {
        (Message::PullRequest {}, Answer::PullRequest(_))
        | (Message::Steps {}, Answer::Steps(_)) => true,
        (Message::Step { .. }, Answer::Step(answer)) => step(answer),
        (Message::FunctionSource { .. }, Answer::FunctionSource(answer)) => source(answer),
        (Message::FunctionSteps { function }, Answer::FunctionSteps(answer)) => {
            function
                .as_ref()
                .is_none_or(|asked| *asked == answer.function)
                && inside(answer)
        }
        (Message::SetNarration { .. } | Message::MoveMarker { .. }, Answer::Changed(answer)) => {
            count(&answer.step)
        }
        (
            Message::ExplainFunction {
                pull_request,
                steps,
                inputs,
                route,
                ..
            },
            Answer::Explained(answer),
        ) => {
            // All of it is taken or nothing.
            let sent = (steps.len(), inputs.len(), route.len());
            *pull_request == answer.pull_request
                && (answer.steps, answer.inputs, answer.route) == sent
        }
        _ => false,
    }
}

/// Whether that can be refused like this. An Annotation can only be wrong if it was sent, and its
/// number says which it is, from 1.
pub(crate) fn can_refuse(message: &Message, refusal: &Refusal) -> bool {
    let sent = match message {
        Message::SetNarration { annotations, .. } => annotations.len(),
        _ => 0,
    };
    // Only what is wrong with an explanation is ever about a part of it.
    let is_wrong = wrong(message, refusal.reason, refusal.entry).is_some();
    let can_be = match refusal.reason {
        Reason::TooManyAnnotations => sent > Narration::MOST_ANNOTATIONS,
        Reason::AnnotationWords
        | Reason::AnnotationLines
        | Reason::AnnotationNotInStep
        | Reason::AnnotationPart
        | Reason::AnnotationPartNotOnce => refusal
            .annotation
            .is_some_and(|number| (1..=sent).contains(&number)),
        Reason::NoOpenMap => matches!(message, Message::FunctionSteps { function: None }),
        Reason::StillReading => matches!(
            message,
            Message::FunctionSteps { .. } | Message::ExplainFunction { .. }
        ),
        Reason::NoSteps
        | Reason::ExplanationEmpty
        | Reason::TooManySteps
        | Reason::TooManyInputs
        | Reason::RouteTooLong
        | Reason::GivenTwice
        | Reason::ExplanationWords
        | Reason::UnknownNumber
        | Reason::AnotherName
        | Reason::NothingEnds
        | Reason::NothingNamed
        | Reason::CallsNothing
        | Reason::CallIsKnown
        | Reason::NamesNoFunction
        | Reason::RouteThroughItself
        | Reason::NotNamedBefore
        | Reason::TooManyExplanations => is_wrong,
        Reason::NarrationEmpty | Reason::NarrationTooLong => {
            matches!(message, Message::SetNarration { .. })
        }
        Reason::UnknownStep => {
            matches!(
                message,
                Message::Step { .. } | Message::SetNarration { .. } | Message::MoveMarker { .. }
            )
        }
        _ => true,
    };
    can_be && (refusal.entry.is_none() || is_wrong)
}

/// Only a Narration has Annotations, and only so many.
fn count(step: &StepState) -> bool {
    let most = step
        .narration
        .as_ref()
        .map_or(0, |_| Narration::MOST_ANNOTATIONS);
    step.annotations <= most
}

fn step(answer: &StepAnswer) -> bool {
    let files = answer.files.len();
    count(&answer.step)
        && answer.annotations.len() == answer.step.annotations
        && answer.annotations.iter().all(|one| annotation(one, files))
}

/// The words and the lines are held against the Core's own rules.
fn annotation(one: &AnnotationInStep, files: usize) -> bool {
    let draft = AnnotationDraft {
        side: one.side,
        path: SOME_PATH.to_owned(),
        first: one.first.get(),
        last: one.last.get(),
        part: None,
        words: one.words.clone(),
    };
    let has_part = one.file.is_some() && one.first == one.last;
    Annotation::new(draft).is_ok()
        && one.file.is_none_or(|file| file < files)
        && one.part.is_none_or(|part| has_part && characters(part))
}

fn characters(PartOfLine { first, last }: PartOfLine) -> bool {
    first >= 1 && first <= last && last - first < Annotation::PART_LIMIT
}

/// A text with more or fewer lines than it says would get wrong numbers.
fn source(answer: &FunctionSourceAnswer) -> bool {
    let lines = answer.function.lines;
    let says = lines.last().get() - lines.first().get();
    let has = answer.text.split_inclusive('\n').count();
    has.checked_sub(1) == usize::try_from(says).ok()
}

/// Without steps nothing that was said about them can fit.
fn inside(answer: &FunctionStepsAnswer) -> bool {
    match (&answer.inside, &answer.explanation) {
        (StepsOrWhy::NotOpened(_), explanation) => {
            !matches!(explanation, ExplanationOrWhy::Whole(_))
        }
        (StepsOrWhy::Opened(of), ExplanationOrWhy::Whole(said)) => {
            steps(of) && explanation(said, &answer.function, answer.side, of)
        }
        (StepsOrWhy::Opened(of), _) => steps(of),
    }
}

/// The numbers of inputs and steps are their places, so nothing can be missing unseen.
fn steps(of: &FunctionSteps) -> bool {
    let inputs = of.inputs.iter();
    let mut texts = inputs
        .clone()
        .filter_map(|input| input.written_type.as_ref());
    of.steps.len() <= Inside::MOST_STEPS
        && (1..)
            .zip(&of.steps)
            .all(|(at, step)| step.number == at && one_step(step, of))
        && (1..)
            .zip(inputs)
            .all(|(at, input)| input.number == at && name(&input.name))
        && list(of.inputs.len(), of.inputs_left_out)
        && texts.all(text)
        && of.gives.as_ref().is_none_or(text)
}

fn one_step(step: &StepOfFunction, of: &FunctionSteps) -> bool {
    let uses = |used: &UsedByStep| match used {
        UsedByStep::Input(number) => has_input(of, *number),
        UsedByStep::Step(number) => (1..step.number).contains(number),
    };
    // Where a call leads is only said of an action (D-198).
    let calls = match step.calls {
        None | Some(WhatItCalls::NotKnown) => true,
        Some(_) => step.does == WhatItDoes::Action,
    };
    name(&step.name)
        && step.first <= step.last
        && step.bound_to.as_ref().is_none_or(text)
        && step
            .within
            .is_none_or(|within| step.number > within.step && is_there(within, of))
        && step.uses.iter().all(uses)
        && list(step.uses.len(), step.uses_left_out)
        && step.ways.iter().all(|way| text(&way.answer))
        && list(step.ways.len(), step.ways_left_out)
        && step.ways.is_empty() != (step.does == WhatItDoes::Decision)
        && calls
}

/// A way that isn't listed has its number all the same.
fn is_there(WithinStep { step, way }: WithinStep, of: &FunctionSteps) -> bool {
    step_of(of, step).is_some_and(|step| {
        let ways = step.ways.len().saturating_add(step.ways_left_out);
        way.is_none_or(|way| (1..=ways).contains(&way))
    })
}

fn step_of(of: &FunctionSteps, number: u32) -> Option<&StepOfFunction> {
    let at = usize::try_from(number).ok()?.checked_sub(1)?;
    of.steps.get(at)
}

/// Those that aren't listed count too: a step can use one, and it can be explained.
fn has_input(of: &FunctionSteps, number: u32) -> bool {
    let inputs = of.inputs.len().saturating_add(of.inputs_left_out);
    usize::try_from(number).is_ok_and(|number| (1..=inputs).contains(&number))
}

const fn list(listed: usize, left_out: usize) -> bool {
    listed == MOST_LISTED || (listed < MOST_LISTED && left_out == 0)
}

/// White space where it is cut is dropped, so a cut one can be shorter than the longest.
fn name(CutText { text, left_out }: &CutText) -> bool {
    let length = text.chars().count();
    let is_cut = *left_out > 0;
    (1..=LONGEST_NAME).contains(&length)
        && (!is_cut
            || (length.saturating_add(*left_out) > LONGEST_NAME
                && !text.ends_with(char::is_whitespace)))
}

fn text(CutText { text, left_out }: &CutText) -> bool {
    let length = text.chars().count();
    length == LONGEST_TEXT || ((1..LONGEST_TEXT).contains(&length) && *left_out == 0)
}

/// Whether each thing that is said has its place at this step (D-201).
fn has_place(said: &SaidOfStep, step: &StepOfFunction) -> bool {
    // The way that ends the call can be one that isn't listed.
    let ends =
        step.ways_left_out > 0 || step.ways.iter().any(|way| way.leaves == Some(Leaves::Call));
    (said.ends.is_none() || ends)
        && (said.holds.is_none() || step.bound_to.is_some())
        && (said.calls.is_none() || step.calls.is_some())
}

/// The Core reads it as if it were stored, and so holds it against its own rules (D-201). The rest
/// is whether its numbers and places lead anywhere.
fn explanation(
    said: &ExplanationInSteps,
    function: &NamedFunction,
    side: Side,
    of: &FunctionSteps,
) -> bool {
    // Asked first: what follows takes longer the more there is, and no time limit is left (D-162).
    // A route that comes back to a Function is none.
    let through: BTreeSet<usize> = said.route.iter().copied().take(MOST_NAMED).collect();
    let odd = through.len() != said.route.len()
        || said.steps.len() > FunctionExplanation::MOST_STEPS
        || said.inputs.len() > FunctionExplanation::MOST_INPUTS
        || said.route.len() > FunctionExplanation::LONGEST_ROUTE
        || said.named.len() > MOST_NAMED;
    if odd {
        return false;
    }
    let named = |place: usize| said.named.get(place.checked_sub(1)?);
    let steps = said.steps.iter().map(|one| {
        let step = step_of(of, one.number).filter(|step| has_place(one, step))?;
        let name = &step.name.text;
        // The Core holds nothing against the Function that a step calls. A copy of its name for each
        // step could take more memory than there is.
        let calls = match one.calls {
            Some(place) => named(place).map(|_| Some(json!({"path": SOME_PATH, "name": "one"})))?,
            None => None,
        };
        Some(
            json!({"number": one.number, "name": name, "line": one.line, "ends": one.ends,
            "holds": one.holds, "calls": calls}),
        )
    });
    let inputs = said.inputs.iter().map(|one| {
        // The name of one that isn't listed isn't known, and none is read back.
        let name = |input: &InputOfFunction| input.name.text.clone();
        let listed = of.inputs.iter().find(|input| input.number == one.number);
        let name = listed.map_or(String::new(), name);
        has_input(of, one.number)
            .then(|| json!({"number": one.number, "name": name, "holds": one.holds}))
    });
    let route = said.route.iter().map(|&place| named(place));
    let (Some(steps), Some(inputs), Some(route)) = (
        steps.collect::<Option<Vec<_>>>(),
        inputs.collect::<Option<Vec<_>>>(),
        route.collect::<Option<Vec<_>>>(),
    ) else {
        return false;
    };
    let side = match side {
        Side::Base => "base",
        Side::Head => "head",
    };
    let stored = json!({"function": function, "side": side, "steps": steps, "inputs": inputs,
        "route": route, "by": said.by, "generated": said.generated});
    let calls = said.steps.iter().filter_map(|one| one.calls);
    let used: BTreeSet<usize> = calls.chain(through).collect();
    let once = (1..)
        .zip(&said.named)
        .all(|(at, one)| !said.named.iter().skip(at).any(|other| other == one));
    once && used.len() == said.named.len()
        && serde_json::from_value::<FunctionExplanation>(stored).is_ok()
}
