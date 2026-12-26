//! Where the keys take the selection, without drawing.

use service::map::{Block, BlockId, BlockState, Kind, Kinds, PackageState, PlateName, Scene};

use super::super::scenes;
use super::{Selection, Way};
use PlateName::{Files, Functions, Packages};
use Way::{Down, Left, PlateAbove, PlateBelow, Right, Up};

/// The Blocks with their middles at these places of a Plate, called by the Plate and their
/// number on it, all untouched.
fn scene(plates: &[(PlateName, &[[f64; 2]])]) -> Scene {
    let names: Vec<_> = plates.iter().map(|(name, _)| *name).collect();
    let mut scene = scenes::empty_sheets(&names);
    for (plate, places) in plates {
        for ([x, y], i) in places.iter().zip(0..) {
            let state = BlockState::Package(PackageState::Untouched);
            let mut block = scenes::one_block(state).blocks.remove(0);
            block.id = id(*plate, i);
            block.plate = *plate;
            (block.x, block.y) = (x - block.width / 2.0, *y);
            scene.blocks.push(block);
        }
    }
    scene
}

fn id(plate: PlateName, number: u32) -> BlockId {
    scenes::file_id(&format!("{plate}/{number}.rs"))
}

fn at(scene: &Scene, plate: PlateName, number: u32) -> Selection {
    let mut selection = Selection::default();
    let mut blocks = scene.blocks.iter();
    let block: &Block = blocks.find(|block| block.id == id(plate, number)).unwrap();
    selection.select(block);
    selection
}

/// Goes from this Block of the only Plate and says where it ends.
fn go(places: &[[f64; 2]], from: u32, ways: &[Way]) -> BlockId {
    let scene = scene(&[(Files, places)]);
    let mut selection = at(&scene, Files, from);
    for way in ways {
        selection.go(&scene, *way);
    }
    selection.id().unwrap().clone()
}

/// Three rows of three, and one that is short.
const GRID: [[f64; 2]; 10] = [
    [100.0, 0.0],
    [300.0, 0.0],
    [500.0, 0.0],
    [100.0, 50.0],
    [300.0, 50.0],
    [500.0, 50.0],
    [100.0, 100.0],
    [300.0, 100.0],
    [500.0, 100.0],
    [100.0, 150.0],
];

#[test]
fn an_arrow_goes_to_the_next_block_and_stops_at_the_edge() {
    for (way, once, more) in [(Left, 3, 3), (Right, 5, 5), (Up, 1, 1), (Down, 7, 9)] {
        assert_eq!(go(&GRID, 4, &[way]), id(Files, once), "{way:?}");
        assert_eq!(go(&GRID, 4, &[way; 5]), id(Files, more), "{way:?}");
    }
}

/// So the diff stays where it is (D-117).
#[test]
fn a_key_says_whether_it_went_anywhere() {
    let scene = scene(&[(Packages, &[[0.0, 0.0]]), (Files, &GRID)]);
    let ways = [Left, Right, Up, Down, PlateAbove, PlateBelow];
    let goes = |from| ways.map(|way| at(&scene, Files, from).go(&scene, way));
    assert_eq!(goes(4), [true, true, true, true, true, false]);
    assert_eq!(goes(0), [false, true, false, true, true, false]);
    assert_eq!(goes(9), [false, false, true, false, true, false]);
    assert!(!Selection::default().go(&scene, Right));
}

#[test]
fn up_and_down_go_to_the_nearest_block_of_a_short_row() {
    assert_eq!(go(&GRID, 8, &[Down]), id(Files, 9));
    assert_eq!(go(&GRID, 9, &[Up]), id(Files, 6));
}

#[test]
fn an_arrow_passes_over_a_gap_and_over_a_row_that_is_gone() {
    let gaps = [[100.0, 0.0], [500.0, 0.0], [300.0, 100.0], [500.0, 200.0]];
    assert_eq!(go(&gaps, 0, &[Right]), id(Files, 1));
    assert_eq!(go(&gaps, 1, &[Left]), id(Files, 0));
    assert_eq!(go(&gaps, 0, &[Down]), id(Files, 2));
    assert_eq!(go(&gaps, 3, &[Up]), id(Files, 2));
}

#[test]
fn of_two_as_near_up_and_down_take_the_left_one() {
    // The numbers of a real grid don't come out even.
    let between = [
        [200.0, 0.0],
        [100.0, 50.0],
        [300.0 - 1e-9, 50.0],
        [200.0, 100.0],
    ];
    assert_eq!(go(&between, 0, &[Down]), id(Files, 1));
    assert_eq!(go(&between, 3, &[Up]), id(Files, 1));
    // Whichever comes first in the Scene.
    let right_first = [[200.0, 0.0], [300.0, 50.0], [100.0, 50.0]];
    assert_eq!(go(&right_first, 0, &[Down]), id(Files, 2));
    let nearer = [[200.0, 0.0], [100.0, 50.0], [290.0, 50.0]];
    assert_eq!(go(&nearer, 0, &[Down]), id(Files, 2));
}

#[test]
fn an_arrow_never_leaves_its_plate() {
    let scene = scene(&[
        (Packages, &GRID),
        (Files, &[[100.0, 20.0]]),
        (Functions, &GRID),
    ]);
    for way in [Left, Right, Up, Down] {
        let mut selection = at(&scene, Files, 0);
        selection.go(&scene, way);
        assert_eq!(selection.id(), Some(&id(Files, 0)), "{way:?}");
    }
}

#[test]
fn another_plate_is_entered_at_its_first_changed_block_or_else_its_first() {
    let mut scene = scene(&[(Packages, &GRID), (Files, &GRID), (Functions, &GRID)]);
    let kinds = Kinds::of(Kind::Tests);
    scene.blocks[4].state = BlockState::Package(PackageState::Changed(kinds));
    scene.blocks[7].state = BlockState::Package(PackageState::Removed(kinds));
    let mut selection = at(&scene, Files, 2);
    selection.go(&scene, PlateAbove);
    assert_eq!(selection.id(), Some(&id(Packages, 4)));
    let mut selection = at(&scene, Files, 2);
    selection.go(&scene, PlateBelow);
    assert_eq!(selection.id(), Some(&id(Functions, 0)));
}

#[test]
fn another_plate_is_entered_where_it_was_left() {
    let scene = scene(&[(Packages, &GRID), (Files, &GRID), (Functions, &GRID)]);
    let mut selection = at(&scene, Files, 2);
    let mut walk = vec![];
    for way in [
        PlateAbove, Right, PlateAbove, PlateBelow, Down, PlateAbove, PlateBelow, PlateBelow,
    ] {
        selection.go(&scene, way);
        walk.push(selection.id().unwrap().clone());
    }
    let expected = [
        (Packages, 0),
        (Packages, 1),
        (Packages, 1),
        (Files, 2),
        (Files, 5),
        (Packages, 1),
        (Files, 5),
        (Functions, 0),
    ];
    assert_eq!(walk, expected.map(|(plate, number)| id(plate, number)));
}

#[test]
fn a_plate_with_no_block_is_passed_over() {
    let one = &GRID[..1];
    let gap = scene(&[(Packages, one), (Files, &[]), (Functions, one)]);
    let mut selection = at(&gap, Packages, 0);
    selection.go(&gap, PlateBelow);
    assert_eq!(selection.id(), Some(&id(Functions, 0)));
    selection.go(&gap, PlateAbove);
    assert_eq!(selection.id(), Some(&id(Packages, 0)));

    let end = scene(&[(Packages, &[]), (Files, one), (Functions, &[])]);
    let mut selection = at(&end, Files, 0);
    for way in [PlateAbove, PlateBelow] {
        selection.go(&end, way);
        assert_eq!(selection.id(), Some(&id(Files, 0)));
    }
}

#[test]
fn it_starts_on_the_first_file_of_the_step_or_else_the_first_package() {
    let scene = scene(&[(Packages, &GRID), (Files, &GRID)]);
    let start = |numbers: &[u32]| {
        let files: Vec<_> = numbers.iter().map(|number| id(Files, *number)).collect();
        let mut selection = Selection::default();
        selection.start(&scene, &files);
        selection.id().cloned()
    };
    assert_eq!(start(&[7, 3, 5]), Some(id(Files, 7)));
    // One that is not on the map is passed over.
    assert_eq!(start(&[99, 5, 3]), Some(id(Files, 5)));
    assert_eq!(start(&[]), Some(id(Packages, 0)));
    // A File that the map does not have.
    assert_eq!(start(&[99]), Some(id(Packages, 0)));
}

#[test]
fn it_stays_on_a_file_of_the_step_and_on_a_function_of_one() {
    let mut scene = scene(&[(Packages, &GRID), (Files, &GRID), (Functions, &GRID)]);
    for block in &mut scene.blocks {
        // The first Function is in the first File, and so on.
        let files = (0..10).map(|number| (id(Functions, number), id(Files, number)));
        block.parent = files
            .filter(|(function, _)| *function == block.id)
            .map(|(_, file)| file)
            .next();
    }
    let step = [id(Files, 7), id(Files, 3)];
    for (plate, number, is_kept) in [
        (Files, 3, true),
        (Functions, 3, true),
        (Files, 4, false),
        (Functions, 4, false),
        (Packages, 3, false),
    ] {
        let mut selection = at(&scene, plate, number);
        selection.start(&scene, &step);
        let kept = if is_kept {
            id(plate, number)
        } else {
            id(Files, 7)
        };
        assert_eq!(selection.id(), Some(&kept), "{plate} {number}");
    }
}

#[test]
fn with_nothing_to_start_on_nothing_is_selected_and_no_key_changes_that() {
    let scene = scene(&[(Files, &GRID)]);
    let mut selection = at(&scene, Files, 0);
    selection.start(&scene, &[]);
    assert_eq!(selection.id(), None);
    for way in [Left, Right, Up, Down, PlateAbove, PlateBelow] {
        selection.go(&scene, way);
        assert_eq!(selection.id(), None);
    }
}
