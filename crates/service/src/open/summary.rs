use std::collections::BTreeSet;

use core_rules::change::kinds::KindRules;
use core_rules::model::{
    Diff, DiffGaps, FileChange, Hunk, Kind, LineCount, Problem, PullRequestId, Snapshot,
};
use git::commits::{Message, PullRequest};

use crate::snapshot::FileCount;

/// What a Pull request is, and how much changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Its two Commits.
    pub id: PullRequestId,
    /// Its title, its number and the sections of its message. All of it is text from the
    /// Repository.
    pub message: Message,
    /// What was left out of the Diff or the Snapshots, or could not be read. What holds for both
    /// Commits alike is here once.
    pub problems: Vec<Problem>,
    /// What may be missing from the Diff.
    pub gaps: DiffGaps,
    /// The Files of code.
    pub code: Totals,
    /// The Files of tests.
    pub tests: Totals,
    /// The paper trail.
    pub paper_trail: Totals,
}

/// How much changed in the Files of one Kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totals {
    /// The Files of the Diff, also those with no line that changed.
    pub files: FileCount,
    /// The lines added.
    pub added: LineCount,
    /// The lines removed.
    pub removed: LineCount,
}

impl Summary {
    pub(super) fn of(
        pull_request: PullRequest,
        diff: &Diff,
        snapshots: [&Snapshot; 2],
        rules: &KindRules,
    ) -> Self {
        let totals = |kind| {
            let files = diff.files().iter();
            Totals::of(files.filter(|file| rules.kind_of(file.path()) == kind))
        };
        Self {
            id: pull_request.id,
            message: pull_request.message,
            problems: problems_of(diff, snapshots),
            gaps: diff.gaps(),
            code: totals(Kind::Code),
            tests: totals(Kind::Tests),
            paper_trail: totals(Kind::PaperTrail),
        }
    }
}

fn problems_of(diff: &Diff, snapshots: [&Snapshot; 2]) -> Vec<Problem> {
    let in_snapshots = snapshots.into_iter().flat_map(Snapshot::problems);
    let once: BTreeSet<_> = diff.problems().iter().chain(in_snapshots).collect();
    once.into_iter().cloned().collect()
}

impl Totals {
    fn of<'a>(files: impl Iterator<Item = &'a FileChange>) -> Self {
        let files: Vec<_> = files.collect();
        let sum = |lines: fn(Hunk) -> LineCount| {
            let hunks = files.iter().flat_map(|file| file.hunks());
            hunks.map(|hunk| lines(*hunk)).sum()
        };
        Self {
            files: FileCount::new(files.len() as u64),
            added: sum(Hunk::added),
            removed: sum(Hunk::removed),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use core_rules::model::{CommitId, Packages};

    use super::*;

    /// A search for renames that was cut short is told by the Diff only. To cut it short for real
    /// takes 64 MB of Files.
    #[test]
    fn what_only_the_diff_or_only_one_snapshot_tells_is_told_and_what_all_tell_is_there_once() {
        let problem = |what: &str| Problem {
            what: what.to_owned(),
            place: ".".to_owned(),
            count: NonZeroU32::MIN,
        };
        let told = |own: &str| vec![problem(own), problem("all")];
        let [base, head] = ["b", "e"].map(|digit| CommitId::new(&digit.repeat(40)).unwrap());
        let snapshot = |commit: &CommitId, own: &str| {
            let packages = Packages::new(vec![]).unwrap();
            Snapshot::new(commit.clone(), packages, vec![], vec![], told(own)).unwrap()
        };
        let snapshots = [&snapshot(&base, "base"), &snapshot(&head, "head")];
        let ends = PullRequestId { base, head };
        let diff = Diff::new(ends, vec![], told("diff")).unwrap();
        let expected = ["all", "base", "diff", "head"].map(problem);
        assert_eq!(problems_of(&diff, snapshots), expected);
    }
}
