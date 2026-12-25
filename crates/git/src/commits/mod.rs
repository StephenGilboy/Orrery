//! A Commit resolved as a Pull request.
//!
//! A merged pull request is one Commit. Its first parent is the base (D-14), and its message
//! says the rest (D-78). Nothing but the Repository is asked.

mod error;
mod head;
mod history;
mod message;
mod raw;

use core_rules::model::{CommitId, PullRequestId};

pub use error::CommitError;
pub use history::HistoryEntry;
pub use message::{Heading, Message, PullRequestNumber, Section, Title};

use crate::repo::{ByteCount, Repository};

/// The largest Commit that is opened. A File may be as large.
const LARGEST: ByteCount = ByteCount::new(2_000_000);

/// A Commit and its first parent, with what its message says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest {
    /// The two Commits. A shallow clone may not have the base.
    pub id: PullRequestId,
    /// The message of the head.
    pub message: Message,
}

impl Repository {
    /// The Pull request that was merged as this Commit.
    pub fn pull_request(&self, head: &CommitId) -> Result<PullRequest, CommitError> {
        let id = raw::object_id(head)?;
        if self.commit_size(id)? > LARGEST {
            return Err(CommitError::TooManyBytes);
        }
        let commit = self.raw_commit(id)?;
        let base = commit.first_parent;
        let base = base.ok_or_else(|| CommitError::NoParent(head.clone()))?;
        Ok(PullRequest {
            id: PullRequestId {
                base: raw::commit_id(base)?,
                head: head.clone(),
            },
            message: Message::read(commit.message()),
        })
    }
}
