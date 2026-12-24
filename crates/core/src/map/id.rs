use std::fmt;

use super::MapError;
use crate::model::{PackageRoot, QualifiedName, RepoPath};

/// Ends the path in a Function's id. No path holds it or ends in `/`.
const AFTER_PATH: &str = "//";

/// What names a Block, the same in the Scenes of any two Pull requests (D-61).
///
/// Ids are made and read back only here, so nothing else has to know what is in one. The text of
/// an id is stored with the slots and never rebuilt (D-68). Packages are ordered by path, the
/// root first.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId(Named);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Named {
    Package(PackageRoot),
    File(RepoPath),
    Function(RepoPath, QualifiedName),
}

impl BlockId {
    /// The id of a Package.
    pub fn package(root: &PackageRoot) -> Self {
        Self(Named::Package(root.clone()))
    }

    /// The id of a File: its path in the head, or in the base if only the base has it.
    pub fn file(path: &RepoPath) -> Self {
        Self(Named::File(path.clone()))
    }

    /// The id of a Function, from the path its File's id has. For a Function removed from a
    /// renamed File that is the new path, not the one in its `FunctionId`.
    pub fn function(file: &RepoPath, name: &QualifiedName) -> Self {
        Self(Named::Function(file.clone(), name.clone()))
    }

    /// Reads the text of an id again. Refuses any other text.
    pub fn parse(text: &str) -> Result<Self, MapError> {
        named(text)
            .map(Self)
            .ok_or_else(|| MapError::NotABlockId(text.to_owned()))
    }
}

fn named(text: &str) -> Option<Named> {
    let (kind, rest) = text.split_once(':')?;
    match kind {
        "package" => rest.to_owned().try_into().ok().map(Named::Package),
        "file" => RepoPath::new(rest).ok().map(Named::File),
        "function" => {
            let (path, name) = rest.split_once(AFTER_PATH)?;
            let path = RepoPath::new(path).ok()?;
            Some(Named::Function(path, QualifiedName::new(name).ok()?))
        }
        _ => None,
    }
}

impl fmt::Display for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Named::Package(root) => write!(f, "package:{root}"),
            Named::File(path) => write!(f, "file:{path}"),
            Named::Function(path, name) => write!(f, "function:{path}{AFTER_PATH}{name}"),
        }
    }
}
