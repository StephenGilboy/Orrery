//! What a Pull request touched, and the way from a File or a Function to its row there.

use std::sync::Arc;

use core_rules::map::BlockId;
use core_rules::model::{PullRequestId, RepoPath};
use core_rules::touched::{StepFiles, Touched, TouchedFile, TouchedFunction, TouchedPackage};

use super::ReadError;
use crate::api::Service;

/// What a Pull request touched.
///
/// A File whose code couldn't be read in full may lack a Function here, as in the diff and on the
/// map (D-143). [`OpenedPullRequest::read_in_part`](crate::open::OpenedPullRequest::read_in_part)
/// has these Files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TouchedAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// Every Package with what changed in it. Each answer about the same opening shares the same
    /// one (D-145).
    pub touched: Arc<Touched>,
}

/// A File in the list, and what it stands under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoundFile<'a> {
    /// The Package it is in.
    pub package: &'a TouchedPackage,
    /// What its Step has of the Package. The diff of that Step has the File too, but no change in
    /// it if no line changed.
    pub step: &'a StepFiles,
    /// The File.
    pub file: &'a TouchedFile,
}

impl TouchedAnswer {
    /// The File with this path, which is the one it has in the diff and on the map. None if it
    /// didn't change.
    pub fn file(&self, path: &RepoPath) -> Option<FoundFile<'_>> {
        self.files().find(|found| found.file.path == *path)
    }

    /// The Function with this id. None for one that didn't change, and for one in a File of tests
    /// or documents: only the File has a row there.
    pub fn function(&self, id: &BlockId) -> Option<(FoundFile<'_>, &TouchedFunction)> {
        let mut functions = self.files().flat_map(|found| {
            let functions = found.file.functions.iter();
            functions.map(move |function| (found, function))
        });
        functions.find(|(_, function)| function.id == *id)
    }

    fn files(&self) -> impl Iterator<Item = FoundFile<'_>> {
        let folders = self.touched.folders.iter();
        let packages = folders.flat_map(|folder| &folder.touched);
        let packages = packages.chain([&self.touched.root]);
        let steps = packages.flat_map(|package| {
            let steps = package.steps.iter();
            steps.map(move |step| (package, step))
        });
        steps.flat_map(|(package, step)| {
            let files = step.files.iter();
            files.map(move |file| FoundFile {
                package,
                step,
                file,
            })
        })
    }
}

impl Service {
    /// What the open Pull request touched. It was made when that was opened, so this works
    /// nothing out.
    pub fn touched(&self) -> Result<TouchedAnswer, ReadError> {
        let state = self.pull_request().ok_or(ReadError::NotOpen)?;
        Ok(TouchedAnswer {
            pull_request: state.id().clone(),
            touched: state.opened.touched.clone(),
        })
    }
}
