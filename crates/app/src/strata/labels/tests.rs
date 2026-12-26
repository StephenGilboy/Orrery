//! Where the names stand, without a window.

use egui::{Context, Pos2, RawInput, Rect, Shape, pos2, vec2};
use service::map::{Block, PlateName, Scene};
use service::steps::StepNumber;

use super::super::camera::{Angle, overlap};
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

/// The names of the Blocks beside the outlines that are drawn, with no change hidden.
fn of_blocks_of(painter: &Painter, scene: &Scene, camera: &Camera, front: &Front<'_>, zoom: f32) {
    let none = BTreeSet::new();
    let widths = outlines(painter, scene, camera, &none);
    of_blocks(painter, scene, camera, front, &none, &widths, zoom);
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
    let counts = [4, 33, 3, 33, 36, 51];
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
    assert_eq!(counts, [[163, 46, 38], [113, 47, 87], [216, 12, 19]]);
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
    let is_code = |block: &&Block| Look::of(block, &BTreeSet::new()) == Look::Changed;
    let code: Vec<_> = scene.blocks.iter().filter(is_code).collect();
    let mut names: Vec<_> = code.iter().map(|block| block.label.full()).collect();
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
    let mut counts = [0; 3];
    for (angle, zoom) in all_angles().flat_map(|angle| [(angle, 1.0), (angle, 2.0)]) {
        let whole = Camera::whole(&scene, angle, Camera::distance(&scene), PANE);
        let camera = whole.larger(zoom, PANE.center(), pos2(1000.0, 1000.0));
        let front = Front::new(&scene, &camera);
        let (mut widths, mut texts) = (vec![], vec![]);
        let mut output = context.run_ui(RawInput::default(), |ui| {
            // As wide as all of the map, so that no Block is out of it.
            let all = Rect::from_min_size(Pos2::ZERO, vec2(2000.0, 2000.0));
            let painter = ui.painter().with_clip_rect(all);
            widths = outlines(&painter, &scene, &camera, &BTreeSet::new());
            of_blocks_of(&painter, &scene, &camera, &front, zoom);
        });
        output.textures_delta.clear();
        for clipped in &output.shapes {
            if let Shape::Text(text) = &clipped.shape {
                texts.push(text.galley.text().to_owned());
            }
        }
        for (block, width) in scene.blocks.iter().zip(&widths) {
            let look = Look::of(block, &BTreeSet::new());
            if look != Look::Changed {
                assert_eq!(*width, look.outline().width, "{}", block.label.full());
                continue;
            }
            let text = block.label.lines().collect::<Vec<_>>().join("\n");
            let size = at_eight(&context, &text);
            let [top, ..] = camera.faces(&scene, block);
            let middle = camera.middle_of(&scene, block);
            let half = |i: usize| top[i] + (top[(i + 1) % 4] - top[i]) / 2.0;
            let has_room = |line: f32| {
                let size = size + Vec2::splat(2.0 * line);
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
            let expected = match (has_room(3.0), has_room(2.0)) {
                (true, _) => 0,
                (false, true) => 1,
                (false, false) => 2,
            };
            counts[expected] += 1;
            let name = block.label.full();
            assert_eq!(
                *width,
                [3.0, 2.0, 3.0][expected],
                "{name} at {angle:?}, {zoom}"
            );
            let nothing_covers_it = (0..=20).all(|x| {
                (0..=20).all(|y| {
                    let [x, y] = [x, y].map(|i| 0.02 + 0.048 * i as f32);
                    let one = top[0] + (top[1] - top[0]) * x;
                    let other = top[3] + (top[2] - top[3]) * x;
                    let seen = front.block_at(one + (other - one) * y);
                    seen.is_some_and(|seen| seen.id == block.id)
                })
            });
            if nothing_covers_it || expected == 2 {
                assert_eq!(
                    texts.contains(&text),
                    expected < 2,
                    "{name} at {angle:?}, {zoom}"
                );
            }
        }
    }
    // Room beside the full width, only beside the narrower one, and beside neither.
    assert_eq!(counts, [1833, 37, 106]);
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
    // Here a Plate in front would be under a part of some, but not under the corner of the Block.
    let some = [at(-35.0, 80.0), at(-10.0, 55.0), at(45.0, 45.0)];
    assert_eq!(some.map(|angle| numbers(angle, None)), [0, 7, 9]);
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
