//! Whether an answer or a refusal is one that Orrery can have given. Something else may listen at
//! its socket, and what that says must not pass for Orrery's (D-162).

use service::api::{Annotation, AnnotationDraft, Narration};
use service::socket::{
    AnnotationInStep, Answer, FunctionSourceAnswer, Message, PartOfLine, Reason, Refusal,
    StepAnswer, StepState,
};

/// Any that a File can have. The path of an Annotation isn't in an answer, so it isn't looked at.
const SOME_PATH: &str = "file";

/// Whether this can be the answer to that.
pub(crate) fn fits(message: &Message, answer: &Answer) -> bool {
    match (message, answer) {
        (Message::PullRequest {}, Answer::PullRequest(_))
        | (Message::Steps {}, Answer::Steps(_)) => true,
        (Message::Step { .. }, Answer::Step(answer)) => step(answer),
        (Message::FunctionSource { .. }, Answer::FunctionSource(answer)) => source(answer),
        (Message::SetNarration { .. } | Message::MoveMarker { .. }, Answer::Changed(answer)) => {
            count(&answer.step)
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
    match refusal.reason {
        Reason::TooManyAnnotations => sent > Narration::MOST_ANNOTATIONS,
        Reason::AnnotationWords
        | Reason::AnnotationLines
        | Reason::AnnotationNotInStep
        | Reason::AnnotationPart
        | Reason::AnnotationPartNotOnce => refusal
            .annotation
            .is_some_and(|number| (1..=sent).contains(&number)),
        _ => true,
    }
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
