//! What a Pull request touched, as a list: every Package under the folder it stands in, and in
//! those that were touched the changed Files by Step, with their Function changes (D-181, D-187).
//!
//! It says nothing of rows, of what is open or of how much is shown.

mod error;
mod list;

use std::collections::BTreeMap;

pub use error::TouchedError;
pub use list::{
    ChangedLines, Folder, PackageName, StepFiles, Touched, TouchedFile, TouchedFunction,
    TouchedPackage,
};

use crate::change::lines::{ChangedPart, changes_in};
use crate::map::BlockId;
use crate::model::{
    CommitId, Diff, FileChange, FileStatus, Kind, Package, PackageRoot, RepoPath, Snapshot,
};
use crate::steps::{ChangedFile, Step, Steps};
use crate::world::Presence;

/// Every Package of the two Commits, with what the Pull request changed in it.
///
/// Refuses a Snapshot of another Commit than the Diff's, and Steps that don't have the Files of
/// the Diff in the Packages of the Snapshots.
pub fn touched(
    base: &Snapshot,
    head: &Snapshot,
    diff: &Diff,
    steps: &Steps,
) -> Result<Touched, TouchedError> {
    let ends = diff.pull_request();
    refuse_other_commit(&ends.base, base)?;
    refuse_other_commit(&ends.head, head)?;
    let mut packages = packages(base, head);
    refuse_other_steps(diff, steps, |file| {
        // By the rule of D-81, which the Steps go by too.
        let side = match file.change().status() {
            FileStatus::Deleted => base,
            _ => head,
        };
        let folder = side.packages().of(file.change().path()).root();
        let package = packages.get(folder).map(|found| found.package);
        package == Some(file.package())
    })?;

    for step in steps.as_slice() {
        // The Files of a Step are sorted by the folder of their Package.
        let files = step.files();
        for files in files.chunk_by(|one, other| one.package().root() == other.package().root()) {
            let Some(folder) = files.first().map(|file| file.package().root()) else {
                continue;
            };
            if let Some(found) = packages.get_mut(folder) {
                found.steps.push(step_files(step, folder, files));
            }
            for file in files.iter().map(ChangedFile::change) {
                let before = file.base_path().map(|path| base.packages().of(path).root());
                if let Some(before) = before.filter(|before| *before != folder)
                    && let Some(found) = packages.get_mut(before)
                {
                    found.moved_out.push(file.path().clone());
                }
            }
        }
    }
    by_folder(packages)
}

fn refuse_other_commit(expected: &CommitId, snapshot: &Snapshot) -> Result<(), TouchedError> {
    if expected == snapshot.commit() {
        return Ok(());
    }
    Err(TouchedError::OtherCommit {
        expected: expected.clone(),
        found: snapshot.commit().clone(),
    })
}

/// Refuses Steps whose Files are not those of the Diff, or not in their own Package.
fn refuse_other_steps(
    diff: &Diff,
    steps: &Steps,
    is_in_its_package: impl Fn(&ChangedFile) -> bool,
) -> Result<(), TouchedError> {
    let files = steps.as_slice().iter().flat_map(Step::files);
    let mut files: Vec<_> = files.collect();
    files.sort_by(|one, other| one.change().path().cmp(other.change().path()));
    let mut expected = diff.files().iter();
    for file in files {
        let change = expected.next();
        if change != Some(file.change()) || !is_in_its_package(file) {
            // Of two different ones the first by path is the one that the other side lacks.
            let paths = [Some(file.change()), change].into_iter().flatten();
            let first = paths.map(FileChange::path).min();
            let first = first.unwrap_or(file.change().path());
            return Err(TouchedError::OtherSteps(first.clone()));
        }
    }
    match expected.next() {
        None => Ok(()),
        Some(missing) => Err(TouchedError::OtherSteps(missing.path().clone())),
    }
}

/// A Package of either Commit, with what was found to have changed in it.
struct Found<'a> {
    /// As the head has it, or as the base does if only that has one at this folder.
    package: &'a Package,
    presence: Presence,
    steps: Vec<StepFiles>,
    moved_out: Vec<RepoPath>,
}

/// Every Package of the two Commits by its folder. Nothing has changed in them yet.
fn packages<'a>(base: &'a Snapshot, head: &'a Snapshot) -> BTreeMap<&'a PackageRoot, Found<'a>> {
    let mut found = BTreeMap::new();
    let mut add = |package: &'a Package, presence| {
        let new = Found {
            package,
            presence,
            steps: vec![],
            moved_out: vec![],
        };
        found.insert(package.root(), new).is_some()
    };
    for package in base.packages().iter() {
        add(package, Presence::OnlyBase);
    }
    for package in head.packages().iter() {
        if add(package, Presence::OnlyHead) {
            add(package, Presence::InBoth);
        }
    }
    found
}

/// What a Step has of the Package at this folder.
fn step_files(step: &Step, folder: &PackageRoot, files: &[ChangedFile]) -> StepFiles {
    let kind = step.key().kind();
    let files: Vec<_> = files
        .iter()
        .map(|file| touched_file(file, folder, kind))
        .collect();
    StepFiles {
        step: step.number(),
        kind,
        lines: files.iter().map(|file| file.lines).sum(),
        files,
    }
}

fn touched_file(file: &ChangedFile, folder: &PackageRoot, kind: Kind) -> TouchedFile {
    let change = file.change();
    let path = change.path();
    let functions = match kind {
        Kind::Code => functions_of(file),
        Kind::Tests | Kind::PaperTrail => vec![],
    };
    TouchedFile {
        id: BlockId::file(path),
        path: path.clone(),
        in_package: within(folder, path).to_owned(),
        status: change.status().clone(),
        lines: ChangedLines {
            added: change.added(),
            removed: change.removed(),
        },
        functions,
    }
}

fn functions_of(file: &ChangedFile) -> Vec<TouchedFunction> {
    let changes = changes_in(file).into_iter();
    let functions = changes.filter_map(|one| match one.part {
        ChangedPart::Function(change) => Some(TouchedFunction { id: one.id, change }),
        ChangedPart::Outside { .. } => None,
    });
    functions.collect()
}

/// The path of a File from this folder on.
fn within<'a>(folder: &PackageRoot, path: &'a RepoPath) -> &'a str {
    let path = path.as_str();
    let PackageRoot::Folder(folder) = folder else {
        return path;
    };
    let rest = path.strip_prefix(folder.as_str());
    rest.and_then(|rest| rest.strip_prefix('/')).unwrap_or(path)
}

/// Puts each Package under the folder it stands in. They come by path and stay so.
fn by_folder(mut packages: BTreeMap<&PackageRoot, Found<'_>>) -> Result<Touched, TouchedError> {
    let root = packages.remove(&PackageRoot::Repository);
    let root = root.ok_or(TouchedError::NoRoot)?;
    let root = touched_package(root.package.name(), root);
    let mut folders: BTreeMap<Option<&str>, Folder> = BTreeMap::new();
    for (holds, found) in packages {
        let PackageRoot::Folder(path) = holds else {
            continue;
        };
        let (above, name) = match path.as_str().rsplit_once('/') {
            Some((above, name)) => (Some(above), name),
            None => (None, path.as_str()),
        };
        let folder = folders.entry(above).or_insert_with(|| Folder {
            // What is above a folder of the Repository is a path too.
            path: above.and_then(|above| RepoPath::new(above).ok()),
            touched: vec![],
            others: vec![],
        });
        let is_touched = !found.steps.is_empty()
            || !found.moved_out.is_empty()
            || found.presence != Presence::InBoth;
        if is_touched {
            folder.touched.push(touched_package(name, found));
        } else {
            folder.others.push(package_name(name, found.package));
        }
    }
    Ok(Touched {
        folders: folders.into_values().collect(),
        root,
    })
}

fn touched_package(folder: &str, found: Found<'_>) -> TouchedPackage {
    let mut moved_out = found.moved_out;
    moved_out.sort();
    TouchedPackage {
        name: package_name(folder, found.package),
        presence: found.presence,
        lines: found.steps.iter().map(|step| step.lines).sum(),
        steps: found.steps,
        moved_out,
    }
}

fn package_name(folder: &str, package: &Package) -> PackageName {
    let manifest = package.name();
    PackageName {
        root: package.root().clone(),
        folder: folder.to_owned(),
        manifest: (manifest != folder).then(|| manifest.to_owned()),
    }
}
