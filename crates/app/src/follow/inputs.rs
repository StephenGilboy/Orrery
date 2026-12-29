//! What goes into a Function, above its map, for one of them to be followed (D-184).

use std::sync::Arc;

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{
    Color32, Frame, Galley, Id, Key, Margin, Modifiers, Popup, PopupCloseBehavior, Rect, Response,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2,
    style::ScrollAnimation, vec2,
};
use service::api::inside::{ComparedInside, ListedInput};
use service::api::queries::Side;

use super::add_code;
use crate::look;
use crate::panels::draw::{self, Look, SMALL};
use crate::panels::letters::{Letters, told};
use crate::panels::words::grouped;

/// How many inputs the list has at most, as the map does (D-174).
const MOST: usize = 500;
/// How many rows the buttons have, if the pane is wide enough for the last two of them.
const ROWS: usize = 2;
/// How high the list of the others is at most.
const LIST: f32 = 260.0;

/// What is free around the rows, and between two buttons.
const AROUND: Vec2 = vec2(14.0, 8.0);
const GAP: Vec2 = vec2(6.0, 6.0);
/// What is free between the letters of a button and its edge.
const INSIDE: f32 = 8.0;

const SIZE: f32 = 13.0;
/// The colour of what goes in on the map (D-174), here as a line, and lighter and darker.
const EDGE: Color32 = Color32::from_rgb(0x9B, 0x82, 0xDC);
const FILL: Color32 = Color32::from_rgb(0xEE, 0xE9, 0xFB);
const PICKED: Color32 = Color32::from_rgb(0x4B, 0x35, 0x96);
const TYPE_IN_PICKED: Color32 = Color32::from_rgb(0xDD, 0xD3, 0xF7);

/// What is followed, or is to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// The value of this input.
    Value(ListedInput),
    /// No value: every step is a stop.
    EveryStep,
}

impl Pick {
    /// What a walk begins with for it.
    pub fn value(self) -> Option<ListedInput> {
        match self {
            Self::Value(input) => Some(input),
            Self::EveryStep => None,
        }
    }
}

/// The buttons, and whether the list of the others is open.
pub struct Inputs {
    names: Letters,
    is_open: bool,
}

impl Default for Inputs {
    fn default() -> Self {
        Self {
            names: Letters::new(look::code(SIZE)),
            is_open: false,
        }
    }
}

/// One of the inputs with its place in the list.
struct One {
    pick: Pick,
    /// Its name, and its Type if it is written.
    text: [String; 2],
    galley: Arc<Galley>,
    width: f32,
}

/// Where the buttons stand.
struct Laid {
    shown: Vec<(One, Rect)>,
    more: Option<Rect>,
    every_step: Rect,
    height: f32,
}

impl Inputs {
    /// How high they are at this width. Nothing if the Function has no step.
    pub fn height(
        &mut self,
        ui: &Ui,
        list: &ComparedInside,
        side: Side,
        picked: Option<Pick>,
        width: f32,
    ) -> f32 {
        if list.steps.is_empty() {
            return 0.0;
        }
        let room = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, f32::INFINITY));
        self.laid(ui, list, side, picked, room).height
    }

    /// Draws them in all the room there is. Returns the one that was pressed, which is the picked
    /// one if it is to be followed no longer.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        list: &ComparedInside,
        side: Side,
        picked: Option<Pick>,
    ) -> Option<Pick> {
        if list.steps.is_empty() {
            return None;
        }
        let all = ui.max_rect();
        ui.set_clip_rect(all.intersect(ui.clip_rect()));
        ui.painter().rect_filled(all, 0, look::PANE);
        let laid = self.laid(ui, list, side, picked, all);
        let title = ui.painter().layout_job(title());
        let at = all.min + AROUND + vec2(0.0, (SMALL - title.size().y) / 2.0);
        ui.painter().galley(at, title, look::TEXT);
        let mut pressed = None;
        let shown: Vec<_> = laid.shown.iter().map(|(one, _)| one.pick).collect();
        for (one, place) in laid.shown {
            let id = ui.scope_id().with(("input", one.pick.value()));
            let button = chip(ui, &one, place, id, picked);
            pressed = pressed.or(draw::is_pressed(ui, &button).then_some(one.pick));
        }
        // Once it is let go it is behind that button again, and so is the focus.
        let goes_back = pressed.is_some() && pressed == picked && {
            let without = self.laid(ui, list, side, None, all).shown;
            !without.iter().any(|(one, _)| Some(one.pick) == picked)
        };
        if let Some(place) = laid.more {
            pressed = pressed.or(self.more(ui, list, side, (&shown, goes_back), place));
        } else {
            self.is_open = false;
        }
        let is_picked = picked == Some(Pick::EveryStep);
        let look = if is_picked { Look::On } else { Look::Other };
        let mut at = ui.new_child(place_of("every step", laid.every_step));
        let button = draw::small_button(&mut at, EVERY_STEP, look);
        told_as(&button, EVERY_STEP, is_picked);
        let every = draw::is_pressed(ui, &button).then_some(Pick::EveryStep);
        pressed.or(every)
    }

    /// The button for those that have no room, and their list if it is open.
    fn more(
        &mut self,
        ui: &mut Ui,
        list: &ComparedInside,
        side: Side,
        (shown, has_focus): (&[Pick], bool),
        place: Rect,
    ) -> Option<Pick> {
        let mut at = ui.new_child(place_of("more", place));
        let name = more(list.takes.len() - shown.len());
        let button = draw::small_button(&mut at, &name, Look::Other);
        if has_focus {
            button.request_focus();
        }
        if draw::is_pressed(ui, &button) {
            self.is_open = !self.is_open;
        }
        let was_open = self.is_open;
        let mut pressed = None;
        let mut is_open = self.is_open;
        let width = ui.max_rect().width() - 2.0 * AROUND.x - 2.0 * GAP.x;
        let frame = Frame::new()
            .fill(look::PANE)
            .stroke(Stroke::new(1.0, look::SECONDARY_TEXT))
            .corner_radius(draw::ROUND)
            .inner_margin(Margin::symmetric(GAP.x as i8, GAP.y as i8));
        Popup::from_response(&button)
            .open_bool(&mut is_open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .frame(frame)
            .show(|ui| {
                draw::set_up(ui);
                ui.spacing_mut().item_spacing = GAP;
                ScrollArea::vertical().max_height(LIST).show(ui, |ui| {
                    let others = numbers(list).take(MOST).map(Pick::Value);
                    for pick in others.filter(|pick| !shown.contains(pick)) {
                        let Some(one) = self.one(ui, list, side, pick, None, width) else {
                            continue;
                        };
                        let (id, place) = ui.allocate_space(vec2(one.width, SMALL));
                        let button = chip(ui, &one, place, id, None);
                        if button.gained_focus() {
                            // At once (D-54).
                            button.scroll_to_me_animation(None, ScrollAnimation::none());
                        }
                        pressed = pressed.or(draw::is_pressed(ui, &button).then_some(pick));
                    }
                    let left_out = list.takes.len().saturating_sub(MOST);
                    if left_out > 0 {
                        let words = format!("{} more aren't shown", grouped(left_out));
                        let job = draw::plain(&words, look::text(SIZE), look::SECONDARY_TEXT);
                        draw::write(ui, job, &words);
                    }
                });
            });
        self.is_open = is_open && pressed.is_none();
        // The map goes out of a floor with the same key, but not while a list is open.
        let is_escaped =
            was_open && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        if was_open && !self.is_open && (pressed.is_some() || is_escaped) {
            button.request_focus();
        }
        pressed
    }

    /// Where each stands: as many inputs as there is room for with the last two buttons.
    fn laid(
        &mut self,
        ui: &Ui,
        list: &ComparedInside,
        side: Side,
        picked: Option<Pick>,
        room: Rect,
    ) -> Laid {
        let row = room.shrink2(AROUND);
        let title = ui.painter().layout_job(title()).size().x + GAP.x;
        let every = draw::small_width(ui, EVERY_STEP);
        // A long name leaves room for others.
        let most = ((row.width() - GAP.x) / 2.0).max(every);
        let all = list.takes.len();
        let mut inputs = vec![];
        for number in numbers(list) {
            let widths = inputs.iter().map(|one: &One| one.width);
            if flow(row, title, widths)
                .last()
                .is_some_and(|it| it.1 >= ROWS)
            {
                break;
            }
            inputs.extend(self.one(ui, list, side, Pick::Value(number), picked, most));
        }
        // The picked one stands last among them if it has no room in its own place (D-190).
        let mut behind = picked.and_then(|pick| self.one(ui, list, side, pick, picked, most));
        loop {
            let is_in = |one: &One| inputs.iter().any(|it| it.pick == one.pick);
            let last = behind.as_ref().filter(|one| !is_in(one));
            let others = all - inputs.len() - usize::from(last.is_some());
            let more = (others > 0).then(|| draw::small_width(ui, &more(others)));
            let ends = more.into_iter().chain([every]);
            let widths = inputs.iter().chain(last).map(|one| one.width).chain(ends);
            let mut places = flow(row, title, widths);
            let rows = places.last().map_or(0, |it| it.1) + 1;
            if rows > ROWS && inputs.pop().is_some() {
                continue;
            }
            if last.is_some() {
                inputs.extend(behind.take());
            }
            let every_step = places.pop().map_or(Rect::NOTHING, |it| it.0);
            let more = more.and_then(|_| places.pop()).map(|it| it.0);
            let height = rows as f32 * (SMALL + GAP.y) - GAP.y + 2.0 * AROUND.y;
            let shown = inputs.into_iter().zip(places.into_iter().map(|it| it.0));
            return Laid {
                shown: shown.collect(),
                more,
                every_step,
                height,
            };
        }
    }

    /// One input with its letters, no wider than this.
    fn one(
        &mut self,
        ui: &Ui,
        list: &ComparedInside,
        side: Side,
        pick: Pick,
        picked: Option<Pick>,
        width: f32,
    ) -> Option<One> {
        let text = text_of(list, side, pick)?;
        let colors = if picked == Some(pick) {
            [look::PANE, TYPE_IN_PICKED]
        } else {
            [look::TEXT, look::SECONDARY_TEXT]
        };
        let mut job = LayoutJob::default();
        add_code(ui, &mut self.names, &mut job, &text[0], colors[0]);
        if !text[1].is_empty() {
            add_code(ui, &mut self.names, &mut job, " ", colors[1]);
            add_code(ui, &mut self.names, &mut job, &text[1], colors[1]);
        }
        let galley = ui
            .painter()
            .layout_job(draw::fit(job, width - 2.0 * INSIDE, 1));
        let width = galley.size().x + 2.0 * INSIDE;
        Some(One {
            pick,
            text,
            galley,
            width,
        })
    }
}

const EVERY_STEP: &str = "Every step";

fn more(others: usize) -> String {
    format!("{} more", grouped(others))
}

fn title() -> LayoutJob {
    draw::plain("What goes in", look::semibold(SIZE), look::TEXT)
}

fn place_of(name: &str, place: Rect) -> UiBuilder {
    UiBuilder::new().id_salt(name).max_rect(place)
}

/// The number of each input.
fn numbers(list: &ComparedInside) -> impl Iterator<Item = ListedInput> {
    (1..=list.takes.len()).filter_map(|number| ListedInput::new(u32::try_from(number).ok()?))
}

/// The name and the Type of an input in this version, or in the other if this one lacks it.
fn text_of(list: &ComparedInside, side: Side, pick: Pick) -> Option<[String; 2]> {
    let sides = list.takes.get(pick.value()?.get() as usize - 1)?.sides();
    let input = sides.on(side).or(sides.base()).or(sides.head())?;
    let written = input.written_type.as_ref();
    let written = written.map(|it| it.shown().into_owned());
    Some([input.name.shown().into_owned(), written.unwrap_or_default()])
}

/// Where things so wide stand, one after the other, and in which row. The first row begins this
/// much further in.
fn flow(room: Rect, first: f32, widths: impl Iterator<Item = f32>) -> Vec<(Rect, usize)> {
    let (mut left, mut row) = (first, 0);
    let places = widths.map(|width| {
        if left > 0.0 && left + width > room.width() {
            (left, row) = (0.0, row + 1);
        }
        let at = pos2(left, row as f32 * (SMALL + GAP.y)) + room.min.to_vec2();
        left += width + GAP.x;
        (Rect::from_min_size(at, vec2(width, SMALL)), row)
    });
    places.collect()
}

/// Draws one as a button.
fn chip(ui: &Ui, one: &One, place: Rect, id: Id, picked: Option<Pick>) -> Response {
    let button = ui.interact(place, id, Sense::click());
    if ui.is_rect_visible(place) {
        draw_chip(ui, one, place, picked == Some(one.pick));
    }
    let [name, written] = &one.text;
    told_as(
        &button,
        told(&format!("{name} {written}")).trim_end(),
        picked == Some(one.pick),
    );
    if button.clicked() {
        button.request_focus();
    }
    draw::focus_ring(ui, &button);
    button
}

/// Draws what it looks like.
fn draw_chip(ui: &Ui, one: &One, place: Rect, is_picked: bool) {
    let (fill, edge) = if is_picked {
        (PICKED, PICKED)
    } else {
        (FILL, EDGE)
    };
    let painter = ui.painter();
    painter.rect(
        place,
        draw::ROUND,
        fill,
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );
    let at = place.left_center() + vec2(INSIDE, -one.galley.size().y / 2.0);
    painter.galley(at, Arc::clone(&one.galley), look::TEXT);
}

/// Says a button to a reader, and whether it is on.
fn told_as(button: &Response, name: &str, is_on: bool) {
    button.widget_info(|| WidgetInfo::selected(Role::Button, true, is_on, name));
}
