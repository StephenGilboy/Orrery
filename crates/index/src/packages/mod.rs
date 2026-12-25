//! Packages, from the manifests of a Commit. Nothing is read or run here (D-03).
//!
//! A Package is a member of a workspace, by the list in the workspace's own file (D-24, D-46).
//! What can't be read or understood is a problem, and the other Packages are still found (D-87).

mod cargo;
mod folders;
mod pattern;
mod pnpm;
mod problems;

use std::collections::{BTreeMap, BTreeSet};

use core_rules::model::{ModelError, Package, PackageKind, Packages, Problem, RepoPath};

use cargo::CargoManifest;
use folders::{Folder, Folders, split};
use problems::{Problems, Reason};

const CARGO: &str = "Cargo.toml";
const NPM: &str = "package.json";
const PNPM: &str = "pnpm-workspace.yaml";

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
    matches!(split(path.as_str()).1, CARGO | NPM | PNPM)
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
    let mut npm = Vec::new();
    let mut pnpm = Vec::new();
    for (file, bytes) in manifests {
        let (path, name) = split(file.as_str());
        let bytes = bytes.as_deref();
        match name {
            CARGO => {
                let read = cargo::read(bytes);
                let read = read.map_err(|reason| problems.at(file).add(reason, 1));
                crates.push(Folder {
                    path,
                    file,
                    manifest: read.ok(),
                });
            }
            // It is read once a workspace names its folder.
            NPM => npm.push(Folder {
                path,
                file,
                manifest: bytes,
            }),
            PNPM => pnpm.push((path, file, bytes)),
            _ => {}
        }
    }
    let crates = Folders::new(crates);
    let npm = Folders::new(npm);
    let mut packages = Vec::new();

    let members = members_of_cargo(&crates, &mut problems);
    for folder in members.iter().filter_map(|path| crates.at(path)) {
        // One that could not be read is a problem already.
        if let Some(manifest) = &folder.manifest {
            let name = manifest.name.as_deref();
            packages.extend(package(folder, name, PackageKind::Crate, &mut problems)?);
        }
    }
    let mut others = BTreeSet::new();
    for (path, file, bytes) in pnpm {
        let mistakes = problems.at(file);
        match pnpm::members(bytes) {
            Ok(Some(listed)) => others.extend(npm.members(path, &listed, mistakes)),
            Ok(None) => mistakes.add(Reason::MembersNotAList, 1),
            Err(reason) => mistakes.add(reason, 1),
        }
    }
    // A folder that both name is a crate, or nothing (D-61).
    for folder in others.difference(&members).filter_map(|path| npm.at(path)) {
        match pnpm::name(folder.manifest) {
            Ok(name) => packages.extend(package(
                folder,
                name.as_deref(),
                PackageKind::Npm,
                &mut problems,
            )?),
            Err(reason) => problems.at(folder.file).add(reason, 1),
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

/// The Package in a folder, if its manifest gives it a name that can be used.
fn package<'a, M>(
    folder: &Folder<'a, M>,
    name: Option<&str>,
    kind: PackageKind,
    problems: &mut Problems<'a>,
) -> Result<Option<Package>, ModelError> {
    let name = name.unwrap_or_default();
    let wrong = match name.len() {
        0 => Reason::NoName,
        1..=LONGEST_NAME => {
            let package = Package::new(RepoPath::new(folder.path)?, name, kind)?;
            return Ok(Some(package));
        }
        _ => Reason::LongName,
    };
    problems.at(folder.file).add(wrong, 1);
    Ok(None)
}

/// A manifest's text.
fn text_of(bytes: Option<&[u8]>) -> Result<&str, Reason> {
    let bytes = bytes.ok_or(Reason::NotRead)?;
    str::from_utf8(bytes).map_err(|_| Reason::NotParsed)
}
