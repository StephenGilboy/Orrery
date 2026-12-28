//! Outlines on screen: of a thing's top, around its solid, and cut off at the edge of the pane.

use egui::{Pos2, Rect};

use super::camera::Point;
use super::parts::Shape;
use super::things::Stands;

/// Where the fold of a File's sheet begins at its back edge, and where it ends at the right one, as
/// parts of its sides.
const FOLD: [f64; 2] = [0.8, 0.28];
/// How round the corners of a Function's block are, as a part of its width, and of its depth, which
/// is as long.
const ROUND: [f64; 2] = [0.1, 0.1 / 0.6];
/// Where a pin stands on a top, as parts of its sides, unless that is outside its outline.
pub(super) const PIN: [f64; 2] = [0.13, 0.84];
/// How far the sheet of what goes in or out is slanted, as a part of its width.
const SLANT: f64 = 0.14;
/// How much further in a funnel's foot is on each side, and how wide the rim around its opening.
const NARROWER: f64 = 0.3;
const RIM: f64 = 0.16;
/// In how many pieces a round corner is drawn.
const PIECES: usize = 4;

/// The outline of a thing's top in parts of its width and depth, from the back left clockwise. No
/// colour is needed to tell the three apart.
pub(super) fn of_top(of: Stands<'_>) -> Vec<[f64; 2]> {
    let [fold, end] = FOLD;
    match of {
        Stands::Group(_) => vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        Stands::File(_) => vec![[0.0, 0.0], [fold, 0.0], [1.0, end], [1.0, 1.0], [0.0, 1.0]],
        Stands::Function(_) => rounded(),
    }
}

/// The outline of a symbol's top in parts of its width and depth, clockwise. A funnel has that of a
/// cube, and an opening in it.
pub(super) fn of_symbol(shape: Shape) -> Vec<[f64; 2]> {
    match shape {
        Shape::Sheet => vec![[SLANT, 0.0], [1.0, 0.0], [1.0 - SLANT, 1.0], [0.0, 1.0]],
        Shape::Cube | Shape::Funnel => vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        Shape::Diamond => vec![[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]],
        Shape::Hexagon => vec![
            [0.2, 0.0],
            [0.8, 0.0],
            [1.0, 0.5],
            [0.8, 1.0],
            [0.2, 1.0],
            [0.0, 0.5],
        ],
        Shape::Wedge => vec![[0.0, 0.0], [1.0, 0.36], [1.0, 0.64], [0.0, 1.0]],
    }
}

/// Where a corner of a symbol's top has its place at the foot.
pub(super) fn at_foot(shape: Shape, corner: [f64; 2]) -> [f64; 2] {
    match shape {
        Shape::Funnel => corner.map(|at| NARROWER + (1.0 - 2.0 * NARROWER) * at),
        _ => corner,
    }
}

/// Where an arrow on the floor begins at the right side of a symbol, half way to the front.
pub(super) fn arrow_from(shape: Shape) -> f64 {
    match shape {
        Shape::Funnel => 1.0 - NARROWER,
        _ => 1.0,
    }
}

/// And what it leads to at the left side of the next one. Under the rim of a funnel it would go on
/// out of sight.
pub(super) fn arrow_to(shape: Shape) -> f64 {
    match shape {
        Shape::Sheet => SLANT / 2.0,
        _ => 0.0,
    }
}

/// Where a pin stands on a symbol's top, which is inside its outline.
pub(super) fn foot_of_pin(shape: Shape) -> [f64; 2] {
    match shape {
        Shape::Diamond => [0.32, 0.72],
        Shape::Hexagon => [0.24, 0.84],
        _ => PIN,
    }
}

/// The opening in the top of a funnel.
pub(super) fn opening() -> [[f64; 2]; 4] {
    let (from, to) = (RIM, 1.0 - RIM);
    [[from, from], [to, from], [to, to], [from, to]]
}

/// The corner of a sheet that is folded over.
pub(super) fn fold() -> [[f64; 2]; 3] {
    let [fold, end] = FOLD;
    [[fold, 0.0], [1.0, end], [fold, end]]
}

fn rounded() -> Vec<[f64; 2]> {
    let [across, along] = ROUND;
    // The middle of each round corner, and at which quarter of a turn it begins.
    let corners = [
        ([across, along], 2.0),
        ([1.0 - across, along], 3.0),
        ([1.0 - across, 1.0 - along], 0.0),
        ([across, 1.0 - along], 1.0),
    ];
    let corner = |([x, y], begins): ([f64; 2], f64)| {
        (0..=PIECES).map(move |piece| {
            let quarters = begins + piece as f64 / PIECES as f64;
            let (down, right) = (quarters * std::f64::consts::FRAC_PI_2).sin_cos();
            [x + across * right, y + along * down]
        })
    };
    corners.into_iter().flat_map(corner).collect()
}

/// The outline around all these points, clockwise on screen.
pub(super) fn around(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let half = |points: &mut dyn Iterator<Item = Point>| {
        let mut kept: Vec<Point> = vec![];
        for point in points {
            while let [.., a, b] = kept[..]
                && turn(a, b, point) <= 0.0
            {
                kept.pop();
            }
            kept.push(point);
        }
        kept.pop();
        kept
    };
    let mut outline = half(&mut points.iter().copied());
    outline.extend(half(&mut points.iter().rev().copied()));
    outline
}

/// Above zero if the way from `a` over `b` to `c` turns clockwise on screen.
pub(super) fn turn(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
}

/// Whether a point is in an area without dents, whose outline runs clockwise on screen.
pub(super) fn holds(area: &[Point], point: Pos2) -> bool {
    let point = [point.x.into(), point.y.into()];
    let mut sides = area.iter().zip(area.iter().cycle().skip(1));
    sides.all(|(from, to)| turn(*from, *to, point) >= 0.0)
}

/// What of an area without dents is in this rectangle. Empty if nothing is.
pub(super) fn cut(area: Vec<Point>, to: Rect) -> Vec<Point> {
    let edges = edges(to);
    edges.into_iter().fold(area, |area, edge| {
        let mut left = Vec::with_capacity(area.len() + 1);
        for (i, to) in area.iter().enumerate() {
            let from = area[(i + area.len() - 1) % area.len()];
            let (before, after) = (edge.inside(from), edge.inside(*to));
            if (before >= 0.0) != (after >= 0.0) {
                left.push(between(from, *to, before / (before - after)));
            }
            if after >= 0.0 {
                left.push(*to);
            }
        }
        left
    })
}

/// What of the line from one point to another is in this rectangle.
pub(super) fn cut_line([from, to]: [Point; 2], rect: Rect) -> Option<[Point; 2]> {
    let (mut first, mut last) = (0.0, 1.0);
    for edge in edges(rect) {
        let (before, after) = (edge.inside(from), edge.inside(to));
        if before < 0.0 && after < 0.0 {
            return None;
        }
        let part = before / (before - after);
        if before < 0.0 {
            first = f64::max(first, part);
        } else if after < 0.0 {
            last = f64::min(last, part);
        }
    }
    (first < last).then(|| [between(from, to, first), between(from, to, last)])
}

/// The outline this far around an area without dents, whose own runs clockwise on screen.
pub(super) fn grown(area: &[Point], by: f64) -> Vec<Point> {
    let count = area.len();
    // To the outside of the side that ends in this corner, with a length of 1.
    let outside = |i: usize| {
        let (from, to) = (area[(i + count - 1) % count], area[i % count]);
        let way = [to[0] - from[0], to[1] - from[1]];
        let length = way[0].hypot(way[1]);
        [way[1] / length, -way[0] / length]
    };
    let corner = |i: usize| {
        let (one, other) = (outside(i), outside(i + 1));
        let both = 1.0 + one[0] * other[0] + one[1] * other[1];
        [0, 1].map(|axis| area[i][axis] + by * (one[axis] + other[axis]) / both)
    };
    (0..count).map(corner).collect()
}

/// The point of an area's outline that is nearest to this one.
pub(super) fn nearest(area: &[Point], point: Point) -> Point {
    let sides = area.iter().zip(area.iter().cycle().skip(1));
    let on_side = |(from, to): (&Point, &Point)| {
        let way = [to[0] - from[0], to[1] - from[1]];
        let along = (point[0] - from[0]) * way[0] + (point[1] - from[1]) * way[1];
        let length = way[0] * way[0] + way[1] * way[1];
        between(*from, *to, (along / length).clamp(0.0, 1.0))
    };
    let far = |at: &Point| (at[0] - point[0]).hypot(at[1] - point[1]);
    let all = sides.map(on_side);
    all.min_by(|one, other| far(one).total_cmp(&far(other)))
        .unwrap_or(point)
}

fn between(from: Point, to: Point, part: f64) -> Point {
    [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
}

/// One edge of a rectangle.
struct Edge {
    axis: usize,
    at: f64,
    /// 1 if what is inside has larger numbers, -1 if smaller ones.
    way: f64,
}

impl Edge {
    /// How far a point is on the inner side of it.
    fn inside(&self, point: Point) -> f64 {
        (point[self.axis] - self.at) * self.way
    }
}

fn edges(of: Rect) -> [Edge; 4] {
    [
        (0, of.min.x, 1.0),
        (0, of.max.x, -1.0),
        (1, of.min.y, 1.0),
        (1, of.max.y, -1.0),
    ]
    .map(|(axis, at, way)| Edge {
        axis,
        at: f64::from(at),
        way,
    })
}

#[cfg(test)]
mod tests;
