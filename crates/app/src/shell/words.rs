//! What the window says in words. D-97 has the list.

use std::path::Path;

use service::api::commands::OpenRepositoryError;
use service::api::queries::CommitsError;
use service::api::{CommitError, CommitId, RepoError};

/// How many letters of a path are shown. A longer one loses its start.
const PATH: usize = 200;

/// On the first screen.
pub(super) const WHAT_IT_DOES: &str =
    "Orrery reads a git checkout on this Mac. It never changes it.";

/// Until the Commits are there.
pub(super) const READING: &str = "Reading the commits";

/// In place of the list, in a Repository without a Commit.
pub(super) const NO_COMMIT: &str = "This repository has no commit yet.";

/// While this is opening.
pub(super) fn opening(what: &str) -> String {
    format!("Opening {what}")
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

/// The first seven letters of an id.
pub(super) fn short(id: &CommitId) -> String {
    id.to_string().chars().take(7).collect()
}
