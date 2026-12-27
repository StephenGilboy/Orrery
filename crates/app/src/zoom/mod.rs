//! The map as one continuous zoom: the System, its Applications, their Files and their Functions
//! (D-80, D-136).
//!
//! It draws the World it is given and works out nothing about the change (D-11).

mod camera;
mod looks;
mod outline;
mod paint;
mod scene;
mod things;

use std::sync::Arc;

use egui::{Sense, Ui};
use service::api::queries::Side;
use service::world::{BlockId, World};

use crate::look;
use camera::Pane;

pub use camera::Camera;

/// The map of one Pull request.
pub struct Zoom {
    world: Arc<World>,
    camera: Camera,
    side: Side,
}

impl Zoom {
    /// The map of this World with all of the System in the pane, as it is after the change.
    pub fn new(world: Arc<World>) -> Self {
        Self {
            world,
            camera: Camera::in_front_of(BlockId::system()),
            side: Side::Head,
        }
    }

    /// Goes to this place at once. Nothing happens if the World lacks what it is on, or nothing can
    /// be seen from there.
    pub fn look_from(&mut self, camera: Camera) {
        if camera.is_possible() && things::way_to(&self.world, &camera.on).is_some() {
            self.camera = camera;
        }
    }

    /// Shows this Commit. Everything stays where it is.
    pub fn show_side(&mut self, side: Side) {
        self.side = side;
    }

    /// Draws the map in all the room there is.
    pub fn show(&self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0, look::MAP);
        if let Some(pane) = Pane::new(rect) {
            let pieces = scene::pieces(&self.world, &self.camera, self.side, &pane);
            paint::paint(&painter, pieces);
        }
    }
}
