//! What the Pull request changed, in every thing and in what is around it.

use std::time::{Duration, Instant};

use super::*;
use core_rules::steps::StepNumber;
use core_rules::world::{Changed, Thing};

const PACKAGES: [(&str, &str); 2] = [("workers/x", "x"), ("workers/y", "y")];
const FILE: &str = "workers/x/a.rs";

/// Lines 1 and 2 are the doc comment of `f`, 3 its signature and 4 its body, 6 is a test, and
/// the others are in no Function.
fn commit(digit: char, at: &str) -> Snapshot {
    let empty = snapshot(digit, &PACKAGES, &[(at, 20)]);
    let line = |first, last| LineRange::new(first, last).ok();
    let function = |name: &str, lines, is_test| Function {
        id: FunctionId {
            path: path(at),
            name: QualifiedName::new(name).unwrap(),
        },
        lines,
        is_test,
    };
    let functions = vec![
        function(
            "f",
            FunctionLines::new(line(1, 2), line(3, 3), line(4, 4)).unwrap(),
            false,
        ),
        function(
            "t",
            FunctionLines::new(None, None, line(6, 6)).unwrap(),
            true,
        ),
    ];
    let (id, packages) = (empty.commit().clone(), empty.packages().clone());
    Snapshot::new(id, packages, empty.files().to_vec(), functions, vec![]).unwrap()
}

fn changes(at: &str, status: FileStatus, content: Content, hunks: Vec<Hunk>) -> World {
    let from = match &status {
        FileStatus::Renamed { from } => from.as_str().to_owned(),
        _ => at.to_owned(),
    };
    let (base, head) = (commit('b', &from), commit('e', at));
    let change = FileChange::new(path(at), status, content, hunks).unwrap();
    let diff = diff_with(&base, &head, change);
    PullRequest::of(base, head, diff).world().unwrap()
}

/// What changed in `f`, if it is there, in its File, in the group of the File and in the System.
fn levels(world: &World) -> (Option<Changed>, [Changed; 3]) {
    let group = find(world, &named("x"));
    let [file] = group.files.as_slice() else {
        panic!("{:?}", group.files);
    };
    let mut functions = file.functions.iter();
    let function = functions.find(|one| one.name.as_str() == "f");
    let around = [file.thing.changed, group.thing.changed, world.changed];
    (function.map(|one| one.thing.changed), around)
}

#[test]
fn what_changed_in_a_function_is_told_by_its_file_its_group_and_the_system() {
    use Changed::{Code, NotCode, Nothing};
    // The File, the line that changed, and what `f` and all around it say.
    for (at, line, function, around) in [
        (FILE, 1, Some(NotCode), NotCode),
        (FILE, 3, Some(Code), Code),
        (FILE, 4, Some(Code), Code),
        (FILE, 5, Some(Nothing), Code),
        (FILE, 6, Some(Nothing), NotCode),
        ("workers/x/test/a.rs", 4, Some(NotCode), NotCode),
        ("workers/x/test/a.rs", 5, None, NotCode),
        ("workers/x/a.md", 4, Some(NotCode), NotCode),
        ("workers/x/a.md", 5, Some(Nothing), NotCode),
    ] {
        for (removed, added) in [(1, 1), (0, 1), (1, 0)] {
            let world = changes(
                at,
                FileStatus::Modified,
                Content::Text,
                vec![hunk(line, removed, added)],
            );
            let what = format!("line {line} of {at}, {removed} removed and {added} added");
            assert_eq!(levels(&world), (function, [around; 3]), "{what}");
        }
    }
}

#[test]
fn a_file_without_hunks_changed_in_something_else_than_code() {
    let expected = (Some(Changed::Nothing), [Changed::NotCode; 3]);
    for (status, content) in [
        (FileStatus::Modified, Content::Text),
        (FileStatus::Modified, Content::Binary),
        (renamed("workers/x/was.rs"), Content::Text),
    ] {
        let world = changes(FILE, status.clone(), content, vec![]);
        assert_eq!(levels(&world), expected, "{status:?} {content:?}");
    }
}

#[test]
fn a_function_that_came_or_went_with_its_file_is_changed_code() {
    let nothing = |digit| snapshot(digit, &PACKAGES, &[]);
    let whole =
        |status, hunk| FileChange::new(path(FILE), status, Content::Text, vec![hunk]).unwrap();
    let (base, head) = (nothing('b'), commit('e', FILE));
    let diff = diff_with(&base, &head, whole(FileStatus::Added, hunk(1, 0, 20)));
    let added = PullRequest::of(base, head, diff).world().unwrap();
    let (base, head) = (commit('b', FILE), nothing('e'));
    let diff = diff_with(&base, &head, whole(FileStatus::Deleted, hunk(1, 20, 0)));
    let removed = PullRequest::of(base, head, diff).world().unwrap();
    for world in [added, removed] {
        assert_eq!(levels(&world), (Some(Changed::Code), [Changed::Code; 3]));
        // A test that came or went is there too, and is no code.
        let functions = &find(&world, &named("x")).files[0].functions;
        let of_test = functions.iter().find(|one| one.is_test).unwrap();
        assert_eq!(of_test.thing.changed, Changed::NotCode);
    }
}

#[test]
fn the_functions_of_a_file_that_is_no_longer_text_are_gone_and_nothing_is_said_of_them() {
    let (base, head) = (commit('b', FILE), snapshot('e', &PACKAGES, &[(FILE, 0)]));
    let diff = diff_of(&base, &head, &[(FILE, FileStatus::Modified)]);
    let world = PullRequest::of(base, head, diff).world().unwrap();
    let functions = &find(&world, &named("x")).files[0].functions;
    let thing = &functions[0].thing;
    assert_eq!(thing.presence, core_rules::world::Presence::OnlyBase);
    assert_eq!((thing.changed, thing.steps.len()), (Changed::Nothing, 0));
    // The test in it is no change either, so it isn't there.
    assert_eq!(functions.len(), 1);
}

fn numbers(steps: &[StepNumber]) -> Vec<u32> {
    steps.iter().map(|step| step.get()).collect()
}

#[test]
fn everything_says_which_steps_it_holds() {
    // Step 1 is the code of x, 2 that of y, 3 the tests and 4 the paper trail.
    let rows = [
        ("workers/x/a.rs", "f", false),
        ("workers/x/b.rs", "f", false),
        ("workers/x/test/a.rs", "f", false),
        ("workers/y/a.rs", "f", false),
    ];
    let commit = |digit| {
        let files: Vec<_> = rows.iter().map(|(at, ..)| (*at, 20)).collect();
        having(&snapshot(digit, &PACKAGES, &files), &rows)
    };
    let (base, head) = (commit('b'), commit('e'));
    let change = |at: &str| {
        // Every line that has a Function in one of the Files.
        let hunks = vec![hunk(1, 4, 4)];
        FileChange::new(path(at), FileStatus::Modified, Content::Text, hunks).unwrap()
    };
    let changes = [
        README,
        "workers/x/a.rs",
        "workers/x/test/a.rs",
        "workers/y/a.rs",
    ]
    .map(change);
    let ends = PullRequestId {
        base: base.commit().clone(),
        head: head.commit().clone(),
    };
    let diff = Diff::new(ends, changes.to_vec(), vec![]).unwrap();
    let world = PullRequest::of(base, head, diff).world().unwrap();

    assert_eq!(numbers(&world.steps), [1, 2, 3, 4]);
    let (x, y) = (find(&world, &named("x")), find(&world, &named("y")));
    let root = find(&world, &BlockId::group(&GroupId::Root));
    assert_eq!(numbers(&x.thing.steps), [1, 3]);
    assert_eq!(numbers(&y.thing.steps), [2]);
    assert_eq!(numbers(&root.thing.steps), [4]);
    let of_files: Vec<_> = x
        .files
        .iter()
        .map(|file| (file.path.as_str(), numbers(&file.thing.steps)))
        .collect();
    let expected = [
        ("workers/x/a.rs", vec![1]),
        ("workers/x/b.rs", vec![]),
        ("workers/x/test/a.rs", vec![3]),
    ];
    assert_eq!(of_files, expected);
    let of_functions = x
        .files
        .iter()
        .map(|file| numbers(&file.functions[0].thing.steps));
    assert_eq!(of_functions.collect::<Vec<_>>(), [vec![1], vec![], vec![3]]);
}

/// Every thing of a World, each group before its Files and each File before its Functions.
pub(super) fn things(world: &World) -> Vec<&Thing> {
    let mut all = vec![];
    for group in &world.groups {
        all.push(&group.thing);
        for file in &group.files {
            all.push(&file.thing);
            all.extend(file.functions.iter().map(|one| &one.thing));
        }
    }
    all
}

/// A Pull request of 34 Packages with so many Files, each with ten Functions, of which it changes
/// every tenth.
fn large(files: usize) -> PullRequest {
    let folders: Vec<String> = (0..34).map(|n| format!("workers/w{n}")).collect();
    let packages: Vec<_> = folders
        .iter()
        .map(|folder| (folder.as_str(), &folder[8..]))
        .collect();
    let paths: Vec<String> = (0..files)
        .map(|n| format!("{}/{n}.rs", folders[n % 34]))
        .collect();
    let names: Vec<String> = (0..10).map(|n| format!("f{n}")).collect();
    let commit = |digit| {
        let files: Vec<_> = paths.iter().map(|at| (at.as_str(), 20)).collect();
        let empty = snapshot(digit, &packages, &files);
        let functions = paths.iter().flat_map(|at| {
            names.iter().zip(1..).map(|(name, line)| Function {
                id: FunctionId {
                    path: path(at),
                    name: QualifiedName::new(name).unwrap(),
                },
                lines: FunctionLines::new(None, None, LineRange::new(line, line).ok()).unwrap(),
                is_test: false,
            })
        });
        let (id, packages) = (empty.commit().clone(), empty.packages().clone());
        Snapshot::new(
            id,
            packages,
            empty.files().to_vec(),
            functions.collect(),
            vec![],
        )
        .unwrap()
    };
    let changes: Vec<_> = paths
        .iter()
        .step_by(3)
        .map(|at| (at.as_str(), FileStatus::Modified))
        .collect();
    PullRequest::new(commit('b'), commit('e'), &changes)
}

#[test]
fn sixteen_times_the_files_take_less_than_twenty_eight_times_as_long() {
    let time = |of: &PullRequest| -> Duration {
        let start = Instant::now();
        let world = of.world().unwrap();
        let time = start.elapsed();
        assert_eq!(
            things(&world).len(),
            34 + 1 + 11 * (of.head.files().len() - 1)
        );
        time
    };
    let (few, many) = (large(625), large(10_000));
    // Sixteen runs of the few together take about as long as one of the many, right after them. So
    // a busy machine slows both alike, and the middle one of the ratios leaves out the odd ones.
    let ratio = |_| {
        let sixteen_times_few: Duration = (0..16).map(|_| time(&few)).sum();
        16.0 * time(&many).as_secs_f64() / sixteen_times_few.as_secs_f64()
    };
    let mut ratios: Vec<f64> = (0..11).map(ratio).collect();
    ratios.sort_by(f64::total_cmp);
    let times = ratios[5];
    // On a machine with far more to do than it can, it was 14 to 22. With one lookup that goes
    // through a whole list for each File it was 33 to 65.
    assert!(times < 28.0, "{times:.1} times as long");
}
