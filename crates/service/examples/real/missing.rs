//! What a clone lacks, looked up before anything is opened.

use std::path::Path;

use core_rules::model::CommitId;
use git::commits::CommitError;
use git::repo::Repository;

/// What to do if a Commit is missing.
pub const ADVICE: &str = "A full clone has it: git fetch, with --unshallow if it is shallow";

/// One line for each thing that is missing, all at once. The Commits come with what they are
/// called, such as `#565`. Nothing is written.
pub fn missing(clone: &Path, commits: &[(String, CommitId)]) -> Vec<String> {
    let repository = match Repository::open(clone) {
        Ok(repository) => repository,
        Err(_) if looks_bare(clone) => {
            return vec![format!(
                "{clone:?} is a bare clone. Orrery opens a checkout: clone it without --bare"
            )];
        }
        Err(error) => return vec![format!("{:?}", error.to_string())],
    };
    let lacks = |(label, commit): &(String, CommitId)| {
        let error = both_commits(&repository, commit).err()?;
        Some(format!("{label}: {error}. {ADVICE}"))
    };
    commits.iter().filter_map(lacks).collect()
}

/// It has at its top what a checkout has in its `.git`.
fn looks_bare(folder: &Path) -> bool {
    !folder.join(".git").exists()
        && folder.join("HEAD").is_file()
        && folder.join("objects").is_dir()
}

/// Lists the Files of the Commit and of its parent, which a shallow clone lacks.
fn both_commits(repository: &Repository, commit: &CommitId) -> Result<(), CommitError> {
    let id = repository.pull_request(commit)?.id;
    repository.tree(&id.base)?;
    repository.tree(&id.head)?;
    Ok(())
}
