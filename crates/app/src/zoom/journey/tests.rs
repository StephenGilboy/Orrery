//! The expected numbers were worked out with 50 digits by a script, from the formulas as van Wijk
//! and Nuij write them, which is not how the code has them.

use super::*;

fn camera(x: f64, y: f64, size: f64) -> Camera {
    Camera {
        x,
        y,
        size,
        ..Camera::in_front_of(BlockId::system())
    }
}

/// On one floor.
fn journey(from: [f64; 3], to: [f64; 3]) -> Journey {
    let [from, to] = [from, to].map(|[x, y, size]| camera(x, y, size));
    Journey::between(&[], &[], from, to)
}

#[track_caller]
fn assert_at(journey: &Journey, seconds: f64, expected: [f64; 3]) {
    let is = journey.at(seconds);
    for (is, expected) in [is.x, is.y, is.size].into_iter().zip(expected) {
        assert!(
            (is / expected - 1.0).abs() < 1e-8,
            "{is} and not {expected}"
        );
    }
}

#[test]
fn it_goes_the_way_of_the_paper() {
    // From one corner to the other, and as far out as it takes to see both.
    let far = journey([10.0, 10.0, 5.0], [90.0, 50.0, 5.0]);
    assert!((far.time() - 1.317_933_150_15).abs() < 1e-9);
    assert_at(
        &far,
        0.1 * far.time(),
        [10.345_990_33, 10.172_995_17, 4.479_349_388],
    );
    assert_at(
        &far,
        0.25 * far.time(),
        [13.346_749_31, 11.673_374_65, 2.756_718],
    );
    assert_at(&far, 0.5 * far.time(), [50.0, 30.0, 1.279_090_348]);
    assert_at(
        &far,
        0.9 * far.time(),
        [89.654_009_67, 49.827_004_83, 4.479_349_388],
    );
    // In to one side.
    let near = journey([50.0, 30.0, 1.0], [27.5, 12.5, 20.0]);
    assert!((near.time() - 1.035_397_265_4).abs() < 1e-9);
    assert_at(
        &near,
        0.25 * near.time(),
        [36.860_530_22, 19.780_412_39, 1.452_694_401],
    );
    assert_at(
        &near,
        0.5 * near.time(),
        [28.571_428_57, 13.333_333_33, 4.064_766_008],
    );
    assert_at(
        &near,
        0.75 * near.time(),
        [27.578_682_57, 12.561_197_55, 12.129_519_05],
    );
}

#[test]
fn it_takes_no_less_than_a_third_of_a_second_and_no_more_than_two() {
    let small = journey([50.0, 30.0, 1.0], [52.0, 30.0, 1.1]);
    assert_eq!(small.time(), 0.35);
    assert_at(&small, 0.175, [51.047_619_05, 30.0, 1.048_644_508]);
    let long = journey([5.0, 5.0, 3000.0], [95.0, 55.0, 8000.0]);
    assert_eq!(long.time(), 2.2);
    assert_at(&long, 0.55, [5.000_941_996, 5.000_523_331, 177.336_917_1]);
    assert_at(&long, 1.1, [70.454_545_45, 41.363_636_36, 1.290_468_512]);
    assert_at(&long, 1.98, [94.999_999_18, 54.999_999_55, 4_819.187_858]);
}

#[test]
fn between_two_sizes_of_one_place_it_only_zooms() {
    let zoom = journey([50.0, 30.0, 1.0], [50.0, 30.0, 20.0]);
    assert!((zoom.time() - 0.967_851_965_3).abs() < 1e-9);
    assert_at(&zoom, 0.5 * zoom.time(), [50.0, 30.0, 20_f64.sqrt()]);
    let out = journey([50.0, 30.0, 20.0], [50.0, 30.0, 1.0]);
    assert_at(&out, 0.5 * out.time(), [50.0, 30.0, 20_f64.sqrt()]);
    // Nowhere to go.
    let none = journey([50.0, 30.0, 3.0], [50.0, 30.0, 3.0]);
    assert_at(&none, 0.1, [50.0, 30.0, 3.0]);
}

/// Ten things in each other, each a fiftieth to a thirtieth as wide as the floor it stands on.
fn ten() -> Vec<Place> {
    let place = |i: u32| {
        let i = f64::from(i);
        let width = 2.0 + i / 8.0;
        Place {
            x: 37.0 + i,
            y: 20.5 + i / 4.0,
            width,
            depth: 0.6 * width,
            height: 0.1,
        }
    };
    (0..10).map(place).collect()
}

/// How far the camera is seen to move at once, in widths of what is in the pane, and how much
/// larger or smaller things get. All of it on the outermost floor, where the numbers can tell.
fn change(one: [f64; 3], other: [f64; 3]) -> f64 {
    let far = (one[0] - other[0]).hypot(one[1] - other[1]);
    far / one[2].min(other[2]) + (one[2] / other[2]).ln().abs()
}

/// Where a camera is on the outermost floor, and how much of that is as wide as the pane.
fn outermost(ten: &[Place], camera: &Camera, is_deep: bool) -> [f64; 3] {
    let places = if is_deep { ten } else { &[] };
    let (at, scale) = outwards(places, [camera.x, camera.y]);
    let width = places
        .last()
        .map_or(FLOOR_WIDTH, |it| it.width / it.floor().scale);
    [at[0], at[1], width * scale / camera.size]
}

#[test]
fn ten_floors_deep_both_ends_are_exact_and_nothing_jumps() {
    let ten = ten();
    let deep = |name: &str| Camera::in_front_of(BlockId::parse(name).unwrap());
    let start = deep("group:named:one");
    let journey = Journey::between(&ten, &[], start.clone(), camera(80.0, 40.0, 1.0));
    assert_eq!(journey.at(0.0), start);
    assert_eq!(journey.at(journey.time()), camera(80.0, 40.0, 1.0));
    assert_eq!(journey.at(99.0), camera(80.0, 40.0, 1.0));
    let mut last = start.clone();
    for i in 1..=20_000 {
        let next = journey.at(journey.time() * f64::from(i) / 20_000.0);
        let [one, other] = [&last, &next].map(|it| outermost(&ten, it, it.on == start.on));
        assert!(change(one, other) < 0.01, "{i}: {one:?} {other:?}");
        last = next;
    }

    // The way in is told on the floor that it ends on, where the numbers can still tell.
    let end = deep("group:named:two");
    let journey = Journey::between(&[], &ten, camera(80.0, 40.0, 1.0), end.clone());
    let nearly = journey.at(0.999 * journey.time());
    assert_eq!(
        (&nearly.on, journey.at(0.0).on),
        (&end.on, BlockId::system())
    );
    assert!((nearly.size - 1.0).abs() < 1e-3, "{nearly:?}");
    assert!(
        (nearly.x - end.x).hypot(nearly.y - end.y) < 1e-3,
        "{nearly:?}"
    );

    // Two things side by side on the tenth floor, too close for the numbers of the first.
    let mut beside = ten.clone();
    beside[9].x += 3.0;
    let (one, other) = (deep("group:named:one"), deep("group:named:two"));
    let shared = 9;
    let journey = Journey::between(&ten[shared..], &beside[shared..], one, other.clone());
    // Half way it is half way between them, and stands still on neither floor.
    let half = journey.at(journey.time() / 2.0);
    let floor = ten[9].floor();
    let off = if half.on == other.on { -3.0 } else { 3.0 };
    assert!((half.x - 50.0 - off / 2.0 / floor.scale).abs() < 1e-6);
    assert!((half.y - FLOOR_DEPTH / 2.0).abs() < 1e-6);
}

/// Also a way so short that nobody sees it is gone all along.
#[test]
fn half_of_a_short_way_is_half_of_it() {
    let journey = Journey::between(&[], &[], camera(50.0, 30.0, 1.0), camera(50.001, 30.0, 1.0));
    let half = journey.at(journey.time() / 2.0);
    assert!((half.x - 50.0005).abs() < 1e-6, "{half:?}");
}
