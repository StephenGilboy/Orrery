//! What isn't of one Pull request is refused.

use super::*;

const PACKAGES: [(&str, &str); 2] = [("a", "a"), ("b", "b")];

fn pull(files: &[AFile]) -> PullRequest {
    PullRequest::of(&PACKAGES, files)
}

fn other_steps(at: &str) -> Result<Touched, TouchedError> {
    Err(TouchedError::OtherSteps(path(at)))
}

#[test]
fn a_snapshot_of_another_commit_is_refused() {
    let one = pull(&[changed("a/x.rs")]);
    let other = |expected, found| {
        Err(TouchedError::OtherCommit {
            expected: commit(expected),
            found: commit(found),
        })
    };
    let (base, head) = (&one.base, &one.head);
    assert_eq!(touched(head, head, &one.diff, &one.steps), other('b', 'e'));
    assert_eq!(touched(base, base, &one.diff, &one.steps), other('e', 'b'));
    assert_eq!(touched(head, base, &one.diff, &one.steps), other('b', 'e'));
}

#[test]
fn steps_of_another_diff_are_refused_with_the_first_file_that_differs() {
    let of = |files: &[AFile]| pull(files);
    let (x, y, z) = (changed("a/x.rs"), changed("a/y.rs"), changed("b/z.md"));
    let one = of(&[x.clone(), y.clone(), z.clone()]);
    let with = |other: &PullRequest| touched(&one.base, &one.head, &one.diff, &other.steps);
    // One too few, at the start, in between and at the end.
    assert_eq!(with(&of(&[y.clone(), z.clone()])), other_steps("a/x.rs"));
    assert_eq!(with(&of(&[x.clone(), z.clone()])), other_steps("a/y.rs"));
    assert_eq!(with(&of(&[x.clone(), y.clone()])), other_steps("b/z.md"));
    // One too many, the same three ways.
    let more = |at| of(&[x.clone(), y.clone(), z.clone(), changed(at)]);
    for at in ["a/a.rs", "a/xx.rs", "b/zz.rs"] {
        assert_eq!(with(&more(at)), other_steps(at));
    }
    // The same path with other Hunks, and the same Hunks with something else that happened.
    let other = changed_at("a/y.rs", &[(None, Some((3, 4)))]);
    let steps = of(&[x.clone(), other, z.clone()]);
    assert_eq!(with(&steps), other_steps("a/y.rs"));
    let whole = (None, Some((1, 4)));
    let new = of(&[added("a/x.rs", 4)]);
    let old = of(&[changed_at("a/x.rs", &[whole])]);
    let answer = touched(&new.base, &new.head, &new.diff, &old.steps);
    assert_eq!(answer, other_steps("a/x.rs"));
    assert_eq!(with(&one), one.touched());
}

#[test]
fn steps_made_with_other_packages_are_refused() {
    // A deleted File goes by the Packages of the base, and any other by those of the head.
    for file in [
        changed("a/in/x.rs"),
        deleted("a/in/x.rs", 4),
        moved("a/in/was.rs", "a/in/x.rs", &[]),
    ] {
        let files = [file];
        let inner = PullRequest::of(&[("a", "a"), ("a/in", "in")], &files);
        let named = PullRequest::of(&[("a", "a"), ("a/in", "other")], &files);
        // Here the File is in the Package around it, which all of them have.
        let around = PullRequest::of(&[("a", "a")], &files);
        for (one, other) in [(&inner, &named), (&inner, &around), (&around, &inner)] {
            let answer = touched(&one.base, &one.head, &one.diff, &other.steps);
            assert_eq!(answer, other_steps("a/in/x.rs"));
        }
    }
}

#[test]
fn a_deleted_file_names_the_package_that_the_head_has_at_its_folder() {
    let files = [deleted("a/x.rs", 3)];
    let one = PullRequest::new(&[("a", "old")], &[("a", "new")], &files);
    assert_eq!(one.told()[1], "  a [new] +0 -3");
}
