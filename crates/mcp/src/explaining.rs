//! What Claude hands in to explain the steps of a Function, and what it is told if something in it
//! is wrong. All words are D-215's.

use rmcp::model::JsonObject;
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use service::api::FunctionExplanation;
use service::socket::{
    AnyFunction, Entry, Message, NamedFunction, NewInputLine, NewStepLine, Reason,
};

use crate::tools::read;

/// The most characters of each text, for the schema. The Core has the rule, and a test sends the
/// app one of each and one more.
const LONGEST_LINE: usize = 160;
const LONGEST_ENDS: usize = 100;
const LONGEST_HOLDS: usize = 60;

/// Something in a list, by way of an object, because serde would take a list of its values too.
pub(crate) struct Entered<T>(T);

impl<'de, T: DeserializeOwned> Deserialize<'de> for Entered<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let one = read(JsonObject::deserialize(from)?);
        one.map(Self).map_err(|_| D::Error::custom("no entry"))
    }
}

/// What to say of a step. A value out of range is taken, so that the app refuses it and Claude is
/// told which it is (D-162).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StepLine {
    number: u32,
    name: String,
    line: String,
    ends: Option<String>,
    holds: Option<String>,
    calls: Option<Entered<AnyFunction>>,
}

/// The three lists as they are sent.
pub(crate) struct Lists {
    pub(crate) steps: Vec<NewStepLine>,
    pub(crate) inputs: Vec<NewInputLine>,
    pub(crate) route: Vec<AnyFunction>,
}

impl Lists {
    pub(crate) fn of(
        steps: Vec<Entered<StepLine>>,
        inputs: Vec<Entered<NewInputLine>>,
        route: Vec<Entered<AnyFunction>>,
    ) -> Self {
        let line = |Entered(step): Entered<StepLine>| NewStepLine {
            number: step.number,
            name: step.name,
            line: step.line,
            ends: step.ends,
            holds: step.holds,
            calls: step.calls.map(|Entered(calls)| calls),
        };
        Self {
            steps: steps.into_iter().map(line).collect(),
            inputs: inputs.into_iter().map(|Entered(input)| input).collect(),
            route: route.into_iter().map(|Entered(one)| one).collect(),
        }
    }
}

/// The three arguments that hold what is said.
pub(crate) fn lists() -> [Value; 3] {
    let text = |most: usize, words: &str| json!({"type": "string", "minLength": 1, "maxLength": most, "description": words});
    let number = |words: &str| json!({"type": "integer", "minimum": 1, "maximum": u32::MAX, "description": words});
    let function = |words: &str| {
        json!({
            "type": "object", "description": words,
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The path of its file in the same version as the explained function.",
                },
                "name": {
                    "type": "string",
                    "description": "Its whole name, as function_source takes it.",
                },
            },
            "required": ["path", "name"], "additionalProperties": false,
        })
    };
    let steps = json!({
        "type": "array", "maxItems": FunctionExplanation::MOST_STEPS,
        "description": "One for each step that you can say something true about, 40 at most, in any \
            order. Not every step needs one. If there are more, take those that decide what \
            happens and those that do what the function is for.",
        "items": {
            "type": "object",
            "properties": {
                "number": number("The number of the step, as function_steps gives it."),
                "name": {
                    "type": "string",
                    "description": "The name of the step in the same record, without the quotes around it \
                        and what stands behind them. It is written there as in JSON, such as \
                        \"\\\"result\\\" in r\". Give it with JSON's escapes undone, here \
                        \"result\" in r. If one name is not that of its number, nothing is \
                        taken.",
                },
                "line": text(
                    LONGEST_LINE,
                    "160 characters at most. For a step: what it does here and what that is \
                    for. For a decision: the question that it asks, so that its ways answer \
                    it, such as \"Was no text found?\". Yes and no go by the condition as it \
                    is written, so check that they are the right way around. Leave out the \
                    names from the code, since the map has them.",
                ),
                "ends": text(
                    LONGEST_ENDS,
                    "Only for a decision with a way that leaves to the end of the call, 100 \
                    characters at most: what it means for whoever called that it ends there.",
                ),
                "holds": text(
                    LONGEST_HOLDS,
                    "Only for a step with kept as, 60 characters at most: what that value is, \
                    such as \"the text of the page\".",
                ),
                "calls": function(
                    "Only if the step calls something imported, or something that nobody knows \
                    where it is: the function of this repository that it calls, by path and \
                    whole name, if you have read it.",
                ),
            },
            "required": ["number", "name", "line"], "additionalProperties": false,
        },
    });
    let inputs = json!({
        "type": "array", "maxItems": FunctionExplanation::MOST_INPUTS,
        "description": "What the inputs are, 20 at most. Leave out those whose name and type say it. Can \
            be an empty list.",
        "items": {
            "type": "object",
            "properties": {
                "number": number("The number of the input, as function_steps gives it."),
                "name": {
                    "type": "string",
                    "description": "The name of the input in the same record, with JSON's escapes undone.",
                },
                "holds": text(
                    LONGEST_HOLDS,
                    "60 characters at most: what this input is, such as \"the page that is \
                    shown now\".",
                ),
            },
            "required": ["number", "name", "holds"], "additionalProperties": false,
        },
    });
    let route = json!({
        "type": "array", "maxItems": FunctionExplanation::LONGEST_ROUTE,
        "description": "How a call gets to this function, for the user who asks where it comes from: from \
            the function where a call enters the program to the last one before this one, 8 at \
            most, each by path and whole name. Give it only if you have read them. The name of \
            each but the first, and that of this function, has to stand in the code of one \
            before it. So give an empty list if you don't know the way, or if it goes through \
            a constructor such as new Page(), a function that is imported under another name, \
            or a call without a name, such as .into() or +.",
        "items": function("One function on the way."),
    });
    [steps, inputs, route]
}

/// What is wrong with an explanation, as it was sent. None if that can't be wrong with this one,
/// and then it is no answer of Orrery's (D-162).
pub(crate) fn wrong(message: &Message, reason: Reason, entry: Option<Entry>) -> Option<String> {
    let Message::ExplainFunction {
        function,
        steps,
        inputs,
        route,
        ..
    } = message
    else {
        return None;
    };
    match entry {
        None => {
            let (can_be, words) = whole(steps.len(), inputs.len(), route.len(), reason)?;
            can_be.then(|| words.to_owned())
        }
        Some(Entry::Step(number)) => {
            let those = steps.iter().filter(|step| step.number == number);
            step(&those.collect::<Vec<_>>(), number, reason)
        }
        Some(Entry::Input(number)) => {
            let times = inputs.iter().filter(|input| input.number == number).count();
            input(times, number, reason)
        }
        Some(Entry::Route(place)) => on_the_route(route, function, place, reason),
    }
}

/// Whether it can be so with lists of these lengths, and the words for it.
fn whole(
    steps: usize,
    inputs: usize,
    route: usize,
    reason: Reason,
) -> Option<(bool, &'static str)> {
    Some(match reason {
        Reason::ExplanationEmpty => (
            steps == 0 && inputs == 0 && route == 0,
            "There is no step, no input and no route in it.",
        ),
        Reason::TooManySteps => (
            steps > FunctionExplanation::MOST_STEPS,
            "There are more than 40 steps. Keep those that decide what happens.",
        ),
        Reason::TooManyInputs => (
            inputs > FunctionExplanation::MOST_INPUTS,
            "There are more than 20 inputs. Keep those whose name and type don't say what \
                they are.",
        ),
        Reason::RouteTooLong => (
            route > FunctionExplanation::LONGEST_ROUTE,
            "The route has more than 8 functions. Give an empty list instead.",
        ),
        Reason::NoSteps => (
            true,
            "This function has no steps that can be explained. function_steps says why.",
        ),
        Reason::TooManyExplanations => (
            true,
            "200 functions of this pull request have an explanation already.",
        ),
        _ => return None,
    })
}

/// `those` are the ones that were sent with this number.
fn step(those: &[&NewStepLine], number: u32, reason: Reason) -> Option<String> {
    let ends = those.iter().any(|step| step.ends.is_some());
    let holds = those.iter().any(|step| step.holds.is_some());
    let calls = those.iter().any(|step| step.calls.is_some());
    let (can_be, words) = match reason {
        Reason::GivenTwice => (those.len() > 1, format!("Step {number} is there twice.")),
        Reason::ExplanationWords => (
            !those.is_empty(),
            format!(
                "A text for step {number} is empty or too long: line has 160 characters at most, ends \
                100 and holds 60."
            ),
        ),
        Reason::UnknownNumber => (
            !those.is_empty(),
            format!("The function has no step {number}. Read function_steps again."),
        ),
        Reason::AnotherName => (
            !those.is_empty(),
            format!(
                "Step {number} has another name. Take number and name from the same record of \
                function_steps, and undo JSON's escapes in the name."
            ),
        ),
        Reason::NothingEnds => (
            ends,
            format!(
                "Step {number} has ends, but no way of it leaves to the end of the call. Leave ends \
                out."
            ),
        ),
        Reason::NothingNamed => (
            holds,
            format!("Step {number} has holds, but no kept as in its record. Leave holds out."),
        ),
        Reason::CallsNothing => (
            calls,
            format!("Step {number} has calls, but it calls nothing. Leave calls out."),
        ),
        Reason::CallIsKnown => (
            calls,
            format!(
                "Step {number} has calls, but Orrery knows already what it calls. Leave calls out."
            ),
        ),
        Reason::NamesNoFunction => (
            calls,
            format!(
                "What step {number} calls is no function of this version. Check path and name with \
                function_source, or leave calls out."
            ),
        ),
        _ => return None,
    };
    can_be.then_some(words)
}

fn input(times: usize, number: u32, reason: Reason) -> Option<String> {
    let (can_be, words) = match reason {
        Reason::GivenTwice => (times > 1, format!("Input {number} is there twice.")),
        Reason::ExplanationWords => (
            times > 0,
            format!("The text for input {number} is empty or has more than 60 characters."),
        ),
        Reason::UnknownNumber => (
            times > 0,
            format!("The function has no input {number}. Read function_steps again."),
        ),
        Reason::AnotherName => (
            times > 0,
            format!(
                "Input {number} has another name. Take number and name from the same record of \
                function_steps, and undo JSON's escapes in the name."
            ),
        ),
        _ => return None,
    };
    can_be.then_some(words)
}

/// The explained Function has the place behind the last. It is only ever wrong there that its name
/// isn't in the code before it, and in an empty route nothing is wrong (D-201).
fn on_the_route(
    route: &[AnyFunction],
    explained: &NamedFunction,
    place: usize,
    reason: Reason,
) -> Option<String> {
    let length = route.len();
    let at = place
        .checked_sub(1)
        .and_then(|at| route.split_at_checked(at));
    let (before, this) = at.map_or((route, None), |(before, on)| (before, on.first()));
    let has_one_before = this.is_some() && !before.is_empty();
    let (can_be, words) = match reason {
        Reason::GivenTwice => (
            this.is_some_and(|this| before.contains(this)),
            format!("Function {place} of the route is there twice."),
        ),
        Reason::NamesNoFunction => (
            this.is_some(),
            format!(
                "Function {place} of the route is no function of this version. Check path and name with \
                function_source, or give an empty list."
            ),
        ),
        Reason::RouteThroughItself => (
            this.is_some_and(|this| {
                this.path == explained.path.as_str() && this.name == explained.name.as_str()
            }),
            format!(
                "Function {place} of the route is the one that is explained. End the route with the \
                function that calls it."
            ),
        ),
        Reason::NotNamedBefore if length > 0 && place > length => (
            place - length == 1,
            "The name of the explained function is not in the code of any function of the \
                route. Give an empty list if it is called by another name."
                .to_owned(),
        ),
        Reason::NotNamedBefore => (
            has_one_before,
            format!(
                "The name of function {place} of the route is not in the code of any before it. Give an \
                empty list if it is called by another name."
            ),
        ),
        _ => return None,
    };
    can_be.then_some(words)
}
