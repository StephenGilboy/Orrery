use gix::ObjectId;

use super::CommitError;
use crate::repo::Repository;

impl Repository {
    /// The Commit that HEAD stands for, or none if its branch has no Commit yet.
    pub(super) fn head_commit(&self) -> Result<Option<ObjectId>, CommitError> {
        let config = self.git.config_snapshot();
        let storage = config.string("extensions.refStorage");
        if storage.is_some_and(|storage| **storage != *b"files") {
            return Err(CommitError::CannotReadHead(
                "it keeps its branches in a format that can't be read here",
            ));
        }
        // The library's own words quote the file.
        let no_sense = CommitError::CannotReadHead("its HEAD or its branch makes no sense");
        let Ok(head) = self.git.head() else {
            return Err(no_sense);
        };
        // The library takes any other name for a branch with no Commit.
        let name = head.referent_name();
        if name.is_some_and(|name| !name.as_bstr().starts_with(b"refs/")) {
            return Err(no_sense);
        }
        Ok(head.id().map(|id| id.detach()))
    }
}
