//! What of a Step is folded, and what holds nothing else of it (D-158).

use std::collections::BTreeSet;

use core_rules::change::lines::changes_in;
use core_rules::steps::Step;
use core_rules::world::folded_things;
use proptest::prelude::*;

use super::any_pull_request::any_pull_request;
use super::*;

const PACKAGES: [(&str, &str); 3] = [("workers/x", "x"), ("workers/y", "y"), ("workers/z", "z")];
const A: &str = "workers/x/a.rs";
const B: &str = "workers/x/b.rs";
const RENAMED: &str = "workers/x/new.rs";
const TESTS: &str = "workers/x/test/a.rs";

/// Each File has the Functions `f`, `g` and the test `t` on its lines 1, 3 and 5, and nothing on the
/// others.
fn commit(digit: char, files: &[&str]) -> Snapshot {
    let functions = files.iter().flat_map(|at| {
        let names = [("f", false), ("g", false), ("t", true)];
        names
            .into_iter()
            .zip((1..).step_by(2))
            .map(|((name, is_test), line)| Function {
                id: FunctionId {
                    path: path(at),
                    name: QualifiedName::new(name).unwrap(),
                },
                lines: FunctionLines::new(None, None, LineRange::new(line, line).ok()).unwrap(),
                is_test,
            })
    });
    let with_lines: Vec<_> = files.iter().map(|at| (*at, 20)).collect();
    let empty = snapshot(digit, &PACKAGES, &with_lines);
    Snapshot::new(
        empty.commit().clone(),
        empty.packages().clone(),
        empty.files().to_vec(),
        functions.collect(),
        vec![],
    )
    .unwrap()
}

/// The path that a File had before.
fn old(at: &str) -> &str {
    if at == RENAMED {
        "workers/x/old.rs"
    } else {
        at
    }
}

/// These Files with the lines of each that changed. The one of [`RENAMED`] only got its name.
fn pull_request(files: &[(&str, &[u32])]) -> PullRequest {
    let base: Vec<_> = files.iter().map(|(at, _)| old(*at)).collect();
    let head: Vec<_> = files.iter().map(|(at, _)| *at).collect();
    let (base, head) = (commit('b', &base), commit('e', &head));
    let change = |(at, lines): &(&str, &[u32])| {
        let status = match old(*at) {
            same if same == *at => FileStatus::Modified,
            old => renamed(old),
        };
        let hunks = lines.iter().map(|line| hunk(*line, 1, 1)).collect();
        FileChange::new(path(at), status, Content::Text, hunks).unwrap()
    };
    let ends = PullRequestId {
        base: base.commit().clone(),
        head: head.commit().clone(),
    };
    let diff = Diff::new(ends, files.iter().map(change).collect(), vec![]).unwrap();
    PullRequest::of(base, head, diff)
}

fn function(at: &str, name: &str) -> BlockId {
    BlockId::function(&path(at), &QualifiedName::new(name).unwrap())
}

fn file(at: &str) -> BlockId {
    BlockId::file(&path(at))
}

fn step(of: &PullRequest, number: usize) -> &Step {
    &of.steps.as_slice()[number - 1]
}

/// What is folded of this Step with these folded.
fn of_step(of: &PullRequest, number: usize, folded: &[BlockId]) -> BTreeSet<BlockId> {
    let folded = folded.iter().cloned().collect();
    folded_things(&of.world().unwrap(), step(of, number), &folded)
}

fn set<const N: usize>(ids: [BlockId; N]) -> BTreeSet<BlockId> {
    BTreeSet::from(ids)
}

#[test]
fn a_file_is_folded_with_its_last_change_the_lines_outside_every_function_among_them() {
    let of = pull_request(&[(A, &[1, 3, 9])]);
    let [f, g, a] = [function(A, "f"), function(A, "g"), file(A)];
    for (folded, expected) in [
        (vec![], set([])),
        (vec![f.clone()], set([f.clone()])),
        (vec![f.clone(), g.clone()], set([f.clone(), g.clone()])),
        // The lines outside alone, which have the id of the File.
        (vec![a.clone()], set([])),
        (vec![g.clone(), a.clone()], set([g.clone()])),
        (
            vec![f.clone(), g.clone(), a.clone()],
            set([f, g, a, named("x"), BlockId::system()]),
        ),
    ] {
        assert_eq!(of_step(&of, 1, &folded), expected, "{folded:?}");
    }
}

#[test]
fn a_file_with_changes_in_code_and_in_a_test_needs_both() {
    let of = pull_request(&[(A, &[1, 5])]);
    let [f, t] = [function(A, "f"), function(A, "t")];
    assert_eq!(of_step(&of, 1, std::slice::from_ref(&f)), set([f.clone()]));
    let all = set([f.clone(), t.clone(), file(A), named("x"), BlockId::system()]);
    assert_eq!(of_step(&of, 1, &[f, t]), all);
}

#[test]
fn a_group_is_folded_with_the_last_file_that_the_step_has_in_it() {
    // The tests are another Step, so they keep nothing open.
    let of = pull_request(&[(A, &[1]), (B, &[3]), (TESTS, &[1])]);
    let [f, g] = [function(A, "f"), function(B, "g")];
    assert_eq!(
        of_step(&of, 1, std::slice::from_ref(&f)),
        set([f.clone(), file(A)])
    );
    let all = set([
        f.clone(),
        file(A),
        g.clone(),
        file(B),
        named("x"),
        BlockId::system(),
    ]);
    assert_eq!(of_step(&of, 1, &[f.clone(), g]), all);
    // What is of one Step isn't of the other.
    assert_eq!(of_step(&of, 2, &[f]), set([]));
}

#[test]
fn the_system_is_folded_with_the_last_group_that_the_step_has_a_file_in() {
    let tests = ["workers/x/test/a.rs", "workers/y/test/a.rs"];
    let of = pull_request(&[(tests[0], &[1]), (tests[1], &[1])]);
    let [x, y] = tests.map(|at| function(at, "f"));
    let of_x = set([x.clone(), file(tests[0]), named("x")]);
    assert_eq!(of_step(&of, 1, std::slice::from_ref(&x)), of_x);
    // The third group has nothing of the Step, so it isn't folded.
    let all = &of_x | &set([y.clone(), file(tests[1]), named("y"), BlockId::system()]);
    assert_eq!(of_step(&of, 1, &[x, y]), all);
}

#[test]
fn a_file_without_a_change_is_never_folded_and_neither_is_what_holds_it() {
    let of = pull_request(&[(A, &[1]), (RENAMED, &[])]);
    let f = function(A, "f");
    let folded = [f.clone(), file(RENAMED)];
    assert_eq!(of_step(&of, 1, &folded), set([f, file(A)]));
    let of = pull_request(&[(RENAMED, &[])]);
    assert_eq!(of_step(&of, 1, &[file(RENAMED)]), set([]));
}

#[test]
fn what_is_no_change_of_the_step_folds_nothing() {
    let of = pull_request(&[(A, &[1, 9])]);
    let others = [
        function(A, "g"),
        function(B, "f"),
        named("x"),
        BlockId::system(),
    ];
    assert_eq!(of_step(&of, 1, &others), set([]));
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

    /// Each thing by itself: it has a change of the Step in it, all such are folded, and it has no
    /// File of the Step without one.
    #[test]
    fn a_thing_is_folded_if_all_that_the_step_changed_in_it_is(
        of in any_pull_request(),
        choice in prop::collection::vec(prop::bool::weighted(0.8), 1..200),
    ) {
        let world = of.world().unwrap();
        for step in of.steps.as_slice() {
            let changes: Vec<_> = step.files().iter().map(|file| {
                let ids: Vec<_> = changes_in(file).into_iter().map(|change| change.id).collect();
                (BlockId::file(file.change().path()), ids)
            }).collect();
            let every = changes.iter().flat_map(|(_, ids)| ids);
            let every = every.zip(choice.iter().cycle());
            let folded: &BTreeSet<_> = &every.filter(|(_, is)| **is).map(|(id, _)| id.clone()).collect();
            let is_folded = |files: &[BlockId]| {
                let mut its = changes.iter().filter(|(file, _)| files.contains(file)).peekable();
                its.peek().is_some()
                    && its.all(|(_, ids)| !ids.is_empty() && ids.iter().all(|id| folded.contains(id)))
            };
            let mut expected: BTreeSet<_> = changes.iter().flat_map(|(file, ids)| {
                ids.iter().filter(move |id| *id != file && folded.contains(*id)).cloned()
            }).collect();
            let mut of_all = vec![];
            for group in &world.groups {
                let files: Vec<_> = group.files.iter().map(|file| file.thing.id.clone()).collect();
                let single = files.iter().filter(|file| is_folded(std::slice::from_ref(file)));
                expected.extend(single.cloned());
                expected.extend(is_folded(&files).then(|| group.thing.id.clone()));
                of_all.extend(files);
            }
            expected.extend(is_folded(&of_all).then(BlockId::system));
            prop_assert_eq!(folded_things(&world, step, folded), expected);
        }
    }
}
