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

/// How far away the camera stands, in widths of the map.
const AWAY: f64 = 6.0;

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
    pub(super) fn whole(scene: &Scene, angle: Angle, pane: Rect) -> Self {
        let from_afar = Self::unscaled(scene, angle);
        let mut seen = Rect::NOTHING;
        for corner in corners_of(scene) {
            seen.extend_with(from_afar.project(corner));
        }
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

    fn unscaled(scene: &Scene, angle: Angle) -> Self {
        let sheets = || scene.plates.iter().map(|plate| &plate.sheet);
        let depth = sheets()
            .map(|sheet| sheet.y + sheet.depth)
            .fold(0.0, f64::max);
        let height = sheets().map(|sheet| sheet.elevation).fold(0.0, f64::max);
        Self {
            target: [width(scene) / 2.0, depth / 2.0, height / 2.0],
            turn: angle.turn.to_radians(),
            steepness: angle.steepness.to_radians(),
            distance: AWAY * width(scene),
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

    /// Where it stands along a row, which says which side of a Block it sees.
    pub(super) fn eye_x(&self) -> f64 {
        self.target[0] + self.distance * self.steepness.cos() * self.turn.sin()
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
