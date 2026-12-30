//! What is drawn around the map, and what the mouse, the keys and a reader do there.

use std::sync::Arc;

use app::follow::below::{self, Below, Pressed};
use app::follow::inputs::{Inputs, Pick};
use app::look;
use egui::accesskit::{Live, Role, Toggled};
use egui::{Key, Modifiers, Rect, UiBuilder, Vec2, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use service::api::inside::SaidOfFunction;

use super::*;

/// The size that the window has for the map.
const SIZE: Vec2 = vec2(580.0, 600.0);

struct Shown {
    opened: Opened,
    side: Side,
    inputs: Inputs,
    picked: Option<Pick>,
    below: Below,
    /// How high the room for it is.
    high: f32,
    walk: Option<Walk>,
    said: Option<Arc<SaidOfFunction>>,
    /// How high the inputs are.
    above: f32,
    chosen: Vec<Pick>,
    pressed: Vec<Pressed>,
    /// How many presses of Escape were left for others.
    escapes: usize,
}

impl Shown {
    fn new(opened: &Opened, walk: Option<Walk>) -> Self {
        Self {
            opened: opened.clone(),
            side: Side::Head,
            inputs: Inputs::default(),
            picked: None,
            below: Below::default(),
            high: below::HEIGHT,
            walk,
            said: None,
            above: 0.0,
            chosen: vec![],
            pressed: vec![],
            escapes: 0,
        }
    }
}

/// The inputs at the top and the card at the bottom, with the room for the map between them.
fn show(ui: &mut egui::Ui, shown: &mut Shown) {
    let all = ui.ctx().content_rect();
    let list = &shown.opened.list();
    let high = shown
        .inputs
        .height(ui, list, shown.side, shown.picked, all.width());
    shown.above = high;
    let above = UiBuilder::new().max_rect(all.with_max_y(high));
    let mut above = ui.new_child(above.id_salt("above"));
    let chosen = shown
        .inputs
        .show(&mut above, list, shown.side, shown.picked);
    shown.chosen.extend(chosen);
    let is_left = ui.input(|input| input.key_pressed(Key::Escape));
    shown.escapes += usize::from(is_left);
    if let Some(walk) = &shown.walk {
        let below = UiBuilder::new().max_rect(all.with_min_y(all.max.y - shown.high));
        let mut below = ui.new_child(below.id_salt("below"));
        shown
            .pressed
            .extend(shown.below.show(&mut below, walk, shown.said.as_ref()));
    }
}

/// A button as a reader has it.
#[derive(Debug, Clone, PartialEq)]
struct Told {
    name: String,
    does: bool,
    is_on: bool,
    at: Rect,
}

struct Window {
    harness: Harness<'static, Shown>,
}

impl Window {
    fn new(opened: &Opened, walk: Option<Walk>, size: Vec2) -> Self {
        let mut harness = Harness::builder()
            .with_size(size)
            .with_context_setup(|context| context.set_fonts(look::fonts()))
            .allow_missing_glyphs()
            .build_ui_state(show, Shown::new(opened, walk));
        harness.run();
        Self { harness }
    }

    fn buttons(&self) -> Vec<Told> {
        let nodes = self.harness.root().children_recursive();
        let nodes = nodes.filter(|node| node.accesskit_node().role() == Role::Button);
        let told = nodes.map(|node| Told {
            name: node.accesskit_node().label().unwrap(),
            does: !node.accesskit_node().is_disabled(),
            is_on: node.accesskit_node().toggled() == Some(Toggled::True),
            at: node.rect(),
        });
        told.collect()
    }

    fn names(&self) -> Vec<String> {
        self.buttons().into_iter().map(|told| told.name).collect()
    }

    fn click(&mut self, name: &str) {
        let button = self.harness.get_by_role_and_label(Role::Button, name);
        button.click();
        self.harness.run();
    }

    fn press(&mut self, key: Key) {
        self.harness.key_press(key);
        self.harness.run();
    }

    /// A key that is pressed, held for a while and let go.
    fn hold(&mut self, key: Key) {
        let held = [true; 3].map(|repeat| (true, repeat));
        for (pressed, repeat) in [(true, false)]
            .into_iter()
            .chain(held)
            .chain([(false, false)])
        {
            self.harness.input_mut().events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat,
                modifiers: Modifiers::NONE,
            });
            self.harness.run();
        }
    }

    fn focus_on(&mut self, name: &str) {
        let button = self.harness.get_by_role_and_label(Role::Button, name);
        button.focus();
        self.harness.run();
    }

    /// Turns the wheel where the pointer is.
    fn wheel(&mut self, by: f32) {
        let events = &mut self.harness.input_mut().events;
        events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, by),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        });
        self.harness.run();
    }

    /// The name of what has the focus.
    fn focus(&self) -> Option<String> {
        let mut nodes = self.harness.root().children_recursive();
        let found = nodes.find(|node| node.accesskit_node().is_focused());
        found.and_then(|node| node.accesskit_node().label())
    }

    fn chosen(&mut self) -> Vec<Pick> {
        std::mem::take(&mut self.harness.state_mut().chosen)
    }

    fn pressed(&mut self) -> Vec<Pressed> {
        std::mem::take(&mut self.harness.state_mut().pressed)
    }

    /// What a reader hears of the card.
    fn heard(&self) -> String {
        let mut nodes = self.harness.root().children_recursive();
        let card = nodes.find(|node| node.accesskit_node().role() == Role::Label);
        let card = card.unwrap();
        assert_eq!(card.accesskit_node().live(), Live::Polite);
        assert!(!card.accesskit_node().is_disabled());
        card.value()
            .or_else(|| card.accesskit_node().label())
            .unwrap()
    }

    /// How many lines stand around what has the focus.
    fn rings(&self) -> usize {
        let shapes = self.harness.output().shapes.iter();
        let is_ring = |shape: &egui::Shape| match shape {
            egui::Shape::Rect(rect) => rect.stroke.width == 2.0,
            _ => false,
        };
        shapes.filter(|clipped| is_ring(&clipped.shape)).count()
    }

    /// Nothing is drawn where the map is.
    fn stays_in_its_place(&self) {
        let shown = self.harness.state();
        let size = self.harness.ctx.content_rect().size();
        for clipped in &self.harness.output().shapes {
            let at = clipped.clip_rect;
            let is_above = at.max.y <= shown.above + 0.1;
            let is_below = at.min.y >= size.y - shown.high - 0.1;
            // The harness has an empty one of its own.
            let is_empty = !clipped.shape.visual_bounding_rect().is_positive();
            assert!(
                is_above || is_below || is_empty,
                "{at}: {:?}",
                clipped.shape
            );
        }
    }

    /// Each text that is drawn.
    fn texts(&self) -> Vec<(String, Rect)> {
        let shapes = self.harness.output().shapes.iter();
        let texts = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                let at = text.galley.rect.translate(text.pos.to_vec2());
                let rows = text.galley.rows.iter().map(|row| row.text());
                Some((rows.collect::<Vec<_>>().join("\n"), at))
            }
            _ => None,
        });
        texts.collect()
    }
}

fn publishing() -> Opened {
    Opened::new(function(PUBLISHING.0, PUBLISHING.1))
}

/// A Function that takes so many, with one step.
fn takes(count: usize) -> Opened {
    let takes = (1..=count).map(|number| format!("in{number}: T{number}"));
    let takes = takes.collect::<Vec<_>>().join(", ");
    Opened::new(function(&takes, "\n1 cube(r) f <- in1\n"))
}

#[path = "drawn/below.rs"]
mod around;
#[path = "drawn/code.rs"]
mod code;
#[path = "drawn/inputs.rs"]
mod inputs;
#[path = "drawn/route.rs"]
mod route;
#[path = "drawn/said.rs"]
mod said;
#[path = "drawn/stored.rs"]
mod stored;
