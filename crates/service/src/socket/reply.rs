use std::collections::BTreeSet;

use core_rules::change::lines::Extent;
use core_rules::model::{FunctionId, PullRequestId};
use core_rules::steps::StepNumber;
use core_rules::walk::{
    AnnotationError, Command, EntryError, ExplanationError, RouteError, WalkError,
};
use git::repo::ByteCount;
use serde::{Deserialize, Serialize};

use super::Message;
use super::answer::{
    AnnotationInStep, Answer, ChangedAnswer, PullRequestAnswer, StepAnswer, StepState, StepsAnswer,
};
use super::function_steps::FunctionStepsAnswer;
use super::message::explanation;
use crate::api::commands::{CommandError, ExplainError};
use crate::api::inside::{OpenFunctionError, StepsError};
use crate::api::queries::ReadError;
use crate::api::{PullRequestState, Service};

/// What the lines of one answer may take, counted as for [`Service::diff`]. It is less than for the
/// window, because four connections can each ask for one at once (D-96).
pub const LINES_LIMIT: ByteCount = ByteCount::new(20_000_000);

/// The words for each line that is refused as [`Reason::NotAMessage`].
const NOT_A_MESSAGE: &str = "this is none of the messages that Orrery takes, or something in it is \
    missing, unknown or of another form";

/// What comes back for a line, whatever stood on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    /// It was one of the eight, and this is what it asked for.
    Answer(Answer),
    /// It was refused, and nothing changed.
    Refused(Refusal),
}

/// Why a message is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    /// For a program.
    pub reason: Reason,
    /// For a reader. It can hold what the sender itself wrote, ids, and paths: of the checkout, of
    /// the data folder and of a File. It holds no other text from the Repository.
    pub words: String,
    /// Which Annotation is meant, counted from 1, if it is refused for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation: Option<usize>,
    /// Which part of an explanation is meant, if it is refused for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<Entry>,
}

/// A part of an explanation of a Function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Entry {
    /// What it says of the step with this number, as it was sent.
    Step(u32),
    /// What it says of the input with this number, as it was sent.
    Input(u32),
    /// The Function at this place of the route, from 1. The explained one has the place behind the
    /// last.
    Route(usize),
}

impl Refusal {
    /// One that isn't for an Annotation or a part of an explanation.
    pub fn new(reason: Reason, words: impl Into<String>) -> Self {
        Self {
            reason,
            words: words.into(),
            annotation: None,
            entry: None,
        }
    }
}

/// The kinds of refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// The line is none of the eight messages, or something in it is missing or unknown.
    NotAMessage,
    /// The line has more than [`LINE_LIMIT`](super::LINE_LIMIT) bytes. The next one can be sent.
    LineTooLong,
    /// Too many programs are connected already, and this connection ends. A later one may do.
    Busy,
    /// No Pull request is open.
    NothingOpen,
    /// Another Pull request is open than the one it names.
    NotTheOpenOne,
    /// Another Pull request was opened while the Step was read. Asking again helps.
    OpenedMeanwhile,
    /// The Pull request has no Step with this number.
    UnknownStep,
    /// The Commit has no such Function.
    UnknownFunction,
    /// No map is open in the window.
    NoOpenMap,
    /// Another Function was read for as long as one waits for it. Asking again helps.
    StillReading,
    /// The Narration has nothing that can be seen.
    NarrationEmpty,
    /// The Narration has too many characters.
    NarrationTooLong,
    /// The Narration has too many Annotations.
    TooManyAnnotations,
    /// The words of an Annotation have nothing that can be seen, or too many characters.
    AnnotationWords,
    /// An Annotation has no lines, or too many.
    AnnotationLines,
    /// An Annotation names lines that no File of the Step with changed lines has on that side.
    AnnotationNotInStep,
    /// An Annotation has a part and more than one line, or its part has nothing that can be seen
    /// or too many characters.
    AnnotationPart,
    /// The part of an Annotation isn't in its line exactly once.
    AnnotationPartNotOnce,
    /// The Function has no steps that can be explained.
    NoSteps,
    /// The explanation says nothing.
    ExplanationEmpty,
    /// It has lines for too many steps.
    TooManySteps,
    /// It is about too many inputs.
    TooManyInputs,
    /// Its route has too many Functions.
    RouteTooLong,
    /// A step, an input or a Function of the route is there twice.
    GivenTwice,
    /// A text of it has nothing that can be seen, or too many characters. The words say which.
    ExplanationWords,
    /// No step or input has this number.
    UnknownNumber,
    /// The step or the input with this number has another name.
    AnotherName,
    /// `ends` stands at a step without a way that ends the call.
    NothingEnds,
    /// `holds` stands at a step whose value has no name.
    NothingNamed,
    /// `calls` stands at a step that calls nothing.
    CallsNothing,
    /// `calls` stands at a step of which Orrery knows what it calls.
    CallIsKnown,
    /// `calls` or the route names a Function that the version lacks.
    NamesNoFunction,
    /// The route goes through the explained Function.
    RouteThroughItself,
    /// The name of a Function isn't in the text of any before it in the route.
    NotNamedBefore,
    /// Too many Functions of the Pull request have an explanation already.
    TooManyExplanations,
    /// It can't be stored, so it would be gone after a restart.
    NotKept,
    /// Something that is needed for it can't be read.
    Failed,
}

/// Does what a message asks for, without its newline. Only the eight in [`Message`] do anything.
///
/// What it reads and changes, and what it refuses, is up to the [`Service`].
pub fn reply_to(service: &Service, line: &[u8]) -> Reply {
    let message = serde_json::from_slice(line);
    // The words of the reader's own error can repeat what was sent.
    let message =
        message.map_err(|_: serde_json::Error| Refusal::new(Reason::NotAMessage, NOT_A_MESSAGE));
    match message.and_then(|message| answer(service, message)) {
        Ok(answer) => Reply::Answer(answer),
        Err(refusal) => Reply::Refused(refusal),
    }
}

fn answer(service: &Service, message: Message) -> Result<Answer, Refusal> {
    Ok(match message {
        Message::PullRequest {} => Answer::PullRequest(PullRequestAnswer::of(&open_in(service)?)),
        Message::Steps {} => Answer::Steps(StepsAnswer::of(&open_in(service)?)),
        Message::Step { step } => Answer::Step(read_step(service, step, || ())?),
        Message::FunctionSource { side, path, name } => {
            let source = service.function_source(side, &FunctionId { path, name })?;
            Answer::FunctionSource(source.into())
        }
        Message::FunctionSteps { function } => {
            let steps = match function {
                Some(function) => service.steps_of(&function.into())?,
                None => service.steps_of_open_map()?,
            };
            Answer::FunctionSteps(FunctionStepsAnswer::of(&steps))
        }
        Message::SetNarration {
            pull_request,
            step,
            text,
            annotations,
            by,
        } => {
            let command = Command::SetNarration {
                step,
                text,
                annotations: annotations.into_iter().map(Into::into).collect(),
                by,
            };
            Answer::Changed(walk(service, &pull_request, step, command)?)
        }
        Message::ExplainFunction {
            pull_request,
            function,
            steps,
            inputs,
            route,
            by,
        } => {
            let draft = explanation(steps, inputs, route);
            let said = service.explain_function(&pull_request, &function.into(), draft, &by);
            Answer::Explained(
                said.map_err(|error| explain_refused(service, error))?
                    .into(),
            )
        }
        Message::MoveMarker { pull_request, step } => {
            let command = Command::MoveMarker(step);
            Answer::Changed(walk(service, &pull_request, step, command)?)
        }
    })
}

fn open_in(service: &Service) -> Result<PullRequestState, Refusal> {
    service
        .pull_request()
        .ok_or_else(|| ReadError::NotOpen.into())
}

/// The diff and the state are read one after the other, so they can be of two Pull requests. Calls
/// `meanwhile` after each of the two, for a test.
fn read_step(
    service: &Service,
    number: StepNumber,
    mut meanwhile: impl FnMut(),
) -> Result<StepAnswer, Refusal> {
    let nothing = BTreeSet::new();
    let diff = service.diff_within(number, &nothing, Extent::Context, LINES_LIMIT)?;
    meanwhile();
    let explained = service.explained(diff.step);
    meanwhile();
    let state = match &explained {
        Ok(explained) => explained.state.clone(),
        Err(_) => open_in(service)?,
    };
    // Another one can also be why it wasn't explained.
    if diff.pull_request != *state.id() {
        let words = "another Pull request was opened while the Step was read";
        return Err(Refusal::new(Reason::OpenedMeanwhile, words));
    }
    let explained = explained?;
    let step = step_in(&state, diff.step)?;
    let annotations = explained.annotations.iter();
    let annotations = annotations.map(|(one, place)| AnnotationInStep::of(one, *place));
    Ok(StepAnswer::of(step, annotations.collect(), diff))
}

fn walk(
    service: &Service,
    of: &PullRequestId,
    step: StepNumber,
    command: Command,
) -> Result<ChangedAnswer, Refusal> {
    let state = service.walk(of, command).map_err(|error| match error {
        // It says the same if none is open.
        CommandError::NotOpen if service.pull_request().is_none() => ReadError::NotOpen.into(),
        other => Refusal::from(other),
    })?;
    Ok(ChangedAnswer {
        pull_request: state.id().clone(),
        step: step_in(&state, step)?,
    })
}

/// It says the same as [`walk`] if nothing is open.
fn explain_refused(service: &Service, error: ExplainError) -> Refusal {
    match error {
        ExplainError::NotOpen if service.pull_request().is_none() => ReadError::NotOpen.into(),
        other => other.into(),
    }
}

fn step_in(state: &PullRequestState, number: StepNumber) -> Result<StepState, Refusal> {
    let step = StepState::of(state, number);
    step.ok_or_else(|| ReadError::UnknownStep(number).into())
}

impl From<ReadError> for Refusal {
    fn from(error: ReadError) -> Self {
        let reason = match &error {
            ReadError::NotOpen => Reason::NothingOpen,
            ReadError::UnknownStep(_) => Reason::UnknownStep,
            ReadError::UnknownFunction { .. } => Reason::UnknownFunction,
            ReadError::UnknownChange(_) | ReadError::Repo(_) | ReadError::Lines(_) => {
                Reason::Failed
            }
        };
        Self::new(reason, error.to_string())
    }
}

impl From<StepsError> for Refusal {
    fn from(error: StepsError) -> Self {
        let reason = match &error {
            StepsError::Open(OpenFunctionError::NotOpen) => Reason::NothingOpen,
            StepsError::UnknownFunction
            | StepsError::Open(OpenFunctionError::UnknownFunction(_)) => Reason::UnknownFunction,
            StepsError::NoOpenMap => Reason::NoOpenMap,
            StepsError::StillReading => Reason::StillReading,
            StepsError::Open(OpenFunctionError::NoThread | OpenFunctionError::Repo(_)) => {
                Reason::Failed
            }
        };
        Self::new(reason, error.to_string())
    }
}

impl From<CommandError> for Refusal {
    fn from(error: CommandError) -> Self {
        let reason = match &error {
            CommandError::NotOpen => Reason::NotTheOpenOne,
            CommandError::NotKept(_) => Reason::NotKept,
            CommandError::Refused(WalkError::UnknownStep(_)) => Reason::UnknownStep,
            CommandError::Refused(WalkError::EmptyNarration) => Reason::NarrationEmpty,
            CommandError::Refused(WalkError::NarrationTooLong { .. }) => Reason::NarrationTooLong,
            CommandError::Refused(WalkError::TooManyAnnotations { .. }) => {
                Reason::TooManyAnnotations
            }
            CommandError::Refused(WalkError::Annotation { why, .. }) => reason_of(*why),
            // The others are about stored events and Tours, and no message has either yet.
            CommandError::Refused(_) | CommandError::Unread(_) | CommandError::NoToursYet => {
                Reason::Failed
            }
        };
        let annotation = match &error {
            CommandError::Refused(WalkError::Annotation { number, .. }) => Some(*number),
            _ => None,
        };
        let refusal = Self::new(reason, error.to_string());
        Self {
            annotation,
            ..refusal
        }
    }
}

impl From<ExplainError> for Refusal {
    fn from(error: ExplainError) -> Self {
        let words = error.to_string();
        let (reason, entry) = match error {
            ExplainError::NotOpen => (Reason::NotTheOpenOne, None),
            ExplainError::Steps(error) => return error.into(),
            ExplainError::NoSteps(_) => (Reason::NoSteps, None),
            ExplainError::Refused(why) => reason_and_entry(why),
            ExplainError::Unread(_) => (Reason::Failed, None),
            ExplainError::TooMany => (Reason::TooManyExplanations, None),
            ExplainError::NotKept(_) => (Reason::NotKept, None),
        };
        Self {
            entry,
            ..Self::new(reason, words)
        }
    }
}

fn reason_and_entry(why: ExplanationError) -> (Reason, Option<Entry>) {
    match why {
        ExplanationError::Nothing => (Reason::ExplanationEmpty, None),
        ExplanationError::TooManySteps { .. } => (Reason::TooManySteps, None),
        ExplanationError::TooManyInputs { .. } => (Reason::TooManyInputs, None),
        ExplanationError::RouteTooLong { .. } => (Reason::RouteTooLong, None),
        ExplanationError::Step { number, why } => (reason_of_entry(why), Some(Entry::Step(number))),
        ExplanationError::Input { number, why } => {
            (reason_of_entry(why), Some(Entry::Input(number)))
        }
        ExplanationError::Route { place, why } => {
            let reason = match why {
                RouteError::NotAFunction | RouteError::NoSuchFunction => Reason::NamesNoFunction,
                RouteError::IsExplained => Reason::RouteThroughItself,
                RouteError::Twice => Reason::GivenTwice,
                RouteError::NotNamed => Reason::NotNamedBefore,
            };
            (reason, Some(Entry::Route(place)))
        }
        // Only of a stored one.
        ExplanationError::NotAFunction | ExplanationError::NotGenerated => (Reason::Failed, None),
    }
}

fn reason_of_entry(why: EntryError) -> Reason {
    match why {
        EntryError::Twice => Reason::GivenTwice,
        EntryError::Empty { .. } | EntryError::TooLong { .. } => Reason::ExplanationWords,
        EntryError::NoSuchNumber => Reason::UnknownNumber,
        EntryError::AnotherName => Reason::AnotherName,
        EntryError::NothingEnds => Reason::NothingEnds,
        EntryError::NothingNamed => Reason::NothingNamed,
        EntryError::CallsNothing => Reason::CallsNothing,
        EntryError::CallIsKnown => Reason::CallIsKnown,
        EntryError::NotAFunction | EntryError::NoSuchFunction => Reason::NamesNoFunction,
    }
}

fn reason_of(why: AnnotationError) -> Reason {
    match why {
        AnnotationError::EmptyWords | AnnotationError::WordsTooLong { .. } => {
            Reason::AnnotationWords
        }
        AnnotationError::NoLines | AnnotationError::TooManyLines { .. } => Reason::AnnotationLines,
        AnnotationError::NotAPath | AnnotationError::NotInStep => Reason::AnnotationNotInStep,
        AnnotationError::PartOfSeveralLines
        | AnnotationError::EmptyPart
        | AnnotationError::PartTooLong { .. } => Reason::AnnotationPart,
        AnnotationError::PartNotOnce => Reason::AnnotationPartNotOnce,
    }
}

/// No test from outside can open another Pull request between the two reads.
#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests {
    use std::path::Path;

    use core_rules::model::Side;
    use core_rules::walk::AnnotationDraft;
    use git::fixtures::FixtureFile;

    use super::*;
    use crate::fixtures::{PullRequestFixture, files_of_base, files_of_head};
    use crate::folder::DataFolder;

    /// Both are of the state that was looked at, whoever explains the Step anew by then.
    #[test]
    fn a_narration_and_its_annotations_come_from_the_same_state() {
        let fixture = PullRequestFixture::new().unwrap();
        let folder = fixture.repository.folder().join("data");
        let service = Service::new(DataFolder::at(&folder).unwrap(), || ());
        service
            .open_repository(fixture.repository.folder())
            .unwrap();
        let state = service.open_pull_request(&fixture.head).unwrap();
        let explain = |text: &str, count| {
            let one = AnnotationDraft {
                side: Side::Head,
                path: "crates/lending/src/loans.rs".to_owned(),
                first: 1,
                last: 1,
                part: None,
                words: text.to_owned(),
            };
            let command = Command::SetNarration {
                step: StepNumber::FIRST,
                text: text.to_owned(),
                annotations: vec![one; count],
                by: "n".to_owned(),
            };
            service.walk(state.id(), command).unwrap();
        };
        explain("before", 1);
        let mut reads = 0;
        let answer = read_step(&service, StepNumber::FIRST, || {
            reads += 1;
            if reads == 2 {
                explain("after", 3);
            }
        });
        let answer = answer.unwrap();
        assert_eq!(reads, 2);
        assert_eq!(answer.step.narration.unwrap().text, "before");
        assert_eq!(answer.step.annotations, 1);
        let words: Vec<_> = answer.annotations.iter().map(|one| &one.words).collect();
        assert_eq!(words, ["before"]);
    }

    #[test]
    fn a_step_of_a_pull_request_that_was_replaced_while_it_was_read_is_refused() {
        let mut fixture = PullRequestFixture::new().unwrap();
        let before = [&fixture.head];
        let later = fixture.repository.commit(&before, "back", &files_of_base());
        let later = later.unwrap();
        // Of the same base as the first.
        let beside = [&fixture.base];
        let beside = fixture
            .repository
            .commit(&beside, "beside", &files_of_head());
        let beside = beside.unwrap();
        // It has one Step, so there is no third in it.
        let more = FixtureFile::file("crates/lending/src/more.rs", "fn more() {}\n");
        let short = [files_of_base(), vec![more]].concat();
        let base = [&fixture.base];
        let short = fixture.repository.commit(&base, "short", &short).unwrap();
        let folder = fixture.repository.folder().join("data");
        let service = Service::new(DataFolder::at(Path::new(&folder)).unwrap(), || ());
        let checkout = fixture.repository.folder();
        service.open_repository(checkout).unwrap();
        let first = service.open_pull_request(&fixture.head).unwrap();
        let read = |meanwhile: &dyn Fn()| read_step(&service, StepNumber::FIRST, meanwhile);
        assert_eq!(read(&|| ()).unwrap().pull_request, *first.id());

        let open_later = || drop(service.open_pull_request(&later).unwrap());
        for other in [&beside, &later] {
            let refusal = read(&|| drop(service.open_pull_request(other).unwrap())).unwrap_err();
            assert_eq!(refusal.reason, Reason::OpenedMeanwhile);
            let words = "another Pull request was opened while the Step was read";
            assert_eq!(refusal.words, words);
        }

        // Asking again helps, and the same one opened again is no other.
        let second = read(&open_later).unwrap().pull_request;
        assert_ne!(second, *first.id());
        assert_eq!(second.head, later);

        service.open_pull_request(&fixture.head).unwrap();
        let third = StepNumber::new(3).unwrap();
        let open_short = || drop(service.open_pull_request(&short).unwrap());
        let refusal = read_step(&service, third, open_short).unwrap_err();
        assert_eq!(refusal.reason, Reason::OpenedMeanwhile);
    }
}
