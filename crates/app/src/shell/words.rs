//! What the window says in words. D-97 has the list.

use std::path::Path;

use service::api::commands::{OpenPullRequestError, OpenRepositoryError};
use service::api::queries::CommitsError;
use service::api::{
    CommitError, CommitId, Problem, PullRequestId, PullRequestNumber, RepoError, StateError,
};
use service::open::{OpenError, OpenWarning};

/// How many letters of a path are shown. A longer one loses its start.
const PATH: usize = 200;

/// On the first screen.
pub(super) const WHAT_IT_DOES: &str =
    "Orrery reads a git checkout on this Mac. It never changes it.";

/// Above the field.
pub(super) const WHAT_TO_TYPE: &str =
    "Type a commit's id, or # and a pull request's number, or pick one of the newest";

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

/// The first seven letters of an id.
pub(super) fn short(id: &CommitId) -> String {
    id.to_string().chars().take(7).collect()
}
