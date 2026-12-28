//! Where D-137, D-138 and D-147 say that things are on screen, and which of them hides the others,
//! worked out another way than the map does: from the System's corner, and with a ray through each
//! point instead of an order.

use app::zoom::Camera;
use egui::{Pos2, Rect, Vec2, pos2, vec2};
use service::world::{BlockId, Place, World};

/// What is on a floor stands on this much of the thing that the floor is in.
const FLOOR: f64 = 0.97;

/// A solid, with its place measured on the System's floor.
#[derive(Debug, Clone)]
pub struct Solid {
    pub id: BlockId,
    /// Its outline from above, from the back left clockwise.
    pub outline: Vec<[f64; 2]>,
    pub height: f64,
    /// How large it is, as a part of what fills the pane.
    pub size: f64,
}

impl Solid {
    /// The same with nothing cut off or rounded.
    pub fn with_all_corners(&self) -> Self {
        let all = |axis: usize| self.outline.iter().map(move |corner| corner[axis]);
        let least = [0, 1].map(|axis| all(axis).fold(f64::INFINITY, f64::min));
        let most = [0, 1].map(|axis| all(axis).fold(0.0, f64::max));
        Self {
            outline: vec![least, [most[0], least[1]], most, [least[0], most[1]]],
            ..self.clone()
        }
    }
}

/// How the System's floor lies on screen.
pub struct Screen {
    middle: [f64; 2],
    camera: [f64; 2],
    scale: f64,
}

/// The screen in front of the floor in this solid.
pub fn in_front_of(solid: &Solid, pane: Vec2) -> Screen {
    let [width, height] = [pane.x, pane.y].map(f64::from);
    let unit = f64::min(0.94 * width / 112.0, (height - 40.0) / 48.0);
    let ground = solid.with_all_corners().outline;
    let [least, most] = [ground[0], ground[2]];
    Screen {
        middle: [width / 2.0, height / 2.0],
        camera: [0, 1].map(|axis| f64::midpoint(least[axis], most[axis])),
        scale: 100.0 * unit / (most[0] - least[0]),
    }
}

/// All things on their places in the System, and the screen for this camera.
pub fn solids(world: &World, camera: &Camera, pane: Vec2) -> (Vec<Solid>, Screen) {
    let mut places = vec![];
    for group in &world.groups {
        let id = &group.thing.id;
        places.push((
            id.clone(),
            group.thing.place,
            vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        ));
        for file in &group.files {
            let on_group = put(file.thing.place, group.thing.place);
            let sheet = vec![[0.0, 0.0], [0.8, 0.0], [1.0, 0.28], [1.0, 1.0], [0.0, 1.0]];
            places.push((file.thing.id.clone(), on_group, sheet));
            for function in &file.functions {
                let on_file = put(function.thing.place, on_group);
                places.push((function.thing.id.clone(), on_file, block()));
            }
        }
    }
    let [width, height] = [pane.x, pane.y].map(f64::from);
    let unit = f64::min(0.94 * width / 112.0, (height - 40.0) / 48.0);
    let on = places.iter().find(|(id, ..)| *id == camera.on);
    let (scale, at) = match on {
        Some((_, on, _)) => {
            let part = |at: f64, side: f64| (0.015 + FLOOR * at / 100.0) * side;
            // A floor is 100 by 60, and as much of it is free at the back as on the left.
            let y = on.y + part(camera.y * 100.0 / 60.0, on.depth);
            (
                camera.size * 100.0 * unit / on.width,
                [on.x + part(camera.x, on.width), y],
            )
        }
        None => (camera.size * unit, [camera.x, camera.y]),
    };
    let screen = Screen {
        middle: [width / 2.0, height / 2.0],
        camera: at,
        scale,
    };
    let solid = |(id, place, outline): (BlockId, Place, Vec<[f64; 2]>)| Solid {
        id,
        outline: outline
            .iter()
            .map(|[x, y]| [place.x + x * place.width, place.y + y * place.depth])
            .collect(),
        height: place.height,
        size: place.width * scale / (100.0 * unit),
    };
    (places.into_iter().map(solid).collect(), screen)
}

/// A block with corners that are a tenth of its width round, in four pieces each.
fn block() -> Vec<[f64; 2]> {
    let (x, y) = (0.1, 0.1 / 0.6);
    let middles = [
        (x, y, 180),
        (1.0 - x, y, 270),
        (1.0 - x, 1.0 - y, 0),
        (x, 1.0 - y, 90),
    ];
    let corner = |(at_x, at_y, from): (f64, f64, u32)| {
        (0..5).map(move |piece| {
            let turned = (f64::from(from) + 22.5 * f64::from(piece)).to_radians();
            [at_x + x * turned.cos(), at_y + y * turned.sin()]
        })
    };
    middles.into_iter().flat_map(corner).collect()
}

/// What stands on the floor in this thing, with an outline given in parts of its sides.
pub fn on_floor_of(thing: &Solid, place: Place, outline: &[[f64; 2]]) -> Solid {
    let ground = thing.with_all_corners().outline;
    let [[left, back], [right, front]] = [ground[0], ground[2]];
    let on = Place {
        x: left,
        y: back,
        width: right - left,
        depth: front - back,
        height: thing.height,
    };
    let place = put(place, on);
    let corner = |[x, y]: &[f64; 2]| [place.x + x * place.width, place.y + y * place.depth];
    Solid {
        id: thing.id.clone(),
        outline: outline.iter().map(corner).collect(),
        height: place.height,
        size: thing.size * place.width / on.width,
    }
}

/// The place of a thing on the floor around the one it stands in.
fn put(thing: Place, on: Place) -> Place {
    let scale = FLOOR * on.width / 100.0;
    Place {
        x: on.x + 0.015 * on.width + thing.x * scale,
        y: on.y + 0.015 * on.depth + thing.y * scale,
        width: thing.width * scale,
        depth: thing.depth * scale,
        height: thing.height * scale,
    }
}

impl Screen {
    /// Everything as many times as large around the middle of the pane.
    pub fn enlarge(&mut self, times: f64) {
        self.scale *= times;
    }

    pub fn at(&self, [x, y]: [f64; 2], up: f64) -> Pos2 {
        let [right, front] = [x - self.camera[0], y - self.camera[1]].map(|way| way * self.scale);
        let x = self.middle[0] + right - 0.2 * front;
        let y = self.middle[1] + 0.8 * front - up * self.scale;
        pos2(x as f32, y as f32)
    }

    /// Whether the middle of the pane is on the ground of a solid.
    pub fn is_over(&self, solid: &Solid) -> bool {
        let ground = solid.with_all_corners().outline;
        [0, 1]
            .iter()
            .all(|axis| (ground[0][*axis]..=ground[2][*axis]).contains(&self.camera[*axis]))
    }

    /// The way on screen from what is so high above a place to that place.
    pub fn up(&self, height: f64) -> Vec2 {
        vec2(0.0, (height * self.scale) as f32)
    }

    /// The place on the System's floor that is seen at this point if nothing stands there.
    pub fn floor_at(&self, point: Pos2) -> [f64; 2] {
        let front = (f64::from(point.y) - self.middle[1]) / 0.8 / self.scale;
        let right = (f64::from(point.x) - self.middle[0]) / self.scale + 0.2 * front;
        [self.camera[0] + right, self.camera[1] + front]
    }

    /// Whether this point is on the ground of a solid.
    pub fn is_on_ground(&self, point: Pos2, solid: &Solid) -> bool {
        let (ground, at) = (solid.with_all_corners().outline, self.floor_at(point));
        [0, 1]
            .iter()
            .all(|axis| (ground[0][*axis]..=ground[2][*axis]).contains(&at[*axis]))
    }

    /// And whether it is on the System's floor.
    pub fn is_on_system(&self, point: Pos2) -> bool {
        let [x, y] = self.floor_at(point);
        (0.0..=100.0).contains(&x) && (0.0..=60.0).contains(&y)
    }

    /// Whether some of the System's floor is in this part of the pane. Two areas without dents are
    /// apart only if a line along a side of one of them is between them.
    pub fn shows_system(&self, part: Rect) -> bool {
        let floor = [[0.0, 0.0], [100.0, 0.0], [100.0, 60.0], [0.0, 60.0]];
        let floor = floor.map(|corner| self.at(corner, 0.0));
        let part = [
            part.left_top(),
            part.right_top(),
            part.right_bottom(),
            part.left_bottom(),
        ];
        [vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(0.8, 0.2)]
            .iter()
            .all(|across| {
                let span = |corners: &[Pos2; 4]| {
                    let all = corners.map(|corner| corner.to_vec2().dot(*across));
                    (
                        all.into_iter().fold(f32::MAX, f32::min),
                        all.into_iter().fold(f32::MIN, f32::max),
                    )
                };
                let (floor, part) = (span(&floor), span(&part));
                // A hundredth of a point is for what is rounded.
                floor.0 <= part.1 + 0.01 && part.0 <= floor.1 + 0.01
            })
    }

    /// Whether some of a solid may be in a pane of this size.
    pub fn shows(&self, solid: &Solid, pane: Vec2) -> bool {
        let low = solid.outline.iter().map(|corner| self.at(*corner, 0.0));
        let corners: Vec<_> = low.chain(self.top(solid)).collect();
        Rect::from_points(&corners).intersects(Rect::from_min_size(Pos2::ZERO, pane))
    }

    /// The outline of a solid's top.
    pub fn top(&self, solid: &Solid) -> Vec<Pos2> {
        let corners = solid.outline.iter();
        corners
            .map(|corner| self.at(*corner, solid.height))
            .collect()
    }

    /// How high above the floor the ray through this point of the screen meets the solid, if it
    /// does. The solid that it meets highest is the one you see.
    pub fn meets(&self, point: Pos2, solid: &Solid) -> Option<f64> {
        let [right, down] = [
            (f64::from(point.x) - self.middle[0]) / self.scale,
            (f64::from(point.y) - self.middle[1]) / self.scale,
        ];
        // Where the ray is over the floor when it is `up` above it.
        let over = |up: f64| {
            let front = (down + up) / 0.8;
            [self.camera[0] + right + 0.2 * front, self.camera[1] + front]
        };
        let (at_0, at_1) = (over(0.0), over(1.0));
        let (mut lowest, mut highest) = (0.0, solid.height);
        for (i, to) in solid.outline.iter().enumerate() {
            let from = solid.outline[(i + solid.outline.len() - 1) % solid.outline.len()];
            // Above zero on the inner side of this edge.
            let inside = |[x, y]: [f64; 2]| {
                (to[0] - from[0]) * (y - from[1]) - (to[1] - from[1]) * (x - from[0])
            };
            let (start, rise) = (inside(at_0), inside(at_1) - inside(at_0));
            if rise.abs() < 1e-12 {
                if start < 0.0 {
                    return None;
                }
            } else if rise > 0.0 {
                lowest = f64::max(lowest, -start / rise);
            } else {
                highest = f64::min(highest, -start / rise);
            }
        }
        (highest > lowest).then_some(highest)
    }
}
