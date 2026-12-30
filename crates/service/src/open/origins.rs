//! Where the new Functions of a Pull request came from (D-183, D-192, D-206).

use std::collections::BTreeMap;
use std::sync::Arc;

use core_rules::change::origins::{FileSide, Origin, comes_from};
use core_rules::map::BlockId;
use core_rules::model::{BlobId, FileChange, FunctionEdit, FunctionId, RepoPath, Snapshot};
use core_rules::steps::Steps;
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
/// these are read, one after the other. One that is too large has none.
pub(super) fn origins(
    base: &Snapshot,
    head: &Snapshot,
    steps: &Steps,
    read: impl Fn(&BlobId) -> Result<Blob, RepoError>,
) -> (Origins, Vec<Unread>) {
    let mut origins = Origins::default();
    let mut unread = vec![];
    for file in steps.as_slice().iter().flat_map(|step| step.files()) {
        let change = file.change();
        let mut functions = file.functions().changes().iter();
        let has_new = functions.any(|function| function.edit() == FunctionEdit::Added);
        let Some(old_path) = change.base_path().filter(|_| has_new) else {
            continue;
        };
        if base.functions_in(old_path).is_empty() {
            continue;
        }
        let sides = [(base, old_path), (head, change.path())];
        match of_file(change, sides, &read) {
            Ok(found) => origins.0.extend(found),
            Err(reason) => unread.push(Unread {
                path: change.path().clone(),
                reason,
            }),
        }
    }
    (origins, unread)
}

/// Those of one File, which has these paths in the base and in the head.
fn of_file(
    change: &FileChange,
    sides: [(&Snapshot, &RepoPath); 2],
    read: impl Fn(&BlobId) -> Result<Blob, RepoError>,
) -> Result<Vec<(BlockId, CameFrom)>, String> {
    let mut texts = [vec![], vec![]];
    for (text, (snapshot, path)) in texts.iter_mut().zip(sides) {
        let Some(file) = snapshot.file(path) else {
            return Ok(vec![]);
        };
        match read(file.blob()).map_err(|error| error.to_string())? {
            Blob::Bytes(bytes) => *text = bytes,
            Blob::TooLarge(_) => return Ok(vec![]),
        }
    }
    let [(base, old_path), (head, path)] = sides;
    let [old_text, text] = &texts;
    let old = FileSide {
        functions: base.functions_in(old_path),
        text: old_text,
    };
    let new = FileSide {
        functions: head.functions_in(path),
        text,
    };
    let found = comes_from(change, old, new).map_err(|error| error.to_string())?;

    // Each name is held once, since a File made for it can have very many that came from one.
    let mut known = BTreeMap::new();
    let origins = found.into_iter().map(|origin| {
        let Origin {
            function,
            from,
            kind,
        } = origin;
        let from = known.entry(from).or_insert_with_key(|name| {
            Arc::new(FunctionId {
                path: old_path.clone(),
                name: name.clone(),
            })
        });
        let from = CameFrom {
            function: Arc::clone(from),
            kind,
        };
        (BlockId::function(path, &function), from)
    });
    Ok(origins.collect())
}
