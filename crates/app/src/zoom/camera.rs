//! Where things are on screen. All of it is worked out as `f64` from the floor that the camera
//! is on, outwards and inwards, so that it stays exact however deep that floor is (D-138, D-147).

use egui::{Pos2, Rect, pos2};
use service::api::inside::InnerPath;
use service::world::{BlockId, FLOOR_DEPTH, FLOOR_WIDTH, Floor, Place};

use super::things::{Holds, On};

/// The System's floor.
pub(super) const SYSTEM: Place = Place {
    x: 0.0,
    y: 0.0,
    width: FLOOR_WIDTH,
    depth: FLOOR_DEPTH,
    height: 0.0,
};

/// How far a step to the front goes to the left on screen, and how far down.
const LEFT: f64 = 0.2;
const DOWN: f64 = 0.8;
/// How much of the pane's width a floor takes that fills it, and what stays free above and below
/// it together, in points.
const WIDE: f64 = 0.94;
const FREE: f64 = 40.0;

/// A thing opens between these two sizes.
const BEGINS_TO_OPEN: f64 = 0.34;
const IS_OPEN: f64 = 0.74;

/// The largest number in a camera. All that can be seen has far smaller ones, and egui can't draw
/// with far larger ones. A size is no smaller than one part of that.
const LARGEST: f64 = 1e6;

/// The place that is in the middle of the pane, and from how near it is seen.
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    /// The thing on whose floor it is, or the System.
    pub on: BlockId,
    /// The step in that Function on whose floor it is, if it is in one.
    pub step: Option<InnerPath>,
    /// Where on that floor, from its left edge.
    pub x: f64,
    /// And from its back edge.
    pub y: f64,
    /// How wide that thing is on screen, as a part of its width when it fills the pane.
    pub size: f64,
}

impl Camera {
    /// The one that has all of this thing in the pane, or all of the System.
    pub fn in_front_of(id: BlockId) -> Self {
        Self::in_front(id.into())
    }

    /// The same for a step too.
    pub(super) fn in_front(On { thing, step }: On) -> Self {
        Self {
            on: thing,
            step,
            x: FLOOR_WIDTH / 2.0,
            y: FLOOR_DEPTH / 2.0,
            size: 1.0,
        }
    }

    /// What it is on the floor of.
    pub(super) fn on(&self) -> On {
        On {
            thing: self.on.clone(),
            step: self.step.clone(),
        }
    }

    /// Whether something can be seen with it, and egui can draw it.
    pub(super) fn is_possible(&self) -> bool {
        let numbers = [self.x, self.y, self.size];
        numbers.iter().all(|it| it.abs() <= LARGEST) && self.size >= 1.0 / LARGEST
    }
}

/// A point on screen, before it is rounded for the GPU.
pub(super) type Point = [f64; 2];

/// The part of the window that the map is in.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pane {
    pub(super) rect: Rect,
    /// How many points a unit of a floor has that fills the pane.
    unit: f64,
}

impl Pane {
    /// None if it has no room for anything.
    pub(super) fn new(rect: Rect) -> Option<Self> {
        let [width, height] = [rect.width(), rect.height()].map(f64::from);
        let by_width = WIDE * width / (FLOOR_WIDTH + LEFT * FLOOR_DEPTH);
        let by_height = (height - FREE) / (DOWN * FLOOR_DEPTH);
        let unit = by_width.min(by_height);
        (unit > 0.0).then_some(Self { rect, unit })
    }

    /// One with no room, for what has to be known of a map that isn't drawn: how open a thing is
    /// is the same in every pane.
    pub(super) fn without_room(rect: Rect) -> Self {
        Self { rect, unit: 1.0 }
    }

    /// A point of the screen, given from the middle of it.
    pub(super) fn off_middle(&self, [x, y]: Point) -> Point {
        let middle = self.rect.center();
        [x - f64::from(middle.x), y - f64::from(middle.y)]
    }

    /// How wide a thing is that fills it, in points.
    fn width(&self) -> f64 {
        FLOOR_WIDTH * self.unit
    }
}

/// How a floor lies on screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lie {
    /// The point of the floor that is in the middle of the pane.
    x: f64,
    y: f64,
    /// How many points one of its units has.
    pub(super) scale: f64,
}

impl Lie {
    /// How each floor on the way to the camera's lies, from the System's on. `way` has the places
    /// of the things that the camera is in, the outermost first.
    pub(super) fn all(pane: &Pane, way: &[Place], camera: &Camera) -> Vec<Self> {
        let scale = match way.last() {
            Some(thing) => {
                let around = camera.size * pane.width() / thing.width;
                around * thing.floor().scale
            }
            None => camera.size * pane.unit,
        };
        let innermost = Self {
            x: camera.x,
            y: camera.y,
            scale,
        };
        let mut lies = vec![innermost];
        for thing in way.iter().rev() {
            let last = lies[lies.len() - 1];
            lies.push(last.around(thing.floor()));
        }
        lies.reverse();
        lies
    }

    /// How the floor lies on which this one is that floor.
    fn around(self, floor: Floor) -> Self {
        Self {
            x: floor.x + self.x * floor.scale,
            y: floor.y + self.y * floor.scale,
            scale: self.scale / floor.scale,
        }
    }

    /// How that floor lies, which is on this one.
    pub(super) fn inside(self, floor: Floor) -> Self {
        Self {
            x: (self.x - floor.x) / floor.scale,
            y: (self.y - floor.y) / floor.scale,
            scale: self.scale * floor.scale,
        }
    }

    /// Where a point of the floor is on screen, or one so far above it.
    pub(super) fn at(self, pane: &Pane, [x, y, up]: [f64; 3]) -> Point {
        let [right, front] = [x - self.x, y - self.y].map(|way| way * self.scale);
        let middle = pane.rect.center();
        [
            f64::from(middle.x) + right - LEFT * front,
            f64::from(middle.y) + DOWN * front - up * self.scale,
        ]
    }

    /// Where a point of a thing on it is on screen, given in parts of its sides, at this height.
    pub(super) fn on_thing(self, pane: &Pane, thing: Place, [x, y]: Point, up: f64) -> Point {
        let (x, y) = (thing.x + x * thing.width, thing.y + y * thing.depth);
        self.at(pane, [x, y, up])
    }

    /// Whether the middle of the pane is on the ground of a thing on it.
    pub(super) fn is_over(self, thing: Place) -> bool {
        let is_in = |at: f64, from: f64, length: f64| (from..=from + length).contains(&at);
        is_in(self.x, thing.x, thing.width) && is_in(self.y, thing.y, thing.depth)
    }

    /// Whether the ground of a thing on it holds all of the pane. It is known from where the pane is
    /// on the floor and not from where the corners of the ground are on screen, which are too far
    /// away to be exact many floors further out.
    pub(super) fn covers(self, pane: &Pane, thing: Place) -> bool {
        let corners = [
            pane.rect.left_top(),
            pane.rect.right_top(),
            pane.rect.right_bottom(),
            pane.rect.left_bottom(),
        ];
        corners.into_iter().all(|corner| {
            let way = pane.off_middle([corner.x.into(), corner.y.into()]);
            self.moved(way.map(|it| -it)).is_over(thing)
        })
    }

    /// The same after this way on screen of everything that is on it.
    pub(super) fn moved(self, [right, down]: Point) -> Self {
        let front = down / DOWN;
        Self {
            x: self.x - (right + LEFT * front) / self.scale,
            y: self.y - front / self.scale,
            ..self
        }
    }

    /// The same with this point of it in the middle of the pane.
    pub(super) fn around_point(self, [x, y]: Point) -> Self {
        Self { x, y, ..self }
    }

    /// The same as many times as large. This point of the screen stays where it is, given from the
    /// middle of the pane.
    pub(super) fn enlarged(self, times: f64, around: Point) -> Self {
        // From here there on the screen, and as far back once all is larger.
        let there = self.moved(around.map(|it| -it));
        let larger = Self {
            scale: self.scale * times,
            ..there
        };
        larger.moved(around)
    }

    /// The camera that sees this floor so, which is in this or is the System's.
    pub(super) fn camera(self, pane: &Pane, of: Option<Holds<'_>>) -> Camera {
        let (On { thing, step }, size) = match of {
            Some(it) => {
                let place = it.place();
                let around = self.scale / place.floor().scale;
                (it.on(), place.width * around / pane.width())
            }
            None => (BlockId::system().into(), self.scale / pane.unit),
        };
        Camera {
            on: thing,
            step,
            x: self.x,
            y: self.y,
            size,
        }
    }

    /// The point of the floor that is in the middle of the pane.
    pub(super) fn middle(self) -> Point {
        [self.x, self.y]
    }

    /// How wide a thing on it is, as a part of its width when it fills the pane.
    pub(super) fn size(self, pane: &Pane, thing: Place) -> f64 {
        thing.width * self.scale / pane.width()
    }
}

/// How open a thing of this size is: 0 up to 34%, 1 from 74% on.
pub(super) fn openness(size: f64) -> f64 {
    let part = ((size - BEGINS_TO_OPEN) / (IS_OPEN - BEGINS_TO_OPEN)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// The point for the GPU.
pub(super) fn rounded([x, y]: Point) -> Pos2 {
    pos2(x as f32, y as f32)
}

#[cfg(test)]
mod tests;
