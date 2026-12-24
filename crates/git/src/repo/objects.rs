use core_rules::model::{CommitId, Content};
use gix::ObjectId;
use gix::objs::{CommitRefIter, Data, Kind};

use super::{RepoError, Repository};

/// A number of bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteCount(u64);

impl ByteCount {
    /// Any number is a count.
    pub const fn new(bytes: u64) -> Self {
        Self(bytes)
    }

    /// The number itself.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// What an object says about itself before it is read. Nothing has checked it.
pub(crate) struct Header {
    pub(crate) kind: Kind,
    pub(crate) size: ByteCount,
}

impl Repository {
    /// The header of an object, or none if the object isn't there.
    pub(crate) fn header(&self, id: ObjectId) -> Result<Option<Header>, RepoError> {
        let header = self.git.try_find_header(id);
        let header = header.map_err(|_| RepoError::Damaged(id.to_string()))?;
        Ok(header.map(|header| Header {
            kind: header.kind(),
            size: ByteCount(header.size()),
        }))
    }

    /// The bytes of an object. They are of this kind and are what the id says.
    pub(crate) fn read(&self, id: ObjectId, kind: Kind) -> Result<Vec<u8>, RepoError> {
        let damaged = || RepoError::Damaged(id.to_string());
        let object = self.git.try_find_object(id).map_err(|_| damaged())?;
        let object = object.ok_or_else(|| RepoError::MissingObject(id.to_string()))?;
        // gix takes the size in a loose object's header for granted and checks no id.
        let sound = Data::new(&object.data, object.kind, id.kind()).verify_checksum(&id);
        if object.kind != kind || sound.is_err() {
            return Err(damaged());
        }
        Ok(object.detach().data)
    }

    /// The bytes of a Commit. One that isn't there is missing from a shallow clone, and unknown
    /// anywhere else.
    pub(crate) fn read_commit(&self, id: ObjectId) -> Result<Vec<u8>, RepoError> {
        match self.header(id)? {
            Some(header) if header.kind == Kind::Commit => self.read(id, Kind::Commit),
            None if self.git.common_dir().join("shallow").exists() => {
                Err(RepoError::MissingObject(id.to_string()))
            }
            // A damaged Commit may say that it is something else. What is too large is not read
            // to find out.
            Some(header) if !Content::is_too_large(header.size.get()) => {
                self.read(id, header.kind)?;
                Err(RepoError::UnknownCommit(id.to_string()))
            }
            _ => Err(RepoError::UnknownCommit(id.to_string())),
        }
    }

    /// The id of the outermost tree of a Commit.
    pub(crate) fn root_of(&self, commit: &CommitId) -> Result<ObjectId, RepoError> {
        // A Commit with an id of 64 digits is of another kind of Repository than is opened here.
        let id = ObjectId::from_hex(commit.as_str().as_bytes())
            .map_err(|_| RepoError::UnknownCommit(commit.to_string()))?;
        let bytes = self.read_commit(id)?;
        let tree = CommitRefIter::from_bytes(&bytes, id.kind()).tree_id();
        tree.map_err(|_| RepoError::Damaged(id.to_string()))
    }
}
