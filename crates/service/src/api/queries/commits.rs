//! The Commits of the open Repository.

use git::commits::{CommitError, HistoryEntry, PullRequestNumber};
use git::repo::Repository;

use super::CommitsError;
use crate::api::{CommitId, Service};

impl Service {
    /// The next 30 Commits after this one, or the newest 30 from HEAD, each the first parent of
    /// the one before it. Fewer mean that the history ends there.
    pub fn history(&self, after: Option<&CommitId>) -> Result<Vec<HistoryEntry>, CommitsError> {
        Ok(self.look_in()?.history(after)?)
    }

    /// The Commit that a text names: by its id, by four or more characters from the start of
    /// that, or by `#` and the number of its pull request. White space around it doesn't count.
    ///
    /// Of two Commits with one number it is the newer one.
    pub fn find_commit(&self, text: &str) -> Result<CommitId, CommitsError> {
        let repository = self.look_in()?;
        let text = text.trim();
        let Some(digits) = text.strip_prefix('#') else {
            let found = repository.resolve(text);
            return Ok(found.map_err(CommitError::Repo)?);
        };
        // To parse alone would take a plus sign and zeros in front (D-78).
        let is_plain = digits.starts_with(|first| matches!(first, '1'..='9'));
        let number = digits.parse().ok().filter(|_| is_plain);
        let number = number.ok_or_else(|| CommitsError::NotANumber(text.to_owned()))?;
        Ok(repository.find_pull_request(PullRequestNumber::new(number))?)
    }

    /// The Repository that is open now.
    fn look_in(&self) -> Result<Repository, CommitsError> {
        let checkout = self.shown().repository.as_ref().map(|r| r.checkout.clone());
        let checkout = checkout.ok_or(CommitsError::NoRepository)?;
        let opened = Repository::open(&checkout);
        Ok(opened.map_err(CommitError::Repo)?)
    }
}
