//! The few things that both panes are drawn with.

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{
    Color32, CornerRadius, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Visuals,
    WidgetInfo, vec2,
};

use crate::look;

/// How round the corners of buttons and tiles are.
pub(super) const ROUND: u8 = 4;

/// The scroll bars are those for a light pane whatever theme the window has, and nothing shades
/// what goes on below an edge.
pub(super) fn set_up(ui: &mut Ui) {
    *ui.visuals_mut() = Visuals::light();
    ui.spacing_mut().scroll.fade.strength = 0.0;
}

/// A text of our own words.
pub(super) fn plain(text: &str, font: FontId, color: Color32) -> LayoutJob {
    LayoutJob::simple(text.to_owned(), font, color, f32::INFINITY)
}

/// The text on at most so many rows. What doesn't fit is cut, with `…` at the end.
pub(super) fn fit(mut job: LayoutJob, width: f32, rows: usize) -> LayoutJob {
    job.wrap.max_width = width;
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = rows == 1;
    job
}

/// Writes the text below what is there, and says this in the accessibility tree.
pub(super) fn write(ui: &mut Ui, job: LayoutJob, told: &str) -> Response {
    let galley = ui.painter().layout_job(job);
    let (room, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(room.min, galley, look::TEXT);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, told));
    response
}

/// Around whatever has the focus.
pub(super) fn focus_ring(ui: &Ui, response: &Response) {
    focus_ring_at(ui, response, response.rect.expand(1.0));
}

/// The same with another place for the line, whose inner side this is.
pub(super) fn focus_ring_at(ui: &Ui, response: &Response, around: Rect) {
    if response.has_focus() {
        let line = Stroke::new(2.0, look::TEXT);
        ui.painter()
            .rect_stroke(around, ROUND, line, StrokeKind::Outside);
    }
}

/// How a button looks, and whether it does something now.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    Main,
    Other,
    /// It does nothing, but keeps the focus if it has it.
    Dim,
}

/// A button with this name, which can show other words. A press while it is dim is none.
pub(super) fn button(ui: &mut Ui, name: &str, shown: &str, look: Look) -> Response {
    let (fill, line, color) = match look {
        Look::Main => (look::MAIN_BUTTON, look::MAIN_BUTTON, look::PANE),
        Look::Other => (look::PANE, look::SECONDARY_TEXT, look::TEXT),
        Look::Dim => (look::TILE, look::TILE, look::SECONDARY_TEXT),
    };
    let galley = ui
        .painter()
        .layout_job(plain(shown, look::text(14.0), color));
    let size = galley.size() + vec2(28.0, 20.0);
    let (room, response) = ui.allocate_exact_size(size, Sense::click());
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
    focus_ring(ui, &response);
    response
}
