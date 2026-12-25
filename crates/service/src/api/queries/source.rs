//! The source of a Function.

use std::fmt;

use core_rules::model::{Function, FunctionId, FunctionLines, PullRequestId, RepoPath, Snapshot};
use git::repo::{Blob, RepoError, Repository};

use super::ReadError;
use crate::api::Service;

/// One of the two Commits of a Pull request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// The one it starts from.
    Base,
    /// The one it ends with.
    Head,
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Base => "base",
            Self::Head => "head",
        })
    }
}

/// A Function as one of the two Commits has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionSource {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// In which of its Commits.
    pub side: Side,
    /// Which Function, and where it stands in its File.
    pub function: Function,
    /// Its lines, from the first of its doc comment to its last, with their newlines. It is text
    /// from the Repository. Bytes that are not UTF-8 are replacement characters.
    pub text: String,
}

impl Service {
    /// The text of a Function of the open Pull request, whether it changed or not.
    ///
    /// It is looked up in what was read of this side when the Pull request was opened, and
    /// nowhere else. A File that was renamed has its old path in the base.
    pub fn function_source(
        &self,
        side: Side,
        function: &FunctionId,
    ) -> Result<FunctionSource, ReadError> {
        let (checkout, state) = self.open_now()?;
        let snapshot = match side {
            Side::Base => &state.opened.base,
            Side::Head => &state.opened.head,
        };
        let mut in_file = snapshot.functions_in(&function.path).iter();
        let found = in_file.find(|other| other.id == *function);
        let found = found.ok_or_else(|| ReadError::UnknownFunction {
            side,
            function: function.clone(),
        })?;
        let repository = Repository::open(&checkout)?;
        let bytes = bytes_of(&repository, snapshot, &function.path)?;
        Ok(FunctionSource {
            pull_request: state.id().clone(),
            side,
            function: found.clone(),
            text: text_of(&bytes, found.lines),
        })
    }
}

/// The bytes of the File at this path. None at all if the Snapshot doesn't have it.
pub(super) fn bytes_of(
    repository: &Repository,
    snapshot: &Snapshot,
    path: &RepoPath,
) -> Result<Vec<u8>, RepoError> {
    let Some(file) = snapshot.file(path) else {
        return Ok(Vec::new());
    };
    match repository.blob(file.blob())? {
        Blob::Bytes(bytes) => Ok(bytes),
        // It wasn't when the Pull request was opened.
        Blob::TooLarge(_) => Err(RepoError::Damaged(file.blob().to_string())),
    }
}

fn text_of(bytes: &[u8], lines: FunctionLines) -> String {
    let before = lines.first().get() - 1;
    let count = lines.last().get() - before;
    let own = bytes.split_inclusive(|byte| *byte == b'\n');
    let own = own.skip(before as usize).take(count as usize);
    String::from_utf8_lossy(&own.collect::<Vec<_>>().concat()).into_owned()
}
