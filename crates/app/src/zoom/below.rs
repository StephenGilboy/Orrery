//! What stands below the map: which thing is meant, a way to its Step, what the colours and signs of
//! a Function's steps say (D-203), and the keys (D-158).

use std::sync::Arc;

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{Galley, Id, Painter, Pos2, Rect, Sense, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2};
use service::api::StepNumber;
use service::api::inside::CanEnd;

use super::looks;
use super::parts::Sign;
use super::words::{self, Line};
use crate::look;
use crate::panels::draw::{self, Look};
use crate::panels::words::{TRY_AGAIN, go_to};

/// What the keys do.
const KEYS: &str = "Click or Return in   Esc out   Arrows select   Space fold   + − zoom   0 all   B before and after";
/// And on the map of one Function (D-199).
const KEYS_OF_ONE: &str = "Click or Return in   Esc out, then to the list   Arrows select   + − zoom   0 all   B before, after";
/// On how many rows they go at the most, how much is free above them, and how large their letters
/// are.
const KEYS_ROWS: usize = 2;
const KEYS_GAP: f32 = 3.0;
const KEYS_SIZE: f32 = 11.0;

/// On how many rows the signs go at the most, how high one is, how large a sign is, what is free
/// beside it and between two of them.
const SIGNS_ROWS: usize = 2;
const SIGNS_ROW: f32 = 13.0;
const SIGN: f32 = 10.0;
const BESIDE_SIGN: f32 = 5.0;
const BETWEEN_SIGNS: f32 = 14.0;
/// The bar in the sign of an end, and how thick the ring is, alone and with its dark sides.
const BAR: Vec2 = vec2(6.0, 2.0);
const RING: f32 = 1.6;
const AROUND_RING: f32 = 4.0;
/// The words for the thing keep so much: two rows of 10.
const LEAST_WORDS: f32 = 26.0;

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

/// Writes the words of a thing, what these signs say if there is room, and the keys, which are others
/// on the map of one Function. Gives the button, if there is something for it to do.
pub(super) fn show(
    ui: &mut Ui,
    line: &Line,
    signs: &[Sign],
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
    let mut above = room.with_max_y(at.y - KEYS_GAP);
    if !above.is_positive() {
        return None;
    }
    ui.painter().galley(at, keys, look::KEYS);

    let name = does.map(|does| match does {
        Does::TriesAgain => TRY_AGAIN.to_owned(),
        Does::GoesTo(step) => go_to(step),
    });
    let wide = name.as_ref().map(|name| draw::small_width(ui, name));
    let is_below = wide.is_some_and(|wide| above.width() - wide - GAP < NARROW);
    let signs = laid(ui, signs, above.width());
    let least = LEAST_WORDS
        + if is_below {
            draw::SMALL + GAP / 2.0
        } else {
            0.0
        };
    if let Some(high) = signs.last().map(|last| last.at.y + SIGNS_ROW + KEYS_GAP)
        && above.height() - high >= least
    {
        above.max.y -= high;
        let from = pos2(above.min.x, above.max.y + KEYS_GAP);
        for sign in signs {
            sign.draw(ui.painter(), from);
        }
    }
    let mut words = above;
    let mut place = above;
    if let Some(wide) = wide {
        if is_below {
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

/// A sign with its words, from the left top corner of the key.
struct Laid {
    sign: Sign,
    at: Vec2,
    words: Arc<Galley>,
}

/// Where each of them stands, one after the other and in rows. None of them if that takes too many.
fn laid(ui: &Ui, signs: &[Sign], width: f32) -> Vec<Laid> {
    let mut at = Vec2::ZERO;
    let mut all = vec![];
    for sign in signs {
        let words = draw::plain(words::sign(*sign), look::text(KEYS_SIZE), look::KEYS);
        let words = ui.painter().layout_job(words);
        let wide = SIGN + BESIDE_SIGN + words.size().x;
        if at.x + wide > width {
            at = vec2(0.0, at.y + SIGNS_ROW);
        }
        if wide > width || at.y >= SIGNS_ROWS as f32 * SIGNS_ROW {
            return vec![];
        }
        all.push(Laid {
            sign: *sign,
            at,
            words,
        });
        at.x += wide + BETWEEN_SIGNS;
    }
    all
}

impl Laid {
    /// It is only painted: a reader hears at each step what it calls and whether the call can end
    /// there, and never a colour or a sign.
    fn draw(self, painter: &Painter, from: Pos2) {
        let row = Rect::from_min_size(from + self.at, vec2(SIGN, SIGNS_ROW));
        let place = Rect::from_center_size(row.center(), Vec2::splat(SIGN));
        let middle = place.center();
        match self.sign {
            Sign::CallsThisFile => {
                painter.rect_filled(place, 0, looks::CUBE);
            }
            Sign::CallsElsewhere => {
                painter.rect_filled(place, 0, looks::CALL);
            }
            Sign::CanEnd(CanEnd::Here) => {
                painter.circle_filled(middle, SIGN / 2.0, looks::END);
                painter.rect_filled(Rect::from_center_size(middle, BAR), 0, looks::BAR);
            }
            Sign::CanEnd(CanEnd::Inside) => {
                let radius = (SIGN - RING) / 2.0;
                painter.circle_stroke(middle, radius, (AROUND_RING, looks::BAR));
                painter.circle_stroke(middle, radius, (RING, looks::END));
            }
        }
        let high = self.words.size().y;
        let at = pos2(place.max.x + BESIDE_SIGN, middle.y - high / 2.0);
        painter.galley(at, self.words, look::KEYS);
    }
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
