use std::collections::BTreeSet;

use super::StepsError;
use crate::model::{Diff, Hunk, RepoPath, StepContents};

/// What has to be in exactly one Step: a Hunk of a File, or a File that has none.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Part<'a> {
    path: &'a RepoPath,
    old_path: Option<&'a RepoPath>,
    hunk: Option<Hunk>,
}

/// Refuses Steps that are not the whole Diff: every Hunk in exactly one of them, and every File
/// that has no Hunks too. Two Steps may share a File if each has other Hunks of it.
///
/// It takes only what the Steps hold, so it can't repeat a mistake that was made in making them.
/// What the Diff doesn't have or what is repeated is told as the Steps are gone through, and only
/// then the first thing that is missing.
pub fn refuse_unless_whole(diff: &Diff, steps: &[StepContents]) -> Result<(), StepsError> {
    let files = diff.files().iter();
    let expected: Vec<_> = files
        .flat_map(|file| parts(file.path(), file.old_path(), file.hunks()))
        .collect();
    let known: BTreeSet<_> = expected.iter().copied().collect();

    let mut read = BTreeSet::new();
    for file in steps.iter().flat_map(StepContents::files) {
        let parts = || parts(file.path(), file.old_path(), file.hunks());
        if !parts().all(|part| known.contains(&part)) {
            return Err(StepsError::NotInDiff(file.path().clone()));
        }
        if let Some(part) = parts().find(|part| !read.insert(*part)) {
            let path = part.path.clone();
            return Err(match part.hunk {
                Some(hunk) => StepsError::HunkRepeated { path, hunk },
                None => StepsError::FileRepeated(path),
            });
        }
    }

    match expected.iter().find(|part| !read.contains(part)) {
        None => Ok(()),
        Some(part) => {
            let path = part.path.clone();
            Err(match part.hunk {
                Some(hunk) => StepsError::HunkNotCovered { path, hunk },
                None => StepsError::FileNotCovered(path),
            })
        }
    }
}

/// The parts of a File: its Hunks, or itself if it has none.
fn parts<'a>(
    path: &'a RepoPath,
    old_path: Option<&'a RepoPath>,
    hunks: &'a [Hunk],
) -> impl Iterator<Item = Part<'a>> {
    let itself = hunks.is_empty().then_some(None);
    let hunks = hunks.iter().copied().map(Some);
    itself.into_iter().chain(hunks).map(move |hunk| Part {
        path,
        old_path,
        hunk,
    })
}
