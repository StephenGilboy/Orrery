use std::fmt;

use super::MapError;
use crate::model::{GroupId, PackageRoot, QualifiedName, RepoPath, ShortName};

/// Ends the path in a Function's id. No path holds it or ends in `/`.
const AFTER_PATH: &str = "//";

/// What a group's id has after `group:` (D-140). A name or a folder comes after the first two.
const NAMED: &str = "named:";
const ALONE: &str = "alone:";
const SHARED: &str = "shared";
const ROOT: &str = "root";

/// What names a thing on the map, the same in any two Pull requests (D-61).
///
/// Ids are made and read back only here, so nothing else has to know what is in one. The text of
/// an id is stored with the slots and never rebuilt (D-68). Packages are ordered by path, the
/// root first, and groups in the order of D-124.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId(Named);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Named {
    Package(PackageRoot),
    File(RepoPath),
    Function(RepoPath, QualifiedName),
    System,
    Group(GroupId),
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

    /// The id of the System, which the slots of its groups are under.
    pub fn system() -> Self {
        Self(Named::System)
    }

    /// The id of a group of Packages.
    pub fn group(id: &GroupId) -> Self {
        Self(Named::Group(id.clone()))
    }

    pub(crate) fn is_package(&self) -> bool {
        matches!(self.0, Named::Package(_))
    }

    pub(crate) fn is_function(&self) -> bool {
        matches!(self.0, Named::Function(..))
    }

    /// The path and the name in the id of a Function. None for any other.
    pub(crate) fn as_function(&self) -> Option<(&RepoPath, &QualifiedName)> {
        match &self.0 {
            Named::Function(path, name) => Some((path, name)),
            _ => None,
        }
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
        "system" => rest.is_empty().then_some(Named::System),
        "group" => group(rest).map(Named::Group),
        _ => None,
    }
}

fn group(text: &str) -> Option<GroupId> {
    if let Some(name) = text.strip_prefix(NAMED) {
        return ShortName::new(name).ok().map(GroupId::Named);
    }
    if let Some(folder) = text.strip_prefix(ALONE) {
        return RepoPath::new(folder).ok().map(GroupId::Alone);
    }
    match text {
        SHARED => Some(GroupId::Shared),
        ROOT => Some(GroupId::Root),
        _ => None,
    }
}

impl fmt::Display for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Named::Package(root) => write!(f, "package:{root}"),
            Named::File(path) => write!(f, "file:{path}"),
            Named::Function(path, name) => write!(f, "function:{path}{AFTER_PATH}{name}"),
            Named::System => f.write_str("system:"),
            Named::Group(GroupId::Named(name)) => write!(f, "group:{NAMED}{name}"),
            Named::Group(GroupId::Alone(folder)) => write!(f, "group:{ALONE}{folder}"),
            Named::Group(GroupId::Shared) => write!(f, "group:{SHARED}"),
            Named::Group(GroupId::Root) => write!(f, "group:{ROOT}"),
        }
    }
}
