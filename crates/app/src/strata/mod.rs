//! The Strata view: the map of one Pull request.
//!
//! It draws the Scene it is given and works out nothing about the change (D-11).

mod camera;
mod labels;
mod legend;
mod looks;
mod marks;
mod picture;

use egui::{Rect, Sense, Ui, Vec2, vec2};
use service::map::Scene;

use crate::look;
use camera::{Angle, Camera};

pub use picture::set_up;

#[cfg(test)]
#[path = "../../tests/scenes/mod.rs"]
mod scenes;

/// The height of the legend, above the map.
const ABOVE: f32 = 44.0;
/// The height of what is written below the map.
const BELOW: f32 = 84.0;
/// What stays free around the map in its pane.
const AROUND: Vec2 = vec2(12.0, 8.0);
/// And below that, for the name of the lowest Plate.
const NAME: f32 = 10.0;

/// The map of one Pull request.
pub struct Strata {
    scene: Scene,
    /// How far away the camera stands.
    distance: f64,
}

impl Strata {
    /// The map of this Scene.
    pub fn new(scene: Scene) -> Self {
        Self {
            distance: Camera::distance(&scene),
            scene,
        }
    }

    /// Draws the map in all the room there is. [`set_up`] has to be called before.
    pub fn show(&mut self, ui: &mut Ui) {
        let (all, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let pane = Rect::from_min_max(all.min + vec2(0.0, ABOVE), all.max - vec2(0.0, BELOW));
        let painter = ui.painter_at(all);
        painter.rect_filled(all, 0, look::MAP);
        legend::draw(&painter, all.with_max_y(pane.min.y));
        let mut inside = pane.shrink2(AROUND);
        inside.max.y -= NAME;
        // A window can be made too small for any of it.
        if inside.is_positive() {
            let camera = Camera::whole(&self.scene, Angle::FIRST, self.distance, inside);
            let pixels_per_point = ui.pixels_per_point();
            painter.add(picture::of(&self.scene, &camera, pane, pixels_per_point));
            let painter = painter.with_clip_rect(pane);
            labels::of_plates(&painter, &self.scene, &camera);
            labels::of_blocks(&painter, &self.scene, &camera);
        }
    }
}
