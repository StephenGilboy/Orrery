//! Where the names stand, without a window.

use std::collections::BTreeSet;

use egui::{Context, Pos2, RawInput, Rect, Shape, pos2, vec2};
use service::map::{Block, BlockState, Kind, PackageState, PlateName, Scene};
use service::steps::StepNumber;

use super::super::camera::{Angle, overlap};
use super::super::{CurrentStep, scenes};
use super::*;

/// The map in the pane of the design page, 580 by 840, below two rows of legend.
const PANE: Rect = Rect {
    min: pos2(12.0, 72.0),
    max: pos2(568.0, 738.0),
};

/// Each text drawn, and its four corners.
fn drawn(
    scene: &Scene,
    angle: Angle,
    draw: impl Fn(&Painter, &Camera, &Front<'_>),
) -> Vec<(String, [Pos2; 4])> {
    let camera = Camera::whole(scene, angle, Camera::distance(scene), PANE);
    drawn_by(scene, &camera, draw)
}

/// The same as this camera sees it.
fn drawn_by(
    scene: &Scene,
    camera: &Camera,
    draw: impl Fn(&Painter, &Camera, &Front<'_>),
) -> Vec<(String, [Pos2; 4])> {
    let context = Context::default();
    context.set_fonts(look::fonts());
    // The fonts are there from the second frame on.
    let mut shapes = vec![];
    for _ in 0..2 {
        let mut output = context.run_ui(RawInput::default(), |ui| {
            let all = Rect::from_min_size(Pos2::ZERO, vec2(580.0, 840.0));
            draw(
                &ui.painter().with_clip_rect(all),
                camera,
                &Front::new(scene, camera),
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

/// How each Block of #565 is drawn in this Step, with no change hidden.
fn looks_of(scene: &Scene, number: u32) -> Vec<Look> {
    let step = step_of_565(scene, number);
    let blocks = scene.blocks.iter();
    blocks
        .map(|block| Look::of(block, &step, &BTreeSet::new()))
        .collect()
}

/// The names of the Blocks of #565 beside the outlines that are drawn, in the first Step.
fn of_blocks_of(painter: &Painter, scene: &Scene, camera: &Camera, front: &Front<'_>, zoom: f32) {
    let looks = looks_of(scene, 1);
    let widths = outlines(painter, scene, camera, &looks);
    of_blocks(painter, scene, camera, front, &looks, &widths, zoom);
}

/// Every angle that the camera allows, in the steps of the keys.
fn all_angles() -> impl Iterator<Item = Angle> {
    let turns = (-9..=9).map(|i| 5.0 * f64::from(i));
    turns.flat_map(|turn| (4..=16).map(move |i| at(turn, 5.0 * f64::from(i))))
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
    let counts = [4, 33, 3, 33, 35, 51];
    let angles = LIMITS.into_iter().chain([[45.0, 50.0], [-10.0, 50.0]]);
    for ([turn, steepness], count) in angles.zip(counts) {
        let angle = at(turn, steepness);
        let camera = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let names = drawn(&scene, angle, |painter, camera, front| {
            of_blocks_of(painter, &scene, camera, front, 1.0)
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
        of_blocks_of(painter, &scene, camera, front, 1.0)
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
            of_plates(painter, &scene, camera, front, 1.0)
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

/// The names of the Plates of #565 at this angle, with their places.
fn plates_at(scene: &Scene, angle: Angle) -> Vec<(String, Rect)> {
    let names = drawn(scene, angle, |painter, camera, front| {
        of_plates(painter, scene, camera, front, 1.0)
    });
    let names = names.into_iter();
    names
        .map(|(name, corners)| (name, Rect::from_points(&corners)))
        .collect()
}

const FUNCTIONS: &str = "FUNCTIONS IN RUST AND TYPESCRIPT";

#[test]
fn no_part_of_the_name_of_a_plate_stands_on_a_block_or_on_a_higher_plate() {
    let scene = scenes::pull_request_565();
    // At the lower corner, at the other one, and nowhere.
    let mut counts = [[0; 3]; 3];
    for angle in all_angles() {
        let camera = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let front = Front::new(&scene, &camera);
        let names = plates_at(&scene, angle);
        let plates = scene.plates.iter().zip(["PACKAGES", "FILES", FUNCTIONS]);
        for ((plate, words), counts) in plates.zip(&mut counts) {
            let Some((_, place)) = names.iter().find(|(name, _)| name == words) else {
                counts[2] += 1;
                continue;
            };
            // What is seen there, point by point, which the names don't go by.
            let nearby = front.within(*place);
            let along = |from: f32, to: f32| (0..=(to - from) as u32).map(move |i| from + i as f32);
            for x in along(place.min.x, place.max.x) {
                for y in along(place.min.y, place.max.y) {
                    let at = pos2(x, y);
                    assert!(nearby.block_at(at).is_none(), "{words} at {angle:?}, {at}");
                    assert!(
                        !nearby.is_a_higher_plate_at(plate, at),
                        "{words} at {angle:?}, {at}"
                    );
                }
            }
            let sheet = &plate.sheet;
            let end = |x| camera.project([x, sheet.y + sheet.depth, sheet.elevation]);
            let ends = [end(sheet.x), end(sheet.x + sheet.width)];
            let is_left = (place.min - ends[0] - vec2(2.0, 3.0)).length() < 0.1;
            let is_right = (place.right_top() - ends[1] - vec2(-2.0, 3.0)).length() < 0.1;
            assert!(is_left != is_right, "{words} at {angle:?}");
            counts[usize::from(is_right != (angle.turn > 5.0))] += 1;
        }
    }
    assert_eq!(counts, [[161, 47, 39], [113, 47, 87], [210, 12, 25]]);
}

#[test]
fn the_name_of_a_plate_goes_to_the_other_corner_and_is_left_out_if_both_are_taken() {
    let scene = scenes::pull_request_565();
    let ends = |angle| {
        let names = plates_at(&scene, angle);
        let names = names.into_iter();
        names
            .map(|(name, place)| (name, place.center().x > PANE.center().x))
            .collect::<Vec<_>>()
    };
    let is_right = |name: &str, is_right| (name.to_owned(), is_right);
    // In the first view the long name would be on the lowest row at the left.
    assert_eq!(
        ends(Angle::FIRST),
        [
            is_right("PACKAGES", false),
            is_right("FILES", false),
            is_right(FUNCTIONS, true)
        ]
    );
    // From steepest the sheets are over each other.
    assert_eq!(ends(at(5.0, 80.0)), [is_right("PACKAGES", false)]);
}

/// The names are nearest to each other in a narrow pane, and without a Block to stand on nothing
/// else keeps them apart.
#[test]
fn no_two_names_of_plates_lie_on_each_other() {
    let with = scenes::pull_request_565();
    let mut without = with.clone();
    without
        .blocks
        .retain(|block| block.plate != PlateName::Functions);
    let of_plates_in = |scene: &Scene, angle, width| {
        let pane = Rect::from_min_size(Pos2::ZERO, vec2(width, 695.0));
        let camera = Camera::whole(scene, angle, Camera::distance(scene), pane);
        let names = drawn_by(scene, &camera, |painter, camera, front| {
            of_plates(&painter.with_clip_rect(pane), scene, camera, front, 1.0)
        });
        let names = names.into_iter();
        names
            .map(|(name, corners)| (name, Rect::from_points(&corners)))
            .collect::<Vec<_>>()
    };
    let mut counts = [0; 4];
    for angle in all_angles() {
        for (scene, width) in [
            (&with, 280.0),
            (&with, 548.0),
            (&without, 280.0),
            (&without, 548.0),
        ] {
            let names = of_plates_in(scene, angle, width);
            counts[names.len()] += 1;
            for (at, (name, place)) in names.iter().enumerate() {
                for (other, its) in &names[at + 1..] {
                    assert!(
                        !place.intersects(*its),
                        "{name} and {other} at {angle:?}, {width}"
                    );
                }
            }
        }
    }
    // The highest is never left out for another name.
    assert!(counts[3] > 400, "{counts:?}");
}

#[test]
fn a_text_on_any_face_of_a_block_overlaps_it() {
    let scene = scenes::pull_request_565();
    for turn in [-45.0, -20.0, 20.0, 45.0] {
        let camera = Camera::whole(&scene, at(turn, 30.0), Camera::distance(&scene), PANE);
        for block in &scene.blocks {
            let faces = camera.faces(&scene, block);
            for face in faces {
                let middle = face[0] + (face[2] - face[0]) / 2.0;
                let text = |at: Pos2| {
                    let text = Rect::from_center_size(at, vec2(2.0, 1.0));
                    [
                        text.left_top(),
                        text.right_top(),
                        text.right_bottom(),
                        text.left_bottom(),
                    ]
                };
                assert!(overlap(&text(middle), &face), "{turn}, {face:?}");
                assert!(overlap(&face, &text(middle)), "{turn}, {face:?}");
                // Beside it, over it and under it.
                let around = Rect::from_points(&face).expand(3.0);
                for at in [
                    around.left_center(),
                    around.right_center(),
                    around.center_top(),
                    around.center_bottom(),
                ] {
                    assert!(!overlap(&text(at), &face), "{turn}, {face:?}, {at}");
                    assert!(!overlap(&face, &text(at)), "{turn}, {face:?}, {at}");
                }
            }
        }
    }
}

#[test]
fn the_name_of_a_plate_is_smaller_only_where_all_of_it_is_in_the_pane_then() {
    let scene = scenes::empty_sheets(&[PlateName::Functions]);
    let context = Context::default();
    context.set_fonts(look::fonts());
    let shown = |angle, pane: Rect, zoom| {
        let camera = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let mut shown = None;
        // The fonts are there from the second frame on.
        for _ in 0..2 {
            let mut output = context.run_ui(RawInput::default(), |ui| {
                let front = Front::new(&scene, &camera);
                let painter = ui.painter().with_clip_rect(pane);
                of_plates(&painter, &scene, &camera, &front, zoom);
            });
            output.textures_delta.clear();
            let mut shapes = output.shapes.iter();
            shown = shapes.find_map(|clipped| match &clipped.shape {
                Shape::Text(text) => {
                    let size = text.galley.job.sections[0].format.font_id.size;
                    Some((size, text.visual_bounding_rect()))
                }
                _ => None,
            });
        }
        shown.unwrap()
    };
    // The name begins at the left end of the sheet, or ends at the right one.
    for (angle, is_cut_at_the_right) in [(Angle::FIRST, true), (at(10.0, 50.0), false)] {
        let mut sizes = vec![];
        for cut in (0..220).map(|i| 180.0 + 2.0 * i as f32) {
            let mut pane = Rect::from_min_size(Pos2::ZERO, vec2(580.0, 840.0));
            if is_cut_at_the_right {
                pane.max.x -= cut;
            } else {
                pane.min.x += cut;
            }
            let (size, name) = shown(angle, pane, 1.0);
            if size < 10.0 {
                assert!(pane.contains_rect(name), "{size}: {name} in {pane}");
            }
            sizes.push(size);
            // Zoomed in it doesn't change while the map moves.
            assert_eq!(shown(angle, pane, 1.25).0, 10.0);
        }
        sizes.dedup();
        assert_eq!(sizes, [10.0, 9.0, 8.0, 10.0]);
    }
}

/// How wide the text of a Block is, and how high, with letters of 8 points.
fn at_eight(context: &Context, text: &str) -> Vec2 {
    let mut size = Vec2::ZERO;
    let mut output = context.run_ui(RawInput::default(), |ui| {
        let format = TextFormat {
            line_height: Some(8.0 * LINE),
            ..TextFormat::simple(look::code(8.0), look::TEXT)
        };
        let mut job = LayoutJob::single_section(text.to_owned(), format);
        job.halign = Align::Center;
        size = ui.painter().layout_job(job).size();
    });
    output.textures_delta.clear();
    size
}

#[test]
fn a_block_of_changed_code_has_its_name_wherever_an_outline_2_wide_leaves_room_for_it() {
    let scene = scenes::pull_request_565();
    let context = Context::default();
    context.set_fonts(look::fonts());
    at_eight(&context, "a");
    let looks = looks_of(&scene, 1);
    let is_code = |look: &Look| matches!(look, Look::Changed { .. });
    let code = scene.blocks.iter().zip(&looks);
    let code = code.filter(|(_, look)| is_code(look));
    let mut names: Vec<_> = code.map(|(block, _)| block.label.full()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "claims_for_call",
            "claims_for_routed",
            "counterpoint",
            "crates/counterpoint/src/calls.rs"
        ]
    );
    // Of the names, and of the one with a word above it.
    let (mut counts, mut with_a_word) = ([0; 5], [0; 5]);
    let mut alone = 0;
    for (angle, zoom) in all_angles().flat_map(|angle| [(angle, 1.0), (angle, 2.0)]) {
        let whole = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let camera = whole.larger(zoom, PANE.center(), pos2(1000.0, 1000.0));
        let front = Front::new(&scene, &camera);
        let (mut widths, mut texts) = (vec![], vec![]);
        let mut output = context.run_ui(RawInput::default(), |ui| {
            // As wide as all of the map, so that no Block is out of it.
            let all = Rect::from_min_size(Pos2::ZERO, vec2(2000.0, 2000.0));
            let painter = ui.painter().with_clip_rect(all);
            widths = outlines(&painter, &scene, &camera, &looks);
            of_blocks_of(&painter, &scene, &camera, &front, zoom);
        });
        output.textures_delta.clear();
        for clipped in &output.shapes {
            if let Shape::Text(text) = &clipped.shape {
                texts.push(text.galley.text().to_owned());
            }
        }
        for ((block, look), width) in scene.blocks.iter().zip(&looks).zip(&widths) {
            if !is_code(look) {
                assert_eq!(*width, look.outline().width, "{}", block.label.full());
                continue;
            }
            let [top, ..] = camera.faces(&scene, block);
            let middle = camera.middle_of(&scene, block);
            let half = |i: usize| top[i] + (top[(i + 1) % 4] - top[i]) / 2.0;
            let has_room = |text: &str, line: f32| {
                let size = at_eight(&context, text) + Vec2::splat(2.0 * line);
                if angle.turn.abs() <= 5.0 {
                    size.x <= half(1).x - half(3).x && size.y <= half(2).y - half(0).y
                } else {
                    let along = (half(1) - half(3)).normalized();
                    [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
                        .iter()
                        .all(|[x, y]| {
                            let down = vec2(-along.y, along.x);
                            contains(&top, middle + along * size.x * *x + down * size.y * *y)
                        })
                }
            };
            let name = block.label.lines().collect::<Vec<_>>().join("\n");
            let word = format!("comment\n{name}");
            let full = block.label.full();
            let is_comment = full == "claims_for_call";
            let expected = match () {
                () if is_comment && has_room(&word, 3.0) => 0,
                () if is_comment && has_room(&word, 2.0) => 1,
                () if has_room(&name, 3.0) => 2,
                () if has_room(&name, 2.0) => 3,
                () => 4,
            };
            if is_comment {
                with_a_word[expected] += 1;
            } else {
                counts[expected] += 1;
            }
            assert_eq!(
                *width,
                [3.0, 2.0, 3.0, 2.0, 3.0][expected],
                "{full} at {angle:?}, {zoom}"
            );
            let there = [&word, &name].map(|text| texts.contains(text));
            let nothing_covers_it = (0..=20).all(|x| {
                (0..=20).all(|y| {
                    let [x, y] = [x, y].map(|i| 0.02 + 0.048 * i as f32);
                    let one = top[0] + (top[1] - top[0]) * x;
                    let other = top[3] + (top[2] - top[3]) * x;
                    let seen = front.block_at(one + (other - one) * y);
                    seen.is_some_and(|seen| seen.id == block.id)
                })
            });
            if nothing_covers_it || expected == 4 {
                let should = [expected < 2, expected == 2 || expected == 3];
                assert_eq!(there, should, "{full} at {angle:?}, {zoom}");
            }
            // Something covers a part of the two, but not of the name.
            alone += usize::from(expected < 2 && there == [false, true]);
            // Never both, and never the word without room for it.
            assert!(
                !(there[0] && (there[1] || expected >= 2)),
                "{full} at {angle:?}"
            );
        }
    }
    // Word and name beside the full width, and beside the narrower one; the name alone beside
    // each; and neither.
    assert_eq!(counts, [0, 0, 1326, 42, 114]);
    assert_eq!(with_a_word, [449, 16, 14, 7, 8]);
    assert_eq!(alone, 9);
}

/// A Step of #565: the first has its code, the second its tests and the third its paper trail.
fn step_of_565(scene: &Scene, number: u32) -> InStep {
    let of = [Kind::Code, Kind::Tests, Kind::PaperTrail][number as usize - 1];
    let is_of_it =
        |block: &&Block| matches!(block.state, BlockState::File { kind, .. } if kind == of);
    let files = scene.blocks.iter().filter(is_of_it);
    let step = CurrentStep {
        number: StepNumber::new(number).unwrap(),
        files: files.map(|block| block.id.clone()).collect(),
    };
    InStep::new(scene, &step)
}

/// The ground of a number of one digit.
const ONE_DIGIT: Vec2 = Vec2::splat(14.0);

/// The mark of each Block of the Step in this view, with none selected.
fn marks<'a>(scene: &'a Scene, camera: &Camera, step: &InStep) -> Vec<(&'a Block, Option<Mark>)> {
    let front = Front::new(scene, camera);
    let blocks = scene.blocks.iter().filter(|block| step.has(block));
    let marks = blocks.map(|block| (block, mark(scene, camera, &front, block, ONE_DIGIT, false)));
    marks.collect()
}

fn whole(scene: &Scene, angle: Angle, width: f32) -> Camera {
    // At 280 the legend has four rows.
    let top = if width < 580.0 { 112.0 } else { 72.0 };
    let pane = Rect::from_min_max(pos2(12.0, top), pos2(width - 12.0, PANE.max.y));
    Camera::whole(scene, angle, Camera::distance(scene), pane)
}

#[test]
fn in_the_first_view_of_pull_request_565_no_block_has_a_dot() {
    let scene = scenes::pull_request_565();
    for (width, number, without) in [
        (580.0, 1, vec![]),
        (580.0, 2, vec![]),
        (580.0, 3, vec![]),
        // The sheet of the Files is in front of it.
        (280.0, 1, vec!["claims_for_call"]),
        (280.0, 2, vec![]),
        (280.0, 3, vec![]),
    ] {
        let step = step_of_565(&scene, number);
        let marks = marks(&scene, &whole(&scene, Angle::FIRST, width), &step);
        let mut none = vec![];
        for (block, mark) in marks {
            match mark {
                Some(Mark::Number(_)) => {}
                Some(Mark::Dot(dot)) => panic!("{} has {dot}", block.label.full()),
                None => none.push(block.label.full()),
            }
        }
        assert_eq!(none, without, "{width}, Step {number}");
    }
}

#[test]
fn a_number_reaches_into_the_pane_from_a_block_just_outside_of_it() {
    let scene = scenes::pull_request_565();
    let step = step_of_565(&scene, 1);
    let camera = whole(&scene, Angle::FIRST, 580.0);
    let is_it = |block: &&Block| block.label.full().ends_with("calls.rs");
    let block = scene.blocks.iter().find(is_it).unwrap();
    // Its top begins 2 below the lower edge of the pane of `drawn_by`.
    let outline = camera.outline_of(&scene, block);
    let camera = camera.larger(1.0, outline.left_top(), pos2(outline.min.x, 842.0));
    let [top, ..] = camera.faces(&scene, block);
    let numbers = drawn_by(&scene, &camera, |painter, camera, front| {
        of_the_step(painter, &scene, camera, front, &step, None);
    });
    let ground = Rect::from_min_size(top[0] - vec2(3.0, 5.0), ONE_DIGIT);
    let is_its = |(_, [corner, ..]): &(String, [Pos2; 4])| ground.contains(*corner);
    assert!(numbers.iter().any(is_its), "{numbers:?}");
}

/// Whether another part of the map is in front of this point just inside the far left corner of a
/// Block's top, by the outlines and by what stands nearer to the eye.
fn is_covered(scene: &Scene, camera: &Camera, block: &Block, at: Pos2) -> bool {
    let is_higher = |plate: PlateName| {
        let elevation = |name| {
            let mut plates = scene.plates.iter();
            plates
                .find(|plate| plate.name == name)
                .unwrap()
                .sheet
                .elevation
        };
        elevation(plate) > elevation(block.plate)
    };
    let mut sheets = scene.plates.iter().filter(|plate| is_higher(plate.name));
    let mut others = scene.blocks.iter().filter(|other| {
        let is_nearer = other.plate == block.plate && other.y + other.depth > block.y;
        other.id != block.id && (is_higher(other.plate) || is_nearer)
    });
    sheets.any(|plate| contains(&camera.sheet(&plate.sheet), at))
        || others.any(|other| {
            let faces = camera.faces(scene, other);
            faces.iter().any(|face| {
                contains(face, at) || contains(&[face[3], face[2], face[1], face[0]], at)
            })
        })
}

#[test]
fn a_block_of_the_step_has_a_mark_wherever_its_corner_is_seen_and_no_higher_plate_is_there() {
    let scene = scenes::pull_request_565();
    let mut counts = [0; 3];
    for (angle, width) in all_angles().flat_map(|angle| [(angle, 580.0), (angle, 280.0)]) {
        let camera = whole(&scene, angle, width);
        let front = Front::new(&scene, &camera);
        for number in 1..=3 {
            for (block, mark) in marks(&scene, &camera, &step_of_565(&scene, number)) {
                let name = block.label.full();
                let [top, ..] = camera.faces(&scene, block);
                let edges = [top[0].distance(top[1]), top[0].distance(top[3])];
                let shorter = edges[0].min(edges[1]);
                let inside = top[0] + 0.02 * (camera.middle_of(&scene, block) - top[0]);
                let place = match mark {
                    Some(Mark::Number(place)) => {
                        assert!(shorter >= 14.0, "{name} at {angle:?}: {shorter}");
                        assert!((place.min - (top[0] - vec2(3.0, 5.0))).length() < 0.01);
                        assert!((place.size() - ONE_DIGIT).length() < 0.01);
                        place
                    }
                    Some(Mark::Dot(place)) => {
                        assert!(shorter < 14.0, "{name} at {angle:?}: {shorter}");
                        assert!((place.size() - Vec2::splat(shorter)).length() < 0.01);
                        assert!(contains(&top, place.center()), "{name} at {angle:?}");
                        place
                    }
                    None => {
                        counts[0] += 1;
                        let way = (top[1] - top[0]).normalized() + (top[3] - top[0]).normalized();
                        let place = if shorter < 14.0 {
                            let middle = top[0] + way * shorter / 2.0;
                            Rect::from_center_size(middle, Vec2::splat(shorter))
                        } else {
                            Rect::from_min_size(top[0] - vec2(3.0, 5.0), ONE_DIGIT)
                        };
                        let mut plates = scene.plates.iter();
                        let plate = plates.find(|plate| plate.name == block.plate).unwrap();
                        assert!(
                            is_covered(&scene, &camera, block, inside)
                                || is_on_a_higher_one(&front, plate, place),
                            "{name} at {angle:?}"
                        );
                        continue;
                    }
                };
                counts[if matches!(mark, Some(Mark::Number(_))) {
                    1
                } else {
                    2
                }] += 1;
                assert!(
                    !is_covered(&scene, &camera, block, inside),
                    "{name} at {angle:?}"
                );
                for corner in [
                    place.left_top(),
                    place.right_top(),
                    place.right_bottom(),
                    place.left_bottom(),
                ] {
                    let mut plates = scene.plates.iter();
                    let sheet = &plates
                        .find(|plate| plate.name == block.plate)
                        .unwrap()
                        .sheet;
                    let mut higher = scene.plates.iter();
                    let is_there = higher.any(|plate| {
                        plate.sheet.elevation > sheet.elevation
                            && contains(&camera.sheet(&plate.sheet), corner)
                    });
                    assert!(!is_there, "{name} at {angle:?}");
                }
            }
        }
    }
    assert!(counts.iter().all(|count| *count > 500), "{counts:?}");
}

#[test]
fn a_dot_is_as_wide_as_the_shorter_edge_of_its_block_whichever_that_is() {
    for [width, depth] in [[10.0, 60.0], [100.0, 10.0]] {
        let state = BlockState::Package(PackageState::Untouched);
        let mut scene = scenes::one_block(state);
        [scene.blocks[0].width, scene.blocks[0].depth] = [width, depth];
        let camera = whole(&scene, Angle::FIRST, 580.0);
        let front = Front::new(&scene, &camera);
        let [top, ..] = camera.faces(&scene, &scene.blocks[0]);
        let shorter = top[if width < depth { 1 } else { 3 }].distance(top[0]);
        let mark = mark(&scene, &camera, &front, &scene.blocks[0], ONE_DIGIT, false);
        let Some(Mark::Dot(place)) = mark else {
            panic!("{mark:?}")
        };
        assert!((place.width() - shorter).abs() < 0.01, "{place}, {shorter}");
        assert!(contains(&top, place.center()));
    }
}

#[test]
fn the_selected_block_has_its_number_in_full_size_whatever_is_in_front_or_however_small_it_is() {
    let scene = scenes::pull_request_565();
    let crowd = scenes::crowd(30, 60, 400);
    let steep = at(5.0, 80.0);
    for (scene, angle) in [(&scene, steep), (&crowd, Angle::FIRST)] {
        let camera = whole(scene, angle, 580.0);
        let front = Front::new(scene, &camera);
        for block in &scene.blocks {
            let [top, ..] = camera.faces(scene, block);
            let mark = mark(scene, &camera, &front, block, ONE_DIGIT, true);
            let place = Rect::from_min_size(top[0] - vec2(3.0, 5.0), ONE_DIGIT);
            assert_eq!(mark, Some(Mark::Number(place)), "{}", block.label.full());
        }
    }
    // Without being the selected one nearly none has it.
    let marks = marks(
        &scene,
        &whole(&scene, steep, 580.0),
        &step_of_565(&scene, 2),
    );
    let there = marks.iter().filter(|(_, mark)| mark.is_some());
    assert_eq!(there.count(), 3);
}

#[test]
fn the_dots_of_a_large_step_stand_on_their_own_blocks_and_become_numbers_when_it_is_enlarged() {
    for (files, functions) in [(60, 100), (60, 400), (64, 30)] {
        let scene = scenes::crowd(30, files, functions);
        let ids = scene.blocks.iter();
        let ids = ids.filter(|block| block.plate == PlateName::Files);
        let step = CurrentStep {
            number: StepNumber::FIRST,
            files: ids.map(|block| block.id.clone()).collect(),
        };
        let step = InStep::new(&scene, &step);
        let camera = whole(&scene, Angle::FIRST, 580.0);
        let marks_of = marks(&scene, &camera, &step);
        let dots: Vec<_> = marks_of
            .iter()
            .filter_map(|(block, mark)| match mark {
                Some(Mark::Dot(place)) => Some((*block, place.center(), place.width() / 2.0)),
                _ => None,
            })
            .collect();
        assert!(dots.len() > files as usize, "{}", dots.len());
        for (at, (block, middle, radius)) in dots.iter().enumerate() {
            let around = (0..32).map(|i| {
                let way = Vec2::angled(std::f32::consts::TAU * i as f32 / 32.0);
                *middle + way * *radius
            });
            for other in scene
                .blocks
                .iter()
                .filter(|other| other.plate == block.plate)
            {
                let [top, ..] = camera.faces(&scene, other);
                let is_own = other.id == block.id;
                assert_eq!(contains(&top, *middle), is_own, "{}", block.label.full());
                assert!(is_own || !around.clone().any(|point| contains(&top, point)));
            }
            for (_, other, its) in &dots[at + 1..] {
                assert!(
                    middle.distance(*other) >= radius + its,
                    "{middle} and {other}"
                );
            }
        }
        let near = camera.larger(10.0, PANE.center(), PANE.center());
        let is_a_dot = |mark: &Option<Mark>| matches!(mark, Some(Mark::Dot(_)));
        assert!(
            !marks(&scene, &near, &step)
                .iter()
                .any(|(_, mark)| is_a_dot(mark))
        );
    }
}

/// The Blocks that get a white line once more when they are the selected one.
fn lined(scene: &Scene, angle: Angle) -> Vec<&str> {
    let camera = Camera::whole(scene, angle, Camera::distance(scene), PANE);
    let front = Front::new(scene, &camera);
    let is_lined = |block: &&Block| {
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            of_the_selected(ui.painter(), scene, &camera, &front, block);
        });
        output.textures_delta.clear();
        let mut shapes = output.shapes.iter();
        shapes.any(|clipped| matches!(clipped.shape, Shape::Path(_)))
    };
    let lined = scene.blocks.iter().filter(is_lined);
    lined.map(|block| block.label.full()).collect()
}

#[test]
fn a_white_line_is_drawn_around_the_selected_block_where_something_is_in_front_of_it() {
    let scene = scenes::pull_request_565();
    // In the first view the high Blocks of a changed row hide a part of the ones behind.
    assert_eq!(
        lined(&scene, at(5.0, 50.0)),
        [
            "(root)",
            "antiphon-wasm",
            "@polyphony/testkit",
            "development/backlog/pr-notes/CTR-0011.md"
        ]
    );
    // From steep the higher sheets hide all of the lower Plates.
    let lower = scene.blocks.iter();
    let lower = lower.filter(|block| block.plate != PlateName::Packages);
    let lower: Vec<_> = lower.map(|block| block.label.full()).collect();
    assert_eq!(lined(&scene, at(5.0, 80.0)), lower);
}

#[test]
fn a_white_line_is_drawn_too_where_only_a_sheet_or_the_middle_of_an_edge_is_in_front() {
    let scene = scenes::pull_request_565();
    let mut empty_on_top = scenes::pull_request_565();
    empty_on_top
        .blocks
        .retain(|block| block.plate != PlateName::Packages);
    let is_lined = |scene: &Scene, angle, part: &str| {
        let lined = lined(scene, angle);
        lined.iter().any(|name| name.contains(part))
    };
    assert!(is_lined(&empty_on_top, at(5.0, 80.0), "calls.rs"));
    // Only the middle of its near edge is behind calls.rs.
    for turn in [-20.0, 20.0] {
        assert!(is_lined(&scene, at(turn, 35.0), "FU-0878"));
    }
    // Only the right near corner, and only the left one.
    assert!(is_lined(&scene, at(30.0, 40.0), "mail-capture"));
    assert!(is_lined(&scene, at(-30.0, 40.0), "motif-echo"));
}
