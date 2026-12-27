//! The expected places were worked out with exact fractions from the words of D-137, D-138 and
//! D-147, and not with this code.

use egui::vec2;

use super::*;

fn pane(width: f32, height: f32) -> Pane {
    Pane::new(Rect::from_min_size(Pos2::ZERO, vec2(width, height))).unwrap()
}

fn camera(x: f64, y: f64, size: f64) -> Camera {
    Camera {
        x,
        y,
        size,
        ..Camera::in_front_of(BlockId::system())
    }
}

#[track_caller]
fn assert_near(is: Point, expected: Point) {
    let off = [0, 1].map(|axis| (is[axis] - expected[axis]).abs());
    assert!(off[0] < 0.1 && off[1] < 0.1, "{is:?} and not {expected:?}");
}

#[test]
fn the_system_fills_its_pane_with_a_little_room_around_it() {
    for (width, height, cube) in [
        (580.0, 600.0, 73.018),
        (900.0, 500.0, 113.304),
        // Its height decides here.
        (900.0, 300.0, 81.25),
        (280.0, 840.0, 35.25),
    ] {
        let pane = pane(width, height);
        let lie = Lie::all(&pane, &[], &camera(50.0, 30.0, 1.0))[0];
        assert!((15.0 * lie.scale - cube).abs() < 0.001, "{width}");
    }
    let pane = pane(580.0, 600.0);
    let lie = Lie::all(&pane, &[], &camera(50.0, 30.0, 1.0))[0];
    let at = |x, y, up| lie.at(&pane, [x, y, up]);
    assert_near(at(0.0, 0.0, 0.0), [75.814, 183.171]);
    assert_near(at(100.0, 0.0, 0.0), [562.6, 183.171]);
    assert_near(at(100.0, 60.0, 0.0), [504.186, 416.829]);
    assert_near(at(0.0, 60.0, 0.0), [17.4, 416.829]);
    assert_near(at(17.5, 15.0, 1.2), [146.398, 235.744]);
}

#[test]
fn a_pane_without_room_for_anything_shows_nothing() {
    for (width, height) in [(0.0, 600.0), (580.0, 40.0), (580.0, 0.0), (-5.0, -5.0)] {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
        assert!(Pane::new(rect).is_none(), "{width} by {height}");
    }
}

/// The thing the camera is on is as large as it says, whatever the pane.
#[test]
fn what_the_camera_is_on_has_its_size() {
    let thing = Place {
        x: 22.5,
        y: 6.0,
        width: 15.0,
        depth: 9.0,
        height: 1.2,
    };
    for pane in [pane(580.0, 600.0), pane(900.0, 500.0), pane(280.0, 840.0)] {
        for size in [0.2, 1.0, 7.0] {
            let lies = Lie::all(&pane, &[thing], &camera(50.0, 30.0, size));
            assert!((lies[0].size(&pane, thing) - size).abs() < 1e-9);
            assert!((lies[1].scale / lies[0].scale - 0.1455).abs() < 1e-9);
        }
    }
}

/// A World has four floors at most today, so these ten things are made up. Each is a fiftieth to a
/// thirtieth as wide as the floor it stands on.
#[test]
fn ten_floors_deep_every_place_is_right_to_a_tenth_of_a_point() {
    let ten: Vec<_> = (0..10u32)
        .map(|i| {
            let i = f64::from(i);
            let width = 2.0 + i / 8.0;
            Place {
                x: 37.0 + i,
                y: 20.5 + i / 4.0,
                width,
                depth: 0.6 * width,
                height: 0.1,
            }
        })
        .collect();
    let pane = pane(580.0, 600.0);
    let lies = Lie::all(&pane, &ten, &camera(30.0, 20.0, 0.9));
    assert_eq!(lies.len(), 11);

    let on = |floor: usize, x, y, up| lies[floor].at(&pane, [x, y, up]);
    assert_near(on(10, 0.0, 0.0, 0.0), [179.509, 232.006]);
    assert_near(on(10, 100.0, 60.0, 0.0), [553.478, 435.988]);
    assert_near(on(10, 47.0, 11.0, 3.0), [369.893, 256.654]);

    // The innermost thing on the floor it stands on, and where one beside it begins.
    let last = ten[9];
    let front = last.y + last.depth;
    assert_near(on(9, last.x, last.y, 0.0), [173.726, 228.851]);
    assert_near(on(9, last.x + last.width, front, 0.1), [559.261, 425.123]);
    assert_near(
        on(9, last.x + 1.5 * last.width, last.y, 0.0),
        [830.887, 228.851],
    );

    let around = ten[8];
    assert_near(on(8, around.x, around.y, 0.0), [-5828.107, -2426.746]);

    // And the same from the floor around it inwards.
    let inwards = lies[9].inside(last.floor());
    assert_near(inwards.at(&pane, [0.0, 0.0, 0.0]), [179.509, 232.006]);
    assert_near(inwards.at(&pane, [47.0, 11.0, 3.0]), [369.893, 256.654]);
}

#[test]
fn a_thing_opens_between_34_and_74_percent_of_its_size() {
    for (size, open) in [
        (0.33, 0.0),
        (0.34, 0.0),
        (0.44, 0.15625),
        (0.54, 0.5),
        (0.64, 0.84375),
        (0.74, 1.0),
        (0.75, 1.0),
    ] {
        assert!((openness(size) - open).abs() < 1e-9, "{size}");
    }
}

#[test]
fn a_camera_that_shows_nothing_is_not_possible() {
    assert!(camera(50.0, 30.0, 1.0).is_possible());
    for (x, y, size) in [
        (f64::NAN, 30.0, 1.0),
        (50.0, f64::INFINITY, 1.0),
        (50.0, 30.0, f64::NAN),
        (50.0, 30.0, f64::INFINITY),
        (50.0, 30.0, 0.0),
        (50.0, 30.0, -1.0),
        // A move from there would have to work with numbers that are none.
        (50.0, 30.0, 1e-155),
    ] {
        assert!(!camera(x, y, size).is_possible(), "{x} {y} {size}");
    }
}
