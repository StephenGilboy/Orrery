//! The Strata view: the map of one Pull request.
//!
//! It draws the Scene it is given and works out nothing about the change (D-11).

mod camera;
mod front;
mod labels;
mod legend;
mod looks;
pub(crate) mod marks;
mod picture;
mod reader;
mod selection;
mod step;
mod view;
mod words;

use std::collections::BTreeSet;
use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Event, EventFilter, Galley, Key, Label, MouseWheelUnit, PointerButton, Rect, Response, Sense,
    Stroke, StrokeKind, Ui, UiBuilder, Vec2, vec2,
};
use service::map::{Block, BlockId, BlockState, Scene};
use service::steps::StepNumber;

use crate::look;
use camera::Camera;
use front::Front;
use legend::Legend;
use looks::{Look, is_folded};
use selection::{Selection, Way};
use step::InStep;
use view::{Map, View};

pub use picture::set_up;

#[cfg(test)]
#[path = "../../tests/scenes/mod.rs"]
mod scenes;

/// The height of what is written below the map.
const BELOW: f32 = 84.0;
/// What stays free around the map in its pane.
const AROUND: Vec2 = vec2(12.0, 8.0);
/// And below that, for the name of the lowest Plate.
const NAME: f32 = 10.0;

/// The sizes of the letters that name the selected Block, below the map.
const SIZES: [f32; 3] = [12.0, 10.0, 8.0];

/// What the keys do, below the map.
const KEYS: &str = "Arrows move   Page Up, Page Down plate   Shift+arrows turn   + − zoom   Space fold   \
    0 first view";

/// The Step that the Marker is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentStep {
    /// Its number in the list of the Steps.
    pub number: StepNumber,
    /// The Files Blocks it holds, in the order of the diff: the selection goes to the first of them
    /// that is on the map.
    pub files: Vec<BlockId>,
}

/// What was pressed on the map.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Pressed {
    /// The Block that you selected with a key or a click, also if it was selected before.
    pub selected: Option<BlockId>,
    /// The Block that a click selected, also if a key selected another one after it.
    pub clicked: Option<BlockId>,
    /// The Block that Return or a double click was on, if there was one.
    pub activated: Option<BlockId>,
    /// The Functions Blocks that Space was on, one for each press.
    pub switched: Vec<BlockId>,
}

/// What the keys and clicks of one frame did.
#[derive(Default)]
struct Did {
    is_selected: bool,
    clicked: Option<BlockId>,
    is_activated: bool,
    switched: Vec<BlockId>,
}

/// The map of one Pull request, and which Block of it is selected.
pub struct Strata {
    scene: Scene,
    step: InStep,
    selection: Selection,
    /// How far away the camera stands.
    distance: f64,
    /// From where it is seen.
    view: View,
    /// The camera of what is on screen.
    camera: Option<Camera>,
    /// Whether the last click was on a Block, not counting those that quickly followed another.
    is_block_clicked: bool,
}

impl Strata {
    /// The map of this Scene, with the first File of the current Step selected that
    /// is on it.
    pub fn new(scene: Scene, step: CurrentStep) -> Self {
        let mut selection = Selection::default();
        selection.start(&scene, &step.files);
        Self {
            distance: Camera::distance(&scene),
            step: InStep::new(&scene, &step),
            scene,
            selection,
            view: View::FIRST,
            camera: None,
            is_block_clicked: false,
        }
    }

    /// Follows the Marker to another Step. The selection goes to the Block of its first File,
    /// unless it is on a File or a Function of that Step already.
    pub fn go_to(&mut self, step: CurrentStep) {
        self.selection.start(&self.scene, &step.files);
        self.step = InStep::new(&self.scene, &step);
    }

    /// Selects this Block, as when the diff goes to its lines. Nothing happens if it isn't on the
    /// map.
    pub fn select(&mut self, id: &BlockId) {
        let mut blocks = self.scene.blocks.iter();
        if let Some(block) = blocks.find(|block| block.id == *id) {
            self.selection.select(block);
        }
    }

    /// The selected Block.
    pub fn selected(&self) -> Option<&BlockId> {
        self.selection.id()
    }

    /// Draws the map in all the room there is and takes its keys and clicks. The Blocks of
    /// these changes are drawn as folded. [`set_up`] has to be called before.
    pub fn show(&mut self, ui: &mut Ui, folded: &BTreeSet<BlockId>) -> Pressed {
        let (all, map) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let legend = Legend::new(ui.painter(), all.width());
        let pane = Rect::from_min_max(
            all.min + vec2(0.0, legend.height()),
            all.max - vec2(0.0, BELOW),
        );
        let mut inside = pane.shrink2(AROUND);
        inside.max.y -= NAME;
        let mut did = Did::default();
        self.take_clicks(ui, &map, pane, &mut did);
        self.take_keys(ui, &map, inside, &mut did);
        self.take_drag(&map, inside);
        self.take_wheel(ui, &map, pane, inside);
        self.camera = self.change(inside, |view, map, selected| view.settle(map, selected));
        let camera = self.camera;

        let painter = ui.painter_at(all);
        painter.rect_filled(all, 0, look::MAP);
        legend.draw(&painter, all.min);
        if let Some(camera) = &camera {
            let (scene, selected) = (&self.scene, self.selection.id());
            let (pixels_per_point, zoom) = (ui.pixels_per_point(), self.view.zoom());
            let of_pane = painter.with_clip_rect(pane);
            let blocks = scene.blocks.iter();
            let looks: Vec<_> = blocks
                .map(|block| Look::of(block, &self.step, folded))
                .collect();
            let outlines = labels::outlines(&of_pane, scene, camera, &looks);
            painter.add(picture::of(
                scene,
                selected,
                &looks,
                &outlines,
                camera,
                pane,
                pixels_per_point,
            ));
            let front = Front::new(scene, camera);
            let painter = of_pane;
            labels::of_plates(&painter, scene, camera, &front, zoom);
            labels::of_blocks(&painter, scene, camera, &front, &looks, &outlines, zoom);
            if let Some(block) = scene
                .blocks
                .iter()
                .find(|block| Some(&block.id) == selected)
            {
                labels::of_the_selected(&painter, scene, camera, &front, block);
            }
            labels::of_the_step(&painter, scene, camera, &front, &self.step, selected);
        }
        if map.has_focus() {
            let line = Stroke::new(1.0, look::SELECTED);
            painter.rect_stroke(all, 0, line, StrokeKind::Inside);
        }
        let (scene, selected) = (&self.scene, self.selection.id());
        reader::tell(
            ui,
            &map,
            scene,
            camera.as_ref(),
            &self.step,
            selected,
            folded,
        );
        self.write_below(ui, all.with_min_y(pane.max.y), folded);

        let selected = self.selection.id();
        Pressed {
            selected: selected.filter(|_| did.is_selected).cloned(),
            clicked: did.clicked,
            activated: selected.filter(|_| did.is_activated).cloned(),
            switched: did.switched,
        }
    }

    /// Changes the view of the map in this part of the window. A window can be made too small for
    /// any of it.
    fn change<T>(
        &mut self,
        inside: Rect,
        change: impl FnOnce(&mut View, Map<'_>, Option<&Block>) -> T,
    ) -> Option<T> {
        let scene = &self.scene;
        let map = Map {
            scene,
            distance: self.distance,
            pane: inside,
        };
        let mut blocks = scene.blocks.iter();
        let selected = blocks.find(|block| Some(&block.id) == self.selection.id());
        let has_room = inside.is_positive();
        has_room.then(|| change(&mut self.view, map, selected))
    }

    fn take_keys(&mut self, ui: &Ui, map: &Response, inside: Rect, did: &mut Did) {
        if !map.has_focus() {
            return;
        }
        let filter = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..EventFilter::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(map.id, filter));
        for event in ui.input(|input| input.events.clone()) {
            let Event::Key {
                key,
                pressed: true,
                repeat,
                mut modifiers,
                ..
            } = event
            else {
                continue;
            };
            let is_shift_down = std::mem::take(&mut modifiers.shift);
            if modifiers.any() {
                continue;
            }
            let mut go = |way| did.is_selected |= self.selection.go(&self.scene, way);
            match (key, is_shift_down) {
                (Key::ArrowLeft, false) => go(Way::Left),
                (Key::ArrowRight, false) => go(Way::Right),
                (Key::ArrowUp, false) => go(Way::Up),
                (Key::ArrowDown, false) => go(Way::Down),
                (Key::PageUp, false) => go(Way::PlateAbove),
                (Key::PageDown, false) => go(Way::PlateBelow),
                (Key::ArrowLeft, true) => self.turn(inside, -view::TURN, 0.0),
                (Key::ArrowRight, true) => self.turn(inside, view::TURN, 0.0),
                (Key::ArrowUp, true) => self.turn(inside, 0.0, -view::TURN),
                (Key::ArrowDown, true) => self.turn(inside, 0.0, view::TURN),
                // Some keyboards need Shift for these.
                (Key::Plus | Key::Equals, _) => self.zoom(inside, view::ZOOM),
                (Key::Minus, _) => self.zoom(inside, 1.0 / view::ZOOM),
                (Key::Num0, _) => self.view = View::FIRST,
                (Key::Space, false) if !repeat => did.switched.extend(self.selected_function()),
                (Key::Enter, false) => did.is_activated |= !repeat,
                _ => {}
            }
        }
    }

    /// The selected Block, if it is a Function.
    fn selected_function(&self) -> Option<BlockId> {
        let mut blocks = self.scene.blocks.iter();
        let block = blocks.find(|block| Some(&block.id) == self.selection.id())?;
        matches!(block.state, BlockState::Function { .. }).then(|| block.id.clone())
    }

    /// Turns the map with the pointer.
    fn take_drag(&mut self, map: &Response, inside: Rect) {
        if !map.dragged_by(PointerButton::Primary) {
            return;
        }
        map.request_focus();
        // egui waits a few points before it calls it a drag.
        let way = if map.drag_started() {
            map.total_drag_delta()
        } else {
            None
        };
        let way = way.unwrap_or(map.drag_delta());
        let [right, down] = [way.x, way.y].map(|way| view::DRAG * f64::from(way));
        self.turn(inside, right, down);
    }

    /// Zooms with the wheel, two fingers or a pinch around the pointer.
    ///
    /// It reads what came and not what egui makes of it, which spreads the wheel over some frames.
    fn take_wheel(&mut self, ui: &Ui, map: &Response, pane: Rect, inside: Rect) {
        let Some(at) = map.hover_pos().filter(|at| pane.contains(*at)) else {
            return;
        };
        for event in ui.input(|input| input.events.clone()) {
            let times = match event {
                Event::MouseWheel { unit, delta, .. } => {
                    let points = match unit {
                        MouseWheelUnit::Point => 1.0,
                        MouseWheelUnit::Line => view::LINE,
                        MouseWheelUnit::Page => pane.height(),
                    };
                    (delta.y * points / view::WHEEL).exp()
                }
                Event::Zoom(times) => times,
                _ => continue,
            };
            self.change(inside, |view, map, _| view.zoom_by(map, times, at));
        }
    }

    fn turn(&mut self, inside: Rect, right: f64, down: f64) {
        self.change(inside, |view, map, selected| {
            view.turn(map, right, down, selected)
        });
    }

    /// Zooms around the selected Block.
    fn zoom(&mut self, inside: Rect, times: f32) {
        self.change(inside, |view, map, selected| {
            view.zoom_around(map, times, selected)
        });
    }

    /// Selects the Block that was clicked.
    ///
    /// The first click of two can move the map, so the ones after it select nothing.
    fn take_clicks(&mut self, ui: &Ui, map: &Response, pane: Rect, did: &mut Did) {
        // egui calls Return and Space on what has the focus a click too, but not this.
        if !map.clicked_by(PointerButton::Primary) {
            return;
        }
        map.request_focus();
        let is_first = !map.double_clicked() && !map.triple_clicked();
        // In a slow frame both clicks can come at once.
        let releases = ui.input(|input| {
            let events = input.events.iter();
            let is_it = |event: &&Event| {
                matches!(
                    event,
                    Event::PointerButton {
                        button: PointerButton::Primary,
                        pressed: false,
                        ..
                    }
                )
            };
            events.filter(is_it).count()
        });
        if is_first || (map.double_clicked() && releases > 1) {
            // A click means what was there when it came.
            let at = map.interact_pointer_pos().filter(|at| pane.contains(*at));
            let seen = at.zip(self.camera.as_ref());
            let block = seen.and_then(|(at, camera)| Front::new(&self.scene, camera).block_at(at));
            self.is_block_clicked = block.is_some();
            if let Some(block) = block {
                self.selection.select(block);
                did.is_selected = true;
                did.clicked = Some(block.id.clone());
            }
        }
        did.is_activated |= self.is_block_clicked && map.double_clicked();
    }

    /// The Plate, the full name and the state of the selected Block, and the keys.
    fn write_below(&self, ui: &mut Ui, room: Rect, folded: &BTreeSet<BlockId>) {
        let mut blocks = self.scene.blocks.iter();
        let block = blocks.find(|block| Some(&block.id) == self.selection.id());
        let [plate, words] = block.map_or([String::new(), words::NOTHING.to_owned()], |block| {
            let words =
                words::name_and_state(block, self.step.has(block), is_folded(block, folded));
            [format!("{}: ", block.plate), words]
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
        let words = fitting(ui, &plate, &words, above.size());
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
/// the state of a Block and what tells two paths apart stand at the end. The Plate stays, because
/// nothing else says it on a map that is turned or seen from near.
fn fitting(ui: &Ui, plate: &str, words: &str, room: Vec2) -> Arc<Galley> {
    let lay_out = |words: String, size| {
        let font = look::code(size);
        let row = ui.fonts_mut(|fonts| fonts.row_height(&font));
        let mut job = LayoutJob::simple(words, font, look::ON_MAP, room.x);
        job.wrap.max_rows = (room.y / row) as usize;
        ui.painter().layout_job(job)
    };
    let mut whole = SIZES
        .map(|size| lay_out(format!("{plate}{words}"), size))
        .into_iter();
    if let Some(whole) = whole.find(|galley| !galley.elided) {
        return whole;
    }
    let cut = |start: usize| {
        let end = words.chars().skip(start);
        lay_out(format!("{plate}…{}", end.collect::<String>()), SIZES[2])
    };
    let starts: Vec<_> = (0..words.chars().count()).collect();
    cut(starts.partition_point(|start| cut(*start).elided))
}
