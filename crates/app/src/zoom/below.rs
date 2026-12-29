//! What stands below the map: which thing is meant, a way to its Step, and the keys (D-158).

use std::sync::Arc;

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{Galley, Id, Rect, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2};
use service::api::StepNumber;

use super::words::Line;
use crate::look;
use crate::panels::draw::{self, Look};
use crate::panels::words::{TRY_AGAIN, go_to};

/// What the keys do.
const KEYS: &str = "Click or Return in   Esc out   Arrows select   Space fold   + − zoom   0 all   B before and after";
/// And on the map of one Function (D-199).
const KEYS_OF_ONE: &str = "Click or Return in   Esc out, then to the list   Arrows select   + − zoom   0 all   B before and after";
/// On how many rows they go at the most, how much is free above them, and how large their letters
/// are.
const KEYS_ROWS: usize = 2;
const KEYS_GAP: f32 = 3.0;
const KEYS_SIZE: f32 = 11.0;

/// The sizes of the letters that name the thing.
const SIZES: [f32; 3] = [12.0, 10.0, 8.0];

/// What stays free around all of it, and between two things.
const AROUND: Vec2 = vec2(16.0, 6.0);
const GAP: f32 = 8.0;
/// With less room than this for the words beside it, the button stands below them.
const NARROW: f32 = 160.0;

/// What the button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Does {
    /// Asks for the steps of the Function again.
    TriesAgain,
    /// Goes to another Step.
    GoesTo(StepNumber),
}

/// The button beside the words.
pub(super) struct Button {
    pub(super) id: Id,
    pub(super) is_pressed: bool,
}

/// Writes the words of a thing and the keys, which are others on the map of one Function, and gives
/// the button, if there is something for it to do.
pub(super) fn show(
    ui: &mut Ui,
    line: &Line,
    is_of_one: bool,
    does: Option<Does>,
) -> Option<Button> {
    let all = ui.max_rect();
    let clip = all.intersect(ui.clip_rect());
    ui.set_clip_rect(clip);
    ui.painter().rect_filled(all, 0, look::MAP);
    let room = all.shrink2(AROUND);
    let keys = if is_of_one { KEYS_OF_ONE } else { KEYS };
    let keys = draw::plain(keys, look::text(KEYS_SIZE), look::KEYS);
    let keys = draw::fit(keys, room.width().max(0.0), KEYS_ROWS);
    let keys = ui.painter().layout_job(keys);
    let at = pos2(room.min.x, room.max.y - keys.size().y);
    let above = room.with_max_y(at.y - KEYS_GAP);
    if !above.is_positive() {
        return None;
    }
    ui.painter().galley(at, keys, look::KEYS);

    let name = does.map(|does| match does {
        Does::TriesAgain => TRY_AGAIN.to_owned(),
        Does::GoesTo(step) => go_to(step),
    });
    let mut words = above;
    let mut place = above;
    if let Some(name) = &name {
        let wide = draw::small_width(ui, name);
        if above.width() - wide - GAP < NARROW {
            words.max.y -= draw::SMALL + GAP / 2.0;
            place = Rect::from_min_size(pos2(above.min.x, words.max.y), vec2(wide, draw::SMALL));
        } else {
            words.max.x -= wide + GAP;
            place = Rect::from_min_size(
                pos2(above.max.x - wide, above.min.y),
                vec2(wide, draw::SMALL),
            );
        }
    }
    let told = format!("{}{}", line.kind, line.rest);
    let galley = fitting(ui, line, words.size());
    let text = ui.interact(words, ui.unique_id().with("words"), Sense::hover());
    ui.painter().galley(words.min, galley, look::ON_MAP);
    text.widget_info(|| WidgetInfo::labeled(Role::Label, true, &told));

    let name = name?;
    let id = ui.unique_id().with("button");
    let mut place = ui.new_child(UiBuilder::new().scope_id(id).max_rect(place));
    let button = draw::small_button(&mut place, &name, Look::Other);
    Some(Button {
        id: button.id,
        is_pressed: draw::is_pressed(ui, &button),
    })
}

/// The words in the largest letters that fit this room. What fits in none loses its start, since
/// what happened to a thing and what tells two paths apart stand at the end.
fn fitting(ui: &Ui, line: &Line, room: Vec2) -> Arc<Galley> {
    let lay_out = |words: String, size| {
        let font = look::code(size);
        let row = ui.fonts_mut(|fonts| fonts.row_height(&font));
        let mut job = LayoutJob::simple(words, font, look::ON_MAP, room.x);
        job.wrap.max_rows = (room.y / row) as usize;
        ui.painter().layout_job(job)
    };
    let Line { kind, rest } = line;
    let mut whole = SIZES
        .into_iter()
        .map(|size| lay_out(format!("{kind}{rest}"), size));
    if let Some(whole) = whole.find(|galley| !galley.elided) {
        return whole;
    }
    let cut = |start: usize| {
        let end = rest.chars().skip(start);
        lay_out(format!("{kind}…{}", end.collect::<String>()), SIZES[2])
    };
    let starts: Vec<_> = (0..rest.chars().count()).collect();
    cut(starts.partition_point(|start| cut(*start).elided))
}
