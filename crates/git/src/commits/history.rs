use core_rules::model::CommitId;
use gix::ObjectId;

use super::raw::{RawCommit, commit_id, object_id};
use super::{CommitError, Message, PullRequestNumber, Title};
use crate::repo::{ByteCount, RepoError, Repository};

/// How many Commits one page of the history has.
const PAGE: usize = 30;
/// How many bytes one page or one search may read.
const USUAL: ByteCount = ByteCount::new(512_000_000);
/// What each Commit costs beside its bytes, for finding and unpacking it.
const EACH: u64 = 2_000;

/// A Commit in the list to choose from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    /// The Commit.
    pub id: CommitId,
    /// Its subject, without the number.
    pub title: Title,
    /// The number of its pull request.
    pub number: Option<PullRequestNumber>,
}

/// Goes from a Commit to its first parent, and on from there.
struct Walk<'a> {
    repository: &'a Repository,
    next: Option<ObjectId>,
    /// Whether the next one was named by a Commit, and not by HEAD or by whoever asks.
    is_parent: bool,
    left: u64,
}

impl Walk<'_> {
    /// The next Commit, or none where the history ends.
    fn step(&mut self) -> Result<Option<(ObjectId, RawCommit)>, CommitError> {
        let Some(id) = self.next else {
            return Ok(None);
        };
        let cost = self.repository.commit_size(id)?.get().saturating_add(EACH);
        self.left = self
            .left
            .checked_sub(cost)
            .ok_or(CommitError::TooManyBytes)?;
        let commit = match self.repository.raw_commit(id) {
            // A shallow clone's history ends where its Commits do.
            Err(RepoError::MissingObject(_)) if self.is_parent => return Ok(None),
            Err(RepoError::UnknownCommit(id)) if self.is_parent => {
                return Err(RepoError::MissingObject(id).into());
            }
            read => read?,
        };
        self.next = commit.first_parent;
        self.is_parent = true;
        Ok(Some((id, commit)))
    }
}

impl Repository {
    /// The next 30 Commits after this one, or the newest 30 from HEAD, each the first parent of
    /// the one before it. Fewer mean that the history ends there.
    pub fn history(&self, after: Option<&CommitId>) -> Result<Vec<HistoryEntry>, CommitError> {
        self.history_within(after, USUAL)
    }

    /// The same with another limit than the usual one.
    pub fn history_within(
        &self,
        after: Option<&CommitId>,
        limit: ByteCount,
    ) -> Result<Vec<HistoryEntry>, CommitError> {
        let start = after.map(object_id).transpose()?;
        let mut walk = self.walk(start, limit)?;
        if start.is_some() {
            walk.step()?;
        }
        let mut entries = Vec::new();
        while entries.len() < PAGE
            && let Some((id, commit)) = walk.step()?
        {
            let (title, number) = Message::read_subject(commit.message());
            entries.push(HistoryEntry {
                id: commit_id(id)?,
                title,
                number,
            });
        }
        Ok(entries)
    }

    /// The newest Commit in the first-parent history from HEAD that carries this number.
    pub fn find_pull_request(&self, number: PullRequestNumber) -> Result<CommitId, CommitError> {
        self.find_pull_request_within(number, USUAL)
    }

    /// The same with another limit than the usual one.
    pub fn find_pull_request_within(
        &self,
        number: PullRequestNumber,
        limit: ByteCount,
    ) -> Result<CommitId, CommitError> {
        let mut walk = self.walk(None, limit)?;
        while let Some((id, commit)) = walk.step()? {
            if Message::read_subject(commit.message()).1 == Some(number) {
                return Ok(commit_id(id)?);
            }
        }
        Err(CommitError::UnknownPullRequest(number))
    }

    /// A walk from this Commit, or from HEAD.
    fn walk(&self, start: Option<ObjectId>, limit: ByteCount) -> Result<Walk<'_>, CommitError> {
        Ok(Walk {
            repository: self,
            next: match start {
                Some(start) => Some(start),
                None => self.head_commit()?,
            },
            is_parent: false,
            left: limit.get(),
        })
    }
}
