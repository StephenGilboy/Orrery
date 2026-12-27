use serde::{Deserialize, Serialize};

use super::ModelError;

fn object_id(text: String) -> Result<String, ModelError> {
    let hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    if matches!(text.len(), 40 | 64) && text.bytes().all(hex) {
        Ok(text)
    } else {
        Err(ModelError::NotAnObjectId(text))
    }
}

/// The id of a Commit: 40 or 64 lowercase hex digits.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CommitId(String);

/// The id of the bytes of a File: 40 or 64 lowercase hex digits. For a submodule it is the id of
/// the commit it points at.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BlobId(String);

/// The path of a File or folder from the root of the Repository, with `/` between its segments.
///
/// One File has one spelling: no segment is empty, `.` or `..`. Paths are ordered by their text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RepoPath(String);

impl CommitId {
    /// Refuses anything but 40 or 64 lowercase hex digits.
    pub fn new(text: &str) -> Result<Self, ModelError> {
        text.to_owned().try_into()
    }
}

impl TryFrom<String> for CommitId {
    type Error = ModelError;

    fn try_from(text: String) -> Result<Self, ModelError> {
        object_id(text).map(Self)
    }
}

impl BlobId {
    /// Refuses anything but 40 or 64 lowercase hex digits.
    pub fn new(text: &str) -> Result<Self, ModelError> {
        text.to_owned().try_into()
    }
}

impl TryFrom<String> for BlobId {
    type Error = ModelError;

    fn try_from(text: String) -> Result<Self, ModelError> {
        object_id(text).map(Self)
    }
}

impl RepoPath {
    /// Refuses a path that is empty or absolute, leaves the Repository or could be spelt shorter.
    pub fn new(text: &str) -> Result<Self, ModelError> {
        text.to_owned().try_into()
    }
}

impl TryFrom<String> for RepoPath {
    type Error = ModelError;

    fn try_from(text: String) -> Result<Self, ModelError> {
        if text.is_empty() {
            Err(ModelError::EmptyPath)
        } else if text.starts_with('/') {
            Err(ModelError::AbsolutePath(text))
        } else if text.contains('\0') || text.split('/').any(|s| matches!(s, "" | "." | "..")) {
            Err(ModelError::PathSegment(text))
        } else {
            Ok(Self(text))
        }
    }
}

/// Refuses two neighbours at one path, in a list that is sorted by path.
pub(super) fn refuse_path_twice<T>(
    sorted: &[T],
    path: impl Fn(&T) -> &RepoPath,
) -> Result<(), ModelError> {
    for pair in sorted.windows(2) {
        if let [one, other] = pair
            && path(one) == path(other)
        {
            return Err(ModelError::PathTwice(path(one).clone()));
        }
    }
    Ok(())
}

/// How to read the text of an id again.
macro_rules! text_of {
    ($($id:ident)*) => {$(
        impl $id {
            /// The text it was made from.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $id {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<$id> for String {
            fn from(id: $id) -> Self {
                id.0
            }
        }
    )*};
}

pub(super) use text_of;

text_of!(CommitId BlobId RepoPath);

/// What names a Pull request: its two Commits (D-53). Its JSON is stored and never rebuilt.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PullRequestId {
    /// The Commit it starts from.
    pub base: CommitId,
    /// The Commit it ends with.
    pub head: CommitId,
}

/// One of the two Commits of a Pull request. Its JSON is stored and never rebuilt (D-142).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// The one it starts from.
    Base,
    /// The one it ends with.
    Head,
}

impl std::fmt::Display for Side {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Base => "base",
            Self::Head => "head",
        })
    }
}
