//! The pins on what the Pull request changed: where they stand, how they look and what they say.

use app::look;
use egui::epaint::{ColorMode, TextShape};
use service::api::StepNumber;

use super::*;

/// The grey of what is left out.
const GREY: Color32 = Color32::from_rgb(0x8E, 0x9B, 0xAB);

/// How a pin looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Filled,
    Ring,
    Grey,
}

/// A pin on screen.
#[derive(Debug, Clone)]
pub struct Pin {
    pub foot: Pos2,
    pub head: Rect,
    pub look: Look,
    pub number: String,
    /// How much of it is there.
    there: f32,
}

/// All pins among these shapes, each with the leg before its head and the number after it.
pub fn pins(shapes: &[Shape]) -> Vec<Pin> {
    let mut found = vec![];
    for (i, shape) in shapes.iter().enumerate() {
        let Shape::Rect(head) = shape else { continue };
        if head.stroke.color == look::SHEET_EDGE {
            continue;
        }
        let there = f32::from(head.stroke.color.a()) / 255.0;
        let is_in = |colour: Color32| is_near(head.stroke.color, colour.gamma_multiply(there));
        let look = match (is_in(look::CHANGED_EDGE), head.fill == head.stroke.color) {
            (true, true) => Look::Filled,
            (true, false) => {
                assert!(
                    is_near(head.fill, look::MAP.gamma_multiply(there)),
                    "{head:?}"
                );
                Look::Ring
            }
            (false, _) => {
                assert!(is_in(GREY) && head.fill == head.stroke.color, "{head:?}");
                Look::Grey
            }
        };
        let Shape::LineSegment { points, stroke } = &shapes[i - 1] else {
            panic!("no leg under {head:?}");
        };
        assert_eq!(stroke.color, head.stroke.color);
        assert!(points[0].distance(head.rect.center_bottom()) < 0.01);
        let number = match shapes.get(i + 1) {
            Some(Shape::Text(TextShape { pos, galley, .. }))
                if galley.job.sections[0].format.font_id.family != egui::FontFamily::Monospace =>
            {
                let place = galley.rect.translate(pos.to_vec2());
                assert!(
                    head.rect.contains_rect(place.shrink2(vec2(0.0, 2.0))),
                    "{place} in {head:?}"
                );
                assert!(place.center().distance(head.rect.center()) < 1.0);
                let colour = match look {
                    Look::Filled | Look::Grey => look::MAP,
                    Look::Ring => look::CHANGED,
                };
                let its = galley.job.sections[0].format.color;
                assert!(is_near(its, colour.gamma_multiply(there)), "{its:?}");
                galley.text().to_owned()
            }
            _ => String::new(),
        };
        found.push(Pin {
            foot: points[1],
            head: head.rect,
            look,
            number,
            there,
        });
    }
    found
}

/// But for the rounding of a colour that is only partly there.
fn is_near(one: Color32, other: Color32) -> bool {
    let parts = one.to_array().into_iter().zip(other.to_array());
    parts
        .into_iter()
        .all(|(one, other)| one.abs_diff(other) <= 1)
}

fn step(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}

/// The number and the look of each pin, from the back to the front.
fn said(pins: &[Pin]) -> Vec<(&str, Look)> {
    pins.iter()
        .map(|pin| (pin.number.as_str(), pin.look))
        .collect()
}

/// The code of #565 is Step 1, its tests Step 2 and its paper trail Step 3. Counterpoint has the
/// first two and the root the third.
#[test]
fn a_pin_has_the_number_of_the_step_you_are_in_or_else_the_lowest() {
    use Look::{Filled, Ring};
    let mut zoom = zoom(&OF_565, Camera::in_front_of(BlockId::system()), Side::Head);
    let mut at = |number| {
        zoom.go_to(step(number));
        pins(&shapes(&mut zoom, PANE))
    };
    // Counterpoint, the root and the System.
    let first = at(1);
    assert_eq!(said(&first), [("1", Filled), ("3", Ring), ("1", Filled)]);
    assert_eq!(said(&at(2)), [("2", Filled), ("3", Ring), ("2", Filled)]);
    assert_eq!(said(&at(3)), [("1", Ring), ("3", Filled), ("3", Filled)]);
    // There is no such Step, so you stay where you are.
    assert_eq!(said(&at(4)), [("1", Ring), ("3", Filled), ("3", Filled)]);
}

/// You are in the first Step to begin with.
#[test]
fn the_first_step_is_the_current_one() {
    let mut zoom = Zoom::new(OF_565.clone(), "Polyphony");
    let pins = pins(&shapes(&mut zoom, PANE));
    assert_eq!(said(&pins)[0], ("1", Look::Filled));
}

/// In the File, on it and around it. Nothing else has one.
#[test]
fn whatever_holds_a_change_has_a_pin_down_to_the_function() {
    let mut changed: Vec<_> = OF_565.groups.iter().map(|group| &group.thing).collect();
    let files = OF_565.groups.iter().flat_map(|group| &group.files);
    for file in files {
        changed.push(&file.thing);
        changed.extend(file.functions.iter().map(|function| &function.thing));
    }
    let calls = format!("file:{}", worlds::CALLS);
    for (camera, on_its_floor) in [
        (Camera::in_front_of(BlockId::system()), "group:"),
        (on("group:named:counterpoint"), "file:"),
        (on(&calls), "function:"),
    ] {
        let (all, screen) = solids(&OF_565, &camera, PANE);
        let shapes = shapes(&mut zoom(&OF_565, camera.clone(), Side::Head), PANE);
        let pins = pins(&shapes);
        let mut expected = 0;
        for thing in &changed {
            let solid = all.iter().find(|it| it.id == thing.id).unwrap();
            // Those on the floor in front of the camera, whose size is 1.
            let is_on_it = thing.id.to_string().starts_with(on_its_floor);
            let places = place_of_pin(solid, &screen);
            if !is_on_it || !Rect::from_min_size(Pos2::ZERO, PANE).contains(places.foot) {
                continue;
            }
            let its = pins.iter().find(|pin| pin.foot.distance(places.foot) < 0.1);
            assert_eq!(its.is_some(), !thing.steps.is_empty(), "{}", thing.id);
            let Some(its) = its else { continue };
            expected += 1;
            assert!(
                its.head.center().distance(places.head) < 0.1,
                "{its:?} {places:?}"
            );
            assert!(
                (its.head.height() / 2.0 - places.radius).abs() < 0.1,
                "{its:?} {places:?}"
            );
        }
        // What the camera is in has its pin on its floor, and so has all that is around it.
        let around = [
            &BlockId::system(),
            &id("group:named:counterpoint"),
            &id(&calls),
        ];
        let mut on_floors = 0;
        for id in around {
            let corner = match all.iter().find(|it| it.id == *id) {
                Some(solid) if solid.size < 0.99 => continue,
                Some(solid) => screen.at(solid.with_all_corners().outline[3], 0.0),
                None => screen.at([0.0, 60.0], 0.0),
            };
            if !Rect::from_min_size(Pos2::ZERO, PANE).contains(corner) {
                continue;
            }
            on_floors += 1;
            let its = pins
                .iter()
                .find(|pin| pin.foot.distance(corner) < 0.1)
                .unwrap();
            assert_eq!(its.head.size(), vec2(18.0, 18.0));
            assert!(its.head.center().distance(corner - vec2(0.0, 19.35)) < 0.1);
        }
        assert!(expected >= 1 && on_floors >= 1);
        assert_eq!(pins.len(), expected + on_floors, "{camera:?}");
    }
}

/// Where D-147 wants a pin on a top.
#[derive(Debug)]
struct Wanted {
    foot: Pos2,
    head: Pos2,
    radius: f32,
}

fn place_of_pin(solid: &Solid, screen: &by_hand::Screen) -> Wanted {
    let outline = solid.with_all_corners().outline;
    let [back, right, _, front] = [outline[0], outline[1], outline[2], outline[3]];
    let at = [
        back[0] + 0.13 * (right[0] - back[0]),
        back[1] + 0.84 * (front[1] - back[1]),
    ];
    let foot = screen.at(at, solid.height);
    let width = screen.at(right, 0.0).x - screen.at(back, 0.0).x;
    let height = screen.at(front, 0.0).y - screen.at(back, 0.0).y;
    Wanted {
        foot,
        head: foot - vec2(0.0, 0.47 * height),
        radius: (0.105 * width).clamp(5.0_f32.min(0.2 * width), 12.0),
    }
}

/// A cube is 15 wide on the System's floor, and one of that floor is 0.94 of the pane's 580 by 112.
#[test]
fn a_small_head_has_no_number() {
    let of = |width: f64| {
        let camera = Camera {
            size: width / (15.0 * 0.94 * 580.0 / 112.0),
            // In front of Counterpoint.
            x: 80.0,
            y: 10.0,
            ..Camera::in_front_of(BlockId::system())
        };
        let pins = pins(&shapes(&mut zoom(&OF_565, camera, Side::Head), PANE));
        (pins[0].head.height() / 2.0, pins[0].number.clone())
    };
    for (width, radius, number) in [
        (20.0, 4.0, ""),
        (30.0, 5.0, ""),
        (66.0, 6.93, ""),
        (67.0, 7.035, "1"),
        (100.0, 10.5, "1"),
        (130.0, 12.0, "1"),
    ] {
        let (found, its) = of(width);
        assert!((found - radius).abs() < 0.01, "{width}: {found}");
        assert_eq!(its, number, "{width}");
    }
}

/// 0.7 of its radius wider for each digit more. The number is whole in it, as [`pins`] checks.
#[test]
fn a_head_grows_with_its_number() {
    for (number, width) in [(9, 18.0), (12, 24.3), (345, 30.6)] {
        let mut world = (**OF_565).clone();
        for group in &mut world.groups {
            group.thing.steps = vec![step(number)];
        }
        world.steps = vec![step(number)];
        let mut zoom = Zoom::new(Arc::new(world), "Polyphony");
        let pins = pins(&shapes(&mut zoom, PANE));
        assert_eq!(pins.len(), 15);
        let of_system = pins.last().unwrap();
        assert_eq!(
            (of_system.number.clone(), of_system.look),
            (number.to_string(), Look::Ring)
        );
        assert!(
            (of_system.head.width() - width).abs() < 0.01,
            "{of_system:?}"
        );
        assert_eq!(of_system.head.height(), 18.0);
    }
}

/// Grey says that you left out what the current Step changed there, so another Step's pin never is.
#[test]
fn what_you_left_out_is_grey_in_its_step() {
    use Look::{Filled, Grey, Ring};
    let mut zoom = zoom(&OF_565, Camera::in_front_of(BlockId::system()), Side::Head);
    let of = |zoom: &mut Zoom, ids: &[&str]| {
        let left_out = ids.iter().map(|text| id(text)).collect();
        let shapes = shapes_without(zoom, PANE, &left_out);
        let pins = pins(&shapes);
        pins.iter().map(|pin| pin.look).collect::<Vec<_>>()
    };
    let both = ["group:named:counterpoint", "group:root"];
    assert_eq!(of(&mut zoom, &both), [Grey, Ring, Filled]);
    assert_eq!(
        of(&mut zoom, &["group:named:counterpoint", "system:"]),
        [Grey, Ring, Grey]
    );
    zoom.go_to(step(3));
    assert_eq!(of(&mut zoom, &both), [Ring, Grey, Filled]);
}

/// The pin on the top goes while the thing opens, and the one at its floor comes after that. A
/// quarter of the way both halves are at a half, as with the names.
#[test]
fn a_pin_goes_down_to_the_floor_as_the_thing_opens() {
    let of = |way: f64| {
        let camera = Camera {
            size: 0.34 + 0.4 * way,
            ..on("group:named:counterpoint")
        };
        let (all, screen) = solids(&OF_565, &camera, PANE);
        let its = all.iter().find(|it| it.id == camera.on).unwrap();
        let top = place_of_pin(its, &screen).foot;
        let floor = screen.at(its.outline[3], 0.0);
        let pins = pins(&shapes(&mut zoom(&OF_565, camera, Side::Head), PANE));
        let there = |at: Pos2| {
            let its = pins.iter().find(|pin| pin.foot.distance(at) < 0.1);
            its.map_or(0.0, |pin| pin.there)
        };
        [there(top), there(floor)]
    };
    for (way, top, floor) in [
        (-0.1, 1.0, 0.0),
        (0.32635, 0.5, 0.0),
        (0.5, 0.0, 0.0),
        (0.67365, 0.0, 0.5),
        (1.1, 0.0, 1.0),
    ] {
        let [on_top, at_floor] = of(way);
        assert!(
            (on_top - top).abs() < 0.01 && (at_floor - floor).abs() < 0.01,
            "{way}: {on_top} {at_floor}"
        );
    }
}

/// A quarter of the way in, 0.7 of that quarter of the pins beside is gone, as with the names. The
/// sheet beside is too small to open.
#[test]
fn the_pins_beside_what_opens_grow_fainter() {
    let world = names::with_small_sheets();
    let camera = Camera {
        size: 0.34 + 0.4 * 0.32635,
        ..on("file:shop-wasm/src/large0.rs")
    };
    // Wide enough to have both in it.
    let wide = vec2(6000.0, 1800.0);
    let (all, screen) = solids(&world, &camera, wide);
    let beside = id("file:shop-core/src/small0.rs");
    let beside = all.iter().find(|it| it.id == beside).unwrap();
    let foot = place_of_pin(beside, &screen).foot;
    let pins = pins(&shapes(&mut zoom(&world, camera, Side::Head), wide));
    let its = pins.iter().find(|pin| pin.foot.distance(foot) < 0.1);
    assert!((its.unwrap().there - 0.825).abs() < 0.01, "{its:?}");
}

/// The corner of the System's floor is under the pane here, but for the first time. The top of
/// the head is 28.35 above it.
#[test]
fn a_pin_is_there_as_long_as_its_head_is() {
    for (under, is_there) in [(-1.0, true), (5.0, true), (27.0, true), (40.0, false)] {
        // Far enough to the left to have the corner in the pane.
        let mut camera = Camera {
            x: 20.0,
            ..Camera::in_front_of(BlockId::system())
        };
        let corner = |camera: &Camera| solids(&OF_565, camera, PANE).1.at([0.0, 60.0], 0.0);
        let one_up = Camera {
            y: camera.y - 1.0,
            ..camera.clone()
        };
        let now = corner(&camera).y;
        camera.y -= f64::from((PANE.y + under - now) / (corner(&one_up).y - now));
        assert!((corner(&camera).y - PANE.y - under).abs() < 0.01);
        let foot = corner(&camera);
        let pins = pins(&shapes(&mut zoom(&OF_565, camera, Side::Head), PANE));
        let its = pins.iter().find(|pin| pin.foot.distance(foot) < 0.1);
        assert_eq!(its.is_some(), is_there, "{under}");
    }
}

/// At a size of 0.44 a thing is open to 0.15625, and none of what is inside is there yet.
#[test]
fn the_sign_of_what_is_missing_fades_with_its_solid() {
    let camera = Camera {
        size: 0.44,
        ..on("file:app/src/old.rs")
    };
    let (all, screen) = solids(&EDITED, &camera, PANE);
    let its = all.iter().find(|it| it.id == camera.on).unwrap();
    let outline = its.with_all_corners().outline;
    let middle = [0, 1].map(|axis| (outline[0][axis] + outline[2][axis]) / 2.0);
    let middle = screen.at(middle, its.height);
    // Its edge is further away than this, and the dashes of its floor are no paths.
    let around = Rect::from_center_size(middle, vec2(90.0, 90.0));
    let shapes = shapes(&mut zoom(&EDITED, camera, Side::Head), PANE);
    let lines = shapes.iter().filter_map(|shape| match shape {
        Shape::Path(path) if path.points.iter().all(|at| around.contains(*at)) => {
            match path.stroke.color {
                ColorMode::Solid(colour) => Some(colour),
                ColorMode::UV(_) => None,
            }
        }
        _ => None,
    });
    let lines: Vec<_> = lines.collect();
    let faded = look::CHANGED_EDGE.gamma_multiply(1.0 - 0.15625);
    // Three for code.
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines.iter().all(|it| is_near(*it, faded)), "{lines:?}");
}

/// No colour is needed to know a cube, the three kinds of sheet and a block. All that is filled
/// has one colour here, and every line and sign another.
#[test]
fn things_are_told_apart_in_one_colour() {
    let functions = [("one", Edit::Same), ("two", Edit::Same)];
    let files = [
        MadeFile::new("app/src/code.rs", Edit::Changed, &functions),
        MadeFile::new("app/tests/tests.rs", Edit::Changed, &[]),
        MadeFile::new("app/notes.md", Edit::Changed, &[]),
        MadeFile::new("README.md", Edit::Changed, &[]),
    ];
    let mut world = world_of(&[("app", "app", 900)], 10, &files);
    // Without a pin or an orange outline.
    let plain = |thing: &mut service::world::Thing| {
        thing.steps.clear();
        thing.changed = service::world::Changed::Nothing;
    };
    world.steps.clear();
    for group in &mut world.groups {
        plain(&mut group.thing);
        group
            .files
            .iter_mut()
            .for_each(|file| plain(&mut file.thing));
    }
    let world = Arc::new(world);
    let pane = vec2(PANE.x, PANE.y / 3.0);
    let mut drawn = vec![];
    for (row, camera) in [
        Camera::in_front_of(BlockId::system()),
        on("group:alone:app"),
        on("file:app/src/code.rs"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut zoom = Zoom::new(world.clone(), "Polyphony");
        zoom.look_from(camera);
        for mut shape in shapes(&mut zoom, pane) {
            shape.translate(vec2(0.0, row as f32 * pane.y));
            let rect = Rect::from_min_size(pos2(0.0, row as f32 * pane.y), pane);
            drawn.extend(in_one_colour(shape).map(|shape| (rect, shape)));
        }
    }
    assert_draws(
        move |ui| {
            let all = ui.max_rect();
            ui.painter().rect_filled(all, 0, Color32::WHITE);
            for (rect, shape) in &drawn {
                ui.painter_at(*rect).add(shape.clone());
            }
        },
        "one-colour",
    );
}

/// Solids light, lines and signs dark, and floors and names left out.
pub fn in_one_colour(shape: Shape) -> Option<Shape> {
    let (light, dark) = (Color32::from_gray(0xD0), Color32::from_gray(0x20));
    match shape {
        Shape::Mesh(mesh) => {
            let mut mesh = (*mesh).clone();
            mesh.vertices
                .iter_mut()
                .for_each(|corner| corner.color = light);
            Some(mesh.into())
        }
        Shape::LineSegment { points, stroke } => {
            Some(Shape::line_segment(points, (stroke.width, dark)))
        }
        // The bowl of `¶` is filled and no floor.
        Shape::Path(path) if path.fill == look::SECONDARY_TEXT => {
            Some(Shape::convex_polygon(path.points, dark, egui::Stroke::NONE))
        }
        Shape::Path(path) if path.stroke.width > 0.0 => Some(Shape::Path(PathShape {
            stroke: egui::epaint::PathStroke::new(path.stroke.width, dark),
            fill: Color32::TRANSPARENT,
            ..path
        })),
        _ => None,
    }
}
