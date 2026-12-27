use egui::pos2;

use super::*;

const SQUARE: [Point; 4] = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];

fn rect(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
    Rect::from_min_max(pos2(left, top), pos2(right, bottom))
}

/// Of an outline, clockwise on screen.
fn size(outline: &[Point]) -> f64 {
    let pairs = outline.iter().zip(outline.iter().cycle().skip(1));
    pairs.map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
}

#[test]
fn around_points_is_what_stands_out_clockwise() {
    let mut points = SQUARE.to_vec();
    points.extend([[5.0, 5.0], [5.0, 0.0], [10.0, 5.0], [0.0, 0.0]]);
    let outline = around(points);
    assert_eq!(outline.len(), 4);
    for corner in SQUARE {
        assert!(outline.contains(&corner), "{corner:?}");
    }
    assert_eq!(size(&outline), 100.0);
}

#[test]
fn an_area_is_cut_at_the_rectangle() {
    let all = cut(SQUARE.to_vec(), rect(-5.0, -5.0, 20.0, 20.0));
    assert_eq!(all, SQUARE);
    let part = cut(SQUARE.to_vec(), rect(4.0, 7.0, 20.0, 20.0));
    assert_eq!(size(&part), 18.0);
    assert!(part.iter().all(|[x, y]| *x >= 4.0 && *y >= 7.0));
    // Larger than the rectangle on all sides.
    let inside = cut(SQUARE.to_vec(), rect(4.0, 4.0, 6.0, 5.0));
    assert_eq!(size(&inside), 2.0);
    let slanted = vec![[5.0, 0.0], [10.0, 5.0], [5.0, 10.0], [0.0, 5.0]];
    assert_eq!(size(&cut(slanted, rect(0.0, 0.0, 5.0, 5.0))), 12.5);
    for outside in [
        rect(11.0, 0.0, 20.0, 10.0),
        rect(-9.0, 0.0, -1.0, 10.0),
        rect(0.0, 11.0, 10.0, 20.0),
        rect(0.0, -9.0, 10.0, -1.0),
    ] {
        assert!(cut(SQUARE.to_vec(), outside).is_empty());
    }
}

#[test]
fn a_line_is_cut_at_the_rectangle() {
    let to = rect(0.0, 0.0, 10.0, 10.0);
    let within = [[1.0, 2.0], [8.0, 9.0]];
    assert_eq!(cut_line(within, to), Some(within));
    let through = [[-10.0, 5.0], [30.0, 5.0]];
    assert_eq!(cut_line(through, to), Some([[0.0, 5.0], [10.0, 5.0]]));
    let back = [[30.0, 5.0], [-10.0, 5.0]];
    assert_eq!(cut_line(back, to), Some([[10.0, 5.0], [0.0, 5.0]]));
    let into = [[5.0, -5.0], [5.0, 5.0]];
    assert_eq!(cut_line(into, to), Some([[5.0, 0.0], [5.0, 5.0]]));
    // Past a corner: each end is beyond another edge.
    assert_eq!(cut_line([[-6.0, 5.0], [5.0, -7.0]], to), None);
    assert_eq!(cut_line([[-6.0, 5.0], [-2.0, 7.0]], to), None);
}

#[test]
fn a_line_around_an_area_is_as_far_from_each_side() {
    let around = grown(&SQUARE, 2.0);
    assert_eq!(
        around,
        [[-2.0, -2.0], [12.0, -2.0], [12.0, 12.0], [-2.0, 12.0]]
    );
    // Of a slanted one: 2 off its sides, which run 3 to the left on 4 down.
    let slanted = [[3.0, 0.0], [13.0, 0.0], [10.0, 4.0], [0.0, 4.0]];
    let around = grown(&slanted, 2.0);
    for (at, expected) in around.iter().zip([-2.0, -2.0, 6.0, 6.0]) {
        assert!((at[1] - expected).abs() < 1e-9, "{at:?}");
    }
    let off = |[x, y]: Point| ((x - 13.0) * 4.0 + y * 3.0) / 5.0;
    assert!((off(around[1]) - 2.0).abs() < 1e-9 && (off(around[2]) - 2.0).abs() < 1e-9);
}

#[test]
fn the_nearest_point_of_an_outline_is_on_a_side_or_a_corner() {
    for (from, to) in [
        ([5.0, -3.0], [5.0, 0.0]),
        ([14.0, 7.0], [10.0, 7.0]),
        ([14.0, 13.0], [10.0, 10.0]),
        ([-1.0, 20.0], [0.0, 10.0]),
        ([2.0, 5.0], [0.0, 5.0]),
    ] {
        assert_eq!(nearest(&SQUARE, from), to);
    }
}
