//! From where the map is seen: how far it is turned, how near it is, and which part of it is in
//! the pane (D-86). Worked out without drawing.

use egui::{Pos2, Rect, Vec2};
use service::map::{Block, Scene};

use super::camera::{Angle, Camera};

/// How many degrees a press of a key turns the map.
pub(super) const TURN: f64 = 5.0;
/// And a drag, for each point.
pub(super) const DRAG: f64 = 0.25;
/// How many times as large a press of a key makes the map.
pub(super) const ZOOM: f32 = 1.25;
/// How many points of the wheel make the map larger by a factor of e.
pub(super) const WHEEL: f32 = 200.0;
/// How many points a line of the wheel is.
pub(super) const LINE: f32 = 50.0;

/// How far the camera turns to either side, so that Right on the keyboard stays right on screen.
const TO_A_SIDE: f64 = 45.0;
/// How level and how steep it looks at most.
const STEEPNESS: [f64; 2] = [20.0, 80.0];
/// How much of the pane's width or height the largest Block takes up from nearest.
const NEAREST: f32 = 0.5;

/// The view of a map, whatever the size of its pane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct View {
    angle: Angle,
    /// How many times as large as when all of the map is in the pane.
    zoom: f32,
    /// What is in the middle of the pane, in parts of the width and the height of the map on
    /// screen.
    middle: Vec2,
}

/// A map and the pane it is seen in.
#[derive(Clone, Copy)]
pub(super) struct Map<'a> {
    pub(super) scene: &'a Scene,
    /// How far away the camera stands.
    pub(super) distance: f64,
    pub(super) pane: Rect,
}

impl View {
    /// All of the map, as the first camera sees it.
    pub(super) const FIRST: Self = Self {
        angle: Angle::FIRST,
        zoom: 1.0,
        middle: Vec2::splat(0.5),
    };

    pub(super) fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Turns the map as if its near side was moved so many degrees to the right and down, as far
    /// as the camera goes. This Block stays where it is on screen.
    pub(super) fn turn(&mut self, map: Map<'_>, right: f64, down: f64, around: Option<&Block>) {
        let place = |seen: &Seen| around.map(|block| seen.camera.middle_of(map.scene, block));
        let before = place(&map.seen_by(self));
        let [least, most] = STEEPNESS;
        self.angle = Angle {
            turn: (self.angle.turn - right).clamp(-TO_A_SIDE, TO_A_SIDE),
            steepness: (self.angle.steepness + down).clamp(least, most),
        };
        // From nearest it can be a little less near at the new angle.
        self.zoom = self.zoom.min(map.nearest(self.angle));
        let seen = map.seen_by(self);
        if let Some((before, after)) = before.zip(place(&seen)) {
            self.middle += (after - before) / seen.outline.size();
        }
    }

    /// Makes the map so many times as large, as far as that goes. What is at this point of the pane
    /// stays there.
    pub(super) fn zoom_by(&mut self, map: Map<'_>, times: f32, around: Pos2) {
        let before = map.seen_by(self).outline;
        self.zoom = (self.zoom * times).clamp(1.0, map.nearest(self.angle));
        let after = map.seen_by(self).outline;
        let there = (around - before.min) / before.size();
        self.middle = there + (map.pane.center() - around) / after.size();
    }

    /// The same around the middle of this Block, or else of the pane.
    pub(super) fn zoom_around(&mut self, map: Map<'_>, times: f32, block: Option<&Block>) {
        let camera = map.seen_by(self).camera;
        let place = block.map(|block| camera.middle_of(map.scene, block));
        self.zoom_by(map, times, place.unwrap_or(map.pane.center()));
    }

    /// The camera for this view, after moving it as little as it takes to fill the pane and to
    /// have this Block in it.
    pub(super) fn settle(&mut self, map: Map<'_>, selected: Option<&Block>) -> Camera {
        self.zoom = self.zoom.min(map.nearest(self.angle));
        let size = map.seen_by(self).outline.size();
        // On a way on which the map is smaller than the pane, it is in the middle.
        let half = (map.pane.size() / size / 2.0).min(Vec2::splat(0.5));
        self.middle = self.middle.max(half).min(Vec2::splat(1.0) - half);
        let camera = map.seen_by(self).camera;
        let Some(block) = selected else {
            return camera;
        };
        let place = camera.outline_of(map.scene, block);
        let (over, under) = (place.max - map.pane.max, place.min - map.pane.min);
        self.middle += (over.max(Vec2::ZERO) + under.min(Vec2::ZERO)) / size;
        map.seen_by(self).camera
    }
}

struct Seen {
    camera: Camera,
    /// Around all of the map, also what is not in the pane.
    outline: Rect,
}

impl Map<'_> {
    fn seen_by(&self, view: &View) -> Seen {
        let whole = Camera::whole(self.scene, view.angle, self.distance, self.pane);
        let outline = whole.outline_of_all(self.scene);
        if view.zoom <= 1.0 {
            // Exactly the picture of all of the map. Without a sheet there is no other.
            return Seen {
                camera: whole,
                outline,
            };
        }
        let size = outline.size() * view.zoom;
        let min = self.pane.center() - size * view.middle;
        Seen {
            camera: whole.larger(view.zoom, outline.min, min),
            outline: Rect::from_min_size(min, size),
        }
    }

    /// How large the map can get.
    fn nearest(&self, angle: Angle) -> f32 {
        let whole = Camera::whole(self.scene, angle, self.distance, self.pane);
        let blocks = self.scene.blocks.iter();
        let sizes = blocks.map(|block| whole.outline_of(self.scene, block).size());
        let largest = sizes.fold(Vec2::ZERO, Vec2::max);
        if largest == Vec2::ZERO {
            return 1.0;
        }
        // Where a Block is that large already, all of the map is the only view.
        (NEAREST * self.pane.size() / largest).min_elem().max(1.0)
    }
}

#[cfg(test)]
mod tests;
