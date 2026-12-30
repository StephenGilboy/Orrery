use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::ids::refuse_path_twice;
use super::{CommitId, FileEntry, Function, FunctionId, ModelError, Packages, Problem, RepoPath};

/// Everything the app knows about one Commit.
///
/// No two Files have one path and no two Functions one id. Every Function lies inside a File
/// that is here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawSnapshot")]
pub struct Snapshot {
    commit: CommitId,
    packages: Packages,
    files: Vec<FileEntry>,
    functions: Vec<Function>,
    problems: Vec<Problem>,
}

impl Snapshot {
    /// Sorts the Files by path, the Functions by File and then as they stand in it, and the
    /// problems.
    ///
    /// Refuses two Files at one path, two Functions with one id, and a Function whose File is
    /// not here or is shorter than the Function.
    pub fn new(
        commit: CommitId,
        packages: Packages,
        mut files: Vec<FileEntry>,
        mut functions: Vec<Function>,
        mut problems: Vec<Problem>,
    ) -> Result<Self, ModelError> {
        files.sort_by(|one, other| one.path().cmp(other.path()));
        refuse_path_twice(&files, FileEntry::path)?;
        let mut ids = BTreeSet::new();
        for Function { id, lines, .. } in &functions {
            let Some(file) = find(&files, &id.path) else {
                return Err(ModelError::FunctionWithoutFile(id.path.clone()));
            };
            if u64::from(lines.last().get()) > file.lines().get() {
                return Err(ModelError::FunctionOutsideFile(id.name.clone()));
            }
            if !ids.insert(id) {
                return Err(ModelError::FunctionTwice(id.name.clone()));
            }
        }
        functions.sort_by(|one, other| {
            let place = |f: &Function| f.lines.first();
            let by_file = one.id.path.cmp(&other.id.path);
            by_file
                .then(place(one).cmp(&place(other)))
                .then_with(|| one.id.name.cmp(&other.id.name))
        });
        problems.sort();
        Ok(Self {
            commit,
            packages,
            files,
            functions,
            problems,
        })
    }

    /// Which Commit.
    pub fn commit(&self) -> &CommitId {
        &self.commit
    }

    /// Its Packages, and which of them a File is in.
    pub fn packages(&self) -> &Packages {
        &self.packages
    }

    /// Its Files, by path.
    pub fn files(&self) -> &[FileEntry] {
        &self.files
    }

    /// The File at a path.
    pub fn file(&self, path: &RepoPath) -> Option<&FileEntry> {
        find(&self.files, path)
    }

    /// Its Functions, by File and then as they stand in it.
    pub fn functions(&self) -> &[Function] {
        &self.functions
    }

    /// The Functions of one File, as they stand in it.
    pub fn functions_in(&self, path: &RepoPath) -> &[Function] {
        let start = self.functions.partition_point(|f| f.id.path < *path);
        let (_, from) = self.functions.split_at(start);
        let (these, _) = from.split_at(from.partition_point(|f| f.id.path == *path));
        these
    }

    /// The Function with this path and this name.
    pub fn function(&self, id: &FunctionId) -> Option<&Function> {
        let mut in_file = self.functions_in(&id.path).iter();
        in_file.find(|function| function.id == *id)
    }

    /// The same without the Functions of these Files, which stay.
    pub(crate) fn without_functions_of(mut self, files: &BTreeSet<&RepoPath>) -> Self {
        self.functions.retain(|f| !files.contains(&f.id.path));
        self
    }

    /// What was left out or could not be read.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }
}

/// The File at a path, in Files sorted by path.
fn find<'a>(files: &'a [FileEntry], path: &RepoPath) -> Option<&'a FileEntry> {
    let at = files.binary_search_by(|file| file.path().cmp(path)).ok()?;
    files.get(at)
}

#[derive(Deserialize)]
struct RawSnapshot {
    commit: CommitId,
    packages: Packages,
    files: Vec<FileEntry>,
    functions: Vec<Function>,
    problems: Vec<Problem>,
}

impl TryFrom<RawSnapshot> for Snapshot {
    type Error = ModelError;

    fn try_from(raw: RawSnapshot) -> Result<Self, ModelError> {
        Self::new(
            raw.commit,
            raw.packages,
            raw.files,
            raw.functions,
            raw.problems,
        )
    }
}
