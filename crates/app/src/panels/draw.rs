//! The few things that both panes are drawn with.

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{
    Color32, CornerRadius, Event, FontId, Key, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, Visuals, WidgetInfo, vec2,
};

use super::letters::told_start;
use crate::look::{
    self,
    pictures::{self, Picture},
};

/// How round the corners of buttons and tiles are.
pub(crate) const ROUND: u8 = 4;

/// The scroll bars are those for a light pane whatever theme the window has, and nothing shades
/// what goes on below an edge.
pub(crate) fn set_up(ui: &mut Ui) {
    *ui.visuals_mut() = Visuals::light();
    ui.spacing_mut().scroll.fade.strength = 0.0;
}

/// A text of our own words.
pub(crate) fn plain(text: &str, font: FontId, color: Color32) -> LayoutJob {
    LayoutJob::simple(text.to_owned(), font, color, f32::INFINITY)
}

/// The text on at most so many rows. What doesn't fit is cut, with `…` at the end.
pub(crate) fn fit(mut job: LayoutJob, width: f32, rows: usize) -> LayoutJob {
    job.wrap.max_width = width;
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = rows == 1;
    job
}

/// Writes the text below what is there, and says this in the accessibility tree.
pub(crate) fn write(ui: &mut Ui, job: LayoutJob, told: &str) -> Response {
    let galley = ui.painter().layout_job(job);
    let (room, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(room.min, galley, look::TEXT);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, told));
    response
}

/// Around whatever has the focus.
pub(crate) fn focus_ring(ui: &Ui, response: &Response) {
    focus_ring_at(ui, response, response.rect.expand(1.0));
}

/// The same with another place for the line, whose inner side this is.
pub(crate) fn focus_ring_at(ui: &Ui, response: &Response, around: Rect) {
    if response.has_focus() {
        let line = Stroke::new(2.0, look::TEXT);
        ui.painter()
            .rect_stroke(around, ROUND, line, StrokeKind::Outside);
    }
}

/// How a button looks, and whether it does something now.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    Main,
    Other,
    /// What it stands for is shown now.
    On,
    /// It does nothing, but keeps the focus if it has it.
    Dim,
}

/// The height of a small button.
pub(crate) const SMALL: f32 = 24.0;
/// The height of the letters of a small button, and what is free beside them.
const IN_SMALL: (f32, f32) = (13.0, 20.0);

/// What is free beside the letters of a button, on both sides together.
pub(super) const BESIDE: f32 = 28.0;

/// A button with this name, which can show other words. A press while it is dim is none.
pub(crate) fn button(ui: &mut Ui, name: &str, shown: &str, look: Look) -> Response {
    button_beside(ui, name, shown, look, BESIDE)
}

/// The same as wide as there is room.
pub(super) fn wide_button(ui: &mut Ui, name: &str, look: Look) -> Response {
    let width = ui.available_width();
    let text = |color| fit(plain(name, look::text(14.0), color), width, 1);
    button_with(ui, name, text, look, |text| vec2(width, text.y + 20.0))
}

/// The same with so much free beside its letters.
pub(super) fn button_beside(
    ui: &mut Ui,
    name: &str,
    shown: &str,
    look: Look,
    beside: f32,
) -> Response {
    let text = |color| plain(shown, look::text(14.0), color);
    button_with(ui, name, text, look, |text| text + vec2(beside, 20.0))
}

/// How wide the letters of a button are.
pub(super) fn button_letters(ui: &Ui, shown: &str) -> f32 {
    let text = plain(shown, look::text(14.0), look::TEXT);
    ui.painter().layout_job(text).size().x
}

/// A button that is no higher than a row of text needs.
pub(crate) fn small_button(ui: &mut Ui, name: &str, look: Look) -> Response {
    let text = |color| plain(name, look::text(IN_SMALL.0), color);
    button_with(ui, name, text, look, |text| {
        vec2(text.x + IN_SMALL.1, SMALL)
    })
}

/// Draws the same for what is at a place of its own, with words of its own for a screen reader.
pub(crate) fn small_button_at(ui: &Ui, it: &Response, (shown, told): (&str, &str), look: Look) {
    let text = |color| plain(shown, look::text(IN_SMALL.0), color);
    draw_button(ui, it, told, text, look);
}

/// How wide a small button with this name is.
pub(crate) fn small_width(ui: &Ui, name: &str) -> f32 {
    let text = plain(name, look::text(IN_SMALL.0), look::TEXT);
    ui.painter().layout_job(text).size().x + IN_SMALL.1
}

/// Draws a button in a row, which opens the map of the Function that the row stands for (D-199). Its
/// place is as wide as [`map_button_width`] says.
pub(crate) fn map_button(ui: &Ui, it: Response, name: &str, is_short: bool) -> Response {
    let told = format!("Open the map of {}", told_start(name));
    let shown = map_words(is_short);
    // A diff can have thousands, and one out of view is there for the keys and a reader alone.
    if !ui.is_rect_visible(it.rect) {
        it.widget_info(|| WidgetInfo::labeled(Role::Button, true, &told));
        return it;
    }
    small_button_at(ui, &it, (shown, &told), Look::Other);
    it.on_hover_text_at_pointer("Open its map (M)")
}

/// How wide that is.
pub(crate) fn map_button_width(ui: &Ui, is_short: bool) -> f32 {
    small_width(ui, map_words(is_short))
}

fn map_words(is_short: bool) -> &'static str {
    if is_short { "Map" } else { "Open its map" }
}

/// Whether this key was pressed just now, by itself. One that is held down is pressed once.
pub(crate) fn is_typed(ui: &Ui, wanted: Key) -> bool {
    let is_it = |event: &Event| {
        matches!(event, Event::Key { key, pressed: true, repeat: false, modifiers, .. }
            if *key == wanted && !modifiers.any())
    };
    ui.input(|input| input.events.iter().any(is_it))
}

/// How far a name starts to the right of where its picture does.
pub(crate) const BESIDE_PICTURE: f32 = pictures::SIZE + 5.0;

/// The picture of a File or a Function with its first corner here.
pub(crate) fn picture(ui: &Ui, picture: Picture, at: Pos2) {
    let [right, down] = [vec2(pictures::SIZE, 0.0), vec2(0.0, pictures::SIZE)];
    ui.painter().extend(picture.shapes(at, right, down));
}

/// How wide an arrow is.
pub(crate) const ARROW: f32 = 8.0;

/// The arrow before what folds, with its middle here. It points down while that is open.
pub(crate) fn arrow(ui: &Ui, middle: Pos2, is_open: bool) {
    let arrow = if is_open {
        [vec2(-4.0, -3.0), vec2(4.0, -3.0), vec2(0.0, 4.0)]
    } else {
        [vec2(-3.0, -4.0), vec2(4.0, 0.0), vec2(-3.0, 4.0)]
    };
    let arrow = arrow.map(|at| middle + at).to_vec();
    let arrow = Shape::convex_polygon(arrow, look::SECONDARY_TEXT, Stroke::NONE);
    ui.painter().add(arrow);
}

/// How large a checkbox is.
pub(super) const BOX: f32 = 14.0;

/// A box with its middle here, and a tick in it if it is on.
pub(super) fn tick_box(ui: &Ui, middle: Pos2, is_on: bool) {
    let around = Rect::from_center_size(middle, vec2(BOX, BOX));
    let (fill, line) = if is_on {
        (look::MAIN_BUTTON, look::MAIN_BUTTON)
    } else {
        (look::PANE, look::SECONDARY_TEXT)
    };
    let line = Stroke::new(1.0, line);
    ui.painter().rect(around, 2, fill, line, StrokeKind::Inside);
    if is_on {
        let tick = [vec2(-3.5, 0.0), vec2(-1.0, 2.5), vec2(3.5, -2.5)];
        let tick = tick.map(|at| middle + at).to_vec();
        let line = Stroke::new(1.5, look::PANE);
        ui.painter().add(Shape::line(tick, line));
    }
}

/// What is free between the box and the name of a small checkbox.
const BESIDE_BOX: f32 = 6.0;

/// A checkbox as high as a small button, with its name beside it.
pub(super) fn small_checkbox(ui: &mut Ui, name: &str, is_on: bool) -> Response {
    let size = vec2(small_checkbox_width(ui, name), SMALL);
    let (room, response) = ui.allocate_exact_size(size, Sense::click());
    tick_box(ui, room.left_center() + vec2(BOX / 2.0, 0.0), is_on);
    let text = plain(name, look::text(IN_SMALL.0), look::TEXT);
    let galley = ui.painter().layout_job(text);
    let at = room.left_center() + vec2(BOX + BESIDE_BOX, -galley.size().y / 2.0);
    ui.painter().galley(at, galley, look::TEXT);
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, is_on, name));
    if response.clicked() {
        response.request_focus();
    }
    focus_ring(ui, &response);
    response
}

/// How wide a small checkbox with this name is.
pub(super) fn small_checkbox_width(ui: &Ui, name: &str) -> f32 {
    let text = plain(name, look::text(IN_SMALL.0), look::TEXT);
    (BOX + BESIDE_BOX + ui.painter().layout_job(text).size().x).ceil()
}

/// Whether it was pressed just now. A key that is held down presses it once.
pub(crate) fn is_pressed(ui: &Ui, response: &Response) -> bool {
    let is_repeated = |event: &Event| match event {
        Event::Key {
            key: Key::Space | Key::Enter,
            pressed: true,
            repeat,
            ..
        } => Some(*repeat),
        _ => None,
    };
    // In a slow frame the press and its first repeat can come together.
    let is_held = ui.input(|input| {
        let mut keys = input.events.iter().filter_map(is_repeated).peekable();
        keys.peek().is_some() && keys.all(|is_repeated| is_repeated)
    });
    response.clicked() && !is_held
}

fn button_with(
    ui: &mut Ui,
    name: &str,
    text: impl Fn(Color32) -> LayoutJob,
    look: Look,
    size: impl Fn(Vec2) -> Vec2,
) -> Response {
    let galley = ui.painter().layout_job(text(look::TEXT));
    let (_, response) = ui.allocate_exact_size(size(galley.size()), Sense::click());
    draw_button(ui, &response, name, text, look);
    response
}

/// Draws a button in its whole place, and gives it the focus when it is clicked.
fn draw_button(
    ui: &Ui,
    response: &Response,
    name: &str,
    text: impl Fn(Color32) -> LayoutJob,
    look: Look,
) {
    let room = response.rect;
    let (fill, line, color) = match look {
        Look::Main => (look::MAIN_BUTTON, look::MAIN_BUTTON, look::PANE),
        Look::Other => (look::PANE, look::SECONDARY_TEXT, look::TEXT),
        Look::On => (look::TEXT, look::TEXT, look::PANE),
        Look::Dim => (look::TILE, look::TILE, look::SECONDARY_TEXT),
    };
    let galley = ui.painter().layout_job(text(color));
    let painter = ui.painter();
    let corners = CornerRadius::same(ROUND);
    painter.rect(
        room,
        corners,
        fill,
        Stroke::new(1.0, line),
        StrokeKind::Inside,
    );
    let at = Rect::from_center_size(room.center(), galley.size()).min;
    painter.galley(at, galley, color);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, look != Look::Dim, name));
    if response.clicked() {
        response.request_focus();
    }
    focus_ring(ui, response);
}
