use std::collections::BTreeMap;

use super::{StepNumber, StepsError, refuse_unless_whole};
use crate::change::functions::{FileFunctions, function_changes};
use crate::change::kinds::KindRules;
use crate::model::{
    Diff, FileChange, FileStatus, Kind, Package, RepoPath, Snapshot, StepContents, StepFile,
    StepKey,
};

/// One File of a Step, with what happened in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    change: FileChange,
    functions: FileFunctions,
    package: Package,
}

impl ChangedFile {
    /// What differs in it. Its Hunks go from the top of the File down.
    pub fn change(&self) -> &FileChange {
        &self.change
    }

    /// Its Function changes, and the changed lines outside them.
    pub fn functions(&self) -> &FileFunctions {
        &self.functions
    }

    /// The Package it is in: the one that the head has at that folder, or the base's if the head
    /// has none there (D-81).
    pub fn package(&self) -> &Package {
        &self.package
    }
}

/// One stop in a Pull request: Files that are read together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    number: StepNumber,
    key: StepKey,
    files: Vec<ChangedFile>,
    contents: StepContents,
}

impl Step {
    /// Its place in Reading order.
    pub fn number(&self) -> StepNumber {
        self.number
    }

    /// What names it for as long as marks are stored (D-49).
    pub fn key(&self) -> &StepKey {
        &self.key
    }

    /// What it is about, in words. The Steps of two Packages have the same title.
    pub fn title(&self) -> &'static str {
        match self.key.kind() {
            Kind::Code => "What changed",
            Kind::Tests => "The proof",
            Kind::PaperTrail => "The paper trail",
        }
    }

    /// The Package whose code it holds. None for the proof and the paper trail, which hold those
    /// of every Package.
    pub fn package(&self) -> Option<&Package> {
        match self.key {
            StepKey::Code(_) => self.files.first().map(ChangedFile::package),
            StepKey::Tests | StepKey::PaperTrail => None,
        }
    }

    /// Its Files, by the folder of their Package and then by path.
    pub fn files(&self) -> &[ChangedFile] {
        &self.files
    }

    /// What is stored of it, to tell later whether a mark still counts (D-49).
    pub fn contents(&self) -> &StepContents {
        &self.contents
    }
}

/// The Steps of a Pull request, in Reading order. There is at least one, and together they are
/// the whole Diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Steps(Vec<Step>);

impl Steps {
    /// Numbers the Steps by the order of their keys. Refuses a list that is not the whole Diff,
    /// and an empty Diff.
    fn new(diff: &Diff, files: BTreeMap<StepKey, Vec<ChangedFile>>) -> Result<Self, StepsError> {
        let mut steps = Vec::new();
        let numbers = (1..).filter_map(StepNumber::new);
        for (number, (key, mut files)) in numbers.zip(files) {
            let parts = files.iter().map(|file| StepFile::whole(&file.change));
            let contents = StepContents::new(parts.collect())?;
            // The Diff has them by path, and this keeps that order within a Package.
            files.sort_by(|one, other| one.package.root().cmp(other.package.root()));
            steps.push(Step {
                number,
                key,
                files,
                contents,
            });
        }
        let contents: Vec<_> = steps.iter().map(|step| step.contents.clone()).collect();
        refuse_unless_whole(diff, &contents)?;
        if steps.is_empty() {
            return Err(StepsError::EmptyChange);
        }
        Ok(Self(steps))
    }

    /// The Steps, in order.
    pub fn as_slice(&self) -> &[Step] {
        &self.0
    }

    /// The Step that holds the File with this path in the Diff: the one in the head, or in the
    /// base if it is deleted. In slice 1a no File is in two Steps.
    pub fn holding(&self, path: &RepoPath) -> Option<&Step> {
        self.0.iter().find(|step| {
            let files = step.contents.files();
            files.binary_search_by(|file| file.path().cmp(path)).is_ok()
        })
    }
}

/// The Steps of a Pull request: the code of each Package, then the tests, then the paper trail.
///
/// A File is in the Step of its Kind, by its path in the head, or in the base if it is deleted.
///
/// Refuses a Snapshot of another Commit than the Diff's, a File of the Diff that its Snapshot
/// lacks, and then a Diff with no Files.
pub fn steps_of(
    base: &Snapshot,
    head: &Snapshot,
    diff: &Diff,
    rules: &KindRules,
) -> Result<Steps, StepsError> {
    let functions = function_changes(base, head, diff)?;
    let mut steps: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (change, functions) in diff.files().iter().zip(functions) {
        let package = package_of(change, base, head);
        let key = match rules.kind_of(change.path()) {
            Kind::Code => StepKey::Code(package.root().clone()),
            Kind::Tests => StepKey::Tests,
            Kind::PaperTrail => StepKey::PaperTrail,
        };
        steps.entry(key).or_default().push(ChangedFile {
            change: change.clone(),
            functions,
            package: package.clone(),
        });
    }
    Steps::new(diff, steps)
}

/// The folder is that of the Package the File has in its own Commit, and the Package is the one
/// the head has there, or else the base's (D-81).
fn package_of<'a>(change: &FileChange, base: &'a Snapshot, head: &'a Snapshot) -> &'a Package {
    if *change.status() != FileStatus::Deleted {
        return head.packages().of(change.path());
    }
    let had = base.packages().of(change.path());
    let mut now = head.packages().iter();
    now.find(|package| package.root() == had.root())
        .unwrap_or(had)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CommitId, Content, PullRequestId};

    #[test]
    fn steps_that_leave_a_file_out_can_not_be_made() {
        let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
        let ends = PullRequestId {
            base: commit("b"),
            head: commit("e"),
        };
        let path = RepoPath::new("a.png").unwrap();
        let change = FileChange::new(path.clone(), FileStatus::Added, Content::Binary, vec![]);
        let diff = Diff::new(ends, vec![change.unwrap()], vec![]).unwrap();
        assert_eq!(
            Steps::new(&diff, BTreeMap::new()),
            Err(StepsError::FileNotCovered(path))
        );
    }
}
