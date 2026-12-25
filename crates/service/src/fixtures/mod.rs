//! A Pull request built for tests. Only with the feature `fixtures`.
//!
//! It has the shape of Polyphony's #565, with names and texts of its own: one File of code, five
//! of tests and four of the paper trail, in four Packages of five.

mod texts;

use git::fixtures::{Fixture, FixtureError, FixtureFile};

use core_rules::model::CommitId;

use texts::{CHANGED, MESSAGE, UNCHANGED};

/// A Repository with a base and a head.
#[derive(Debug)]
pub struct PullRequestFixture {
    /// The Repository. Further Commits can be made in it.
    pub repository: Fixture,
    /// The first Commit, which has no parent.
    pub base: CommitId,
    /// The Commit that is opened.
    pub head: CommitId,
}

impl PullRequestFixture {
    /// Builds it. The same ids come out each time.
    pub fn new() -> Result<Self, FixtureError> {
        let mut repository = Fixture::new()?;
        let base = repository.commit(&[], "Start the library", &files_of_base())?;
        let head = repository.commit(&[&base], MESSAGE, &files_of_head())?;
        Ok(Self {
            repository,
            base,
            head,
        })
    }
}

/// The Files of the base.
pub fn files_of_base() -> Vec<FixtureFile> {
    let changed = CHANGED.iter();
    files(changed.filter_map(|(path, base, _)| Some((*path, (*base)?))))
}

/// The Files of the head.
pub fn files_of_head() -> Vec<FixtureFile> {
    files(CHANGED.iter().map(|(path, _, head)| (*path, *head)))
}

fn files<'a>(changed: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<FixtureFile> {
    let all = UNCHANGED.iter().copied().chain(changed);
    all.map(|(path, text)| FixtureFile::file(path, text))
        .collect()
}
