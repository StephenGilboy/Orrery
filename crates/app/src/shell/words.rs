//! What the window says in words. D-97 has the list.

use std::path::Path;
use std::time::Duration;

use service::api::commands::{OpenPullRequestError, OpenRepositoryError};
use service::api::queries::{CommitsError, LastRun};
use service::api::{
    CommitError, CommitId, DiffGaps, Problem, PullRequestId, PullRequestNumber, RepoError,
    StateError,
};
use service::open::{OpenError, OpenRun, OpenWarning};
use service::socket::SocketError;

use crate::panels::{self, words::count};

/// How many letters of a path are shown. A longer one loses its start.
const PATH: usize = 200;

/// On the first screen.
pub(super) const WHAT_IT_DOES: &str =
    "Orrery reads a git checkout on this Mac. It never changes it.";

/// Above the field.
pub(super) const WHAT_TO_TYPE: &str =
    "Type a commit's id, or # and a pull request's number, or pick one of the newest";

/// Above the list of what was touched (D-181).
pub(super) const TOUCHED: &str = "What this pull request touched";

/// The button that puts the map in the place of the list, and the one back.
pub(super) const MAP: &str = "Map";
pub(super) const LIST: &str = "What was touched";

/// Until the Commits are there.
pub(super) const READING: &str = "Reading the commits";

/// In place of the list, in a Repository without a Commit.
pub(super) const NO_COMMIT: &str = "This repository has no commit yet.";

/// While this is opening.
pub(super) fn opening(what: &str) -> String {
    format!("Opening {what}")
}

/// While a Commit is looked for.
pub(super) fn looking_for(text: &str) -> String {
    format!("Looking for {text}")
}

/// What a Pull request is called: its number, or the start of its id if it has none.
pub(super) fn name_of_pull_request(number: Option<PullRequestNumber>, head: &CommitId) -> String {
    number.map_or_else(|| short(head), |number| format!("#{number}"))
}

/// From which Commit to which, such as `ca7b004 → bafd109`.
pub(super) fn commits(id: &PullRequestId) -> String {
    format!("{} → {}", short(&id.base), short(&id.head))
}

/// A path, or the end of it with `…` in place of what is missing.
pub(super) fn path(path: &Path) -> String {
    let path = path.display().to_string();
    let too_many = path.chars().count().saturating_sub(PATH);
    if too_many == 0 {
        return path;
    }
    let end: String = path.chars().skip(too_many + 1).collect();
    format!("…{end}")
}

/// What a Repository is called: the folder it is in.
pub(super) fn name_of(checkout: &Path) -> String {
    let name = checkout.file_name();
    name.map_or_else(
        || path(checkout),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Why a Repository wasn't opened.
pub(super) fn repository_not_opened(checkout: &Path, error: &OpenRepositoryError) -> String {
    let folder = path(checkout);
    let reason = match error {
        OpenRepositoryError::Repo(RepoError::NotARepository(_)) => {
            return format!("{folder} is not a git checkout.");
        }
        OpenRepositoryError::Repo(RepoError::CannotOpen { reason, .. }) => reason.clone(),
        OpenRepositoryError::CalledOff => "something else was opened instead".to_owned(),
        other => other.to_string(),
    };
    format!("{folder} can't be opened: {reason}.")
}

/// Why the Commits can't be listed.
pub(super) fn not_listed(error: &CommitsError) -> String {
    let reason = match error {
        CommitsError::Commit(CommitError::CannotReadHead(reason)) => (*reason).to_owned(),
        CommitsError::Commit(CommitError::TooManyBytes) => "they are too large".to_owned(),
        other => other.to_string(),
    };
    format!("The commits can't be listed: {reason}. You can still open one by its id.")
}

/// Why what you typed names no Commit.
pub(super) fn not_found(text: &str, error: &CommitsError) -> String {
    let CommitsError::Commit(error) = error else {
        return match error {
            CommitsError::NotANumber(_) => {
                format!("{text} is not # and a number, such as #565.")
            }
            other => format!("{text} can't be opened: {other}."),
        };
    };
    match error {
        CommitError::Repo(RepoError::UnknownCommit(_)) => {
            let hint = hint_at_number(text);
            format!("No commit here has an id that starts with {text}.{hint}")
        }
        CommitError::Repo(RepoError::TooShort(_)) => {
            let hint = hint_at_number(text);
            format!("An id needs at least four characters.{hint}")
        }
        CommitError::Repo(RepoError::AmbiguousId { candidates, .. }) => {
            let count = candidates.len();
            format!("{count} commits have an id that starts with {text}. Type more of it.")
        }
        CommitError::UnknownPullRequest(number) => {
            format!("No commit in the history that is here has the number #{number}.")
        }
        CommitError::TooManyBytes => format!(
            "{text} isn't among the newest commits. If it is an older one, you can open it by its id."
        ),
        other => format!("{text} can't be opened: {other}."),
    }
}

/// How to ask for a pull request, if this looks like its number.
fn hint_at_number(text: &str) -> String {
    let is_number = text.starts_with(|first| matches!(first, '1'..='9'))
        && text.chars().all(|digit| digit.is_ascii_digit());
    if is_number {
        format!(" For a pull request's number, write #{text}.")
    } else {
        String::new()
    }
}

/// Why a Pull request wasn't opened.
pub(super) fn pull_request_not_opened(name: &str, error: &OpenPullRequestError) -> String {
    let reason = match error {
        OpenPullRequestError::CalledOff => "something else was opened instead".to_owned(),
        OpenPullRequestError::Open(OpenError::NoParent(_)) => {
            "there is no commit before it to compare it with".to_owned()
        }
        OpenPullRequestError::Open(OpenError::EmptyChange { problems }) => {
            let left_out = left_out(problems);
            return format!(
                "{name} can't be opened: it changes nothing that can be shown.{left_out}"
            );
        }
        OpenPullRequestError::Open(OpenError::Commit(CommitError::TooManyBytes)) => {
            "the commit itself is over 2 MB".to_owned()
        }
        other => other.to_string(),
    };
    format!("{name} can't be opened: {reason}.")
}

/// How much was left out, and the first of it.
fn left_out(problems: &[Problem]) -> String {
    let Some(Problem { what, place, .. }) = problems.first() else {
        return String::new();
    };
    match problems.len() {
        1 => format!(" 1 thing was left out, in {place}: {what}."),
        count => format!(" {count} things were left out, the first in {place}: {what}."),
    }
}

/// Until the last run is there.
pub(super) const READING_RUN: &str = "Reading the last run";

/// In place of the last run, if there is none.
pub(super) const NO_RUN: &str = "No pull request was opened since Orrery started.";

/// Which Pull request the last run opened, and in which checkout if that isn't the open one.
pub(super) fn last_run(run: &LastRun) -> String {
    let commits = commits(&run.pull_request);
    let place = run.elsewhere.as_deref().map(path);
    let place = place.map_or_else(String::new, |place| format!(", in {place}"));
    format!("The last pull request that opened: {commits}{place}")
}

/// Each stage of an opening, with its time and what the log says that it counted.
pub(super) fn stages(run: &OpenRun) -> [(&'static str, Duration, String); 3] {
    let OpenRun { git, index, core } = run;
    let of_git = [(git.files.get(), "file"), (git.hunks as u64, "hunk")];
    let of_core = [
        (core.steps, "step"),
        (core.functions, "changed function"),
        (core.things, "thing"),
    ];
    let of_index = format!(
        "{} parsed, {} from the cache",
        index.parsed().get(),
        index.cached().get()
    );
    let of_git = of_git.map(|(number, of)| count(number, of)).join(", ");
    let of_core = of_core.map(|(number, of)| count(number as u64, of));
    [
        ("Comparing the commits", git.duration, of_git),
        ("Reading the functions", index.duration, of_index),
        (
            "Making the steps and the map",
            core.duration,
            of_core.join(", "),
        ),
    ]
}

pub(super) fn time(duration: Duration) -> String {
    match duration.as_millis() {
        0 => "under 1 ms".to_owned(),
        ms => format!("{ms} ms"),
    }
}

/// Above the problems, or in their place.
pub(super) fn problems(number: usize) -> String {
    match number {
        0 => "Nothing was left out.".to_owned(),
        number => count(number as u64, "problem"),
    }
}

/// Between the number of problems and their list: what they mean for you (D-128).
pub(super) fn about_problems(gaps: DiffGaps) -> String {
    match panels::words::gaps(gaps) {
        None => "Orrery couldn't read these. There is nothing for you to do: the pull request is \
            fine, but the map may lack a function."
            .to_owned(),
        Some(gaps) => {
            format!("Orrery couldn't read these. There is nothing for you to do. {gaps}")
        }
    }
}

/// After what happened, how often it did if that was more than once.
pub(super) fn times(problem: &Problem) -> String {
    match problem.count.get() {
        1 => String::new(),
        times => format!(", {times} times"),
    }
}

/// What went wrong beside the Pull request of this name.
pub(super) fn warning(name: &str, warning: &OpenWarning) -> String {
    match warning {
        OpenWarning::StateSetAside(file) => {
            let file = path(file);
            format!(
                "The file that keeps your marks was damaged, so it was moved to {file} and no \
                 longer counts."
            )
        }
        // Marks may be kept all the same (D-92). The reason is last because it can be cut.
        OpenWarning::StateUnusable(error) => {
            let reason = match error {
                StateError::Unavailable { reason, .. } => reason.as_str(),
                StateError::NewerSchema { .. } => "a newer Orrery made it",
                StateError::SlotsChanged => "another Orrery is changing it",
            };
            format!(
                "New marks and explanations may not be kept, and packages may stand elsewhere on \
                 the map than before, because the file that keeps them can't be used: {reason}."
            )
        }
        OpenWarning::EventsUnreadable { opened, others } => {
            let of_others = match others {
                0 => None,
                1 => Some("1 mark, explanation or move between steps that was".to_owned()),
                more => Some(format!(
                    "{more} marks, explanations or moves between steps that were"
                )),
            };
            let of_others =
                of_others.map(|which| format!("{which} kept of {name} can't be read any more."));
            let of_opened = (*opened > 0).then(|| {
                format!(
                    "Orrery can't read in full which steps {name} had before, so a mark may be \
                     shown that you set before its step changed, or be missing."
                )
            });
            let sentences: Vec<_> = of_others.into_iter().chain(of_opened).collect();
            sentences.join(" ")
        }
    }
}

/// Why Claude can't move the Marker or explain anything.
pub(super) fn claude_cannot_connect(why: &SocketError) -> String {
    format!("Claude can't connect: {why}.")
}

/// The first seven letters of an id.
pub(super) fn short(id: &CommitId) -> String {
    id.to_string().chars().take(7).collect()
}
