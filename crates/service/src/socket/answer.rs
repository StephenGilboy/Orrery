use std::collections::BTreeMap;

use core_rules::change::lines::{ChangeInFile, ChangedPart, DiffLine, LineMark, NoHunks};
use core_rules::map::BlockId;
use core_rules::model::{
    FileStatus, Function, FunctionChange, LineCount, LineNumber, Package, Problem, PullRequestId,
    RepoPath,
};
use core_rules::steps::{ChangedFile, Step, StepNumber};
use core_rules::walk::{Annotation, Narration, NarratorName, WalkStep};
use serde::{Deserialize, Serialize};

use super::function_steps::FunctionStepsAnswer;
use super::wire;
use crate::api::PullRequestState;
use crate::api::commands::Explanation;
use crate::api::queries::{self, AnnotationPlace, FileDiff, FunctionSource, Side, StepDiff};
use crate::open;

/// What a [`Message`](super::Message) gets. Each says of which Pull request it is (D-53).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// To `pull_request`.
    PullRequest(PullRequestAnswer),
    /// To `steps`.
    Steps(StepsAnswer),
    /// To `step`.
    Step(StepAnswer),
    /// To `function_source`.
    FunctionSource(FunctionSourceAnswer),
    /// To `function_steps`.
    FunctionSteps(FunctionStepsAnswer),
    /// To `set_narration` and `move_marker`, once it is done.
    Changed(ChangedAnswer),
    /// To `explain_function`, once it is kept.
    Explained(ExplainedAnswer),
}

/// How much there is now of what was said about the steps of a Function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExplainedAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// How many steps have a line.
    pub steps: usize,
    /// How many inputs have one.
    pub inputs: usize,
    /// How many Functions the route has.
    pub route: usize,
}

impl From<Explanation> for ExplainedAnswer {
    fn from(Explanation { pull_request, said }: Explanation) -> Self {
        Self {
            pull_request,
            steps: said.steps().len(),
            inputs: said.inputs().len(),
            route: said.route().len(),
        }
    }
}

/// What a Pull request is, and how much changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestAnswer {
    /// Its two Commits.
    pub pull_request: PullRequestId,
    /// The first line of its message. Text from the Repository.
    pub title: String,
    /// Its number on GitHub.
    pub number: Option<u64>,
    /// The rest of its message. Text from the Repository.
    pub sections: Vec<Section>,
    /// The Files of code.
    pub code: Totals,
    /// The Files of tests.
    pub tests: Totals,
    /// The paper trail.
    pub paper_trail: Totals,
    /// What was left out or could not be read. The places are text from the Repository.
    pub problems: Vec<Problem>,
}

/// A part of the message of a Pull request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    /// None for what stands before the first heading.
    pub heading: Option<String>,
    /// What stands below it.
    pub text: String,
}

/// How much changed in the Files of one Kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Totals {
    /// How many Files changed.
    pub files: u64,
    /// The lines added.
    pub added: LineCount,
    /// The lines removed.
    pub removed: LineCount,
}

/// The Steps of a Pull request, in Reading order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepsAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// Each with its Files.
    pub steps: Vec<StepWithFiles>,
}

/// A Step and which Files it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepWithFiles {
    /// The Step.
    pub step: StepState,
    /// Its Files, in its order.
    pub files: Vec<FileInStep>,
}

/// What a Step is, and what was said and marked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepState {
    /// Its place in Reading order.
    #[serde(with = "wire::step_number")]
    pub number: StepNumber,
    /// What it is about. The words are Orrery's own.
    pub title: String,
    /// The Package whose code it holds. None for the proof and the paper trail. The name and the
    /// folder are text from the Repository.
    pub package: Option<Package>,
    /// Whether you are on it.
    pub marker: bool,
    /// Whether you marked it so.
    pub understood: bool,
    /// The newest explanation of it, with its flag that it was generated.
    pub narration: Option<NarrationInStep>,
    /// How many Annotations that has. The answer to `step` has them.
    pub annotations: usize,
}

/// An explanation without its Annotations. Whoever reads one refuses what the Core refuses, such as
/// one that doesn't say that it was generated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Narration")]
pub struct NarrationInStep {
    /// What it says.
    pub text: String,
    /// What its writer calls itself.
    pub by: Option<NarratorName>,
    /// Whether it was generated, which is always so.
    pub generated: bool,
}

/// A File of a Step, without its lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileInStep {
    /// Its path in the head, or in the base if it is deleted.
    pub path: RepoPath,
    /// What happened to it as a whole.
    pub status: FileStatus,
    /// The lines added.
    pub added: LineCount,
    /// The lines removed.
    pub removed: LineCount,
}

/// A Step with its diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// The Step.
    pub step: StepState,
    /// What its explanation says about a few lines at a time, in the order in which to read it.
    pub annotations: Vec<AnnotationInStep>,
    /// Its Files, in its order.
    pub files: Vec<FileOfStep>,
}

/// What is said about a few lines of a File of the Step (D-159). No text in it is from the
/// Repository: the File and the part are told by number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationInStep {
    /// What it says. A program wrote it.
    pub words: String,
    /// In which of the two Commits the lines are.
    #[serde(with = "wire::SideName")]
    pub side: Side,
    /// The number of the first line.
    pub first: LineNumber,
    /// The number of the last line.
    pub last: LineNumber,
    /// Which of the Step's Files has them, by its place in their list, from 0. None if the lines
    /// or the part aren't there, which only one can have that was stored otherwise.
    pub file: Option<usize>,
    /// Which part of its line is meant. None if all of its lines are, or if there is no `file`.
    pub part: Option<PartOfLine>,
}

/// Some characters of a line, both counted from 1. A character is one Unicode scalar value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartOfLine {
    /// The first of them.
    pub first: usize,
    /// The last of them.
    pub last: usize,
}

/// What changed in a File.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileOfStep {
    /// Its path in the head, or in the base if it is deleted.
    pub path: RepoPath,
    /// What happened to it as a whole.
    pub status: FileStatus,
    /// What changed in it, part by part. It is whole also if the lines are missing.
    pub changes: Vec<Change>,
    /// Its lines, or why they aren't here.
    pub lines: FileLines,
}

/// The part of a File that a change is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// A Function. Its path is the old one if it was removed from a File that was renamed.
    Function(FunctionChange),
    /// The lines outside every Function.
    OutsideFunctions {
        /// The lines added.
        added: LineCount,
        /// The lines removed.
        removed: LineCount,
    },
}

/// The lines of a File, or why they aren't here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileLines {
    /// Its changed lines with three around them. Between two runs lines are left out.
    Runs(Vec<Vec<Line>>),
    /// It has no Hunks, and so no lines.
    NoHunks(#[serde(with = "wire::NoHunksName")] NoHunks),
    /// It has Hunks, but its lines are left out: this File and those before it have more than one
    /// answer may hold (D-96).
    TooMuch,
}

/// One line of a File as the diff shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// What it is in the diff.
    pub mark: Mark,
    /// Its number in the base.
    pub old: Option<LineNumber>,
    /// Its number in the head.
    pub new: Option<LineNumber>,
    /// Which of the File's changes it belongs to, by its place in their list, from 0. None for
    /// context. A place, because an id can be long and the lines many.
    pub change: Option<usize>,
    /// Its text without the newline. Text from the Repository.
    pub text: String,
    /// Whether it ends in a newline.
    pub has_newline: bool,
}

/// What a line is in a diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    /// Only the head has it.
    Added,
    /// Only the base has it.
    Removed,
    /// Both have it.
    Context,
}

/// The text of a Function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionSourceAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// From which of its two Commits.
    #[serde(with = "wire::SideName")]
    pub side: Side,
    /// Which Function, and where it stands in its File.
    pub function: Function,
    /// Its lines, with their newlines. Text from the Repository.
    pub text: String,
}

/// What a command came to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// The Step that it was about, as it is now.
    pub step: StepState,
}

impl PullRequestAnswer {
    pub(super) fn of(state: &PullRequestState) -> Self {
        let summary = &state.opened.summary;
        let message = &summary.message;
        let sections = message.sections.iter().map(|section| Section {
            heading: section.heading().map(|heading| heading.as_str().to_owned()),
            text: section.text().to_owned(),
        });
        Self {
            pull_request: summary.id.clone(),
            title: message.title.as_str().to_owned(),
            number: message.number.map(|number| number.get()),
            sections: sections.collect(),
            code: summary.code.into(),
            tests: summary.tests.into(),
            paper_trail: summary.paper_trail.into(),
            problems: summary.problems.clone(),
        }
    }
}

impl From<open::Totals> for Totals {
    fn from(totals: open::Totals) -> Self {
        Self {
            files: totals.files.get(),
            added: totals.added,
            removed: totals.removed,
        }
    }
}

impl StepsAnswer {
    pub(super) fn of(state: &PullRequestState) -> Self {
        let steps = state.opened.steps.as_slice().iter();
        let steps = steps.filter_map(|step| {
            Some(StepWithFiles {
                step: StepState::of(state, step.number())?,
                files: step.files().iter().map(FileInStep::of).collect(),
            })
        });
        Self {
            pull_request: state.id().clone(),
            steps: steps.collect(),
        }
    }
}

impl StepState {
    /// None if there is no Step with this number.
    pub(super) fn of(state: &PullRequestState, number: StepNumber) -> Option<Self> {
        let mut steps = state.opened.steps.as_slice().iter();
        let step: &Step = steps.find(|step| step.number() == number)?;
        let walked: &WalkStep = state.walkthrough.step(number)?;
        Some(Self {
            number,
            title: step.title().to_owned(),
            package: step.package().cloned(),
            marker: state.walkthrough.marker() == number,
            understood: walked.understood(),
            narration: walked.narration().cloned().map(Into::into),
            annotations: walked.narration().map_or(0, |all| all.annotations().len()),
        })
    }
}

impl From<Narration> for NarrationInStep {
    fn from(narration: Narration) -> Self {
        Self {
            text: narration.text().to_owned(),
            by: narration.by().cloned(),
            generated: narration.is_generated(),
        }
    }
}

impl AnnotationInStep {
    pub(super) fn of(annotation: &Annotation, place: Option<AnnotationPlace>) -> Self {
        let lines = annotation.lines();
        Self {
            words: annotation.words().to_owned(),
            side: lines.side,
            first: lines.range.first(),
            last: lines.range.last(),
            file: place.map(|place| place.file),
            part: place.and_then(|place| place.part).map(|part| PartOfLine {
                first: part.first,
                last: part.last,
            }),
        }
    }
}

impl FileInStep {
    fn of(file: &ChangedFile) -> Self {
        let change = file.change();
        Self {
            path: change.path().clone(),
            status: change.status().clone(),
            added: change.added(),
            removed: change.removed(),
        }
    }
}

impl StepAnswer {
    pub(super) fn of(step: StepState, annotations: Vec<AnnotationInStep>, diff: StepDiff) -> Self {
        Self {
            pull_request: diff.pull_request,
            step,
            annotations,
            files: diff.files.into_iter().map(FileOfStep::from).collect(),
        }
    }
}

impl From<FileDiff> for FileOfStep {
    fn from(file: FileDiff) -> Self {
        let ids = file.changes.iter().enumerate();
        let places: BTreeMap<_, _> = ids.map(|(at, change)| (&change.id, at)).collect();
        let lines = match file.lines {
            queries::FileLines::Runs(runs) => {
                let runs = runs.into_iter().map(|run| {
                    let lines = run.lines.into_iter();
                    lines.map(|line| Line::of(line, &places)).collect()
                });
                FileLines::Runs(runs.collect())
            }
            queries::FileLines::NoHunks(reason) => FileLines::NoHunks(reason),
            queries::FileLines::TooMuch => FileLines::TooMuch,
        };
        Self {
            path: file.path,
            status: file.status,
            changes: file.changes.into_iter().map(Change::from).collect(),
            lines,
        }
    }
}

impl From<ChangeInFile> for Change {
    fn from(change: ChangeInFile) -> Self {
        match change.part {
            ChangedPart::Function(function) => Self::Function(function),
            ChangedPart::Outside { added, removed } => Self::OutsideFunctions { added, removed },
        }
    }
}

impl Line {
    fn of(line: DiffLine, places: &BTreeMap<&BlockId, usize>) -> Self {
        let (mark, change) = match &line.mark {
            LineMark::Added { change, .. } => (Mark::Added, Some(change)),
            LineMark::Removed { change, .. } => (Mark::Removed, Some(change)),
            LineMark::Context { .. } => (Mark::Context, None),
        };
        Self {
            mark,
            old: line.mark.old_line(),
            new: line.mark.new_line(),
            change: change.and_then(|id| places.get(&**id).copied()),
            text: line.text,
            has_newline: line.has_newline,
        }
    }
}

impl From<FunctionSource> for FunctionSourceAnswer {
    fn from(source: FunctionSource) -> Self {
        Self {
            pull_request: source.pull_request,
            side: source.side,
            function: source.function,
            text: source.text,
        }
    }
}
