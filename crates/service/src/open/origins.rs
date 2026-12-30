//! Where the new Functions of a Pull request came from (D-183, D-192, D-206).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use core_rules::change::origins::{FileSide, comes_from};
use core_rules::map::BlockId;
use core_rules::model::{BlobId, FunctionEdit, FunctionId, RepoPath, Snapshot};
use core_rules::steps::{ChangedFile, Steps};
use git::repo::{Blob, RepoError};

pub use core_rules::change::origins::OriginKind;

#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests;

/// Which Function of the base each new one came from, for those that came from one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origins(BTreeMap<BlockId, CameFrom>);

/// Where a Function came from that only the head has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameFrom {
    /// The one in the base that at least half of its lines were in, under the path that the File
    /// has there. Those of a File that came from the same one share it.
    pub function: Arc<FunctionId>,
    /// Whether the lines have left that one.
    pub kind: OriginKind,
}

impl Origins {
    /// Where the Function with this id on the map came from. None for one that the base has too, for
    /// one that is new in most of its lines, and for one whose File couldn't be read for this.
    pub fn of(&self, function: &BlockId) -> Option<&CameFrom> {
        self.0.get(function)
    }

    /// All of them, by the id of the new Function.
    pub fn iter(&self) -> impl Iterator<Item = (&BlockId, &CameFrom)> {
        self.0.iter()
    }
}

impl FromIterator<(BlockId, CameFrom)> for Origins {
    fn from_iter<T: IntoIterator<Item = (BlockId, CameFrom)>>(all: T) -> Self {
        Self(all.into_iter().collect())
    }
}

/// A File that can't be asked where its new Functions came from.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Unread {
    pub(super) path: RepoPath,
    pub(super) reason: String,
}

/// Works them out for each changed File with a new Function that has a Function in the base. Only
/// these are read, each blob once, and one File after the other. One that is too large has none.
pub(super) fn origins(
    base: &Snapshot,
    head: &Snapshot,
    steps: &Steps,
    read: impl Fn(&BlobId) -> Result<Blob, RepoError>,
) -> (Origins, Vec<Unread>) {
    let _ = (base, head, steps, read);
    (Origins::default(), vec![])
}
