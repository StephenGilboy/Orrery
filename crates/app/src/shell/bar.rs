//! The bar at the top of the window.

use egui::accesskit::Role;
use egui::{Id, Rect, Response, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2};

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

/// The height of the tag with the number, and what stays free in it beside the letters.
const TAG: f32 = 24.0;
const IN_TAG: f32 = 8.0;
/// What the name keeps at the least. The Commits and then the tag make way for it.
const NAME: f32 = 120.0;

/// Which Pull request is open.
pub(super) struct Facts {
    /// Such as `PR #565`, if it has a number.
    pub(super) number: Option<String>,
    /// Such as `ca7b004 → bafd109`.
    pub(super) commits: String,
}

/// Draws the name of the Repository at the left, with the Pull request after it if one is shown,
/// and these buttons at the right. A name that is too long is cut, and the buttons stay whole.
pub(super) fn show<const N: usize>(
    ui: &mut Ui,
    room: Rect,
    fonts: &mut Fonts,
    name: &str,
    facts: Option<&Facts>,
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

    let painter = ui.painter().clone();
    let small =
        |text: &str| painter.layout_job(plain(text, look::code(12.0), look::SECONDARY_TEXT));
    let mut left = (right - GAP - inside.min.x).max(0.0);
    let mut shown = Vec::new();
    let tag = facts.and_then(|facts| facts.number.as_ref());
    let commits = facts.map(|facts| &facts.commits);
    for (text, around) in [(tag, IN_TAG), (commits, 0.0)] {
        let Some(text) = text else {
            continue;
        };
        let galley = small(text);
        let width = galley.size().x + 2.0 * around;
        if left - width - GAP >= NAME {
            left -= width + GAP;
            shown.push((text, galley, around));
        }
    }

    let job = fonts.name.drawn(ui, name, look::TEXT);
    let place = Rect::from_x_y_ranges(inside.min.x..=inside.min.x + left, room.y_range());
    let mut place = ui.new_child(UiBuilder::new().max_rect(place));
    place.add_space(18.0);
    let name = write(&mut place, fit(job, left, 1), &told(name));
    let mut at = name.rect.max.x + GAP;
    for (text, galley, around) in shown {
        let size = vec2(galley.size().x + 2.0 * around, TAG);
        let place = Rect::from_min_size(pos2(at, room.center().y - TAG / 2.0), size);
        if around > 0.0 {
            painter.rect_filled(place, draw::ROUND, look::TILE);
        }
        let inside = Rect::from_center_size(place.center(), galley.size());
        painter.galley(inside.min, galley, look::SECONDARY_TEXT);
        let label = ui.allocate_rect(place, Sense::hover());
        label.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
        at = place.max.x + GAP;
    }

    let top = room.center().y - BUTTON / 2.0;
    let right = Rect::from_min_max(pos2(right, top), room.max);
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
