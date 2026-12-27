//! The row above the map: the way there with a button for each part, and which Commit is shown
//! (D-150).

use std::fmt::Debug;
use std::hash::Hash;

use egui::accesskit::{Role, Toggled};
use egui::{Color32, Rect, Response, Sense, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use service::api::queries::Side;
use service::world::BlockId;

use super::words::NOT_HERE;
use crate::look;
use crate::panels::draw::{self, Look};
use crate::panels::letters::Letters;

/// How large the letters are.
pub(super) const SIZE: f32 = 13.0;
/// What is free around all of it, beside the letters of a part, and between two things.
const SIDE: f32 = 8.0;
const BESIDE: f32 = 5.0;
const GAP: f32 = 8.0;
/// Between two parts, and what stands there.
const BETWEEN: f32 = 12.0;
const SIGN: &str = "›";
/// A cut name that would be narrower than this brings a second row.
const NARROW: f32 = 48.0;
/// egui rounds the widths of texts.
const ROUNDED: f32 = 1.0;

/// One part of the way there.
pub(super) struct Part {
    pub(super) id: BlockId,
    /// Its name on the button, and its whole one.
    pub(super) name: String,
    pub(super) whole: String,
}

/// What was pressed.
pub(super) enum Chosen {
    Part(BlockId),
    Side(Side),
}

/// Draws the row, or two of them where one has no room.
pub(super) fn show(
    ui: &mut Ui,
    letters: &mut Letters,
    way: &[Part],
    is_lacking: bool,
    side: Side,
) -> Option<Chosen> {
    let width = ui.available_width() - 2.0 * SIDE;
    let sides = [(Side::Base, "Before"), (Side::Head, "After")];
    let sides = sides.map(|(of, name)| (of, name, draw::small_width(ui, name)));
    let of_sides = sides.iter().map(|(.., width)| width + GAP).sum::<f32>();
    let lacking = draw::plain(NOT_HERE, look::text(SIZE), look::SECONDARY_TEXT);
    let of_text = if is_lacking {
        ui.painter().layout_job(lacking.clone()).size().x + ROUNDED + GAP
    } else {
        0.0
    };

    let jobs: Vec<_> = way
        .iter()
        .map(|part| letters.drawn(ui, &part.name, look::TEXT))
        .collect();
    let wide: Vec<_> = jobs
        .iter()
        .map(|job| ui.painter().layout_job(job.clone()).size().x + ROUNDED)
        .collect();
    let count = way.len() as f32;
    let for_names = width - count * 2.0 * BESIDE - (count - 1.0) * BETWEEN;
    let in_one = widest(&wide, for_names - of_text - of_sides);
    let rows = if in_one < NARROW { 2 } else { 1 };
    let most = if rows == 1 {
        in_one
    } else {
        widest(&wide, for_names)
    };

    let high = 2.0 * SIDE + draw::SMALL + (rows - 1) as f32 * (draw::SMALL + GAP);
    let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), high), Sense::hover());
    ui.painter().rect_filled(all, 0, look::PANE);
    let inner = all.shrink(SIDE);
    let mut chosen = None;
    let mut at = inner.min;
    for (i, (part, (job, wide))) in way.iter().zip(jobs.into_iter().zip(wide)).enumerate() {
        if i > 0 {
            let place = Rect::from_min_size(at, vec2(BETWEEN, draw::SMALL));
            let sign = draw::plain(SIGN, look::text(SIZE), look::SECONDARY_TEXT);
            let sign = ui.painter().layout_job(sign);
            let corner = Rect::from_center_size(place.center(), sign.size()).min;
            ui.painter().galley(corner, sign, look::SECONDARY_TEXT);
            at.x += BETWEEN;
        }
        let wide = wide.min(most).max(0.0);
        let place = Rect::from_min_size(at, vec2(wide + 2.0 * BESIDE, draw::SMALL));
        let mut ui = part_of(ui, place, &part.id);
        if button(&mut ui, draw::fit(job, wide, 1), part).clicked() {
            chosen = Some(Chosen::Part(part.id.clone()));
        }
        at.x += place.width();
    }

    let bottom = inner.max.y - draw::SMALL;
    let mut left = inner.max.x - of_sides + GAP;
    // In line with the letters above it.
    let begins = if rows == 1 {
        at.x + GAP
    } else {
        inner.min.x + BESIDE
    };
    if is_lacking {
        let place = Rect::from_min_max(pos2(begins, bottom), pos2(left - GAP, inner.max.y));
        let mut ui = part_of(ui, place, "lacking");
        let job = draw::fit(lacking, place.width().max(0.0), 1);
        let high = ui.painter().layout_job(job.clone()).size().y;
        ui.add_space((place.height() - high) / 2.0);
        draw::write(&mut ui, job, NOT_HERE);
    }
    for (of, name, wide) in sides {
        let place = Rect::from_min_size(pos2(left, bottom), vec2(wide, draw::SMALL));
        let look = if of == side { Look::On } else { Look::Other };
        let pressed = draw::small_button(&mut part_of(ui, place, name), name, look);
        let is_shown = Toggled::from(of == side);
        ui.ctx().accesskit_node_builder(pressed.id, |node| {
            node.set_toggled(is_shown);
        });
        if pressed.clicked() {
            chosen = Some(Chosen::Side(of));
        }
        left += wide + GAP;
    }
    chosen
}

/// A place in the row with an id of its own, so that what has the focus in it keeps that while the
/// way changes.
fn part_of(ui: &mut Ui, place: Rect, name: impl Hash + Debug) -> Ui {
    let id = ui.unique_id().with(name);
    ui.new_child(UiBuilder::new().scope_id(id).max_rect(place))
}

fn button(ui: &mut Ui, job: egui::text::LayoutJob, part: &Part) -> Response {
    let (place, response) = ui.allocate_exact_size(ui.max_rect().size(), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(place, draw::ROUND, look::TILE);
    }
    let galley = ui.painter().layout_job(job);
    let corner = pos2(
        place.min.x + BESIDE,
        place.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(corner, galley, Color32::PLACEHOLDER);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &part.name));
    draw::focus_ring(ui, &response);
    response.on_hover_text(&part.whole)
}

/// How wide the widest name may be for all of them to have room, the longest cut first. It is less
/// than nothing if there is none.
fn widest(names: &[f32], room: f32) -> f32 {
    let mut names = names.to_vec();
    names.sort_by(f32::total_cmp);
    let (mut left, mut count) = (room, names.len() as f32);
    for name in names {
        if name * count > left {
            return left / count;
        }
        left -= name;
        count -= 1.0;
    }
    f32::INFINITY
}

#[cfg(test)]
mod tests {
    use super::widest;

    #[test]
    fn the_longest_names_are_cut_first() {
        for (names, room, expected) in [
            (&[50.0, 60.0][..], 110.0, f32::INFINITY),
            (&[50.0, 60.0], 109.0, 59.0),
            (&[60.0, 50.0], 90.0, 45.0),
            (&[10.0, 200.0, 30.0, 90.0], 200.0, 80.0),
            (&[10.0, 200.0, 30.0, 90.0], 230.0, 100.0),
            (&[], 0.0, f32::INFINITY),
        ] {
            let most = widest(names, room);
            assert_eq!(most, expected, "{names:?} in {room}");
        }
    }
}
