use core_rules::model::CommitId;
use gix::ObjectId;
use gix::objs::Kind;

use crate::repo::{ByteCount, RepoError, Repository};

/// What is needed of a Commit's bytes.
pub(super) struct RawCommit {
    pub(super) first_parent: Option<ObjectId>,
    /// The whole Commit, so that a large message isn't there twice.
    bytes: Vec<u8>,
    /// Where the message starts in it.
    message: usize,
}

impl RawCommit {
    pub(super) fn message(&self) -> &[u8] {
        self.bytes.get(self.message..).unwrap_or_default()
    }
}

/// The id as the library has it. One of 64 digits is of another kind of Repository.
pub(super) fn object_id(commit: &CommitId) -> Result<ObjectId, RepoError> {
    ObjectId::from_hex(commit.as_str().as_bytes())
        .map_err(|_| RepoError::UnknownCommit(commit.to_string()))
}

/// The id as the model has it.
pub(super) fn commit_id(id: ObjectId) -> Result<CommitId, RepoError> {
    CommitId::new(&id.to_string()).map_err(|_| RepoError::Damaged(id.to_string()))
}

impl Repository {
    /// How many bytes a Commit says it has. Zero if there is no such Commit.
    pub(super) fn commit_size(&self, id: ObjectId) -> Result<ByteCount, RepoError> {
        let header = self.header(id)?;
        let header = header.filter(|header| header.kind == Kind::Commit);
        Ok(header.map_or(ByteCount::new(0), |header| header.size))
    }

    pub(super) fn raw_commit(&self, id: ObjectId) -> Result<RawCommit, RepoError> {
        parse(self.read_commit(id)?).ok_or_else(|| RepoError::Damaged(id.to_string()))
    }
}

/// Looks at the tree, the parents and the message, and at nothing else, as git does: there are
/// Commits with an author line that makes no sense. None if one of the first two makes none.
fn parse(bytes: Vec<u8>) -> Option<RawCommit> {
    let blank = bytes.windows(2).position(|pair| pair == b"\n\n");
    let header = bytes.get(..blank.unwrap_or(bytes.len()))?;
    let mut lines = header.split(|byte| *byte == b'\n');
    let id = |line: &[u8], name: &[u8]| ObjectId::from_hex(line.strip_prefix(name)?).ok();
    id(lines.next()?, b"tree ")?;
    let parents = lines.take_while(|line| line.starts_with(b"parent "));
    let parents: Option<Vec<_>> = parents.map(|line| id(line, b"parent ")).collect();
    Some(RawCommit {
        first_parent: parents?.first().copied(),
        message: blank.map_or(bytes.len(), |at| at + 2),
        bytes,
    })
}
