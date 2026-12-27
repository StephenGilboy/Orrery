//! What a press, a click and a key do (D-150).

use egui::{
    Event, EventFilter, Key, Modifiers, MouseWheelSource, PointerButton, Pos2, Response, Ui,
};
use service::world::BlockId;

use super::camera::Pane;
use super::here::{Way, around};
use super::{Pressed, Zoom, outline};

/// A press so soon after a click and so near to it is part of a double click. These are egui's own
/// numbers, which it looks at only when the button comes up again. A press that goes farther than
/// that is a drag.
const AGAIN_WITHIN: f64 = 0.3;
const AGAIN_AS_NEAR: f32 = 6.0;

/// What has to be kept from one frame to the next to know a double click.
#[derive(Debug, Default)]
pub(super) struct Clicks {
    /// When and where the last one was.
    last: Option<(f64, Pos2)>,
    /// Whether the last press was part of a double one.
    is_again: bool,
    /// Where the button went down on the map, while it is held and until it is dragged.
    pressed: Option<Pos2>,
}

impl Zoom {
    /// Takes what was pressed since the last frame. It means what was on screen then.
    pub(super) fn take_input(&mut self, ui: &Ui, map: &Response) -> Pressed {
        let mut pressed = Pressed::default();
        let (events, now) = ui.input(|input| (input.events.clone(), input.time));
        let has_focus = map.has_focus();
        if has_focus {
            let filter = EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
                ..EventFilter::default()
            };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(map.id, filter));
        }
        let is_over = map.hovered() || map.is_pointer_button_down_on();
        for event in events {
            match event {
                Event::PointerButton {
                    pos,
                    button,
                    pressed: is_down,
                    ..
                } => {
                    let is_first = button == PointerButton::Primary;
                    self.clicks.pressed = None;
                    if is_down && is_over {
                        self.clicks.is_again = self.is_again(now, pos);
                        if !self.clicks.is_again {
                            self.moving = None;
                        }
                        self.clicks.pressed = Some(pos);
                    } else if !is_down && is_first && map.clicked_by(PointerButton::Primary) {
                        self.clicks.last = Some((now, pos));
                        if !self.clicks.is_again {
                            map.request_focus();
                            self.clicked(pos, &mut pressed);
                        }
                    }
                }
                Event::PointerMoved(to) => {
                    let is_far = |from: &mut Pos2| from.distance(to) > AGAIN_AS_NEAR;
                    if self.clicks.pressed.take_if(is_far).is_some() {
                        self.moving = None;
                    }
                }
                Event::MouseWheel { delta, source, .. } if is_over && delta != egui::Vec2::ZERO => {
                    // macOS sends this after the fingers are lifted, for a second or more.
                    if source != MouseWheelSource::Momentum {
                        self.moving = None;
                    }
                }
                Event::Zoom(times) if is_over && times != 1.0 => self.moving = None,
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if has_focus && !held(modifiers) => self.typed(key, &mut pressed),
                _ => {}
            }
        }
        pressed
    }

    fn is_again(&self, now: f64, at: Pos2) -> bool {
        self.clicks.last.is_some_and(|(then, there)| {
            now - then <= AGAIN_WITHIN && at.distance(there) <= AGAIN_AS_NEAR
        })
    }

    /// Goes into what is seen at this point, or selects nothing on the floor you are on.
    fn clicked(&mut self, at: Pos2, pressed: &mut Pressed) {
        let mut seen = self.hits.iter().rev();
        let seen = seen.find(|hit| outline::holds(&hit.outline, at));
        let seen = seen.map(|hit| hit.of.clone());
        self.selected = None;
        if let Some(id) = seen.filter(|id| Some(id) != self.here().as_ref()) {
            self.go_to_as_pressed(&id, pressed);
        }
    }

    fn typed(&mut self, key: Key, pressed: &mut Pressed) {
        match key {
            Key::Enter => {
                self.moving = None;
                if let Some(id) = self.selected.take() {
                    self.go_to_as_pressed(&id, pressed);
                    pressed.selected = None;
                }
            }
            Key::Escape => {
                // During a move it counts from its end, or a quick second one would be lost.
                let end = self.moving.take().map(|it| it.journey.end().on.clone());
                let Some(from) = end.or_else(|| self.here()) else {
                    return;
                };
                let out = around(&self.world, &from);
                if out.is_some() {
                    self.selected = Some(from.clone());
                    pressed.selected = Some(from);
                }
                self.go_to_as_pressed(&out.unwrap_or_else(BlockId::system), pressed);
            }
            _ => {}
        }
    }

    fn go_to_as_pressed(&mut self, id: &BlockId, pressed: &mut Pressed) {
        if self.sets_off(id) {
            pressed.gone_into = Some(id.clone());
        }
    }

    /// The thing on whose floor you are, or the System.
    fn here(&self) -> Option<BlockId> {
        // How open a thing is doesn't depend on the pane.
        let pane = Pane::without_room(egui::Rect::ZERO);
        let way = Way::to(&self.world, &self.camera, &pane)?;
        Some(way.here(&self.world, &pane).id())
    }
}

/// Whether a key is held with which the others are egui's or the window's.
fn held(modifiers: Modifiers) -> bool {
    modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd
}
