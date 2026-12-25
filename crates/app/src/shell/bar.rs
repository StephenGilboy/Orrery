//! The bar at the top of the window.

use egui::{Id, Rect, Response, Stroke, Ui, UiBuilder, vec2};

use super::Fonts;
use crate::look;
use crate::panels::draw::{self, Look, fit, plain, write};
use crate::panels::letters::told;

/// How high it is.
pub(super) const HEIGHT: f32 = 60.0;
/// What stays free at its ends.
const SIDE: f32 = 20.0;
/// What stays free between two things in it.
const GAP: f32 = 14.0;
/// The height of a button.
const BUTTON: f32 = 37.0;

/// Draws the name of the Repository at the left and these buttons at the right. A name that is
/// too long is cut, and the buttons stay whole.
pub(super) fn show<const N: usize>(
    ui: &mut Ui,
    room: Rect,
    fonts: &mut Fonts,
    name: &str,
    buttons: [&str; N],
) -> [Response; N] {
    let painter = ui.painter();
    let line = Stroke::new(1.0, look::TILE);
    painter.hline(room.x_range(), room.max.y - 0.5, line);
    let widths = buttons.map(|button| {
        let job = plain(button, look::text(14.0), look::TEXT);
        painter.layout_job(job).size().x + 28.0 + GAP
    });
    let inside = room.shrink2(vec2(SIDE, 0.0));
    let right = (inside.max.x + GAP - widths.iter().sum::<f32>()).max(inside.min.x);

    let job = fonts.name.drawn(ui, name, look::TEXT);
    let width = (right - GAP - inside.min.x).max(0.0);
    let left = Rect::from_x_y_ranges(inside.min.x..=inside.min.x + width, room.y_range());
    let mut place = ui.new_child(UiBuilder::new().max_rect(left));
    place.add_space(18.0);
    write(&mut place, fit(job, width, 1), &told(name));

    let top = room.center().y - BUTTON / 2.0;
    let right = Rect::from_min_max(egui::pos2(right, top), room.max);
    let mut place = ui.new_child(
        UiBuilder::new()
            .max_rect(right)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    place.spacing_mut().item_spacing.x = GAP;
    // Each keeps its id by its place from the right, and so the focus, when another one comes in
    // at the left or its name changes.
    let mut from_right = N;
    buttons.map(|button| {
        from_right -= 1;
        let its = UiBuilder::new().scope_id(Id::unique(("bar", from_right)));
        let its = place.scope_builder(its, |ui| draw::button(ui, button, button, Look::Other));
        its.inner
    })
}
