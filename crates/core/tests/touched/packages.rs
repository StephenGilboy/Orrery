//! Packages that only one Commit has, and Files that are in another one than before.

use super::*;

const A: (&str, &str) = ("x/a", "a");
const B: (&str, &str) = ("x/b", "b");
const INNER: (&str, &str) = ("x/a/inner", "inner");

#[test]
fn a_package_that_only_one_commit_has_says_which() {
    let files = [deleted("x/a/a.rs", 4), added("x/b/b.rs", 5)];
    assert_eq!(
        PullRequest::new(&[A], &[B], &files).told(),
        [
            "x/",
            "  a +0 -4, only in the base",
            "    step 1, Code, +0 -4",
            "      a.rs removed +0 -4",
            "  b +5 -0, only in the head",
            "    step 2, Code, +5 -0",
            "      b.rs new +5 -0",
            "  (root) +0 -0",
        ]
    );
}

#[test]
fn a_package_that_only_one_commit_has_is_touched_without_a_changed_file_in_it() {
    let files = [changed("Cargo.toml")];
    let told = |base, head| PullRequest::new(base, head, &files).told();
    assert_eq!(
        told(&[A, B], &[A])[..3],
        ["x/", "  b +0 -0, only in the base", "  not touched: a"]
    );
    assert_eq!(
        told(&[B], &[A, B])[..3],
        ["x/", "  a +0 -0, only in the head", "  not touched: b"]
    );
}

#[test]
fn a_head_without_any_member_has_the_packages_of_the_base_and_the_root() {
    let files = [deleted("x/a/a.rs", 4), changed("x/b/b.rs")];
    assert_eq!(
        PullRequest::new(&[A, B], &[], &files).told(),
        [
            "x/",
            "  a +0 -4, only in the base",
            "    step 2, Code, +0 -4",
            "      a.rs removed +0 -4",
            "  b +0 -0, only in the base, moved out: x/b/b.rs",
            "  (root) +2 -1",
            "    step 1, Code, +2 -1",
            "      x/b/b.rs changed +2 -1",
        ]
    );
}

#[test]
fn a_file_that_moved_to_another_package_stands_there_and_the_one_it_left_is_touched() {
    let files = [moved("x/a/src/f.rs", "x/b/src/f.rs", &[ONE_TO_TWO])];
    assert_eq!(
        PullRequest::of(&[A, B], &files).told(),
        [
            "x/",
            "  a +0 -0, moved out: x/b/src/f.rs",
            "  b +2 -1",
            "    step 1, Code, +2 -1",
            "      src/f.rs moved from x/a/src/f.rs +2 -1",
            "  (root) +0 -0",
        ]
    );
}

#[test]
fn a_file_that_moved_within_its_package_left_nothing() {
    let files = [moved("x/a/f.rs", "x/a/src/f.rs", &[])];
    let told = PullRequest::of(&[A, B], &files).told();
    assert_eq!(
        told[1..4],
        [
            "  a +0 -0",
            "    step 1, Code, +0 -0",
            "      src/f.rs moved from x/a/f.rs +0 -0",
        ]
    );
}

#[test]
fn a_file_can_move_into_the_root_and_out_of_it() {
    let files = [
        moved("x/a/f.rs", "f.rs", &[]),
        moved("g.rs", "x/a/g.rs", &[]),
    ];
    assert_eq!(
        PullRequest::of(&[A], &files).told(),
        [
            "x/",
            "  a +0 -0, moved out: f.rs",
            "    step 2, Code, +0 -0",
            "      g.rs moved from g.rs +0 -0",
            "  (root) +0 -0, moved out: x/a/g.rs",
            "    step 1, Code, +0 -0",
            "      f.rs moved from x/a/f.rs +0 -0",
        ]
    );
}

#[test]
fn a_package_whose_folder_moved_leaves_the_old_one_with_all_its_files_by_path() {
    // The test comes in a later Step than the code, and by path before it.
    let files = [
        moved("x/a/z.rs", "x/b/z.rs", &[]),
        moved("x/a/b.test.ts", "x/b/b.test.ts", &[]),
        moved("x/a/c.md", "x/b/c.md", &[]),
    ];
    let told = PullRequest::new(&[A], &[B], &files).told();
    assert_eq!(
        told[..3],
        [
            "x/",
            "  a +0 -0, only in the base, moved out: x/b/b.test.ts, x/b/c.md, x/b/z.rs",
            "  b +0 -0, only in the head",
        ]
    );
}

#[test]
fn a_file_that_changed_where_a_package_came_or_went_is_moved_out_of_the_one_around_it() {
    let files = [changed("x/a/inner/f.rs")];
    assert_eq!(
        PullRequest::new(&[A], &[A, INNER], &files).told()[..4],
        [
            "x/",
            "  a +0 -0, moved out: x/a/inner/f.rs",
            "x/a/",
            "  inner +2 -1, only in the head",
        ]
    );
    assert_eq!(
        PullRequest::new(&[A, INNER], &[A], &files).told()[..6],
        [
            "x/",
            "  a +2 -1",
            "    step 1, Code, +2 -1",
            "      inner/f.rs changed +2 -1",
            "x/a/",
            "  inner +0 -0, only in the base, moved out: x/a/inner/f.rs",
        ]
    );
}

#[test]
fn the_root_too_loses_a_file_to_a_package_that_came() {
    let files = [changed("x/a/f.rs")];
    let told = PullRequest::new(&[], &[A], &files).told();
    assert_eq!(told[1], "  a +2 -1, only in the head");
    assert_eq!(told[4], "  (root) +0 -0, moved out: x/a/f.rs");
}
