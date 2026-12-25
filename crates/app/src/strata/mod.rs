//! The Strata view: the map of one Pull request.
//!
//! It draws the Scene it is given and works out nothing about the change (D-11).

mod camera;
mod labels;
mod legend;
mod looks;
mod marks;
mod picture;
mod reader;
mod selection;
mod words;

use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Event, EventFilter, Galley, Key, Label, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2, vec2,
};
use service::map::{BlockId, Scene};
use service::steps::StepNumber;

use crate::look;
use camera::{Angle, Camera};
use selection::{Selection, Way};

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

/// The sizes of the letters that name the selected Block, below the map.
const SIZES: [f32; 3] = [12.0, 10.0, 8.0];

/// What the keys do, below the map.
const KEYS: &str = "Arrows move    Page Up and Page Down change the plate";

/// The Step that the Marker is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentStep {
    /// Its number in the list of the Steps.
    pub number: StepNumber,
    /// The Files Blocks it holds.
    pub files: Vec<BlockId>,
}

/// The map of one Pull request, and which Block of it is selected.
pub struct Strata {
    scene: Scene,
    step: CurrentStep,
    selection: Selection,
    /// How far away the camera stands.
    distance: f64,
}

impl Strata {
    /// The map of this Scene, with the first Files Block of the current Step selected.
    pub fn new(scene: Scene, step: CurrentStep) -> Self {
        let mut selection = Selection::default();
        selection.start(&scene, &step.files);
        Self {
            distance: Camera::distance(&scene),
            scene,
            step,
            selection,
        }
    }

    /// Follows the Marker to another Step. The selection goes to its first Files Block, unless
    /// it is on one of that Step's already.
    pub fn go_to(&mut self, step: CurrentStep) {
        self.selection.start(&self.scene, &step.files);
        self.step = step;
    }

    /// The selected Block.
    pub fn selected(&self) -> Option<&BlockId> {
        self.selection.id()
    }

    /// Draws the map in all the room there is and takes its keys and clicks. Gives the Block that
    /// was activated, if one was. [`set_up`] has to be called before.
    pub fn show(&mut self, ui: &mut Ui) -> Option<BlockId> {
        let (all, map) = ui.allocate_exact_size(ui.available_size(), Sense::click());
        let pane = Rect::from_min_max(all.min + vec2(0.0, ABOVE), all.max - vec2(0.0, BELOW));
        let mut inside = pane.shrink2(AROUND);
        inside.max.y -= NAME;
        // A window can be made too small for any of it.
        let camera = inside
            .is_positive()
            .then(|| Camera::whole(&self.scene, Angle::FIRST, self.distance, inside));

        let is_activated = self.take_keys(ui, &map) | self.take_clicks(&map, camera.as_ref());

        let painter = ui.painter_at(all);
        painter.rect_filled(all, 0, look::MAP);
        legend::draw(&painter, all.with_max_y(pane.min.y));
        if let Some(camera) = &camera {
            let (scene, selected) = (&self.scene, self.selection.id());
            let pixels_per_point = ui.pixels_per_point();
            painter.add(picture::of(scene, selected, camera, pane, pixels_per_point));
            labels::of_plates(&painter, scene, camera);
            labels::of_blocks(&painter, scene, camera);
            labels::of_the_step(&painter, scene, camera, &self.step);
        }
        if map.has_focus() {
            let line = Stroke::new(1.0, look::SELECTED);
            painter.rect_stroke(all, 0, line, StrokeKind::Inside);
        }
        let (scene, selected) = (&self.scene, self.selection.id());
        reader::tell(ui, &map, scene, camera.as_ref(), &self.step, selected);
        self.write_below(ui, all.with_min_y(pane.max.y));

        let activated = self.selection.id().filter(|_| is_activated);
        activated.cloned()
    }

    /// Whether Return was pressed.
    fn take_keys(&mut self, ui: &Ui, map: &Response) -> bool {
        if !map.has_focus() {
            return false;
        }
        let filter = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(map.id, filter));
        let mut is_return_pressed = false;
        for event in ui.input(|input| input.events.clone()) {
            let Event::Key {
                key,
                pressed: true,
                repeat,
                modifiers,
                ..
            } = event
            else {
                continue;
            };
            if modifiers.any() {
                continue;
            }
            let way = match key {
                Key::ArrowLeft => Way::Left,
                Key::ArrowRight => Way::Right,
                Key::ArrowUp => Way::Up,
                Key::ArrowDown => Way::Down,
                Key::PageUp => Way::PlateAbove,
                Key::PageDown => Way::PlateBelow,
                Key::Enter => {
                    is_return_pressed |= !repeat;
                    continue;
                }
                _ => continue,
            };
            self.selection.go(&self.scene, way);
        }
        is_return_pressed
    }

    /// Selects the Block that was clicked. Whether it was a double click on one.
    fn take_clicks(&mut self, map: &Response, camera: Option<&Camera>) -> bool {
        // egui calls Return and Space on what has the focus a click too, but not this.
        if !map.clicked_by(egui::PointerButton::Primary) {
            return false;
        }
        map.request_focus();
        let at = map.interact_pointer_pos().zip(camera);
        let block = at.and_then(|(at, camera)| camera.block_at(&self.scene, at));
        if let Some(block) = block {
            self.selection.select(block);
        }
        block.is_some() && map.double_clicked()
    }

    /// The full name and state of the selected Block, and the keys.
    fn write_below(&self, ui: &mut Ui, room: Rect) {
        let mut blocks = self.scene.blocks.iter();
        let block = blocks.find(|block| Some(&block.id) == self.selection.id());
        let words = block.map_or(words::NOTHING.to_owned(), |block| {
            words::name_and_state(block, self.step.files.contains(&block.id))
        });
        let room = room.shrink2(vec2(16.0, 6.0));
        let keys = room.with_min_y(room.max.y - 16.0);
        let above = room.with_max_y(keys.min.y);
        let mut text = LayoutJob::simple(
            KEYS.to_owned(),
            look::text(11.0),
            look::BROKEN_EDGE,
            room.width(),
        );
        text.wrap.max_rows = 1;
        let words = fitting(ui, &words, above.size());
        for (text, room) in [(words, above), (ui.painter().layout_job(text), keys)] {
            if room.is_positive() {
                // In a ui of its own, so that what the caller draws next is below all of the map.
                let mut place = ui.new_child(UiBuilder::new().max_rect(room));
                place.add(Label::new(text).selectable(false));
            }
        }
    }
}

/// The words in the largest letters that fit this room. What fits in none loses its start, since
/// the state of a Block and what tells two paths apart stand at the end.
fn fitting(ui: &Ui, words: &str, room: Vec2) -> Arc<Galley> {
    let lay_out = |words: String, size| {
        let font = look::code(size);
        let row = ui.fonts_mut(|fonts| fonts.row_height(&font));
        let mut job = LayoutJob::simple(words, font, look::ON_MAP, room.x);
        job.wrap.max_rows = (room.y / row) as usize;
        ui.painter().layout_job(job)
    };
    let mut whole = SIZES
        .map(|size| lay_out(words.to_owned(), size))
        .into_iter();
    if let Some(whole) = whole.find(|galley| !galley.elided) {
        return whole;
    }
    let cut = |start: usize| {
        let end = words.chars().skip(start);
        lay_out(std::iter::once('…').chain(end).collect(), SIZES[2])
    };
    let starts: Vec<_> = (0..words.chars().count()).collect();
    cut(starts.partition_point(|start| cut(*start).elided))
}
