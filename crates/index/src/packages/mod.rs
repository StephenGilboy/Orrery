//! Packages, from the manifests of a Commit. Nothing is read or run here (D-03).
//!
//! A Package is a member of a workspace, by the list in the workspace's own file (D-24, D-46).
//! What can't be read or understood is a problem, and the other Packages are still found (D-87).

mod cargo;
mod pattern;
mod problems;

use std::collections::{BTreeMap, BTreeSet};

use core_rules::model::{
    ModelError, Package, PackageKind, PackageRoot, Packages, Problem, RepoPath,
};

use cargo::CargoManifest;
use pattern::Pattern;
use problems::{Problems, Reason};

const CARGO: &str = "Cargo.toml";

/// The most bytes in the name of a Package, as in that of a Function (D-77).
const LONGEST_NAME: usize = 1_000;

/// The Packages of a Commit, and what could not be read or understood on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundPackages {
    /// The root and every Package that was found.
    pub packages: Packages,
    /// By place: for each manifest one problem a reason.
    pub problems: Vec<Problem>,
}

/// What a workspace file lists.
#[derive(Debug, Default)]
struct Listed {
    /// Its member patterns, as they are written.
    patterns: Vec<String>,
    /// How many entries of the list are no text.
    not_text: usize,
}

/// Whether [`find_packages`] wants the bytes of the File at this path.
pub fn is_manifest(path: &RepoPath) -> bool {
    split(path).1 == CARGO
}

/// Finds the Packages of a Commit in its manifests: every File of it for which [`is_manifest`] is
/// true, with its bytes, or none if it is a link or too large. Other Files are passed over.
///
/// All of them are held at once, so the caller limits what they take in all (FU-0047).
///
/// The error is the Core's, for Packages it refuses. No manifest is known that brings it.
pub fn find_packages(
    manifests: &BTreeMap<RepoPath, Option<Vec<u8>>>,
) -> Result<FoundPackages, ModelError> {
    let mut problems = Problems::default();
    let mut crates = Folders::default();
    for (path, bytes) in manifests {
        let (folder, CARGO) = split(path) else {
            continue;
        };
        let read = cargo::read(bytes.as_deref());
        let read = read.map_err(|reason| problems.add(path, reason, 1));
        crates.add(folder, path, read.ok());
    }
    let mut packages = Vec::new();
    for folder in members_of_cargo(&crates, &mut problems) {
        // One that could not be read is a problem already.
        if let Some((path, Some(manifest))) = crates.held.get(&PackageRoot::Folder(folder.clone()))
        {
            let name = manifest.name.as_deref().unwrap_or_default();
            packages.extend(package(
                folder,
                name,
                PackageKind::Crate,
                path,
                &mut problems,
            ));
        }
    }
    Ok(FoundPackages {
        packages: Packages::new(packages)?,
        problems: problems.into_list(),
    })
}

/// The folders that hold a manifest of one sort, with its path and what was read from it, or none
/// if it could not be read.
struct Folders<'a, M> {
    held: BTreeMap<PackageRoot, (&'a RepoPath, Option<M>)>,
    /// The same folders, by the one they are directly in.
    within: BTreeMap<PackageRoot, Vec<RepoPath>>,
}

impl<M> Default for Folders<'_, M> {
    fn default() -> Self {
        Self {
            held: BTreeMap::new(),
            within: BTreeMap::new(),
        }
    }
}

impl<'a, M> Folders<'a, M> {
    fn add(&mut self, folder: PackageRoot, manifest: &'a RepoPath, read: Option<M>) {
        if let PackageRoot::Folder(path) = &folder {
            let (parent, _) = split(path);
            self.within.entry(parent).or_default().push(path.clone());
        }
        self.held.insert(folder, (manifest, read));
    }

    /// The folders that a workspace names, but for its own.
    fn members(
        &self,
        workspace: &PackageRoot,
        listed: &Listed,
        file: &RepoPath,
        problems: &mut Problems,
    ) -> BTreeSet<RepoPath> {
        problems.add(file, Reason::MemberNotText, listed.not_text);
        let mut seen = BTreeSet::new();
        let mut members = BTreeSet::new();
        for text in &listed.patterns {
            let pattern = match Pattern::read(text, workspace) {
                Ok(pattern) => pattern,
                Err(reason) => {
                    problems.add_text(file, reason, text);
                    continue;
                }
            };
            // The same list of folders is not gone through again.
            if !seen.insert(pattern.clone()) {
                continue;
            }
            match pattern {
                Pattern::EachIn(folder) => {
                    members.extend(self.within.get(&folder).into_iter().flatten().cloned());
                }
                Pattern::One(folder) if folder == *workspace => {}
                Pattern::One(folder) => match folder {
                    PackageRoot::Folder(path) if self.holds(&path) => {
                        members.insert(path);
                    }
                    _ => problems.add_text(file, Reason::NoManifest, text),
                },
            }
        }
        members
    }

    fn holds(&self, folder: &RepoPath) -> bool {
        self.held.contains_key(&PackageRoot::Folder(folder.clone()))
    }
}

/// The folders that Cargo workspaces name.
fn members_of_cargo(
    crates: &Folders<'_, CargoManifest>,
    problems: &mut Problems,
) -> BTreeSet<RepoPath> {
    let mut members = BTreeSet::new();
    for (folder, (path, manifest)) in &crates.held {
        let Some(workspace) = manifest.as_ref().and_then(|m| m.workspace.as_ref()) else {
            continue;
        };
        problems.add(path, Reason::Excluded, workspace.excluded);
        match &workspace.members {
            Some(listed) => members.extend(crates.members(folder, listed, path, problems)),
            None => problems.add(path, Reason::MembersNotAList, 1),
        }
    }
    members
}

/// The Package of a member, if its manifest gives it a name.
fn package(
    folder: RepoPath,
    name: &str,
    kind: PackageKind,
    manifest: &RepoPath,
    problems: &mut Problems,
) -> Option<Package> {
    if name.len() > LONGEST_NAME {
        problems.add(manifest, Reason::LongName, 1);
        return None;
    }
    let package = Package::new(folder, name, kind);
    // The kind is never the root here, so what the Core refuses is an empty name.
    package
        .map_err(|_| problems.add(manifest, Reason::NoName, 1))
        .ok()
}

/// The folder a File or a folder is directly in, and its own name.
fn split(path: &RepoPath) -> (PackageRoot, &str) {
    let text = path.as_str();
    let (folder, name) = text.rsplit_once('/').unwrap_or(("", text));
    // The front of a path is one too.
    let folder = PackageRoot::try_from(folder.to_owned()).unwrap_or(PackageRoot::Repository);
    (folder, name)
}

/// A manifest's text, without the byte order mark that some editors put in front.
fn text_of(bytes: Option<&[u8]>) -> Result<&str, Reason> {
    let bytes = bytes.ok_or(Reason::NotRead)?;
    let text = str::from_utf8(bytes).map_err(|_| Reason::NotParsed)?;
    Ok(text.strip_prefix('\u{feff}').unwrap_or(text))
}
