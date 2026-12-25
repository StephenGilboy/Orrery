//! The camera, worked out without drawing.

use egui::{Pos2, Rect, pos2, vec2};
use service::map::{Block, BlockState, PackageState, PlateName, Scene};

use super::super::scenes;
use super::{Angle, Camera, Point, block_corners, corners_of, elevation, overlap};

fn lowered(mut scene: Scene) -> Scene {
    for block in &mut scene.blocks {
        block.height = 0.75;
    }
    scene
}

/// Scenes of all sizes, each with its name.
fn all_sizes() -> Vec<(&'static str, Scene)> {
    vec![
        ("#565", scenes::pull_request_565()),
        ("twelve rows of Files", twelve_rows_of_files()),
        ("300 Blocks", scenes::crowd(100, 100, 100)),
        ("400 Files", scenes::crowd(33, 400, 9)),
        ("60 rows a Plate", scenes::crowd(300, 180, 180)),
        ("60 low rows", lowered(scenes::crowd(300, 180, 180))),
        ("one Block", one_block()),
    ]
}

fn twelve_rows_of_files() -> Scene {
    scenes::crowd(33, 36, 9)
}

fn one_block() -> Scene {
    scenes::one_block(BlockState::Package(PackageState::Untouched))
}

/// Where the eye is in the Scene.
fn eye(camera: &Camera) -> Point {
    let (turn, steepness) = (camera.turn, camera.steepness);
    let towards_the_eye = [
        turn.sin() * steepness.cos(),
        turn.cos() * steepness.cos(),
        steepness.sin(),
    ];
    [0, 1, 2].map(|axis| camera.target[axis] + camera.distance * towards_the_eye[axis])
}

/// Whether a sheet is between the eye and a point on a Block, for points all over the Blocks'
/// tops and fronts. It follows lines through the Scene and never looks at the screen.
fn is_a_sheet_in_the_way(scene: &Scene, distance: f64) -> bool {
    let camera = Camera::unscaled(scene, Angle::FIRST, distance);
    let eye = eye(&camera);
    let is_hidden = |point: Point| {
        scene.plates.iter().map(|plate| &plate.sheet).any(|sheet| {
            let part = (sheet.elevation - point[2]) / (eye[2] - point[2]);
            let [x, y] = [0, 1].map(|axis| point[axis] + part * (eye[axis] - point[axis]));
            part > 0.0
                && part < 1.0
                && (sheet.x..=sheet.x + sheet.width).contains(&x)
                && (sheet.y..=sheet.y + sheet.depth).contains(&y)
        })
    };
    scene.blocks.iter().any(|block| {
        let base = elevation(scene, block);
        let parts = || (0..=6).map(|part| f64::from(part) / 6.0);
        let points = parts().flat_map(|across| {
            parts().flat_map(move |part| {
                let x = block.x + across * block.width;
                [
                    [x, block.y + part * block.depth, base + block.height],
                    [x, block.y + block.depth, base + part * block.height],
                ]
            })
        });
        // Not the line where it stands on its own sheet.
        points.filter(|point| point[2] > base).any(is_hidden)
    })
}

#[test]
fn the_first_camera_has_every_block_in_the_pane() {
    for (name, scene) in all_sizes() {
        let distance = Camera::distance(&scene);
        for size in [vec2(556.0, 682.0), vec2(120.0, 682.0), vec2(1400.0, 90.0)] {
            let pane = Rect::from_min_size(pos2(30.0, 50.0), size);
            let camera = Camera::whole(&scene, Angle::FIRST, distance, pane);
            for block in &scene.blocks {
                let base = elevation(&scene, block);
                for corner in [base, base + block.height].map(|z| block_corners(block, z)) {
                    let mut seen = corner.map(|corner| camera.project(corner)).into_iter();
                    assert!(
                        seen.all(|at| pane.expand(0.1).contains(at)),
                        "{name}, {size}"
                    );
                }
            }
        }
    }
}

#[test]
fn no_sheet_covers_a_block_of_another() {
    for (name, scene) in all_sizes() {
        let distance = Camera::distance(&scene);
        assert!(!is_a_sheet_in_the_way(&scene, distance), "{name}");
    }
}

#[test]
fn the_camera_goes_back_only_when_a_sheet_would_cover_a_block() {
    let far = twelve_rows_of_files();
    let least = Camera::least_distance(&far);
    assert!(is_a_sheet_in_the_way(&far, least));
    assert!(Camera::distance(&far) >= 2.0 * least);
    assert!(is_a_sheet_in_the_way(&far, Camera::distance(&far) / 2.0));
    for (name, scene) in all_sizes() {
        let doublings = (Camera::distance(&scene) / Camera::least_distance(&scene)).log2();
        assert_eq!(doublings, doublings.round(), "{name}");
    }

    let near = scenes::pull_request_565();
    // Six widths of the map, which is 800 wide.
    assert!((Camera::distance(&near) - 6.0 * 790.0).abs() < 0.1);
}

#[test]
fn no_sheet_covers_a_high_block_however_many_rows_there_are() {
    for rows in 1..=24 {
        let mut scene = scenes::crowd(5 * rows, 3 * rows, 3 * rows);
        for block in &mut scene.blocks {
            // As high as the Core makes one (D-70).
            block.height = 30.0;
        }
        let distance = Camera::distance(&scene);
        assert!(!is_a_sheet_in_the_way(&scene, distance), "{rows}");
    }
}

#[test]
fn two_outlines_overlap_unless_a_side_of_one_of_them_parts_them() {
    let square = [[-5.0, -5.0], [5.0, -5.0], [5.0, 5.0], [-5.0, 5.0]].map(Pos2::from);
    let on_its_tip = |x: f32, y: f32| {
        [[0.0, -5.0], [5.0, 0.0], [0.0, 5.0], [-5.0, 0.0]].map(|[a, b]| pos2(x + a, y + b))
    };
    // Off each corner of the square, where only a side of the other one can part them.
    for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let [apart, over] = [8.0, 7.0].map(|away| on_its_tip(away * x, away * y));
        assert!(!overlap(&square, &apart) && !overlap(&apart, &square));
        assert!(overlap(&square, &over) && overlap(&over, &square));
    }
}

#[test]
fn at_any_angle_every_corner_is_well_in_front_of_the_eye() {
    for (name, scene) in all_sizes() {
        for (turn, steepness) in [(5.0, 50.0), (45.0, 20.0), (-45.0, 20.0), (45.0, 80.0)] {
            let angle = Angle { turn, steepness };
            let camera = Camera::unscaled(&scene, angle, Camera::distance(&scene));
            let nearest = corners_of(&scene).map(|corner| camera.seen(corner)[2]);
            assert!(nearest.fold(f64::INFINITY, f64::min) >= 0.75, "{name}");
        }
    }
}

/// In the numbers of 32 bits that the GPU works with.
#[test]
fn a_low_block_is_many_steps_of_depth_nearer_than_its_sheet() {
    for rows in [60, 200] {
        let scene = lowered(scenes::crowd(5 * rows, 3 * rows, 3 * rows));
        let pane = Rect::from_min_size(pos2(0.0, 0.0), vec2(580.0, 708.0));
        let camera = Camera::whole(&scene, Angle::FIRST, Camera::distance(&scene), pane);
        let matrix = camera.matrix(&scene, pane);
        let depth = |point: Point| {
            let [x, y, z] = point.map(|part| part as f32);
            let row = |i: usize| {
                let [a, b, c, d] = matrix.map(|column| column[i]);
                a * x + b * y + c * z + d
            };
            row(2) / row(3)
        };
        for block in &scene.blocks {
            let z = elevation(&scene, block);
            let [sheet, top] = [z, z + block.height].map(|z| depth([block.x, block.y, z]));
            assert!((0.0..=1.0).contains(&top) && sheet <= 1.0);
            let steps = sheet.to_bits().abs_diff(top.to_bits());
            assert!(top < sheet && steps > 100, "{rows} rows: {steps} steps");
        }
    }
}

#[test]
fn a_scene_with_nothing_in_it_has_a_camera_too() {
    let pane = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
    let scene = scenes::empty_sheets(&[]);
    let camera = Camera::whole(&scene, Angle::FIRST, Camera::distance(&scene), pane);
    assert!(camera.project([0.0; 3]).is_finite());
}

/// The part of the way from the eye through a point after which a Block is met.
fn is_met_after(scene: &Scene, block: &Block, eye: Point, through: Point) -> Option<f64> {
    let least = [block.x, block.y, elevation(scene, block)];
    let size = [block.width, block.depth, block.height];
    let (mut enters, mut leaves) = (f64::NEG_INFINITY, f64::INFINITY);
    for axis in 0..3 {
        let way = through[axis] - eye[axis];
        let one = (least[axis] - eye[axis]) / way;
        let other = (least[axis] + size[axis] - eye[axis]) / way;
        enters = enters.max(one.min(other));
        leaves = leaves.min(one.max(other));
    }
    (enters < leaves).then_some(enters)
}

fn meets_the_same(name: &str, scene: &Scene, angle: Angle) {
    let pane = Rect::from_min_size(pos2(12.0, 44.0), vec2(556.0, 716.0));
    let parts = [0.02, 0.35, 0.65, 0.98];
    let camera = Camera::whole(scene, angle, Camera::distance(scene), pane);
    let eye = eye(&camera);
    let step = scene.blocks.len() / 20 + 1;
    for block in scene.blocks.iter().step_by(step) {
        let base = elevation(scene, block);
        let points = parts.iter().flat_map(|one| {
            parts.iter().flat_map(move |other| {
                [
                    [*one, *other, 1.0],
                    [*one, 0.0, *other],
                    [*one, 1.0, *other],
                    [0.0, *one, *other],
                    [1.0, *one, *other],
                ]
            })
        });
        for [x, y, z] in points {
            let point = [
                block.x + x * block.width,
                block.y + y * block.depth,
                base + z * block.height,
            ];
            let met = scene
                .blocks
                .iter()
                .filter_map(|other| Some((is_met_after(scene, other, eye, point)?, &other.id)));
            let first = met.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id);
            let found = camera.block_at(scene, camera.project(point));
            assert_eq!(
                found.map(|block| &block.id),
                first,
                "{name} {angle:?}: {point:?}"
            );
        }
    }
}

/// Points all over the tops, fronts and both sides of the Blocks, against the Block that a line
/// from the eye through the point meets first. In the first view no sheet and no other Plate's
/// Block is in front of a Block. In the others that is so for the Blocks of one Plate alone.
#[test]
fn the_block_at_a_point_is_the_first_one_that_the_eye_meets_there() {
    let mut last_first = scenes::pull_request_565();
    last_first.blocks.reverse();
    let mut scenes = all_sizes();
    scenes.push(("#565, the last Block first", last_first));
    for (name, scene) in &scenes {
        meets_the_same(name, scene, Angle::FIRST);
    }
    for (name, scene) in &mut scenes {
        scene
            .blocks
            .retain(|block| block.plate == PlateName::Packages);
        for (turn, steepness) in [(-45.0, 20.0), (-20.0, 50.0), (45.0, 20.0)] {
            let angle = Angle { turn, steepness };
            meets_the_same(name, scene, angle);
        }
    }
}

#[test]
fn beside_the_blocks_there_is_none() {
    let pane = Rect::from_min_size(pos2(12.0, 44.0), vec2(556.0, 716.0));
    let scene = one_block();
    let camera = Camera::whole(&scene, Angle::FIRST, Camera::distance(&scene), pane);
    let block = &scene.blocks[0];
    let seen = camera.faces(&scene, block).into_iter().flatten();
    let around = Rect::from_points(&seen.collect::<Vec<_>>()).expand(2.0);
    for at in [
        around.left_center(),
        around.right_center(),
        around.center_top(),
        around.center_bottom(),
    ] {
        assert_eq!(camera.block_at(&scene, at), None, "{at}");
    }
}

#[test]
fn the_camera_turns_and_tilts_as_far_as_its_limits() {
    let angle = |turn, steepness| Angle { turn, steepness };
    assert_eq!(Angle::FIRST, angle(5.0, 50.0));
    assert_eq!(Angle::FIRST.turned(5.0, -5.0), angle(10.0, 45.0));
    assert_eq!(Angle::FIRST.turned(40.0, 30.0), angle(45.0, 80.0));
    assert_eq!(Angle::FIRST.turned(41.0, 31.0), angle(45.0, 80.0));
    assert_eq!(Angle::FIRST.turned(-50.0, -30.0), angle(-45.0, 20.0));
    assert_eq!(Angle::FIRST.turned(-51.0, -31.0), angle(-45.0, 20.0));
}

/// The first view and angles all over what the camera can do.
fn all_angles() -> impl Iterator<Item = Angle> {
    let turns = [-45.0, -20.0, 0.0, 20.0, 45.0];
    let all = turns
        .into_iter()
        .flat_map(|turn| [20.0, 50.0, 80.0].map(|steepness| Angle { turn, steepness }));
    std::iter::once(Angle::FIRST).chain(all)
}

#[test]
fn at_any_angle_all_of_the_map_is_in_the_pane_and_as_large_as_that_allows() {
    let panes = [vec2(556.0, 686.0), vec2(1400.0, 90.0), vec2(90.0, 700.0)];
    for (name, scene) in all_sizes() {
        let distance = Camera::distance(&scene);
        for angle in all_angles() {
            for size in panes {
                let pane = Rect::from_min_size(pos2(12.0, 52.0), size);
                let camera = Camera::whole(&scene, angle, distance, pane);
                let corners = corners_of(&scene).map(|corner| camera.project(corner));
                let map = Rect::from_points(&corners.collect::<Vec<_>>());
                assert!(
                    pane.expand(0.01).contains_rect(map),
                    "{name} {angle:?}: {map}"
                );
                let free = pane.size() - map.size();
                assert!(free.min_elem() < 0.01, "{name} {angle:?}: {map}");
                assert!(
                    map.center().distance(pane.center()) < 0.01,
                    "{name} {angle:?}"
                );
            }
        }
    }
}

/// The side of a Block that is drawn, across the rows and along them, is the one that looks to
/// the eye. Where the eye is between the two of them, neither does.
#[test]
fn at_any_angle_the_sides_of_a_block_that_are_drawn_look_to_the_eye() {
    let mut far_sides = 0;
    for (name, scene) in all_sizes() {
        for angle in all_angles() {
            let camera = Camera::unscaled(&scene, angle, Camera::distance(&scene));
            let [eye_x, eye_y, _] = eye(&camera);
            for block in &scene.blocks {
                let [_, across, along] = camera.faces(&scene, block);
                let z = elevation(&scene, block);
                let corner = |x: f64, y: f64| {
                    camera.project([block.x + x * block.width, block.y + y * block.depth, z])
                };
                let near = [corner(1.0, 1.0), corner(0.0, 1.0)];
                let far = [corner(1.0, 0.0), corner(0.0, 0.0)];
                if eye_y > block.y + block.depth {
                    assert_eq!(across[2..], near, "{name} {angle:?}");
                } else if eye_y < block.y {
                    assert_eq!(across[2..], far, "{name} {angle:?}");
                    far_sides += 1;
                }
                if eye_x > block.x + block.width {
                    assert_eq!(along[2..], [near[0], far[0]], "{name} {angle:?}");
                } else if eye_x < block.x {
                    assert_eq!(along[2..], [near[1], far[1]], "{name} {angle:?}");
                }
            }
        }
    }
    assert!(far_sides > 50, "{far_sides}");
}
