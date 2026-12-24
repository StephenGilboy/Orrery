use std::io;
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
                    reason: reason(&error),
                }
            }
        })?;
        // A linked worktree of a bare repository is no less a checkout. gix's own `is_bare`
        // doesn't count what `config.worktree` says.
        let linked = git.git_dir() != git.common_dir();
        if !linked && git.config_snapshot().boolean("core.bare") == Some(true) {
            return Err(not_a_repository());
        }
        // The cache is keyed by blob id, so an id has to give its own bytes (D-13).
        git.objects.ignore_replacements = true;
        Ok(Self { git })
    }
}

/// Why gix refuses to open, in our own words. Its words quote the config, which may hold a
/// password in the address of a remote.
fn reason(error: &gix::Error) -> String {
    for cause in error.iter_errors() {
        if let Some(parsing) = cause.downcast_ref::<gix::config::parse::Error>() {
            let line = parsing.line_number();
            return format!("its config can't be understood near line {line}");
        }
        if let Some(io) = cause.downcast_ref::<io::Error>() {
            return format!("a file in its .git can't be read: {}", io.kind());
        }
        let text = cause.to_string().to_lowercase();
        if text.contains("extensions.objectformat") {
            return "it does not name its objects by SHA-1".to_owned();
        }
        if text.contains("core.repositoryformatversion") {
            return "its format is not 0 or 1".to_owned();
        }
    }
    "its config or its .git makes no sense".to_owned()
}

#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests {
    use super::*;
    use crate::fixtures::Fixture;

    #[test]
    fn a_repository_is_opened_apart_from_its_machine_and_with_a_limit_of_our_own() {
        let fixture = Fixture::new().unwrap();
        let config = b"[gitoxide \"objects\"]\n allocLimit = 1\n";
        fixture.raw("config", config).unwrap();
        let git = Repository::open(fixture.folder()).unwrap().git;
        let permissions = git.open_options().permissions;
        assert_eq!(permissions, gix::open::Permissions::isolated());
        let config = git.config_snapshot();
        let limit = config.integer("gitoxide.objects.allocLimit");
        assert_eq!(limit, Some(512 * 1024 * 1024));
    }
}
