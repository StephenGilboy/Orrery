//! Packages, from the manifests of a Commit. Nothing is read or run here (D-03).
//!
//! A Package is a member of a workspace, by the list in the workspace's own file (D-24, D-46).
//! What can't be read or understood is a problem, and the other Packages are still found (D-87).

mod cargo;
mod folders;
mod pattern;
mod problems;

use std::collections::{BTreeMap, BTreeSet};

use core_rules::model::{ModelError, Package, PackageKind, Packages, Problem, RepoPath};

use cargo::CargoManifest;
use folders::{Folder, Folders, split};
use problems::{Mistakes, Problems, Reason};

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

/// Whether [`find_packages`] wants the bytes of the File at this path.
pub fn is_manifest(path: &RepoPath) -> bool {
    split(path.as_str()).1 == CARGO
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
    let mut crates = Vec::new();
    for (file, bytes) in manifests {
        let (path, CARGO) = split(file.as_str()) else {
            continue;
        };
        let read = cargo::read(bytes.as_deref());
        let read = read.map_err(|reason| problems.at(file).add(reason, 1));
        crates.push(Folder {
            path,
            file,
            manifest: read.ok(),
        });
    }
    let crates = Folders::new(crates);
    let mut packages = Vec::new();
    for path in members_of_cargo(&crates, &mut problems) {
        // One that could not be read is a problem already.
        if let Some(folder) = crates.at(path)
            && let Some(manifest) = &folder.manifest
        {
            let name = manifest.name.as_deref().unwrap_or_default();
            if is_a_name(name, problems.at(folder.file)) {
                packages.push(Package::new(
                    RepoPath::new(path)?,
                    name,
                    PackageKind::Crate,
                )?);
            }
        }
    }
    Ok(FoundPackages {
        packages: Packages::new(packages)?,
        problems: problems.into_list(),
    })
}

/// The folders that Cargo workspaces name.
fn members_of_cargo<'a>(
    crates: &Folders<'a, CargoManifest>,
    problems: &mut Problems<'a>,
) -> BTreeSet<&'a str> {
    let mut members = BTreeSet::new();
    for folder in crates.iter() {
        let Some(workspace) = folder.manifest.as_ref().and_then(|m| m.workspace.as_ref()) else {
            continue;
        };
        let mistakes = problems.at(folder.file);
        mistakes.add(Reason::Excluded, workspace.excluded);
        match &workspace.members {
            Some(listed) => members.extend(crates.members(folder.path, listed, mistakes)),
            None => mistakes.add(Reason::MembersNotAList, 1),
        }
    }
    members
}

/// Whether a manifest gives its Package a name that can be used.
fn is_a_name(name: &str, mistakes: &mut Mistakes) -> bool {
    let wrong = match name.len() {
        0 => Reason::NoName,
        1..=LONGEST_NAME => return true,
        _ => Reason::LongName,
    };
    mistakes.add(wrong, 1);
    false
}

/// A manifest's text.
fn text_of(bytes: Option<&[u8]>) -> Result<&str, Reason> {
    let bytes = bytes.ok_or(Reason::NotRead)?;
    str::from_utf8(bytes).map_err(|_| Reason::NotParsed)
}
