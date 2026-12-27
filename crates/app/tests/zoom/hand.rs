//! A hand on the map: what egui is given frame by frame, and what comes of it.

use std::collections::BTreeSet;
use std::time::Duration;

use app::look;
use app::zoom::{Pressed, Zoom};
use egui::accesskit::TreeUpdate;
use egui::{
    Context, Event, FullOutput, Id, Key, Modifiers, MouseWheelSource, MouseWheelUnit,
    PointerButton, Pos2, RawInput, Rect, Shape, TouchPhase, Vec2, ViewportId,
};

/// So long is a frame.
pub const FRAME: f64 = 1.0 / 60.0;

/// And so wide is what stands beside the map.
const MORE: f32 = 30.0;

pub struct Hand {
    pub zoom: Zoom,
    pub pane: Vec2,
    /// Whether a row stands above the map and a column to its left, with a button in each.
    pub has_more: bool,
    /// Whether the way there stands above it.
    pub has_way: bool,
    pub time: f64,
    context: Context,
    output: Output,
}

/// What came of the last frame.
#[derive(Default)]
struct Output {
    pressed: Pressed,
    shapes: Vec<Shape>,
    tree: Option<TreeUpdate>,
    asks_again: bool,
}

impl Hand {
    /// The map in a pane of this size, after a frame in which nothing is pressed.
    pub fn on(zoom: Zoom, pane: Vec2) -> Self {
        let context = Context::default();
        context.set_fonts(look::fonts());
        context.enable_accesskit();
        let mut hand = Self {
            zoom,
            pane,
            has_more: false,
            has_way: false,
            time: 10.0,
            context,
            output: Output::default(),
        };
        hand.waits();
        hand
    }

    /// One frame with all of these.
    pub fn frame(&mut self, events: Vec<Event>) -> Pressed {
        self.time += FRAME;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.pane)),
            time: Some(self.time),
            events,
            focused: true,
            ..RawInput::default()
        };
        let (zoom, has_more, has_way) = (&mut self.zoom, self.has_more, self.has_way);
        let mut pressed = Pressed::default();
        let mut output = self.context.run_ui(input, |ui| {
            if !has_more {
                let on_way = if has_way {
                    zoom.show_way(ui)
                } else {
                    Pressed::default()
                };
                pressed = zoom.show(ui, &BTreeSet::new());
                if on_way != Pressed::default() {
                    pressed = on_way;
                }
                return;
            }
            let row = Vec2::new(ui.available_width(), MORE);
            ui.allocate_ui(row, |ui| ui.button("Above"));
            ui.horizontal_top(|ui| {
                let column = Vec2::new(MORE, ui.available_height());
                ui.allocate_ui(column, |ui| ui.button("Left"));
                pressed = zoom.show(ui, &BTreeSet::new());
            });
        });
        self.output = Output {
            pressed: pressed.clone(),
            asks_again: asks_again(&output),
            shapes: std::mem::take(&mut output.shapes)
                .into_iter()
                .map(|it| it.shape)
                .collect(),
            tree: output.platform_output.accesskit_update.take(),
        };
        output.drop_without_applying_deltas();
        pressed
    }

    /// One frame in which the window shows something else.
    pub fn frame_without_the_map(&mut self, events: Vec<Event>) {
        self.time += FRAME;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.pane)),
            time: Some(self.time),
            events,
            focused: true,
            ..RawInput::default()
        };
        let output = self.context.run_ui(input, |_| {});
        output.drop_without_applying_deltas();
    }

    pub fn waits(&mut self) {
        self.frame(vec![]);
    }

    /// Frames until nothing moves, and how long that took.
    pub fn arrives(&mut self) -> f64 {
        let start = self.time;
        loop {
            let before = self.zoom.camera().clone();
            self.waits();
            if *self.zoom.camera() == before && !self.zoom.is_moving() {
                return self.time - FRAME - start;
            }
            assert!(self.time - start < 5.0, "it never arrives");
        }
    }

    pub fn presses(&mut self, at: Pos2) -> Pressed {
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![button(at, true)])
    }

    pub fn lets_go(&mut self, at: Pos2) -> Pressed {
        self.frame(vec![Event::PointerMoved(at), button(at, false)])
    }

    /// Down and up at one place, in two frames.
    pub fn clicks(&mut self, at: Pos2) -> Pressed {
        self.presses(at);
        self.lets_go(at)
    }

    /// A click for the focus. A key counts from the frame after the next one on, because egui asks
    /// only then which keys it is to leave alone.
    pub fn clicks_for_focus(&mut self, at: Pos2) {
        self.clicks(at);
        self.waits();
    }

    /// The key goes down and up, or egui would take the next time for one that repeats.
    pub fn types(&mut self, key: Key) -> Pressed {
        let up = Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![pressed(key), up])
    }

    /// A click long after the last one.
    pub fn clicks_alone(&mut self, at: Pos2) -> Pressed {
        self.time += 1.0;
        self.clicks(at)
    }

    /// Whether the next frame was asked for at once.
    pub fn asks_again(&self) -> bool {
        self.output.asks_again
    }

    pub fn shapes(&self) -> &[Shape] {
        &self.output.shapes
    }

    pub fn tree(&self) -> &TreeUpdate {
        self.output.tree.as_ref().unwrap()
    }

    pub fn last(&self) -> &Pressed {
        &self.output.pressed
    }

    pub fn focus(&self) -> Option<Id> {
        self.context.memory(|memory| memory.focused())
    }
}

fn asks_again(output: &FullOutput) -> bool {
    output.viewport_output[&ViewportId::ROOT].repaint_delay == Duration::ZERO
}

pub fn button(at: Pos2, is_down: bool) -> Event {
    button_of(PointerButton::Primary, at, is_down)
}

pub fn button_of(button: PointerButton, at: Pos2, is_down: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button,
        pressed: is_down,
        modifiers: Modifiers::NONE,
    }
}

pub fn pressed(key: Key) -> Event {
    pressed_with(key, Modifiers::NONE)
}

pub fn pressed_with(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

pub fn wheel(source: MouseWheelSource, delta: Vec2) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase: TouchPhase::Move,
        source,
        modifiers: Modifiers::NONE,
    }
}
