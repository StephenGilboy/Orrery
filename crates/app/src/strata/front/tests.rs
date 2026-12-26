//! What is in front, against a second way of working it out.

use egui::{pos2, vec2};
use service::map::{BlockState, PackageState, PlateName};

use super::super::camera::Angle;
use super::super::scenes;
use super::*;

const PANE: Rect = Rect {
    min: pos2(12.0, 52.0),
    max: pos2(568.0, 738.0),
};

const ANGLES: [[f64; 2]; 6] = [
    [5.0, 50.0],
    [-45.0, 20.0],
    [-45.0, 80.0],
    [45.0, 20.0],
    [45.0, 80.0],
    [10.0, 65.0],
];

fn camera(scene: &Scene, [turn, steepness]: [f64; 2]) -> Camera {
    let angle = Angle { turn, steepness };
    Camera::whole(scene, angle, Camera::distance(scene), PANE)
}

/// The part of the way from one point through another after which a box is met, by asking each of
/// its six sides.
fn is_met_after(corner: Point, size: Point, from: Point, through: Point) -> Option<f64> {
    let sides = [0, 1, 2]
        .into_iter()
        .flat_map(|axis| [(axis, 0.0), (axis, size[axis])]);
    let met = sides.filter_map(|(axis, further)| {
        let part = (corner[axis] + further - from[axis]) / (through[axis] - from[axis]);
        let is_on_it = [0, 1, 2]
            .into_iter()
            .filter(|other| *other != axis)
            .all(|other| {
                let at = from[other] + part * (through[other] - from[other]) - corner[other];
                (0.0..=size[other]).contains(&at)
            });
        is_on_it.then_some(part)
    });
    met.min_by(f64::total_cmp)
}

/// Points all over the tops and all four sides of the Blocks, and over the sheets, against what a
/// line from the eye through the point meets first.
#[test]
fn what_is_seen_at_a_point_is_the_first_thing_that_the_eye_meets_there() {
    let mut last_first = scenes::pull_request_565();
    last_first.blocks.reverse();
    let scenes = [
        ("#565", scenes::pull_request_565()),
        ("#565, the last Block first", last_first),
        ("60 rows a Plate", scenes::crowd(300, 180, 180)),
        (
            "one Block",
            scenes::one_block(BlockState::Package(PackageState::Untouched)),
        ),
        (
            "no Block",
            scenes::empty_sheets(&[PlateName::Packages, PlateName::Files]),
        ),
    ];
    for (name, scene) in scenes {
        let boxes = scene.plates.iter().flat_map(|plate| {
            let sheet = &plate.sheet;
            let on_it = scene
                .blocks
                .iter()
                .filter(|block| block.plate == plate.name);
            let blocks = on_it.map(|block| {
                let corner = [block.x, block.y, sheet.elevation];
                (
                    plate.name,
                    Some(&block.id),
                    corner,
                    [block.width, block.depth, block.height],
                )
            });
            let corner = [sheet.x, sheet.y, sheet.elevation];
            blocks.chain([(plate.name, None, corner, [sheet.width, sheet.depth, 0.0])])
        });
        let boxes: Vec<_> = boxes.collect();
        for angle in ANGLES {
            let camera = camera(&scene, angle);
            let front = Front::new(&scene, &camera);
            let eye = camera.eye();
            for (_, _, corner, size) in boxes.iter().step_by(boxes.len() / 20 + 1) {
                let parts = [0.02, 0.35, 0.65, 0.98];
                let points = parts.iter().flat_map(|one| {
                    parts.iter().flat_map(move |other| {
                        [
                            [*one, *other, 1.0],
                            [*one, 1.0, *other],
                            [*one, 0.0, *other],
                            [0.0, *one, *other],
                            [1.0, *one, *other],
                        ]
                    })
                });
                // A sheet has no sides.
                let points = points.filter(|point| {
                    size[2] > 0.0 || [point[0], point[1]].iter().all(|part| parts.contains(part))
                });
                for point in points {
                    let point = [0, 1, 2].map(|axis| corner[axis] + point[axis] * size[axis]);
                    let met = boxes.iter().filter_map(|(plate, block, corner, size)| {
                        Some((is_met_after(*corner, *size, eye, point)?, (*plate, *block)))
                    });
                    let first = met.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, seen)| seen);
                    let seen = front.part_at(camera.project(point));
                    let seen =
                        seen.map(|part| (part.plate.name, part.block.map(|block| &block.id)));
                    assert_eq!(seen, first, "{name} from {angle:?}: {point:?}");
                }
            }
        }
    }
}

#[test]
fn beside_the_map_there_is_nothing() {
    let scene = scenes::one_block(BlockState::Package(PackageState::Untouched));
    let camera = camera(&scene, [45.0, 50.0]);
    let front = Front::new(&scene, &camera);
    for at in [
        PANE.left_top(),
        PANE.right_top(),
        pos2(290.0, 60.0),
        PANE.min - vec2(9.0, 9.0),
    ] {
        assert!(front.part_at(at).is_none(), "{at}");
    }
}

#[test]
fn a_higher_plate_is_in_front_only_of_the_lower_ones() {
    let scene = scenes::pull_request_565();
    let camera = camera(&scene, [5.0, 80.0]);
    let front = Front::new(&scene, &camera);
    let [packages, files, functions] = [0, 1, 2].map(|i| &scene.plates[i]);
    // On the Packages sheet, over the Files one.
    let sheet = &packages.sheet;
    let at = camera.project([
        sheet.x + 700.0,
        sheet.y + sheet.depth - 1.0,
        sheet.elevation,
    ]);
    assert!(!front.is_a_higher_plate_at(packages, at));
    assert!(front.is_a_higher_plate_at(files, at));
    assert!(front.is_a_higher_plate_at(functions, at));
    // From the first view no sheet covers another.
    let camera = self::camera(&scene, [5.0, 50.0]);
    let front = Front::new(&scene, &camera);
    for plate in &scene.plates {
        let sheet = &plate.sheet;
        let at = camera.project([
            sheet.x + 700.0,
            sheet.y + sheet.depth - 1.0,
            sheet.elevation,
        ]);
        assert!(!front.is_a_higher_plate_at(plate, at));
    }
}

#[test]
fn a_place_is_taken_by_any_face_of_a_block_and_not_beside_it() {
    let scene = scenes::one_block(BlockState::Package(PackageState::Untouched));
    let (plate, block) = (&scene.plates[0], &scene.blocks[0]);
    for turn in [-40.0, 40.0] {
        let angle = Angle {
            turn,
            steepness: 30.0,
        };
        let camera = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let front = Front::new(&scene, &camera);
        let is_taken = |at| front.is_taken(plate, Rect::from_center_size(at, vec2(2.0, 1.0)));
        for face in camera.faces(&scene, block) {
            assert!(is_taken(face[0] + (face[2] - face[0]) / 2.0), "{turn}");
        }
        // Between the turned Block and the corners of the rectangle around it.
        let around = camera.outline_of(&scene, block).shrink(1.0);
        for corner in [around.left_top(), around.right_top()] {
            assert!(!is_taken(corner), "{turn}, {corner}");
        }
    }
}
