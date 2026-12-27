//! The map as one continuous zoom: the System, its Applications, their Files and their Functions
//! (D-80, D-136).
//!
//! It draws the World it is given and works out nothing about the change (D-11).

mod camera;
mod looks;
mod names;
mod outline;
mod paint;
mod pins;
mod scene;
mod things;
mod words;

use std::collections::BTreeSet;
use std::sync::Arc;

use egui::{Sense, Ui};
use service::api::StepNumber;
use service::api::queries::Side;
use service::world::{BlockId, World};

use crate::look;
use camera::Pane;
use names::Names;
use pins::Pins;

pub use camera::Camera;

/// The map of one Pull request.
pub struct Zoom {
    world: Arc<World>,
    camera: Camera,
    side: Side,
    step: StepNumber,
    selected: Option<BlockId>,
    names: Names,
}

impl Zoom {
    /// The map of this World with all of the System in the pane, as it is after the change, and in
    /// the first Step.
    pub fn new(world: Arc<World>) -> Self {
        Self {
            names: Names::new(&world),
            world,
            camera: Camera::in_front_of(BlockId::system()),
            side: Side::Head,
            step: StepNumber::FIRST,
            selected: None,
        }
    }

    /// Goes to this place at once. Nothing happens if the World lacks what it is on, or nothing can
    /// be seen from there.
    pub fn look_from(&mut self, camera: Camera) {
        if camera.is_possible() && things::way_to(&self.world, &camera.on).is_some() {
            self.camera = camera;
        }
    }

    /// Makes this Step the one you are in. One that the World lacks changes nothing.
    pub fn go_to(&mut self, step: StepNumber) {
        if self.world.steps.contains(&step) {
            self.step = step;
        }
    }

    /// Shows this Commit. Everything stays where it is.
    pub fn show_side(&mut self, side: Side) {
        self.side = side;
    }

    /// Selects this thing in place of what was, or nothing. What the World lacks changes nothing.
    pub fn select(&mut self, id: Option<BlockId>) {
        let is_there = |id: &BlockId| things::way_to(&self.world, id).is_some();
        if id.as_ref().is_none_or(is_there) {
            self.selected = id;
        }
    }

    /// Draws the map in all the room there is. `left_out` are the things in which every change of
    /// the current Step is left out: Functions, Files, groups and the System (FU-0119).
    pub fn show(&mut self, ui: &mut Ui, left_out: &BTreeSet<BlockId>) {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0, look::MAP);
        let Some(pane) = Pane::new(rect) else {
            return;
        };
        let selected = self.selected.as_ref();
        let pins = Pins {
            current: self.step,
            left_out,
        };
        let scene = scene::scene(&self.world, &self.camera, self.side, selected, pins, &pane);
        let Some(scene) = scene else {
            return;
        };
        paint::paint(&painter, scene.pieces);
        let names = &mut self.names;
        let names = names.write(
            ui,
            rect,
            scene.named,
            &scene.solids,
            scene.selected,
            &scene.empty,
        );
        paint::paint(&painter, names);
    }
}
