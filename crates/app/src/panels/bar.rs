//! The bar above the diff: how many changes are shown, and the buttons to go through them.

use egui::accesskit::Live;
use egui::{Id, Rect, Ui, UiBuilder, pos2, vec2};

use super::choice::Choice;
use super::diff::Pressed;
use super::draw::{self, Look, fit, plain, write};
use super::words;
use crate::look;

/// What stays free at the sides, above it and below it.
const SIDE: f32 = 12.0;
/// What stays free between two things in it.
const GAP: f32 = 8.0;

/// Draws it at the top of the room and gives where it ends. A Step in which nothing can be hidden
/// has none.
pub(super) fn show(
    ui: &mut Ui,
    room: Rect,
    choice: &Choice,
    is_reading: bool,
    stops: &mut Vec<Id>,
    pressed: &mut Vec<Pressed>,
) -> f32 {
    if !choice.is_there() {
        return room.min.y;
    }
    let count = words::showing(choice.shown(), choice.count());
    let sentence = if is_reading { words::READING } else { &count };
    let wide = |text: &str| {
        let text = plain(text, look::text(13.0), look::TEXT);
        ui.painter().layout_job(text).size().x
    };
    // As wide as either, so that nothing moves while it says the other.
    let sentence_width = wide(&count).max(wide(words::READING)).ceil();

    let only = |id: Option<&_>| id.cloned().map(Pressed::Only);
    let all = (choice.shown() < choice.count()).then_some(Pressed::All);
    let above = [("Show all", all)];
    let below = [
        ("Previous change", only(choice.previous())),
        ("Next change", only(choice.next())),
    ];
    let width_of = |name: &str| draw::small_width(ui, name);
    let mut top = room.min.y + SIDE;
    let inside = room.shrink2(vec2(SIDE, 0.0));
    let mut places = in_rows(
        &[sentence_width, width_of(above[0].0)],
        true,
        inside,
        &mut top,
    );
    let widths = below.each_ref().map(|(name, _)| width_of(name));
    places.extend(in_rows(&widths, false, inside, &mut top));

    let mut places = places.into_iter();
    if let Some(place) = places.next() {
        let mut place = part(ui, place, "sentence");
        place.add_space(4.0);
        let job = plain(sentence, look::text(13.0), look::TEXT);
        let width = place.available_width();
        let line = write(&mut place, fit(job, width, 1), sentence);
        place.ctx().accesskit_node_builder(line.id, |node| {
            node.set_live(Live::Polite);
        });
    }
    for ((name, press), place) in above.into_iter().chain(below).zip(places) {
        let look = if press.is_some() {
            Look::Other
        } else {
            Look::Dim
        };
        let button = draw::small_button(&mut part(ui, place, name), name, look);
        stops.push(button.id);
        pressed.extend(press.filter(|_| draw::is_pressed(ui, &button)));
    }
    top + SIDE - GAP
}

/// A place in the bar with an id of its own, so that what has the focus in it keeps that.
fn part(ui: &mut Ui, place: Rect, name: &str) -> Ui {
    let id = Id::unique(("above the diff", name));
    ui.new_child(UiBuilder::new().scope_id(id).max_rect(place))
}

/// Places for things of these widths beside each other. What doesn't fit in a row begins another
/// one. If all fit in one, the last can stand at its right end.
fn in_rows(widths: &[f32], is_last_right: bool, room: Rect, top: &mut f32) -> Vec<Rect> {
    let mut left = room.min.x;
    let all = widths.iter().sum::<f32>() + GAP * (widths.len() as f32 - 1.0);
    let at_the_end = (is_last_right && all <= room.width()).then_some(widths.len() - 1);
    let mut places = Vec::new();
    for (i, width) in widths.iter().enumerate() {
        if at_the_end == Some(i) {
            left = room.max.x - width;
        }
        if left > room.min.x && left + width > room.max.x {
            left = room.min.x;
            *top += draw::SMALL + GAP;
        }
        let size = vec2(width.min(room.width().max(0.0)), draw::SMALL);
        places.push(Rect::from_min_size(pos2(left, *top), size));
        left += width + GAP;
    }
    *top += draw::SMALL + GAP;
    places
}
