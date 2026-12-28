//! What holds for any two Snapshots with their Diff and Steps, and how long it takes.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use super::*;
use core_rules::change::lines::{ChangedPart, changes_in};
use core_rules::model::{Kind, PackageRoot};
use proptest::prelude::*;

/// Where a File can be, and where a Package can be, one of them in another.
const FOLDERS: [&str; 6] = ["x/a", "x/b", "x/b/inner", "y/a", "z", "none"];
const ENDINGS: [&str; 3] = ["rs", "test.ts", "md"];

/// A File with Functions of three lines, four of them at most on each side.
fn a_file() -> impl Strategy<Value = (usize, usize, usize, u8, (u32, u32, u32), [u8; 2])> {
    (
        0..FOLDERS.len(),
        0..FOLDERS.len(),
        0..ENDINGS.len(),
        0..5_u8,
        (1..12_u32, 0..6_u32, 0..6_u32),
        [any::<u8>(), any::<u8>()],
    )
}

fn any_pull_request() -> impl Strategy<Value = PullRequest> {
    // In no Commit, in one or in both.
    let packages = prop::collection::vec(0..4_u8, FOLDERS.len() - 1);
    let files = prop::collection::vec(a_file(), 1..30);
    (packages, files).prop_map(|(packages, files)| {
        let on = |side: u8| -> Vec<_> {
            let rows = FOLDERS.iter().zip(&packages);
            let rows = rows.filter(|(_, on)| **on & side != 0);
            rows.map(|(folder, _)| (*folder, "name")).collect()
        };
        let file = |(n, (folder, from, ending, status, hunk, functions)): (usize, _)| {
            let at = format!("{}/{n}.{}", FOLDERS[folder], ENDINGS[ending]);
            let was = format!("{}/was{n}.{}", FOLDERS[from], ENDINGS[ending]);
            let (first, removed, added_lines): (u32, u32, u32) = hunk;
            let side = |count: u32| (count > 0).then(|| (first, first + count - 1));
            let hunks = [(side(removed), side(added_lines))];
            let hunks = if removed + added_lines == 0 {
                &[][..]
            } else {
                &hunks[..]
            };
            let file = match status {
                0 => added(&at, 20),
                1 => deleted(&at, 20),
                2 => moved(&was, &at, hunks),
                _ => changed_at(&at, hunks),
            };
            let names = ["f0", "f1", "f2", "f3"];
            let some = |on: u8| -> Vec<Named<'_>> {
                let rows = names.iter().zip(0..);
                let rows = rows.filter(|(_, at)| on >> at & 1 == 1);
                rows.map(|(name, at)| (*name, 1 + 4 * at, 3 + 4 * at))
                    .collect()
            };
            let functions: [u8; 2] = functions;
            file.with(&some(functions[0]), &some(functions[1]))
        };
        let files: Vec<_> = files.into_iter().enumerate().map(file).collect();
        PullRequest::new(&on(1), &on(2), &files)
    })
}

/// Every Package of the list that says what changed in it.
fn packages(list: &Touched) -> Vec<&TouchedPackage> {
    let touched = list.folders.iter().flat_map(|folder| &folder.touched);
    touched.chain([&list.root]).collect()
}

fn sum(lines: impl Iterator<Item = (LineCount, LineCount)>) -> ChangedLines {
    let (added, removed): (Vec<_>, Vec<_>) = lines.unzip();
    ChangedLines {
        added: added.into_iter().sum(),
        removed: removed.into_iter().sum(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

    #[test]
    fn the_lines_of_all_files_are_those_of_the_diff_and_each_level_has_the_sum_of_its_insides(
        pull in any_pull_request(),
    ) {
        let list = pull.touched().unwrap();
        let all = packages(&list).into_iter().map(|one| (one.lines.added, one.lines.removed));
        let of_diff = pull.diff.files().iter().map(|file| (file.added(), file.removed()));
        prop_assert_eq!(sum(all), sum(of_diff));
        for package in packages(&list) {
            let steps = package.steps.iter().map(|one| (one.lines.added, one.lines.removed));
            prop_assert_eq!(package.lines, sum(steps));
            for step in &package.steps {
                let files = step.files.iter().map(|one| (one.lines.added, one.lines.removed));
                prop_assert_eq!(step.lines, sum(files));
            }
        }
    }

    #[test]
    fn every_file_is_there_once_in_its_package_and_step_with_what_the_step_has_of_it(
        pull in any_pull_request(),
    ) {
        let list = pull.touched().unwrap();
        let mut found = vec![];
        for package in packages(&list) {
            for step in &package.steps {
                prop_assert!(!step.files.is_empty());
                prop_assert!(step.files.is_sorted_by_key(|file| &file.path));
                for file in &step.files {
                    let functions = file.functions.iter();
                    let functions: Vec<_> = functions.map(|one| (one.id.clone(), one.change.clone())).collect();
                    let whole = match &package.name.root {
                        PackageRoot::Repository => file.in_package.clone(),
                        PackageRoot::Folder(folder) => format!("{folder}/{}", file.in_package),
                    };
                    prop_assert_eq!(&whole, file.path.as_str());
                    let lines = (file.lines.added, file.lines.removed);
                    found.push((file.path.clone(), step.step, step.kind, package.name.root.clone(), file.status.clone(), lines, functions));
                }
            }
            prop_assert!(package.steps.is_sorted_by(|one, other| one.step < other.step));
        }
        found.sort_by(|one, other| one.0.cmp(&other.0));
        let mut expected = vec![];
        for change in pull.diff.files() {
            let step = pull.steps.holding(change.path()).unwrap();
            let mut files = step.files().iter();
            let file = files.find(|file| file.change() == change).unwrap();
            let kind = step.key().kind();
            let functions = changes_in(file).into_iter().filter_map(|one| match one.part {
                ChangedPart::Function(change) if kind == Kind::Code => Some((one.id, change)),
                _ => None,
            });
            let lines = (change.added(), change.removed());
            let side = if *change.status() == FileStatus::Deleted { &pull.base } else { &pull.head };
            let package = side.packages().of(change.path()).root().clone();
            expected.push((change.path().clone(), step.number(), kind, package, change.status().clone(), lines, functions.collect()));
        }
        prop_assert_eq!(found, expected);
    }

    #[test]
    fn every_package_of_both_commits_is_there_once_and_is_not_touched_only_if_nothing_happened(
        pull in any_pull_request(),
    ) {
        let list = pull.touched().unwrap();
        let of = |side: &Snapshot| -> BTreeSet<PackageRoot> {
            side.packages().iter().map(|package| package.root().clone()).collect()
        };
        let (base, head) = (of(&pull.base), of(&pull.head));
        let touched = packages(&list).into_iter().map(|one| &one.name.root);
        let others = list.folders.iter().flat_map(|folder| &folder.others);
        let mut found: Vec<_> = touched.chain(others.map(|one| &one.root)).cloned().collect();
        found.sort();
        prop_assert_eq!(found, Vec::from_iter(base.union(&head).cloned()));

        // The Packages that a File of the Diff was in, and the ones it is in.
        let mut with_files = BTreeSet::new();
        for file in pull.diff.files() {
            if let Some(at) = file.base_path() {
                with_files.insert(pull.base.packages().of(at).root().clone());
            }
            if *file.status() != FileStatus::Deleted {
                with_files.insert(pull.head.packages().of(file.path()).root().clone());
            }
        }
        for other in list.folders.iter().flat_map(|folder| &folder.others) {
            prop_assert!(base.contains(&other.root) && head.contains(&other.root));
            prop_assert!(!with_files.contains(&other.root));
        }
        for package in list.folders.iter().flat_map(|folder| &folder.touched) {
            let root = &package.name.root;
            let presence = match (base.contains(root), head.contains(root)) {
                (true, true) => Presence::InBoth,
                (true, false) => Presence::OnlyBase,
                _ => Presence::OnlyHead,
            };
            prop_assert_eq!(package.presence, presence);
            prop_assert!(presence != Presence::InBoth || with_files.contains(root));
        }
    }
}

/// A Pull request of 34 Packages with so many Files, each with ten Functions that all changed. Every
/// third File comes from another Package.
fn large(files: usize) -> PullRequest {
    let folders: Vec<String> = (0..34).map(|n| format!("workers/w{n}")).collect();
    let packages: Vec<_> = folders.iter().map(|folder| (&**folder, "name")).collect();
    let names: Vec<String> = (0..10).map(|n| format!("f{n}")).collect();
    let functions = names
        .iter()
        .zip(0..)
        .map(|(name, n)| (&**name, 2 * n + 1, 2 * n + 1));
    let functions: Vec<Named<'_>> = functions.collect();
    let hunks = functions
        .iter()
        .map(|(_, at, _)| (Some((*at, *at)), Some((*at, *at))));
    let hunks: Vec<_> = hunks.collect();
    let file = |n: usize| {
        let at = format!("{}/{n}.rs", folders[n % 34]);
        let from = format!("{}/was{n}.rs", folders[(n + 1) % 34]);
        let file = if n.is_multiple_of(3) {
            moved(&from, &at, &hunks)
        } else {
            changed_at(&at, &hunks)
        };
        file.with(&functions, &functions)
    };
    PullRequest::of(&packages, &(0..files).map(file).collect::<Vec<_>>())
}

#[test]
fn sixteen_times_the_files_take_less_than_twenty_eight_times_as_long() {
    let time = |of: &PullRequest| -> Duration {
        let start = Instant::now();
        let list = of.touched().unwrap();
        let time = start.elapsed();
        let steps = packages(&list)
            .into_iter()
            .flat_map(|package| &package.steps);
        let files = steps.flat_map(|step| &step.files);
        let functions: usize = files.map(|file| file.functions.len()).sum();
        assert_eq!(functions, 10 * of.diff.files().len());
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
    assert!(times < 28.0, "{times:.1} times as long");
}
