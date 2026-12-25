//! What a clone lacks, looked up before anything is opened.

use std::path::Path;

use core_rules::model::CommitId;
use git::commits::CommitError;
use git::repo::Repository;

/// One line for each thing that is missing, all at once. The Commits come with their numbers on
/// GitHub. Nothing is written.
pub fn missing(clone: &Path, commits: &[(u64, CommitId)]) -> Vec<String> {
    let repository = match Repository::open(clone) {
        Ok(repository) => repository,
        Err(_) if looks_bare(clone) => {
            return vec![format!(
                "{clone:?} is a bare clone. Orrery opens a checkout: clone it without --bare"
            )];
        }
        Err(error) => return vec![format!("{:?}", error.to_string())],
    };
    let lacks = |(number, commit): &(u64, CommitId)| {
        let error = both_commits(&repository, commit).err()?;
        Some(format!(
            "#{number}: {error}. A full clone has it: git fetch, with --unshallow if it is shallow"
        ))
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
