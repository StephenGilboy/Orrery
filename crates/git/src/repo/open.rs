use std::path::Path;

use super::RepoError;

/// Git stores nothing larger as a delta, so no smaller object needs one to be unpacked (D-67).
const LARGEST_OBJECT: &str = "gitoxide.objects.allocLimit=536870912";

/// A git checkout, opened to be read.
///
/// A copy is cheap. It can be moved to another thread, but not shared with one.
#[derive(Debug, Clone)]
pub struct Repository {
    /// For refs only. Objects are read through [`Repository::header`] and [`Repository::read`].
    pub(crate) git: gix::Repository,
}

impl Repository {
    /// Opens the checkout in this very folder, a linked worktree included.
    ///
    /// Refuses a folder inside a checkout, a `.git` folder and a bare repository.
    pub fn open(folder: &Path) -> Result<Self, RepoError> {
        let not_a_repository = || RepoError::NotARepository(folder.to_owned());
        // Whoever owns the files, their config is not trusted, and no other config is read.
        let options = gix::open::Options::isolated()
            .with_enforced_trust(gix::sec::Trust::Reduced)
            .config_overrides([LARGEST_OBJECT]);
        let mut git = options.open(folder.join(".git")).map_err(|error| {
            if error.is_not_found() {
                not_a_repository()
            } else {
                RepoError::CannotOpen {
                    folder: folder.to_owned(),
                    reason: format!("{error:#}"),
                }
            }
        })?;
        // `is_bare` is also true for a linked worktree of a bare repository.
        if git.workdir().is_none() {
            return Err(not_a_repository());
        }
        // The cache is keyed by blob id, so an id has to give its own bytes (D-13).
        git.objects.ignore_replacements = true;
        Ok(Self { git })
    }
}
