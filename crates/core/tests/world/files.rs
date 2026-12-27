//! The Files of a group on its floor. The numbers were worked out from the texts of D-137 and
//! D-140, apart from the code.

use super::system::POLYPHONY;
use super::*;
use core_rules::model::Kind;
use core_rules::world::{File, LeftOut, Presence};

/// `count` Files of code in a folder, in the order of their paths.
fn some(folder: &str, count: usize) -> Vec<String> {
    (0..count).map(|n| format!("{folder}/{n:03}.rs")).collect()
}

/// The Application `x` with this many Files of code in each of its Packages, which nothing
/// changed.
fn application(files: &[usize]) -> Group {
    let folders: Vec<String> = (0..files.len())
        .map(|n| format!("workers/{n:02}"))
        .collect();
    let rows: Vec<(&str, &str)> = folders
        .iter()
        .map(|folder| (folder.as_str(), "x"))
        .collect();
    let paths: Vec<String> = folders
        .iter()
        .zip(files)
        .flat_map(|(folder, count)| some(folder, *count))
        .collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let pull_request = read_me(coded('b', &rows, &paths), coded('e', &rows, &paths));
    let world = pull_request.world().unwrap();
    let group = find(&world, &named("x")).clone();
    let found: Vec<&str> = group.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(found, paths);
    group
}

#[test]
fn the_files_of_one_package_stand_in_rows_on_the_whole_floor() {
    // How many, the columns, and the first and the last.
    let expected = [
        (1, 1, [8.0, 2.0, 20.0, 12.0], [8.0, 2.0, 20.0, 12.0]),
        (2, 2, [8.0, 2.0, 20.0, 12.0], [40.0, 2.0, 20.0, 12.0]),
        (5, 3, [8.0, 2.0, 20.0, 12.0], [40.0, 30.0, 20.0, 12.0]),
        (6, 3, [8.0, 2.0, 20.0, 12.0], [72.0, 30.0, 20.0, 12.0]),
        (
            20,
            5,
            [5.276, 2.0, 10.92, 6.552],
            [75.164, 44.0, 10.92, 6.552],
        ),
        (78, 12, [2.88, 2.0, 6.24, 3.744], [42.88, 50.0, 6.24, 3.744]),
        (
            109,
            14,
            [2.754285714, 2.0, 5.348571429, 3.209142857],
            [71.325714286, 51.0, 5.348571429, 3.209142857],
        ),
    ];
    for (count, columns, first, last) in expected {
        let group = application(&[count]);
        assert!(group.areas.is_empty());
        assert_eq!(group.files.len(), count);
        let place = |at: usize| group.files[at].thing.place;
        assert_near(&flat(place(0)), &first, &format!("first of {count}"));
        assert_near(&flat(place(count - 1)), &last, &format!("last of {count}"));
        let row = group.files.iter().filter(|file| file.thing.place.y == 2.0);
        assert_eq!(row.count(), columns, "columns of {count}");
        for file in &group.files {
            let place = file.thing.place;
            assert!(is_near(place.height, place.width * 0.03), "{place:?}");
        }
    }
}

/// An area, and the first and the last File on it.
type Ground = (usize, [f64; 4], Option<[[f64; 4]; 2]>);

fn assert_grounds(expected: &[Ground]) {
    let counts: Vec<usize> = expected.iter().map(|(count, ..)| *count).collect();
    let group = application(&counts);
    assert_eq!(group.areas.len(), expected.len());
    let mut files = group.files.iter();
    for (at, (area, (count, ground, ends))) in group.areas.iter().zip(expected).enumerate() {
        let what = format!("area {at} of {counts:?}");
        assert_eq!(area.package.to_string(), format!("workers/{at:02}"));
        assert_eq!(area.name, "x");
        let on = area.rectangle;
        assert_near(&[on.x, on.y, on.width, on.depth], ground, &what);
        let on_it: Vec<&File> = files.by_ref().take(*count).collect();
        let found =
            [on_it.first(), on_it.last()].map(|file| file.map(|file| flat(file.thing.place)));
        match (ends, found) {
            (Some(ends), [Some(first), Some(last)]) => {
                assert_near(&first, &ends[0], &what);
                assert_near(&last, &ends[1], &what);
            }
            (None, [None, None]) => {}
            _ => panic!("{what}: {found:?}"),
        }
    }
}

#[test]
fn packages_share_the_floor_by_their_files_with_a_tenth_at_least() {
    assert_grounds(&[
        (
            40,
            [1.3, 1.3, 62.083307332, 57.4],
            Some([
                [2.95359483, 5.0, 6.761854246, 4.057112547],
                [37.629770448, 49.166666667, 6.761854246, 4.057112547],
            ]),
        ),
        (
            16,
            [63.983307332, 1.3, 34.716692668, 42.083982684],
            Some([
                [65.599516381, 5.0, 6.49675507, 3.898053042],
                [90.587035881, 33.262987013, 6.49675507, 3.898053042],
            ]),
        ),
        (
            2,
            [63.983307332, 43.983982684, 34.716692668, 14.716017316],
            Some([
                [67.316465774, 46.747186147, 8.777194805, 5.266316883],
                [81.359977462, 46.747186147, 8.777194805, 5.266316883],
            ]),
        ),
    ]);
    assert_grounds(&[
        (
            3,
            [1.3, 1.3, 48.4, 57.4],
            Some([[4.585, 5.0, 18.33, 10.998], [4.585, 31.5, 18.33, 10.998]]),
        ),
        (
            3,
            [50.3, 1.3, 48.4, 57.4],
            Some([[53.585, 5.0, 18.33, 10.998], [53.585, 31.5, 18.33, 10.998]]),
        ),
    ]);
    assert_grounds(&[
        (
            1,
            [1.3, 1.3, 38.6, 57.4],
            Some([[8.0, 5.0, 20.0, 12.0], [8.0, 5.0, 20.0, 12.0]]),
        ),
        (0, [40.5, 1.3, 58.2, 18.733333333], None),
        (
            1,
            [40.5, 20.633333333, 58.2, 38.066666667],
            Some([
                [47.2, 24.333333333, 20.0, 12.0],
                [47.2, 24.333333333, 20.0, 12.0],
            ]),
        ),
    ]);
    assert_grounds(&[
        (
            2,
            [1.3, 1.3, 72.9, 57.4],
            Some([[8.0, 5.0, 20.0, 12.0], [40.0, 5.0, 20.0, 12.0]]),
        ),
        (0, [74.8, 1.3, 23.9, 57.4], None),
    ]);
    assert_grounds(&[
        (
            1,
            [1.3, 1.3, 32.066666667, 57.4],
            Some([
                [7.333333333, 5.0, 20.0, 12.0],
                [7.333333333, 5.0, 20.0, 12.0],
            ]),
        ),
        (
            1,
            [33.966666667, 1.3, 64.733333333, 28.4],
            Some([
                [40.282666667, 5.0, 18.72, 11.232],
                [40.282666667, 5.0, 18.72, 11.232],
            ]),
        ),
        (
            1,
            [33.966666667, 30.3, 64.733333333, 28.4],
            Some([
                [40.282666667, 34.0, 18.72, 11.232],
                [40.282666667, 34.0, 18.72, 11.232],
            ]),
        ),
    ]);
    assert_grounds(&[
        (
            60,
            [1.3, 1.3, 73.938653367, 57.4],
            Some([
                [3.077068044, 5.0, 5.905714286, 3.543428571],
                [43.376319914, 50.428571429, 5.905714286, 3.543428571],
            ]),
        ),
        (0, [75.838653367, 1.3, 22.861346633, 18.733333333], None),
        (
            0,
            [75.838653367, 20.633333333, 22.861346633, 18.733333333],
            None,
        ),
        (
            0,
            [75.838653367, 39.966666667, 22.861346633, 18.733333333],
            None,
        ),
    ]);
    // The best cut is before the last.
    assert_grounds(&[
        (
            2,
            [1.3, 1.3, 17.360159363, 28.4],
            Some([[4.808, 5.0, 9.36, 5.616], [4.808, 17.0, 9.36, 5.616]]),
        ),
        (
            1,
            [1.3, 30.3, 17.360159363, 28.4],
            Some([
                [3.75561753, 34.0, 12.448924303, 7.469354582],
                [3.75561753, 34.0, 12.448924303, 7.469354582],
            ]),
        ),
        (
            40,
            [19.260159363, 1.3, 79.439840637, 57.4],
            Some([
                [21.033207171, 5.0, 7.608884462, 4.565330677],
                [89.318067729, 47.4, 7.608884462, 4.565330677],
            ]),
        ),
    ]);
    // Shares that are a little wider than deep on screen, or a little less.
    assert_grounds(&[
        (0, [1.3, 1.3, 23.9, 57.4], None),
        (
            1,
            [25.8, 1.3, 48.4, 57.4],
            Some([[32.5, 5.0, 20.0, 12.0], [32.5, 5.0, 20.0, 12.0]]),
        ),
        (0, [74.8, 1.3, 23.9, 57.4], None),
    ]);
    assert_grounds(&[
        (0, [1.3, 1.3, 8.883870968, 57.4], None),
        (
            9,
            [10.783870968, 1.3, 62.625806452, 57.4],
            Some([
                [14.798172043, 5.0, 13.78, 8.268],
                [55.615376344, 40.333333333, 13.78, 8.268],
            ]),
        ),
        (
            3,
            [74.009677419, 1.3, 24.690322581, 57.4],
            Some([
                [78.843677419, 5.0, 13.78, 8.268],
                [78.843677419, 40.333333333, 13.78, 8.268],
            ]),
        ),
    ]);
    assert_grounds(&[
        (
            1,
            [1.3, 1.3, 71.610526316, 7.685714286],
            Some([
                [3.317085714, 2.657142857, 4.390285714, 2.634171429],
                [3.317085714, 2.657142857, 4.390285714, 2.634171429],
            ]),
        ),
        (
            11,
            [1.3, 9.585714286, 71.610526316, 49.114285714],
            Some([
                [4.963458647, 13.285714286, 11.625714286, 6.975428571],
                [40.068721805, 43.095238095, 11.625714286, 6.975428571],
            ]),
        ),
        (
            4,
            [73.510526316, 1.3, 25.189473684, 57.4],
            Some([
                [77.311026316, 5.0, 10.335, 6.201],
                [77.311026316, 44.75, 10.335, 6.201],
            ]),
        ),
    ]);
}

#[test]
fn the_files_of_pull_request_538_of_polyphony_have_room_in_their_packages() {
    // The Files that are drawn in each Package of Antiphon and of the shared packages at 58111b8.
    assert_grounds(&[
        (
            22,
            [1.3, 1.3, 51.929313233, 41.0875],
            Some([
                [2.926370743, 5.0, 6.56881072, 3.941286432],
                [28.191027359, 32.515625, 6.56881072, 3.941286432],
            ]),
        ),
        (
            8,
            [1.3, 42.9875, 51.929313233, 15.7125],
            Some([
                [2.694778057, 45.95, 4.92660804, 2.955964824],
                [46.907927136, 45.95, 4.92660804, 2.955964824],
            ]),
        ),
        (
            2,
            [53.829313233, 1.3, 44.870686767, 11.335018051],
            Some([
                [56.529548612, 3.38700361, 6.667451264, 4.000470758],
                [67.197470634, 3.38700361, 6.667451264, 4.000470758],
            ]),
        ),
        (
            21,
            [53.829313233, 13.235018051, 44.870686767, 45.464981949],
            Some([
                [55.673313317, 16.935018051, 6.406137184, 3.84368231],
                [55.673313317, 49.78700361, 6.406137184, 3.84368231],
            ]),
        ),
    ]);
    assert_grounds(&[
        (
            2,
            [1.3, 1.3, 57.923943662, 6.786792453],
            Some([
                [3.148807547, 2.477358491, 3.829358491, 2.297615094],
                [9.275781132, 2.477358491, 3.829358491, 2.297615094],
            ]),
        ),
        (
            36,
            [1.3, 8.686792453, 57.923943662, 50.013207547],
            Some([
                [3.745470148, 12.386792453, 5.929716981, 3.557830189],
                [50.848756533, 50.397798742, 5.929716981, 3.557830189],
            ]),
        ),
        (
            1,
            [59.823943662, 1.3, 38.876056338, 10.351048951],
            Some([
                [62.339980026, 3.19020979, 6.053454545, 3.632072727],
                [62.339980026, 3.19020979, 6.053454545, 3.632072727],
            ]),
        ),
        (
            1,
            [59.823943662, 12.251048951, 19.138028169, 21.302097902],
            Some([
                [62.801139565, 15.951048951, 13.183636364, 7.910181818],
                [62.801139565, 15.951048951, 13.183636364, 7.910181818],
            ]),
        ),
        (
            0,
            [79.561971831, 12.251048951, 19.138028169, 21.302097902],
            None,
        ),
        (
            6,
            [59.823943662, 34.153146853, 21.684870513, 24.546853147],
            Some([
                [61.267722247, 37.853146853, 5.274066333, 3.1644398],
                [74.790969256, 47.926573427, 5.274066333, 3.1644398],
            ]),
        ),
        (
            1,
            [82.108814175, 34.153146853, 16.591185825, 24.546853147],
            Some([
                [84.479844616, 37.853146853, 11.849124943, 7.109474966],
                [84.479844616, 37.853146853, 11.849124943, 7.109474966],
            ]),
        ),
    ]);
}

#[test]
fn thirty_packages_have_an_area_each_and_none_is_too_thin() {
    let group = application(&[0; 30]);
    assert_eq!(group.areas.len(), 30);
    for (at, expected) in [
        (0, [1.3, 1.3, 20.4, 8.422222222]),
        (1, [1.3, 10.322222222, 20.4, 8.422222222]),
        (3, [22.3, 1.3, 13.4, 12.933333333]),
        (29, [87.05, 43.833333333, 11.65, 14.866666667]),
    ] {
        let on = group.areas[at].rectangle;
        assert_near(
            &[on.x, on.y, on.width, on.depth],
            &expected,
            &format!("area {at}"),
        );
    }
}

#[test]
fn an_area_too_small_for_its_edges_and_its_name_keeps_three_fifths() {
    // So many that a share is less than 1.5 wide, and one with a File.
    let mut counts = vec![0; 6_000];
    counts[0] = 1;
    let group = application(&counts);
    for area in &group.areas {
        let on = area.rectangle;
        assert!(on.width > 0.0 && on.depth > 0.0, "{on:?}");
    }
    let (on, file) = (group.areas[0].rectangle, group.files[0].thing.place);
    // The edges take a fifth on each side of the share, and so does the name.
    let share = (
        [1.231209749, 1.16389159, 0.693629247, 0.491674769],
        [1.346261645, 1.16389159, 0.38350632, 0.230103792],
    );
    assert_near(&[on.x, on.y, on.width, on.depth], &share.0, "area");
    assert_near(&flat(file), &share.1, "file");
}

#[test]
fn two_of_the_fourteen_groups_of_a_pull_request_like_565_are_laid_out_whole() {
    let expected = [
        ("crates/counterpoint/000.rs", [4.585, 5.0, 18.33, 10.998]),
        ("crates/counterpoint/001.rs", [28.085, 5.0, 18.33, 10.998]),
        ("crates/counterpoint/002.rs", [4.585, 31.5, 18.33, 10.998]),
        ("crates/counterpoint/003.rs", [28.085, 31.5, 18.33, 10.998]),
        (
            "crates/counterpoint-wasm/000.rs",
            [55.2588, 5.0, 14.196, 8.5176],
        ),
        (
            "edge/packages/counterpoint/000.rs",
            [53.585, 28.2, 18.33, 10.998],
        ),
        (
            "edge/packages/counterpoint/001.rs",
            [77.085, 28.2, 18.33, 10.998],
        ),
    ];
    let five = [
        [6.1, 2.0],
        [33.3, 2.0],
        [60.5, 2.0],
        [6.1, 30.0],
        [33.3, 30.0],
    ];
    let paths: Vec<&str> = expected
        .iter()
        .map(|(at, _)| *at)
        .chain(["edge/workers/cadence/src/index.ts"])
        .collect();
    // One Function in each, but five in the one that changed.
    let calls = "crates/counterpoint/001.rs";
    let functions: Vec<_> = paths
        .iter()
        .map(|at| (*at, "f", false))
        .chain(["g", "h", "i", "j"].map(|name| (calls, name, false)))
        .collect();
    let sizes: Vec<_> = paths.iter().map(|at| (*at, 10_000)).collect();
    let commit = |digit| having(&snapshot(digit, &POLYPHONY, &sizes), &functions);
    let changes = [(calls, FileStatus::Modified)];
    let world = PullRequest::new(commit('b'), commit('e'), &changes)
        .world()
        .unwrap();

    assert_eq!(world.groups.len(), 14);
    let group = find(&world, &named("counterpoint"));
    assert_place(
        group.thing.place,
        [82.5, 6.0, 15.0, 9.0, 4.5],
        "counterpoint",
    );
    let grounds = group.areas.iter().map(|area| area.rectangle);
    let grounds: Vec<_> = grounds.map(|on| [on.x, on.y, on.width, on.depth]).collect();
    assert_eq!(grounds.len(), 3);
    for (found, expected) in grounds.iter().zip([
        [1.3, 1.3, 48.4, 57.4],
        [50.3, 1.3, 48.4, 22.6],
        [50.3, 24.5, 48.4, 34.2],
    ]) {
        assert_near(found, &expected, "area");
    }
    assert_eq!(group.files.len(), expected.len());
    for (file, (at, place)) in group.files.iter().zip(expected) {
        assert_eq!(file.path.as_str(), at);
        assert_near(&flat(file.thing.place), &place, at);
        let functions: Vec<_> = file.functions.iter().map(|one| one.thing.place).collect();
        let expected = &five[..if at == calls { 5 } else { 1 }];
        assert_eq!(functions.len(), expected.len(), "{at}");
        for (place, [x, y]) in functions.iter().zip(expected) {
            assert_place(*place, [*x, *y, 17.0, 10.2, 1.04975], at);
        }
    }
    let cadence = find(&world, &named("cadence"));
    assert_place(
        cadence.thing.place,
        [62.5, 6.0, 15.0, 9.0, 1.671428571429],
        "cadence",
    );
    assert_eq!(cadence.files.len(), 1);
    assert_near(
        &flat(cadence.files[0].thing.place),
        &[8.0, 2.0, 20.0, 12.0],
        "cadence",
    );
}

mod which {
    use super::*;

    const TESTS_AND_CODE: [(&str, &str); 1] = [("workers/x", "x")];

    /// The Files here, by path, and what is in them.
    fn commit(digit: char, functions: &[(&str, &str, bool)], others: &[&str]) -> Snapshot {
        let mut files: Vec<(&str, u64)> = functions.iter().map(|(at, ..)| (*at, 100)).collect();
        files.extend(others.iter().map(|at| (*at, 100)));
        files.sort();
        files.dedup();
        having(&snapshot(digit, &TESTS_AND_CODE, &files), functions)
    }

    fn shown(world: &World) -> Vec<(&str, Presence)> {
        let files = find(world, &named("x")).files.iter();
        files
            .map(|file| (file.path.as_str(), file.thing.presence))
            .collect()
    }

    const FUNCTIONS: [(&str, &str, bool); 6] = [
        ("workers/x/code.rs", "f", false),
        ("workers/x/mixed.rs", "t", true),
        ("workers/x/mixed.rs", "f", false),
        ("workers/x/only.rs", "t", true),
        ("workers/x/only.rs", "u", true),
        ("workers/x/test/helper.rs", "f", false),
    ];
    const OTHERS: [&str; 3] = [
        "workers/x/data.json",
        "workers/x/test/data.json",
        "workers/x/notes.md",
    ];

    #[test]
    fn a_file_of_tests_or_without_functions_that_did_not_change_is_only_counted() {
        let pull_request = read_me(
            commit('b', &FUNCTIONS, &OTHERS),
            commit('e', &FUNCTIONS, &OTHERS),
        );
        let world = pull_request.world().unwrap();
        let expected = ["workers/x/code.rs", "workers/x/mixed.rs"].map(|at| (at, Presence::InBoth));
        assert_eq!(shown(&world), expected);
        // Of tests: only.rs, test/helper.rs and test/data.json, which has no Function either.
        let left_out = LeftOut {
            tests: 3,
            without_functions: 2,
        };
        assert_eq!(find(&world, &named("x")).left_out, left_out);
        // The README of the root changed, so it is there.
        let root = find(&world, &BlockId::group(&GroupId::Root));
        assert_eq!(root.left_out, LeftOut::default());
        assert_eq!(root.files.len(), 1);
        assert_eq!(root.files[0].kind, Kind::PaperTrail);
        assert_eq!(root.files[0].thing.id, BlockId::file(&path(README)));
    }

    #[test]
    fn every_file_that_changed_is_there_whatever_it_is() {
        let changes = [
            "workers/x/only.rs",
            "workers/x/test/helper.rs",
            "workers/x/data.json",
            "workers/x/test/data.json",
            "workers/x/notes.md",
        ];
        let modified: Vec<_> = changes
            .iter()
            .map(|at| (*at, FileStatus::Modified))
            .collect();
        let commits = [
            commit('b', &FUNCTIONS, &OTHERS),
            commit('e', &FUNCTIONS, &OTHERS),
        ];
        let [base, head] = commits;
        let world = PullRequest::new(base, head, &modified).world().unwrap();
        let group = find(&world, &named("x"));
        assert_eq!(group.left_out, LeftOut::default());
        let kinds: Vec<_> = group
            .files
            .iter()
            .map(|file| (file.path.as_str(), file.kind))
            .collect();
        let expected = [
            ("workers/x/code.rs", Kind::Code),
            ("workers/x/data.json", Kind::Code),
            ("workers/x/mixed.rs", Kind::Code),
            ("workers/x/notes.md", Kind::PaperTrail),
            ("workers/x/only.rs", Kind::Code),
            ("workers/x/test/data.json", Kind::Tests),
            ("workers/x/test/helper.rs", Kind::Tests),
        ];
        assert_eq!(kinds, expected);
    }

    #[test]
    fn a_renamed_file_is_of_the_kind_of_its_new_path() {
        let base = [
            ("workers/x/a.rs", "f", false),
            ("workers/x/test/b.rs", "f", false),
        ];
        let head = [
            ("workers/x/b.rs", "f", false),
            ("workers/x/test/a.rs", "f", false),
        ];
        let changes = [
            ("workers/x/b.rs", renamed("workers/x/test/b.rs")),
            ("workers/x/test/a.rs", renamed("workers/x/a.rs")),
        ];
        let pull_request =
            PullRequest::new(commit('b', &base, &[]), commit('e', &head, &[]), &changes);
        let world = pull_request.world().unwrap();
        let files = find(&world, &named("x")).files.iter();
        let kinds: Vec<_> = files.map(|file| (file.path.as_str(), file.kind)).collect();
        let expected = [
            ("workers/x/b.rs", Kind::Code),
            ("workers/x/test/a.rs", Kind::Tests),
        ];
        assert_eq!(kinds, expected);
    }

    #[test]
    fn the_counts_of_all_packages_of_a_group_are_added() {
        let rows = [("lib/a", "x"), ("workers/x", "x")];
        let files = [
            "lib/a/1.json",
            "lib/a/test/1.rs",
            "lib/a/test/2.rs",
            "workers/x/1.json",
            "workers/x/2.json",
            "workers/x/test/1.rs",
        ];
        let files = files.map(|at| (at, 1));
        let pull_request = read_me(snapshot('b', &rows, &files), snapshot('e', &rows, &files));
        let world = pull_request.world().unwrap();
        let expected = LeftOut {
            tests: 3,
            without_functions: 3,
        };
        assert_eq!(find(&world, &named("x")).left_out, expected);
    }

    #[test]
    fn a_function_of_either_commit_keeps_a_file_that_the_diff_does_not_have() {
        // One Commit couldn't read the Functions of a File, whose bytes are the same in both.
        let with = [("workers/x/a.rs", "f", false)];
        for (base, head) in [(&with[..], &[][..]), (&[], &with)] {
            let others = ["workers/x/a.rs"];
            let pull_request = read_me(commit('b', base, &others), commit('e', head, &others));
            let world = pull_request.world().unwrap();
            assert_eq!(shown(&world), [("workers/x/a.rs", Presence::InBoth)]);
        }
    }

    #[test]
    fn a_file_says_which_commit_has_it_and_stands_at_its_path_in_the_head() {
        let base = [
            ("workers/x/b_gone.rs", "f", false),
            ("workers/x/c_was.rs", "f", false),
            ("workers/x/d_same.rs", "f", false),
            ("workers/x/f_moved.rs", "f", false),
            ("workers/x/g_lost.rs", "f", false),
        ];
        let head = [
            ("workers/x/a_is.rs", "f", false),
            ("workers/x/d_same.rs", "f", false),
            ("workers/x/e_new.rs", "f", false),
            // It came to where another was that moved on.
            ("workers/x/f_moved.rs", "f", false),
            ("workers/x/h_moved.rs", "f", false),
            ("workers/x/i_found.rs", "f", false),
        ];
        // The Diff has neither g nor i. The app never makes such a one: a File that is left out with
        // a Problem is in no Snapshot either.
        let changes = [
            ("workers/x/a_is.rs", renamed("workers/x/c_was.rs")),
            ("workers/x/b_gone.rs", FileStatus::Deleted),
            ("workers/x/e_new.rs", FileStatus::Added),
            ("workers/x/f_moved.rs", FileStatus::Added),
            ("workers/x/h_moved.rs", renamed("workers/x/f_moved.rs")),
        ];
        let pull_request =
            PullRequest::new(commit('b', &base, &[]), commit('e', &head, &[]), &changes);
        let world = pull_request.world().unwrap();
        let expected = [
            ("workers/x/a_is.rs", Presence::InBoth),
            ("workers/x/b_gone.rs", Presence::OnlyBase),
            ("workers/x/d_same.rs", Presence::InBoth),
            ("workers/x/e_new.rs", Presence::OnlyHead),
            ("workers/x/f_moved.rs", Presence::OnlyHead),
            ("workers/x/g_lost.rs", Presence::OnlyBase),
            ("workers/x/h_moved.rs", Presence::InBoth),
            ("workers/x/i_found.rs", Presence::OnlyHead),
        ];
        assert_eq!(shown(&world), expected);
        for file in &find(&world, &named("x")).files {
            assert_eq!(file.thing.id, BlockId::file(&file.path));
        }
    }
}

#[test]
fn a_file_stands_in_the_package_it_has_in_the_commit_of_its_path() {
    let base = coded(
        'b',
        &[("workers/a", "a"), ("workers/old", "old")],
        &["workers/a/1.rs", "workers/old/2.rs"],
    );
    let head = coded(
        'e',
        &[("workers/a", "a"), ("workers/b", "b")],
        &["workers/b/1.rs"],
    );
    let changes = [
        ("workers/b/1.rs", renamed("workers/a/1.rs")),
        ("workers/old/2.rs", FileStatus::Deleted),
    ];
    let world = PullRequest::new(base, head, &changes).world().unwrap();
    let files = |name| {
        let files = find(&world, &named(name)).files.iter();
        files.map(|file| file.path.as_str()).collect::<Vec<_>>()
    };
    assert_eq!(files("a"), <[&str; 0]>::default());
    assert_eq!(files("b"), ["workers/b/1.rs"]);
    assert_eq!(files("old"), ["workers/old/2.rs"]);
}
