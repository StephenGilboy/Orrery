//! Where the names stand, without a window.

use egui::{Context, Pos2, RawInput, Rect, Shape, pos2, vec2};
use service::map::{PlateName, Scene};
use service::steps::StepNumber;

use super::super::camera::Angle;
use super::super::scenes;
use super::*;

const PANE: Rect = Rect {
    min: pos2(12.0, 52.0),
    max: pos2(568.0, 738.0),
};

/// Each text drawn, and its four corners.
fn drawn(
    scene: &Scene,
    angle: Angle,
    draw: impl Fn(&Painter, &Camera, &Front<'_>),
) -> Vec<(String, [Pos2; 4])> {
    let camera = Camera::whole(scene, angle, Camera::distance(scene), PANE);
    let context = Context::default();
    context.set_fonts(look::fonts());
    // The fonts are there from the second frame on.
    let mut shapes = vec![];
    for _ in 0..2 {
        let mut output = context.run_ui(RawInput::default(), |ui| {
            let all = Rect::from_min_size(Pos2::ZERO, vec2(580.0, 840.0));
            draw(
                &ui.painter().with_clip_rect(all),
                &camera,
                &Front::new(scene, &camera),
            );
        });
        output.textures_delta.clear();
        shapes = std::mem::take(&mut output.shapes);
    }
    let texts = shapes
        .into_iter()
        .filter_map(|clipped| match clipped.shape {
            Shape::Text(text) => {
                let rect = text.galley.rect;
                let corners = [
                    rect.left_top(),
                    rect.right_top(),
                    rect.right_bottom(),
                    rect.left_bottom(),
                ];
                let turned = Rot2::from_angle(text.angle);
                let corners = corners.map(|corner| text.pos + turned * corner.to_vec2());
                Some((text.galley.text().to_owned(), corners))
            }
            _ => None,
        });
    texts.collect()
}

/// The first view turned to these degrees.
fn at(turn: f64, steepness: f64) -> Angle {
    Angle { turn, steepness }
}

const LIMITS: [[f64; 2]; 4] = [[-45.0, 20.0], [-45.0, 80.0], [45.0, 20.0], [45.0, 80.0]];

#[test]
fn a_name_on_a_turned_map_runs_along_its_row_and_is_inside_the_top_of_its_block() {
    let scene = scenes::pull_request_565();
    // From level there is hardly room for any, and from steep a sheet covers some.
    let counts = [3, 33, 2, 33, 36, 51];
    let angles = LIMITS.into_iter().chain([[45.0, 50.0], [-10.0, 50.0]]);
    for ([turn, steepness], count) in angles.zip(counts) {
        let angle = at(turn, steepness);
        let camera = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let names = drawn(&scene, angle, |painter, camera, front| {
            of_blocks(painter, &scene, camera, front)
        });
        for (name, corners) in &names {
            let middle = corners[0] + (corners[2] - corners[0]) / 2.0;
            let mut blocks = scene.blocks.iter();
            let block = blocks.find(|block| camera.middle_of(&scene, block).distance(middle) < 0.6);
            let block = block.unwrap_or_else(|| panic!("{name} is in the middle of no Block"));
            let [top, ..] = camera.faces(&scene, block);
            assert!(
                corners.iter().all(|corner| contains(&top, *corner)),
                "{name} at {turn}, {steepness}"
            );
            let row = (top[1] - top[0]).normalized() + (top[2] - top[3]).normalized();
            let along = (corners[1] - corners[0]).normalized();
            assert!(
                row.normalized().dot(along) > 0.9999,
                "{name} at {turn}, {steepness}"
            );
        }
        assert_eq!(names.len(), count, "{turn}, {steepness}");
    }
}

#[test]
fn up_to_five_degrees_to_a_side_every_name_is_level() {
    let scene = scenes::pull_request_565();
    let of_blocks = |painter: &Painter, camera: &Camera, front: &Front<'_>| {
        of_blocks(painter, &scene, camera, front)
    };
    for angle in [at(5.0, 50.0), at(-5.0, 80.0), at(5.0, 80.0), at(0.0, 20.0)] {
        for (name, corners) in drawn(&scene, angle, of_blocks) {
            assert_eq!(corners[0].y, corners[1].y, "{name}");
        }
    }
    for angle in [at(5.25, 50.0), at(-5.25, 50.0)] {
        for (name, corners) in drawn(&scene, angle, of_blocks) {
            assert_ne!(corners[0].y, corners[1].y, "{name}");
        }
    }
}

#[test]
fn the_name_of_a_plate_is_under_the_lower_end_of_its_sheet_and_in_the_pane() {
    let all = [PlateName::Packages, PlateName::Files, PlateName::Functions];
    let scene = scenes::empty_sheets(&all);
    for [turn, steepness] in LIMITS
        .into_iter()
        .chain([[5.0, 50.0], [5.25, 50.0], [-5.25, 50.0]])
    {
        let angle = at(turn, steepness);
        let camera = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let names = drawn(&scene, angle, |painter, camera, front| {
            of_plates(painter, &scene, camera, front)
        });
        assert_eq!(names.len(), 3);
        for ((name, corners), plate) in names.iter().zip(&scene.plates) {
            let sheet = &plate.sheet;
            let ends = [sheet.x, sheet.x + sheet.width]
                .map(|x| camera.project([x, sheet.y + sheet.depth, sheet.elevation]));
            let lower = if turn > 5.0 { ends[1] } else { ends[0] };
            let nearest = Rect::from_points(corners).distance_to_pos(lower);
            assert!((3.0..4.0).contains(&nearest), "{name}: {nearest}");
            assert!(
                corners
                    .iter()
                    .all(|corner| (0.0..=580.0).contains(&corner.x)),
                "{name}"
            );
            // Under the edge, however it runs.
            let edge = |x: f32| {
                ends[0].y + (x - ends[0].x) / (ends[1].x - ends[0].x) * (ends[1].y - ends[0].y)
            };
            if turn.abs() > 5.0 {
                assert!(
                    corners[..2].iter().all(|corner| corner.y > edge(corner.x)),
                    "{name} at {turn}, {steepness}"
                );
            }
        }
    }
}

#[test]
fn the_name_of_a_plate_that_a_higher_one_covers_is_left_out() {
    let scene = scenes::pull_request_565();
    for (angle, are_there) in [
        (at(5.0, 50.0), &["PACKAGES", "FILES", "FUNCTIONS"][..]),
        (at(5.0, 80.0), &["PACKAGES"]),
        // One corner of FILES is on the Packages sheet, the right one and the left one.
        (at(-20.0, 72.0), &["PACKAGES", "FUNCTIONS"]),
        (at(20.0, 72.0), &["PACKAGES", "FUNCTIONS"]),
    ] {
        let names = drawn(&scene, angle, |painter, camera, front| {
            of_plates(painter, &scene, camera, front)
        });
        let names: Vec<_> = names.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, are_there, "{angle:?}");
    }
}

#[test]
fn a_covered_file_of_the_step_has_its_number_only_when_it_is_the_selected_one() {
    let scene = scenes::pull_request_565();
    let files = scene.blocks.iter();
    let files = files.filter(|block| block.plate == PlateName::Files);
    let files: Vec<_> = files.map(|block| block.id.clone()).collect();
    let step = CurrentStep {
        number: StepNumber::FIRST,
        files: files.clone(),
    };
    let numbers = |angle, selected: Option<&BlockId>| {
        let numbers = drawn(&scene, angle, |painter, camera, front| {
            of_the_step(painter, &scene, camera, front, &step, selected)
        });
        numbers.len()
    };
    assert_eq!(numbers(at(5.0, 50.0), None), files.len());
    let seen = numbers(at(5.0, 80.0), None);
    let selected = files.iter().map(|id| numbers(at(5.0, 80.0), Some(id)));
    let more: usize = selected.map(|with| with - seen).sum();
    // Each covered one gets its number back, and no other one a second.
    assert_eq!((seen, more), (0, files.len()));
}

#[test]
fn a_white_line_is_drawn_around_the_selected_block_only_where_something_is_in_front_of_it() {
    let scene = scenes::pull_request_565();
    let lines = |angle: Angle| {
        let camera = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let front = Front::new(&scene, &camera);
        let count = |plate: PlateName| {
            let blocks = scene.blocks.iter().filter(|block| block.plate == plate);
            let context = Context::default();
            let output = context.run_ui(RawInput::default(), |ui| {
                for block in blocks.clone() {
                    of_the_selected(ui.painter(), &scene, &camera, &front, block);
                }
            });
            let mut output = output;
            output.textures_delta.clear();
            let lines = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Path(path) => Some(path.points.clone()),
                    _ => None,
                });
            lines.count()
        };
        [PlateName::Packages, PlateName::Files, PlateName::Functions].map(count)
    };
    // In the first view only the high Blocks of a changed row hide a part of the one behind.
    assert_eq!(lines(at(5.0, 50.0)), [3, 1, 0]);
    assert_eq!(lines(at(5.0, 80.0)), [0, 10, 8]);
}
