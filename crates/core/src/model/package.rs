use std::fmt;

use serde::{Deserialize, Serialize};

use super::{ModelError, RepoPath};

/// The name of the root Package (D-46).
const ROOT_NAME: &str = "(root)";

/// The folder a Package holds. The root of the Repository sorts first, and its text is empty.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum PackageRoot {
    /// The root of the Repository, which no [`RepoPath`] names.
    Repository,
    /// A folder in it.
    Folder(RepoPath),
}

impl PackageRoot {
    /// Whether the File is somewhere below this folder.
    fn contains(&self, file: &RepoPath) -> bool {
        match self {
            Self::Repository => true,
            Self::Folder(folder) => file
                .as_str()
                .strip_prefix(folder.as_str())
                .is_some_and(|rest| rest.starts_with('/')),
        }
    }
}

impl fmt::Display for PackageRoot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Repository => Ok(()),
            Self::Folder(path) => path.fmt(f),
        }
    }
}

impl TryFrom<String> for PackageRoot {
    type Error = ModelError;

    fn try_from(text: String) -> Result<Self, ModelError> {
        if text.is_empty() {
            return Ok(Self::Repository);
        }
        text.try_into().map(Self::Folder)
    }
}

impl From<PackageRoot> for String {
    fn from(root: PackageRoot) -> Self {
        root.to_string()
    }
}

/// What makes a folder a Package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PackageKind {
    /// A member of a Cargo workspace.
    Crate,
    /// A member of a pnpm workspace.
    Npm,
    /// The root of the Repository, whatever it holds itself.
    Root,
}

/// One buildable piece of a Commit: a member of a Cargo or pnpm workspace, or the root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawPackage")]
pub struct Package {
    root: PackageRoot,
    name: String,
    kind: PackageKind,
}

impl Package {
    /// A crate or an npm package, with the name its manifest gives it. The root Package is not
    /// made: [`Packages`] always has it.
    ///
    /// Refuses an empty name, and a folder as the root.
    pub fn new(folder: RepoPath, name: &str, kind: PackageKind) -> Result<Self, ModelError> {
        if name.is_empty() {
            return Err(ModelError::EmptyName);
        }
        if kind == PackageKind::Root {
            return Err(ModelError::RootInFolder(folder));
        }
        Ok(Self {
            root: PackageRoot::Folder(folder),
            name: name.to_owned(),
            kind,
        })
    }

    fn of_the_repository() -> Self {
        Self {
            root: PackageRoot::Repository,
            name: ROOT_NAME.to_owned(),
            kind: PackageKind::Root,
        }
    }

    fn is_root(&self) -> bool {
        self.root == PackageRoot::Repository
    }

    /// The folder it holds.
    pub fn root(&self) -> &PackageRoot {
        &self.root
    }

    /// Its name in its manifest, or `(root)`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What makes it a Package.
    pub fn kind(&self) -> PackageKind {
        self.kind
    }
}

#[derive(Deserialize)]
struct RawPackage {
    root: PackageRoot,
    name: String,
    kind: PackageKind,
}

impl TryFrom<RawPackage> for Package {
    type Error = ModelError;

    fn try_from(raw: RawPackage) -> Result<Self, ModelError> {
        match raw.root {
            PackageRoot::Folder(folder) => Self::new(folder, &raw.name, raw.kind),
            PackageRoot::Repository if raw.name == ROOT_NAME && raw.kind == PackageKind::Root => {
                Ok(Self::of_the_repository())
            }
            PackageRoot::Repository => Err(ModelError::NotTheRoot(raw.name)),
        }
    }
}

/// Every Package of a Commit. The root is always one of them, so every File is in a Package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<Package>", into = "Vec<Package>")]
pub struct Packages {
    root: Package,
    members: Vec<Package>,
}

impl Packages {
    /// Adds the root to these members and sorts them by path. Refuses two at one path, and the
    /// root itself, which would then be there twice.
    pub fn new(members: Vec<Package>) -> Result<Self, ModelError> {
        if members.iter().any(Package::is_root) {
            return Err(ModelError::NotOneRoot);
        }
        Self::with(Package::of_the_repository(), members)
    }

    fn with(root: Package, mut members: Vec<Package>) -> Result<Self, ModelError> {
        members.sort_by(|one, other| one.root.cmp(&other.root));
        for pair in members.windows(2) {
            if let [one, other] = pair
                && let PackageRoot::Folder(folder) = &one.root
                && one.root == other.root
            {
                return Err(ModelError::PathTwice(folder.clone()));
            }
        }
        Ok(Self { root, members })
    }

    /// The Package a File is in: the deepest one whose root contains it (D-46).
    pub fn of(&self, file: &RepoPath) -> &Package {
        // Of two folders that contain one File, the deeper one sorts later.
        let mut from_the_last = self.members.iter().rev();
        from_the_last
            .find(|package| package.root.contains(file))
            .unwrap_or(&self.root)
    }

    /// The root, then the members by path.
    pub fn iter(&self) -> impl Iterator<Item = &Package> {
        std::iter::once(&self.root).chain(&self.members)
    }
}

impl TryFrom<Vec<Package>> for Packages {
    type Error = ModelError;

    fn try_from(packages: Vec<Package>) -> Result<Self, ModelError> {
        let (mut roots, members): (Vec<_>, Vec<_>) =
            packages.into_iter().partition(Package::is_root);
        match (roots.pop(), roots.is_empty()) {
            (Some(root), true) => Self::with(root, members),
            _ => Err(ModelError::NotOneRoot),
        }
    }
}

impl From<Packages> for Vec<Package> {
    fn from(packages: Packages) -> Self {
        std::iter::once(packages.root)
            .chain(packages.members)
            .collect()
    }
}
