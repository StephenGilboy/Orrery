//! Which Packages stand together on the first level of the zoom (D-124).

use std::collections::BTreeMap;
use std::fmt;

use super::{ModelError, Package, PackageKind, PackageRoot, Packages, RepoPath};

/// The folder whose direct folders are Workers.
const WORKERS: &str = "workers";
const START: &str = "motif-";
/// The endings that make a Library of Packages without a Worker.
const LIBRARY_ENDINGS: [&str; 2] = ["-core", "-wasm"];
const WORKER_ENDING: &str = "-worker";
/// What the shared packages are shown under.
const SHARED: &str = "Shared packages";

/// What the Packages of one Application or Library have in common: the name in the manifest
/// without its npm scope, `motif-` at the start and one of `-core`, `-wasm` and `-worker` at the
/// end. So `@polyphony/motif-fugue` and `fugue-core` are both `fugue`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShortName(String);

impl ShortName {
    /// Reads a short name again from its text, which is taken as it is. Refuses an empty one.
    pub fn new(text: &str) -> Result<Self, ModelError> {
        if text.is_empty() {
            return Err(ModelError::EmptyName);
        }
        Ok(Self(text.to_owned()))
    }

    /// The short name itself, such as `fugue` for the Package `fugue-core`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The short name of a Package, and whether `-core` or `-wasm` was left out of it.
    fn of(package: &Package) -> (Self, bool) {
        let name = without_scope(package);
        let name = something(name.strip_prefix(START)).unwrap_or(name);
        let without = |ending: &str| something(name.strip_suffix(ending));
        if let Some(short) = LIBRARY_ENDINGS.into_iter().find_map(without) {
            (Self(short.to_owned()), true)
        } else {
            let short = without(WORKER_ENDING).unwrap_or(name);
            (Self(short.to_owned()), false)
        }
    }

    /// As it is shown: with spaces for `-` and a capital at the start.
    fn shown(&self) -> String {
        let spaced = self.0.replace('-', " ");
        let mut characters = spaced.chars();
        let first = characters.next().into_iter().flat_map(char::to_uppercase);
        first.chain(characters).collect()
    }
}

impl fmt::Display for ShortName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The name in the manifest, without the scope of an npm Package. A crate has none (D-76).
fn without_scope(package: &Package) -> &str {
    let name = package.name();
    if package.kind() != PackageKind::Npm || !name.starts_with('@') {
        return name;
    }
    something(name.split_once('/').map(|(_, rest)| rest)).unwrap_or(name)
}

/// What is left of a name, if anything is.
fn something(rest: Option<&str>) -> Option<&str> {
    rest.filter(|rest| !rest.is_empty())
}

/// What names a group of Packages, the same in any two Pull requests while it is an Application
/// or a Library.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupId {
    /// An Application or a Library. Which of the two is not in the id, so a Library that gets a
    /// Worker keeps it.
    Named(ShortName),
    /// The one Package in this folder, where there is no Application and no Library.
    Alone(RepoPath),
    /// The Packages that belong to no Application or Library, where there is one.
    Shared,
    /// The root of the Repository.
    Root,
}

/// What a group of Packages is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroupKind {
    /// Packages of one short name, with a Worker among them.
    Application,
    /// Packages of one short name without a Worker, one of them a `-core` or a `-wasm`.
    Library,
    /// One Package, where there is no Application and no Library.
    Alone,
    /// The shared packages.
    Shared,
    /// The root of the Repository.
    Root,
}

/// Packages that stand in one cube on the first level of the zoom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageGroup {
    id: GroupId,
    kind: GroupKind,
    name: String,
    packages: Vec<Package>,
}

impl PackageGroup {
    /// What names it.
    pub fn id(&self) -> &GroupId {
        &self.id
    }

    /// What it is.
    pub fn kind(&self) -> GroupKind {
        self.kind
    }

    /// The name it is shown under. Two groups may be shown alike, but their ids differ.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its Packages, by their folder. There is always one.
    pub fn packages(&self) -> &[Package] {
        &self.packages
    }
}

/// The Packages that have one short name, each with its folder.
#[derive(Default)]
struct Namesakes<'a> {
    has_worker: bool,
    has_library_ending: bool,
    packages: Vec<(&'a RepoPath, &'a Package)>,
}

/// Puts every Package of the two Commits in one group, by the rule of D-124. One that is in the
/// same folder of both counts once, as it is in the head.
///
/// The Applications and Libraries come first by their short name, or the Packages alone by their
/// folder; then the shared packages, if there are any; then the root.
pub fn group_packages(base: &Packages, head: &Packages) -> Vec<PackageGroup> {
    let mut by_folder = BTreeMap::new();
    for package in base.iter().chain(head.iter()) {
        by_folder.insert(package.root(), package);
    }

    let mut root = vec![];
    let mut by_name: BTreeMap<ShortName, Namesakes<'_>> = BTreeMap::new();
    for (holds, package) in by_folder {
        let PackageRoot::Folder(folder) = holds else {
            root.push(package);
            continue;
        };
        let (name, had_library_ending) = ShortName::of(package);
        let namesakes = by_name.entry(name).or_default();
        namesakes.has_worker |= is_worker(folder);
        namesakes.has_library_ending |= had_library_ending;
        namesakes.packages.push((folder, package));
    }

    let mut groups = vec![];
    let mut others = vec![];
    for (name, namesakes) in by_name {
        let kind = if namesakes.has_worker {
            GroupKind::Application
        } else if namesakes.has_library_ending {
            GroupKind::Library
        } else {
            others.extend(namesakes.packages);
            continue;
        };
        let packages = namesakes.packages.into_iter().map(|(_, package)| package);
        let shown = name.shown();
        groups.push(group(GroupId::Named(name), kind, &shown, packages));
    }

    others.sort_by_key(|(folder, _)| *folder);
    if groups.is_empty() {
        groups.extend(others.into_iter().map(|(folder, package)| {
            let id = GroupId::Alone(folder.clone());
            group(id, GroupKind::Alone, package.name(), [package])
        }));
    } else if !others.is_empty() {
        let packages = others.into_iter().map(|(_, package)| package);
        groups.push(group(GroupId::Shared, GroupKind::Shared, SHARED, packages));
    }
    groups.extend(
        root.into_iter()
            .map(|package| group(GroupId::Root, GroupKind::Root, package.name(), [package])),
    );
    groups
}

fn group<'a>(
    id: GroupId,
    kind: GroupKind,
    name: &str,
    packages: impl IntoIterator<Item = &'a Package>,
) -> PackageGroup {
    PackageGroup {
        id,
        kind,
        name: name.to_owned(),
        packages: packages.into_iter().cloned().collect(),
    }
}

/// Whether the folder is directly inside one called `workers`.
fn is_worker(folder: &RepoPath) -> bool {
    let above = folder.as_str().rsplit_once('/').map(|(above, _)| above);
    above.and_then(|above| above.rsplit('/').next()) == Some(WORKERS)
}
