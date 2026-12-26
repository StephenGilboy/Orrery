//! The camera that looks at the map.

use egui::{Pos2, Rect, vec2};
use service::map::{Block, Scene, Sheet};

/// A point of the Scene: along a row, across the rows, and up.
pub(super) type Point = [f64; 3];

/// How far the camera is turned and how steeply it looks down, in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Angle {
    /// To the side, from straight in front.
    pub(super) turn: f64,
    /// From level.
    pub(super) steepness: f64,
}

impl Angle {
    /// The first camera's (D-70).
    pub(super) const FIRST: Self = Self {
        turn: 5.0,
        steepness: 50.0,
    };
}

/// How far away the camera stands at least, in widths of the map.
const WIDTHS: f64 = 6.0;
/// And at least so many times as far as the farthest corner is from the middle of the map, so
/// that at any angle all of it is well in front of the eye.
const REACHES: f64 = 4.0;
/// How often the camera may go twice as far back. By the spacing of D-70 a few times are enough
/// for any Scene that the Core lays out.
const STEPS_BACK: usize = 16;

/// Looks at one point of the Scene from in front and above, with perspective.
#[derive(Debug, Clone, Copy)]
pub(super) struct Camera {
    target: Point,
    turn: f64,
    steepness: f64,
    distance: f64,
    /// Points on screen for one unit at the target.
    pub(super) scale: f64,
    /// Where the target is on screen.
    middle: Pos2,
}

impl Camera {
    /// The camera at this angle that has the whole Scene in the pane.
    pub(super) fn whole(scene: &Scene, angle: Angle, distance: f64, pane: Rect) -> Self {
        let from_afar = Self::unscaled(scene, angle, distance);
        let seen = from_afar.outline_of_all(scene);
        if !seen.is_positive() {
            return from_afar;
        }
        let scale = (pane.width() / seen.width()).min(pane.height() / seen.height());
        Self {
            scale: f64::from(scale),
            middle: pane.center() - seen.center().to_vec2() * scale,
            ..from_afar
        }
    }

    /// The same picture so many times as large, with what was at one point of the screen now at
    /// another.
    pub(super) fn larger(self, times: f32, from: Pos2, to: Pos2) -> Self {
        Self {
            scale: self.scale * f64::from(times),
            middle: to + (self.middle - from) * times,
            ..self
        }
    }

    /// Around the whole map on screen.
    pub(super) fn outline_of_all(&self, scene: &Scene) -> Rect {
        let mut outline = Rect::NOTHING;
        for corner in corners_of(scene) {
            outline.extend_with(self.project(corner));
        }
        outline
    }

    /// Around a Block on screen.
    pub(super) fn outline_of(&self, scene: &Scene, block: &Block) -> Rect {
        let corner = [block.x, block.y, elevation(scene, block)];
        self.outline(corner, [block.width, block.depth, block.height])
    }

    /// How far away the camera has to stand for this Scene. As long as the first camera would see
    /// a sheet in front of a Block of another, it goes back, since from farther away the sheets
    /// come apart on screen.
    pub(super) fn distance(scene: &Scene) -> f64 {
        let least = Self::least_distance(scene);
        let is_clear = |distance: &f64| {
            let camera = Self::unscaled(scene, Angle::FIRST, *distance);
            !is_a_block_covered(scene, &camera)
        };
        let mut distances = std::iter::successors(Some(least), |last| Some(last * 2.0));
        let clear = distances.by_ref().take(STEPS_BACK).find(is_clear);
        clear.unwrap_or(least)
    }

    fn least_distance(scene: &Scene) -> f64 {
        let target = target(scene);
        let away = |corner: Point| {
            let ways = [0, 1, 2].map(|axis| corner[axis] - target[axis]);
            ways.iter().map(|way| way * way).sum::<f64>().sqrt()
        };
        let reach = corners_of(scene).map(away).fold(0.0, f64::max);
        f64::max(WIDTHS * width(scene), REACHES * reach)
    }

    fn unscaled(scene: &Scene, angle: Angle, distance: f64) -> Self {
        Self {
            target: target(scene),
            turn: angle.turn.to_radians(),
            steepness: angle.steepness.to_radians(),
            distance,
            scale: 1.0,
            middle: Pos2::ZERO,
        }
    }

    /// Right and down on screen before perspective, and the divisor that makes the perspective.
    fn seen(&self, point: Point) -> [f64; 3] {
        let [x, y, z] = [0, 1, 2].map(|axis| point[axis] - self.target[axis]);
        let right = x * self.turn.cos() - y * self.turn.sin();
        let towards = x * self.turn.sin() + y * self.turn.cos();
        let down = towards * self.steepness.sin() - z * self.steepness.cos();
        let nearer = towards * self.steepness.cos() + z * self.steepness.sin();
        [right, down, 1.0 - nearer / self.distance]
    }

    /// Where a point of the Scene is on screen.
    pub(super) fn project(&self, point: Point) -> Pos2 {
        let [right, down, divisor] = self.seen(point);
        let on_screen = |way: f64| (way * self.scale / divisor) as f32;
        self.middle + vec2(on_screen(right), on_screen(down))
    }

    /// Where it stands in the Scene. That says which sides of a Block it sees.
    pub(super) fn eye(&self) -> Point {
        let away = self.away();
        [0, 1, 2].map(|axis| self.target[axis] + away[axis])
    }

    fn away(&self) -> Point {
        let (aside, ahead) = self.turn.sin_cos();
        let (steep, level) = self.steepness.sin_cos();
        [aside * level, ahead * level, steep].map(|part| part * self.distance)
    }

    /// How far it is turned to the side, in degrees.
    pub(super) fn turn(&self) -> f64 {
        self.turn.to_degrees()
    }

    /// Where the faces of a Block that can be seen are on screen: its top, its front or back, and
    /// its left or right side.
    pub(super) fn faces(&self, scene: &Scene, block: &Block) -> [[Pos2; 4]; 3] {
        let z = elevation(scene, block);
        let [back_left, back_right, front_right, front_left] =
            block_corners(block, z).map(|corner| self.project(corner));
        let top = block_corners(block, z + block.height).map(|corner| self.project(corner));
        let [eye_x, eye_y, _] = self.eye();
        let across = if eye_y > block.y + block.depth / 2.0 {
            [top[3], top[2], front_right, front_left]
        } else {
            [top[0], top[1], back_right, back_left]
        };
        let along = if eye_x > block.x + block.width / 2.0 {
            [top[1], top[2], front_right, back_right]
        } else {
            [top[0], top[3], front_left, back_left]
        };
        [top, across, along]
    }

    /// Around a box on screen.
    pub(super) fn outline(&self, corner: Point, size: Point) -> Rect {
        let [x, y, z] = corner;
        let ends = [z, z + size[2]].map(|z| corners([x, y], [size[0], size[1]], z));
        let ends = ends
            .as_flattened()
            .iter()
            .map(|corner| self.project(*corner));
        Rect::from_points(&ends.collect::<Vec<_>>())
    }

    /// Where a sheet is on screen.
    pub(super) fn sheet(&self, sheet: &Sheet) -> [Pos2; 4] {
        sheet_corners(sheet).map(|corner| self.project(corner))
    }

    /// The middle of a Block's top on screen.
    pub(super) fn middle_of(&self, scene: &Scene, block: &Block) -> Pos2 {
        let z = elevation(scene, block) + block.height;
        self.project([block.x + block.width / 2.0, block.y + block.depth / 2.0, z])
    }

    /// The way from the eye to what is at this point of the screen and as far away as the target.
    pub(super) fn way_to(&self, at: Pos2) -> Point {
        let (aside, ahead) = self.turn.sin_cos();
        let (steep, level) = self.steepness.sin_cos();
        let on_screen = at - self.middle;
        let [right, down] = [on_screen.x, on_screen.y].map(|way| f64::from(way) / self.scale);
        let there = [
            right * ahead + down * aside * steep,
            down * ahead * steep - right * aside,
            -down * level,
        ];
        let away = self.away();
        [0, 1, 2].map(|axis| there[axis] - away[axis])
    }

    /// The same view for the shader, as the columns of a matrix, one after another. Depth runs
    /// from the nearest corner of the Scene to the farthest, so that a low Block stands clear of
    /// its sheet from however far away.
    pub(super) fn matrix(&self, scene: &Scene, pane: Rect) -> [[f32; 4]; 4] {
        let divisors = corners_of(scene).map(|corner| self.seen(corner)[2]);
        let (nearest, farthest) = divisors.fold((f64::INFINITY, 0.0), |(least, most), divisor| {
            (f64::min(least, divisor), f64::max(most, divisor))
        });
        // A little room at both ends, so that nothing on the edge is cut off.
        let (nearest, farthest) = (nearest * 0.999, farthest * 1.001);
        let steepness = farthest / (farthest - nearest);

        let aside = self.middle - pane.center();
        let half = pane.size() / 2.0;
        let clip = |point| {
            let [right, down, divisor] = self.seen(point);
            let x = (right * self.scale + f64::from(aside.x) * divisor) / f64::from(half.x);
            let y = (down * self.scale + f64::from(aside.y) * divisor) / f64::from(half.y);
            [x, -y, (divisor - nearest) * steepness, divisor]
        };
        let origin = clip([0.0; 3]);
        let column = |along| {
            let at = clip(along);
            [0, 1, 2, 3].map(|row| (at[row] - origin[row]) as f32)
        };
        [
            column([1.0, 0.0, 0.0]),
            column([0.0, 1.0, 0.0]),
            column([0.0, 0.0, 1.0]),
            origin.map(|value| value as f32),
        ]
    }
}

/// The middle of the Scene, which the camera looks at.
fn target(scene: &Scene) -> Point {
    let sheets = || scene.plates.iter().map(|plate| &plate.sheet);
    let depths = sheets().map(|sheet| sheet.y + sheet.depth);
    let heights = sheets().map(|sheet| sheet.elevation);
    [
        width(scene) / 2.0,
        depths.fold(0.0, f64::max) / 2.0,
        heights.fold(0.0, f64::max) / 2.0,
    ]
}

/// The corners of every sheet and every Block.
fn corners_of(scene: &Scene) -> impl Iterator<Item = Point> {
    let sheets = scene
        .plates
        .iter()
        .flat_map(|plate| sheet_corners(&plate.sheet));
    let blocks = scene.blocks.iter().flat_map(|block| {
        let z = elevation(scene, block);
        [z, z + block.height]
            .into_iter()
            .flat_map(|z| block_corners(block, z))
    });
    sheets.chain(blocks)
}

fn width(scene: &Scene) -> f64 {
    let ends = scene
        .plates
        .iter()
        .map(|plate| plate.sheet.x + plate.sheet.width);
    ends.fold(1.0, f64::max)
}

/// How high the sheet of a Block's Plate lies.
pub(super) fn elevation(scene: &Scene, block: &Block) -> f64 {
    let plate = scene.plates.iter().find(|plate| plate.name == block.plate);
    plate.map_or(0.0, |plate| plate.sheet.elevation)
}

fn sheet_corners(sheet: &Sheet) -> [Point; 4] {
    corners(
        [sheet.x, sheet.y],
        [sheet.width, sheet.depth],
        sheet.elevation,
    )
}

fn block_corners(block: &Block, z: f64) -> [Point; 4] {
    corners([block.x, block.y], [block.width, block.depth], z)
}

/// The corners of a level rectangle, one after another around it.
fn corners([x, y]: [f64; 2], [width, depth]: [f64; 2], z: f64) -> [Point; 4] {
    [
        [x, y, z],
        [x + width, y, z],
        [x + width, y + depth, z],
        [x, y + depth, z],
    ]
}

/// Whether a sheet is in front of a part of a Block that lies lower. The camera looks down, so a
/// sheet that shares a point of the screen with a lower Block is in front of it.
fn is_a_block_covered(scene: &Scene, camera: &Camera) -> bool {
    let on_screen = |corners: [Point; 4]| corners.map(|corner| camera.project(corner));
    scene.blocks.iter().any(|block| {
        let z = elevation(scene, block);
        let top = on_screen(block_corners(block, z + block.height));
        let sheets = scene.plates.iter().map(|plate| &plate.sheet);
        sheets
            .filter(|sheet| sheet.elevation > z)
            .any(|sheet| overlap(&on_screen(sheet_corners(sheet)), &top))
    })
}

/// Whether two outlines without a dent overlap, which they do unless all of one is outside a
/// side of the other. Each goes round either way.
pub(super) fn overlap(one: &[Pos2; 4], other: &[Pos2; 4]) -> bool {
    let is_outside_a_side = |of: &[Pos2; 4], outline: &[Pos2; 4]| {
        (0..4).any(|i| {
            let across = (of[(i + 1) % 4] - of[i]).rot90();
            let away = |corner: &Pos2| across.dot(*corner - of[i]);
            let inward = of.iter().map(away).sum::<f32>().signum();
            outline.iter().all(|corner| inward * away(corner) <= 0.0)
        })
    };
    !is_outside_a_side(one, other) && !is_outside_a_side(other, one)
}

/// Whether a point is inside an outline without a dent: on the same hand of all its sides.
pub(super) fn contains(outline: &[Pos2; 4], at: Pos2) -> bool {
    let hands = [0, 1, 2, 3].map(|i| {
        let side = outline[(i + 1) % 4] - outline[i];
        side.rot90().dot(at - outline[i])
    });
    hands.iter().all(|hand| *hand >= 0.0) || hands.iter().all(|hand| *hand <= 0.0)
}

#[cfg(test)]
mod tests;
