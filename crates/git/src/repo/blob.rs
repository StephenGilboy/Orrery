use core_rules::model::{BlobId, Content};
use gix::ObjectId;
use gix::objs::Kind;

use super::{ByteCount, RepoError, Repository};

/// What a blob holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blob {
    /// Its bytes as git stores them, with no conversion.
    Bytes(Vec<u8>),
    /// It is over 2 MB, and was not read. The size is what the object says of itself.
    TooLarge(ByteCount),
}

impl Repository {
    /// Reads the bytes of a File, or where a link points to.
    pub fn blob(&self, blob: &BlobId) -> Result<Blob, RepoError> {
        let missing = || RepoError::MissingObject(blob.to_string());
        // An id of 64 digits is of another kind of Repository than is opened here.
        let id = ObjectId::from_hex(blob.as_str().as_bytes()).map_err(|_| missing())?;
        let header = self.header(id)?.ok_or_else(missing)?;
        if !self.is_a(Kind::Blob, id, &header)? {
            return Err(RepoError::NotABlob(blob.clone()));
        }
        if Content::is_too_large(header.size.get()) {
            return Ok(Blob::TooLarge(header.size));
        }
        Ok(Blob::Bytes(self.read(id, Kind::Blob)?))
    }
}
