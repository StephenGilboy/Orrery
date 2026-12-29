//! What a press, a click and a key do (D-150).

use egui::accesskit::Action;
use egui::{
    Event, EventFilter, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2,
    Response, Ui, Vec2,
};
use service::api::queries::Side;
use service::world::BlockId;

use super::arrows::{self, Arrow};
use super::camera::{Camera, Pane, Point};
use super::following::Move;
use super::here::{Here, Way, around};
use super::parts::Spot;
use super::things::{self, On, Stands};
use super::{Pressed, Zoom, hand, outline};

/// A press so soon after a click and so near to it is part of a double click. These are egui's own
/// numbers, which it looks at only when the button comes up again. A press that goes farther than
/// that is a drag.
const AGAIN_WITHIN: f64 = 0.3;
const AGAIN_AS_NEAR: f32 = 6.0;

/// So many points is a line of the wheel, and so many are a factor of e.
const LINE: f32 = 50.0;
const WHEEL: f64 = 200.0;
/// How many times as large all gets with `+`.
const BY_KEY: f64 = 1.25;

/// What has to be kept from one frame to the next to know a double click.
#[derive(Debug, Default)]
pub(super) struct Clicks {
    /// When and where the last one was.
    last: Option<(f64, Pos2)>,
    /// Whether the last press of the first button was part of a double one.
    is_again: bool,
}

/// The button of the pointer, pressed on the map.
#[derive(Debug, Clone, Copy)]
pub(super) struct Held {
    /// Where it went down, and once it is a drag where that is by now.
    at: Pos2,
    is_drag: bool,
}

impl Zoom {
    /// Takes what was pressed since the last frame. It means what was on screen then.
    pub(super) fn take_input(&mut self, ui: &Ui, map: &Response, pane: Option<&Pane>) -> Pressed {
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
        // The button came up while the map wasn't shown.
        let is_up = |event: &Event| {
            matches!(event, Event::PointerButton { button, pressed, .. }
                if *button == PointerButton::Primary && !pressed)
        };
        if !ui.input(|input| input.pointer.primary_down()) && !events.iter().any(is_up) {
            self.held = None;
        }
        let is_over = map.hovered() || map.is_pointer_button_down_on();
        let pointer = ui.input(|input| input.pointer.latest_pos());
        for event in events {
            match event {
                Event::PointerButton {
                    pos,
                    button,
                    pressed: is_down,
                    ..
                } => {
                    let is_first = button == PointerButton::Primary;
                    if is_down && is_over {
                        if is_first {
                            self.clicks.is_again = self.is_again(now, pos);
                            self.held = Some(Held {
                                at: pos,
                                is_drag: false,
                            });
                        }
                        if !is_first || !self.clicks.is_again {
                            self.moving = None;
                        }
                    } else if !is_down && is_first {
                        self.held = None;
                        if map.clicked_by(PointerButton::Primary) {
                            self.clicks.last = Some((now, pos));
                            if !self.clicks.is_again {
                                map.request_focus();
                                self.clicked(pos, &mut pressed);
                            }
                        }
                    }
                }
                Event::PointerMoved(to) => self.dragged(to, pane),
                Event::MouseWheel {
                    unit,
                    delta,
                    source,
                    ..
                } if is_over => {
                    let points = match unit {
                        MouseWheelUnit::Point => 1.0,
                        MouseWheelUnit::Line => LINE,
                        MouseWheelUnit::Page => map.rect.height(),
                    };
                    self.rolled(delta * points, source, pointer, pane);
                }
                Event::Zoom(times) if is_over => self.zoomed(times.into(), pointer, pane),
                // A key that is still down went in, or pressed the button that gave the map the
                // focus.
                Event::Key {
                    key: Key::Enter,
                    repeat: true,
                    ..
                } => {}
                Event::Key {
                    key: Key::Space,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } if has_focus && !held(modifiers) => {
                    if !repeat && self.following.is_none() && self.only.is_none() {
                        pressed.switched.extend(self.function_named());
                    }
                }
                Event::Key {
                    key: key @ (Key::N | Key::P),
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } if has_focus && !held(modifiers) => {
                    if !repeat && self.following.is_some() {
                        let next = key == Key::N;
                        pressed
                            .moves
                            .push(if next { Move::Next } else { Move::Back });
                    }
                }
                // A held key only goes out as far as that floor.
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } if has_focus && !held(modifiers) && self.is_on_its_own_floor() => {
                    pressed.is_left |= !repeat;
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if has_focus && !held(modifiers) => self.typed(key, pane, &mut pressed),
                // What a reader presses gives the map the focus, so that Escape leads out again.
                Event::AccessKitActionRequest(asked) if asked.action == Action::Click => {
                    let mut items = self.items.iter();
                    let item = items.find(|(node, _)| *node == asked.target_node);
                    if let Some((_, spot)) = item.cloned() {
                        map.request_focus();
                        match spot {
                            Spot::Thing(id) => self.chosen(&id.into(), &mut pressed),
                            Spot::Part(on, number) => self.pressed(on, number, &mut pressed),
                        }
                    }
                }
                _ => {}
            }
        }
        pressed
    }

    /// Whether the map is under a button that has gone some way.
    pub(super) fn is_dragged(&self) -> bool {
        self.held.is_some_and(|held| held.is_drag)
    }

    /// What was to be clicked at this point when it was last drawn.
    pub(super) fn seen_at(&self, at: Pos2) -> Option<&Spot> {
        let mut seen = self.hits.iter().rev();
        let seen = seen.find(|hit| outline::holds(&hit.outline, at));
        seen.map(|hit| &hit.of)
    }

    /// Ends a move where it is and puts the camera there.
    fn by_hand(&mut self, pane: Option<&Pane>, to: impl FnOnce(&Self, &Pane) -> Camera) {
        self.moving = None;
        if let Some(pane) = pane {
            self.camera = to(self, pane);
        }
    }

    /// The pointer goes there, and what is on screen with it if it is held.
    fn dragged(&mut self, to: Pos2, pane: Option<&Pane>) {
        let Some(held) = &mut self.held else {
            return;
        };
        if !held.is_drag && held.at.distance(to) <= AGAIN_AS_NEAR {
            return;
        }
        let by = to - held.at;
        *held = Held {
            at: to,
            is_drag: true,
        };
        self.by_hand(pane, |zoom, pane| {
            hand::moved(zoom.seen(), &zoom.camera, pane, point(by))
        });
    }

    /// Two fingers move the map, and a wheel zooms.
    fn rolled(
        &mut self,
        by: Vec2,
        source: MouseWheelSource,
        pointer: Option<Pos2>,
        pane: Option<&Pane>,
    ) {
        // macOS sends momentum after the fingers are lifted, for a second or more.
        if source == MouseWheelSource::Momentum {
            if self.is_momentum_old {
                return;
            }
        } else {
            self.is_momentum_old = false;
        }
        if by == Vec2::ZERO {
            return;
        }
        // Also a wheel that is only turned sideways, which zooms nothing.
        self.moving = None;
        match source {
            MouseWheelSource::Trackpad | MouseWheelSource::Momentum => {
                self.by_hand(pane, |zoom, pane| {
                    hand::moved(zoom.seen(), &zoom.camera, pane, point(by))
                });
            }
            MouseWheelSource::Wheel | MouseWheelSource::Unknown => {
                self.zoomed((f64::from(by.y) / WHEEL).exp(), pointer, pane);
            }
        }
    }

    /// Everything gets as many times as large around the pointer.
    fn zoomed(&mut self, times: f64, pointer: Option<Pos2>, pane: Option<&Pane>) {
        if times == 1.0 || times.is_nan() {
            return;
        }
        self.by_hand(pane, |zoom, pane| {
            let around = pointer.map_or([0.0; 2], |at| point(at - pane.rect.center()));
            zoom.nearer(pane, times, around)
        });
    }

    /// And here around what is selected, or else the middle of the pane.
    fn zoomed_by_key(&mut self, times: f64, pane: Option<&Pane>) {
        self.by_hand(pane, |zoom, pane| {
            let middle = zoom.selected.as_ref().and_then(|spot| {
                let (on, part) = match spot {
                    Spot::Thing(id) => (id.clone().into(), None),
                    Spot::Part(on, number) => {
                        let inside = zoom.insides.get(&on.thing)?;
                        let floor = inside.floor(zoom.side, on.step.as_ref())?;
                        (on.clone(), Some(floor.parts.get(*number)?.place))
                    }
                };
                hand::middle_of(zoom.seen(), &zoom.camera, pane, &on, part)
            });
            zoom.nearer(pane, times, middle.unwrap_or_default())
        });
    }

    fn nearer(&self, pane: &Pane, times: f64, around: Point) -> Camera {
        let on = |here: &Here<'_>| self.places_on(here);
        hand::nearer(self.seen(), &self.camera, pane, on, times, around)
    }

    /// Selects the next thing or part that way on the floor you are on, or without one that is
    /// selected there the nearest one, and brings it into the pane.
    fn selects_next(&mut self, arrow: Arrow, pane: Option<&Pane>, pressed: &mut Pressed) {
        self.moving = None;
        let next = pane.and_then(|pane| {
            let way = Way::to(self.seen(), &self.camera, pane)?;
            let here = way.here(pane);
            let on = here.things();
            let from = match &self.selected {
                Some(Spot::Thing(id)) => on.iter().position(|it| it.thing().id == *id),
                Some(Spot::Part(floor, number)) => (here.on() == *floor).then_some(*number),
                None => None,
            };
            let places = self.places_on(&here);
            let next = match from {
                Some(from) => arrows::next(&places, *places.get(from)?, arrow),
                None => arrows::nearest(&places, here.lie.middle()),
            }?;
            let place = *places.get(next)?;
            let camera = hand::showing(self.seen(), &self.camera, pane, here.lie, place);
            let spot = match on.get(next) {
                Some(thing) => Spot::Thing(thing.thing().id.clone()),
                None => Spot::Part(here.on(), next),
            };
            Some((spot, camera))
        });
        if let Some((spot, camera)) = next {
            self.camera = camera;
            self.selected = Some(spot);
            pressed.selected = self.selected().cloned();
        }
    }

    fn is_again(&self, now: f64, at: Pos2) -> bool {
        self.clicks.last.is_some_and(|(then, there)| {
            now - then <= AGAIN_WITHIN && at.distance(there) <= AGAIN_AS_NEAR
        })
    }

    /// Goes into what is seen at this point. On the floor you are on it selects a part that has no
    /// floor in it, or nothing.
    fn clicked(&mut self, at: Pos2, pressed: &mut Pressed) {
        let seen = self.seen_at(at).cloned();
        let here = self.here();
        match seen {
            // The walk stays where it is.
            Some(Spot::Thing(id)) if self.is_followed(&id) && here == Some(id.clone().into()) => {}
            Some(Spot::Part(on, number)) => self.pressed(on, number, pressed),
            Some(Spot::Thing(id)) if here.as_ref() != Some(&id.clone().into()) => {
                self.chosen(&id.into(), pressed);
            }
            Some(Spot::Thing(_)) | None => self.selected = None,
        }
    }

    /// Goes into this part. One without a floor is selected if you are on the floor that it stands
    /// on, and else that is gone to. On the floor of the one you are in nothing is selected.
    fn pressed(&mut self, on: On, number: usize, pressed: &mut Pressed) {
        let here = self.here();
        match self.follows(&on, number) {
            Some(Move::Floor(step)) => {
                if here.as_ref().and_then(|here| here.step.as_ref()) != step.as_ref() {
                    let on = On {
                        thing: on.thing,
                        step,
                    };
                    self.go_to_as_pressed(&on, pressed);
                }
                return;
            }
            Some(its) => return pressed.moves.push(its),
            None => {}
        }
        match self.opens(&on, number) {
            Some(inside) if here.as_ref() == Some(&inside) => self.selected = None,
            Some(inside) => self.chosen(&inside, pressed),
            None if here.as_ref() == Some(&on) => self.selected = Some(Spot::Part(on, number)),
            None => self.chosen(&on, pressed),
        }
    }

    /// What you are in on the floor of this part, if it has one.
    fn opens(&self, on: &On, number: usize) -> Option<On> {
        let inside = self.insides.get(&on.thing)?;
        let floor = inside.floor(self.side, on.step.as_ref())?;
        floor.parts.get(number)?.opens.clone()
    }

    /// Goes to this thing, or to the System, and selects nothing.
    pub(super) fn chosen(&mut self, on: &On, pressed: &mut Pressed) {
        self.selected = None;
        self.go_to_as_pressed(on, pressed);
    }

    fn typed(&mut self, key: Key, pane: Option<&Pane>, pressed: &mut Pressed) {
        match key {
            Key::Enter => {
                if let Some(Spot::Part(on, number)) = &self.selected
                    && let Some(Move::Step(step)) = self.follows(on, *number)
                {
                    pressed.moves.push(Move::Into(step));
                    return;
                }
                let to = match &self.selected {
                    Some(Spot::Thing(id)) => Some(id.clone().into()),
                    Some(Spot::Part(on, number)) => self.opens(on, *number),
                    None => None,
                };
                if let Some(on) = to {
                    self.selected = None;
                    self.go_to_as_pressed(&on, pressed);
                    pressed.selected = None;
                } else {
                    self.moving = None;
                }
            }
            Key::Escape => {
                let Some(from) = self.going_or_here() else {
                    return;
                };
                let out = around(&self.world, &from);
                if out.is_some() {
                    self.selected = self.spot_of(&from);
                    pressed.selected = self.selected().cloned();
                }
                let out = out.unwrap_or_else(|| BlockId::system().into());
                self.go_to_as_pressed(&out, pressed);
            }
            Key::Num0 => match self.only.clone() {
                // The value that is followed stays at its stop (D-190).
                Some(only) if self.is_on_its_own_floor() => {
                    self.sets_off(&only.into());
                }
                only => {
                    let all = only.unwrap_or_else(BlockId::system);
                    self.go_to_as_pressed(&all.into(), pressed);
                }
            },
            Key::Plus | Key::Equals => self.zoomed_by_key(BY_KEY, pane),
            Key::Minus => self.zoomed_by_key(1.0 / BY_KEY, pane),
            Key::B => {
                self.moving = None;
                self.show_side(match self.side {
                    Side::Base => Side::Head,
                    Side::Head => Side::Base,
                });
            }
            Key::ArrowLeft => self.selects_next(Arrow::Left, pane, pressed),
            Key::ArrowRight => self.selects_next(Arrow::Right, pane, pressed),
            Key::ArrowUp => self.selects_next(Arrow::Back, pane, pressed),
            Key::ArrowDown => self.selects_next(Arrow::Front, pane, pressed),
            _ => {}
        }
    }

    /// What the words below the map are about, if it is a Function.
    fn function_named(&self) -> Option<BlockId> {
        let named = self.named()?;
        let stands = things::way_to(&self.world, &named)?.pop();
        stands
            .is_some_and(|it| matches!(it, Stands::Function(_)))
            .then_some(named)
    }

    fn go_to_as_pressed(&mut self, to: &On, pressed: &mut Pressed) {
        let from = self.going_or_here();
        let is_out = self.is_out(&to.thing);
        if self.sets_off(to) {
            // From step to step in one Function, what the diff shows is still what you are in.
            let is_in_it = from.is_some_and(|from| {
                from.thing == to.thing && (from.step.is_some() || to.step.is_some())
            });
            let is_told = !is_in_it && self.only.is_none();
            pressed.gone_into = is_told.then(|| to.thing.clone());
            pressed.is_out = is_out && is_told;
            if self.is_followed(&to.thing) {
                pressed.moves.push(Move::Floor(to.step.clone()));
            }
        }
    }

    /// Whether the map is of one Function, and you are on the floor of that or are going there.
    fn is_on_its_own_floor(&self) -> bool {
        let only = self.only.clone();
        only.is_some_and(|only| self.going_or_here() == Some(only.into()))
    }

    /// Whether you go out if you go there: to the System, to the thing you are in or are going to,
    /// or to one around it (D-158).
    fn is_out(&self, to: &BlockId) -> bool {
        let from = self.going_or_here();
        let way = from.and_then(|from| things::way_to(&self.world, &from.thing));
        let is_on_it = |way: Vec<_>| way.iter().any(|it: &Stands<'_>| it.thing().id == *to);
        *to == BlockId::system() || way.is_some_and(is_on_it)
    }

    /// What the map is on its way to, or else what you are in. A quick second Escape goes out of
    /// where the first one goes.
    pub(super) fn going_or_here(&self) -> Option<On> {
        let end = self.moving.as_ref();
        let end = end.map(|moving| moving.journey.end().on());
        end.or_else(|| self.here())
    }

    /// What you are on the floor of.
    fn here(&self) -> Option<On> {
        // How open a thing is doesn't depend on the pane.
        let pane = Pane::without_room(egui::Rect::ZERO);
        let way = Way::to(self.seen(), &self.camera, &pane)?;
        Some(way.here(&pane).on())
    }
}

/// Whether a key is held with which the others are egui's or the window's.
fn held(modifiers: Modifiers) -> bool {
    modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd
}

fn point(way: Vec2) -> Point {
    [way.x.into(), way.y.into()]
}
