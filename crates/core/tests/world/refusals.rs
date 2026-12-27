//! What must belong together and doesn't.

use super::*;
use core_rules::steps::StepsError;

const NOTHING: &[(&str, &str)] = &[];

fn commit(digit: char, files: &[&str]) -> Snapshot {
    coded(digit, NOTHING, files)
}

#[test]
fn a_snapshot_of_another_commit_is_refused_on_either_side() {
    let pull_request = read_me(commit('b', &[]), commit('e', &[]));
    let other = commit('c', &[]);
    let refused = |opened: Opened<'_>| place_world(&opened, &SlotTable::default()).unwrap_err();
    let error = |of: &Snapshot| WorldError::OtherCommit {
        expected: of.commit().clone(),
        found: other.commit().clone(),
    };
    let opened = pull_request.opened();
    let wrong_base = Opened {
        base: &other,
        ..opened
    };
    let wrong_head = Opened {
        head: &other,
        ..opened
    };
    assert_eq!(refused(wrong_base), error(&pull_request.base));
    assert_eq!(refused(wrong_head), error(&pull_request.head));
}

#[test]
fn steps_of_another_diff_are_refused() {
    let commits = || (commit('b', &["a.rs"]), commit('e', &["a.rs"]));
    let (base, head) = commits();
    let one = PullRequest::new(base, head, &[("a.rs", FileStatus::Modified)]);
    let (base, head) = commits();
    let other = read_me(base, head);
    let mixed = Opened {
        steps: &other.steps,
        ..one.opened()
    };
    let error = StepsError::NotInDiff(path(README));
    assert_eq!(
        place_world(&mixed, &SlotTable::default()),
        Err(WorldError::Steps(error))
    );
}

/// What comes of a Diff that was made for these Files, on Snapshots with others.
fn with_others(
    made_for: [&[&str]; 2],
    changes: &[(&str, FileStatus)],
    given: [&[&str]; 2],
) -> Result<World, WorldError> {
    let [base, head] = made_for;
    let mut pull_request = PullRequest::new(commit('b', base), commit('e', head), changes);
    let [base, head] = given;
    pull_request.base = commit('b', base);
    pull_request.head = commit('e', head);
    pull_request.world()
}

#[test]
fn a_file_of_the_diff_that_its_snapshot_lacks_is_refused() {
    use FileStatus::{Added, Deleted, Modified};
    let missing = |at| Err(WorldError::FileMissing(path(at)));
    let (none, a, b): (&[&str], &[&str], &[&str]) = (&[], &["a.rs"], &["b.rs"]);
    for (made_for, change, given, at) in [
        ([none, a], ("a.rs", Added), [none, none], "a.rs"),
        ([a, none], ("a.rs", Deleted), [none, none], "a.rs"),
        ([a, a], ("a.rs", Modified), [none, a], "a.rs"),
        ([a, a], ("a.rs", Modified), [a, none], "a.rs"),
        ([a, b], ("b.rs", renamed("a.rs")), [none, b], "a.rs"),
        ([a, b], ("b.rs", renamed("a.rs")), [a, none], "b.rs"),
    ] {
        let what = format!("{change:?} on {given:?}");
        assert_eq!(
            with_others(made_for, &[change], given),
            missing(at),
            "{what}"
        );
    }
}

#[test]
fn a_diff_that_says_a_file_came_or_went_that_was_there_all_along_is_refused() {
    use FileStatus::{Added, Deleted};
    let contradiction = |at| Err(WorldError::Contradiction(path(at)));
    let (none, a, b): (&[&str], &[&str], &[&str]) = (&[], &["a.rs"], &["b.rs"]);
    let both: &[&str] = &["a.rs", "b.rs"];
    for (made_for, change, given, at) in [
        ([none, a], ("a.rs", Added), [a, a], "a.rs"),
        ([a, none], ("a.rs", Deleted), [a, a], "a.rs"),
        ([a, b], ("b.rs", renamed("a.rs")), [both, b], "b.rs"),
        ([a, b], ("b.rs", renamed("a.rs")), [a, both], "a.rs"),
    ] {
        let what = format!("{change:?} on {given:?}");
        assert_eq!(
            with_others(made_for, &[change], given),
            contradiction(at),
            "{what}"
        );
    }
}
