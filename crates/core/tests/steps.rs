//! The Steps of a Pull request, and that nothing of its Diff is lost.
#![cfg(test)]

use core_rules::model::{
    CommitId, Content, Diff, FileChange, FileStatus, Hunk, LineRange, PullRequestId, RepoPath,
    StepContents, StepFile,
};
use core_rules::steps::{StepNumber, StepsError, refuse_unless_whole};

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn commit(digit: char) -> CommitId {
    CommitId::new(&digit.to_string().repeat(40)).unwrap()
}

/// The first and last line of one side of a Hunk.
type Ends = Option<(u32, u32)>;

fn hunk((old, new): (Ends, Ends)) -> Hunk {
    let range = |ends: Ends| ends.map(|(first, last)| LineRange::new(first, last).unwrap());
    Hunk::new(range(old), range(new)).unwrap()
}

fn renamed(from: &str) -> FileStatus {
    FileStatus::Renamed { from: path(from) }
}

fn changed(at: &str, status: FileStatus, content: Content, hunks: &[(Ends, Ends)]) -> FileChange {
    let hunks = hunks.iter().copied().map(hunk).collect();
    FileChange::new(path(at), status, content, hunks).unwrap()
}

fn diff(files: Vec<FileChange>) -> Diff {
    let ends = PullRequestId {
        base: commit('b'),
        head: commit('e'),
    };
    Diff::new(ends, files, Vec::new()).unwrap()
}

mod the_check {
    use super::*;

    /// Two lines become one.
    const TOP: (Ends, Ends) = (Some((2, 3)), Some((2, 2)));
    /// Two lines are new. Sorted by range this one comes before the others.
    const MIDDLE: (Ends, Ends) = (None, Some((5, 6)));
    /// One line is gone.
    const LAST: (Ends, Ends) = (Some((8, 8)), None);

    /// A File with three Hunks, a renamed one with one, a binary one and one that only moved.
    fn four_files() -> Diff {
        let modified = FileStatus::Modified;
        diff(vec![
            changed(
                "a.rs",
                modified.clone(),
                Content::Text,
                &[TOP, MIDDLE, LAST],
            ),
            changed("b.rs", renamed("old.rs"), Content::Text, &[TOP]),
            changed("c.png", modified, Content::Binary, &[]),
            changed("d.md", renamed("old.md"), Content::Text, &[]),
        ])
    }

    fn part(at: &str, old: Option<&str>, hunks: &[(Ends, Ends)]) -> StepFile {
        let hunks = hunks.iter().copied().map(hunk).collect();
        StepFile::new(path(at), old.map(path), hunks).unwrap()
    }

    fn a(hunks: &[(Ends, Ends)]) -> StepFile {
        part("a.rs", None, hunks)
    }

    fn b() -> StepFile {
        part("b.rs", Some("old.rs"), &[TOP])
    }

    fn c() -> StepFile {
        part("c.png", None, &[])
    }

    fn d() -> StepFile {
        part("d.md", Some("old.md"), &[])
    }

    const ALL: &[(Ends, Ends)] = &[TOP, MIDDLE, LAST];

    /// Checks Steps that hold these Files against the four.
    fn check(steps: Vec<Vec<StepFile>>) -> Result<(), StepsError> {
        let steps: Vec<_> = steps
            .into_iter()
            .map(|files| StepContents::new(files).unwrap())
            .collect();
        refuse_unless_whole(&four_files(), &steps)
    }

    fn not_in_diff(at: &str) -> Result<(), StepsError> {
        Err(StepsError::NotInDiff(path(at)))
    }

    fn not_covered(at: &str, missing: (Ends, Ends)) -> Result<(), StepsError> {
        Err(StepsError::HunkNotCovered {
            path: path(at),
            hunk: hunk(missing),
        })
    }

    fn repeated(at: &str, twice: (Ends, Ends)) -> Result<(), StepsError> {
        Err(StepsError::HunkRepeated {
            path: path(at),
            hunk: hunk(twice),
        })
    }

    #[test]
    fn steps_that_hold_every_file_with_all_its_hunks_are_whole() {
        assert_eq!(check(vec![vec![a(ALL), b(), c(), d()]]), Ok(()));
        assert_eq!(check(vec![vec![d(), b()], vec![c()], vec![a(ALL)]]), Ok(()));
    }

    #[test]
    fn two_steps_may_share_a_file_if_each_has_other_hunks_of_it() {
        let steps = vec![vec![a(&[LAST, TOP]), b()], vec![a(&[MIDDLE]), c(), d()]];
        assert_eq!(check(steps), Ok(()));
    }

    #[test]
    fn a_hunk_in_no_step_is_refused() {
        for (left, missing) in [
            ([MIDDLE, LAST], TOP),
            ([TOP, LAST], MIDDLE),
            ([TOP, MIDDLE], LAST),
        ] {
            let steps = vec![vec![a(&left), b()], vec![c(), d()]];
            assert_eq!(check(steps), not_covered("a.rs", missing));
        }
    }

    #[test]
    fn of_more_than_one_missing_the_first_in_the_diff_is_told() {
        // Sorted by range, the middle Hunk would come first.
        assert_eq!(check(vec![vec![b(), c(), d()]]), not_covered("a.rs", TOP));
        assert_eq!(check(vec![vec![a(ALL), c()]]), not_covered("b.rs", TOP));
        assert_eq!(check(Vec::new()), not_covered("a.rs", TOP));
    }

    #[test]
    fn a_file_with_no_hunks_in_no_step_is_refused() {
        let missing = |at| Err(StepsError::FileNotCovered(path(at)));
        assert_eq!(check(vec![vec![a(ALL), b(), d()]]), missing("c.png"));
        assert_eq!(check(vec![vec![a(ALL), b(), c()]]), missing("d.md"));
    }

    #[test]
    fn a_hunk_in_two_steps_is_refused() {
        let steps = vec![vec![a(ALL), b()], vec![a(&[LAST]), c(), d()]];
        assert_eq!(check(steps), repeated("a.rs", LAST));
        let steps = vec![vec![a(ALL), b()], vec![b(), c(), d()]];
        assert_eq!(check(steps), repeated("b.rs", TOP));
    }

    #[test]
    fn a_file_with_no_hunks_in_two_steps_is_refused() {
        let twice = |at| Err(StepsError::FileRepeated(path(at)));
        let steps = vec![vec![a(ALL), b(), c()], vec![c(), d()]];
        assert_eq!(check(steps), twice("c.png"));
        let steps = vec![vec![a(ALL), b(), d()], vec![c()], vec![d()]];
        assert_eq!(check(steps), twice("d.md"));
    }

    #[test]
    fn what_the_diff_does_not_have_is_refused() {
        let other = (Some((2, 3)), Some((2, 3)));
        for (wrong, at) in [
            (part("e.rs", None, &[TOP]), "e.rs"),
            (part("e.rs", None, &[]), "e.rs"),
            // The old path of a renamed File is not in the Diff as a File of its own.
            (part("old.rs", None, &[TOP]), "old.rs"),
            // Another old path than the Diff's, one too many and one too few.
            (part("b.rs", Some("a.rs"), &[TOP]), "b.rs"),
            (part("b.rs", None, &[TOP]), "b.rs"),
            (part("a.rs", Some("old.rs"), ALL), "a.rs"),
            (part("d.md", None, &[]), "d.md"),
            // A Hunk that isn't there, alone, beside one that is, and in a File that has none.
            (a(&[other]), "a.rs"),
            (a(&[MIDDLE, other]), "a.rs"),
            (part("c.png", None, &[TOP]), "c.png"),
            // A File with Hunks, listed as if it had none.
            (a(&[]), "a.rs"),
        ] {
            assert_eq!(
                check(vec![vec![wrong.clone()]]),
                not_in_diff(at),
                "{wrong:?}"
            );
        }
    }

    #[test]
    fn what_is_not_in_the_diff_is_told_before_what_is_repeated_and_that_before_what_is_missing() {
        // One File with both faults, and Hunks left out besides.
        let other = (None, Some((9, 9)));
        let steps = vec![vec![a(&[TOP])], vec![a(&[TOP, other])]];
        assert_eq!(check(steps), not_in_diff("a.rs"));
        let steps = vec![vec![a(&[TOP])], vec![a(&[TOP])]];
        assert_eq!(check(steps), repeated("a.rs", TOP));
        // Two Files: the Steps are gone through in the order given.
        let unknown = || part("e.rs", None, &[]);
        let steps = vec![vec![c()], vec![c()], vec![unknown()]];
        assert_eq!(check(steps), Err(StepsError::FileRepeated(path("c.png"))));
        let steps = vec![vec![c()], vec![unknown()], vec![c()]];
        assert_eq!(check(steps), not_in_diff("e.rs"));
    }

    #[test]
    fn a_diff_with_no_files_is_covered_by_no_steps_only() {
        assert_eq!(refuse_unless_whole(&diff(Vec::new()), &[]), Ok(()));
        let steps = [StepContents::new(vec![c()]).unwrap()];
        let answer = refuse_unless_whole(&diff(Vec::new()), &steps);
        assert_eq!(answer, not_in_diff("c.png"));
    }
}

#[test]
fn the_numbers_of_steps_start_at_1() {
    assert_eq!(StepNumber::new(0), None);
    assert_eq!(StepNumber::new(1).unwrap().get(), 1);
    assert_eq!(StepNumber::new(12).unwrap().to_string(), "12");
    assert!(StepNumber::new(2) < StepNumber::new(10));
}
