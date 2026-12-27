//! The bar above the diff: how many changes are shown, and the buttons to go through them.

use egui::accesskit::Live;
use egui::text::TextFormat;
use egui::{Id, Rect, Ui, UiBuilder, pos2, vec2};

use super::diff::{Pressed, SIZE};
use super::draw::{self, Look, fit, plain, write};
use super::letters::{Letters, told_start};
use super::scroll::ROW;
use super::words::Named;
use super::{DiffPane, Read, words};
use crate::look::{self, pictures};

/// What stays free at the sides, above it and below it.
const SIDE: f32 = 12.0;
/// What stays free between two things in it.
const GAP: f32 = 8.0;
const WHOLE_FILE: &str = "Whole file";

/// Draws it at the top of the room and gives where it ends. A Step in which nothing can be hidden
/// has only `Whole file`, and says when its diff is read anew. In any other there is room for a
/// name, whether or not one stands there, so that nothing below it moves.
pub(super) fn show(
    ui: &mut Ui,
    room: Rect,
    diff: &DiffPane,
    letters: &mut Letters,
    stops: &mut Vec<Id>,
    pressed: &mut Vec<Pressed>,
) -> f32 {
    let choice = &diff.choice;
    let is_whole_file = diff.is_whole_file;
    let is_reading = diff.is_reading && matches!(diff.diff, Read::Done { .. });
    let has_choice = choice.is_there();
    let count = if has_choice {
        words::showing(choice.shown(), choice.count())
    } else {
        String::new()
    };
    let sentence = if is_reading { words::READING } else { &count };
    let wide = |text: &str| {
        let text = plain(text, look::text(13.0), look::TEXT);
        ui.painter().layout_job(text).size().x
    };
    // As wide as either, so that nothing moves while it says the other.
    let sentence_width = wide(&count).max(wide(words::READING)).ceil();

    let only = |id: Option<&_>| id.cloned().map(Pressed::Only);
    let all = (choice.shown() < choice.count()).then_some(Pressed::All);
    let above = ("Show all", all);
    let below = [
        ("Previous change", only(choice.previous())),
        ("Next change", only(choice.next())),
    ];
    let width_of = |name: &str| draw::small_width(ui, name);
    let whole_width = draw::small_checkbox_width(ui, WHOLE_FILE);
    let mut top = room.min.y + SIDE;
    let inside = room.shrink2(vec2(SIDE, 0.0));
    let places = if has_choice {
        let mut places = in_rows(&[sentence_width, width_of(above.0)], inside, &mut top);
        let [previous, next] = below.each_ref().map(|(name, _)| width_of(name));
        places.extend(in_rows(&[previous, next, whole_width], inside, &mut top));
        places
    } else {
        in_rows(&[sentence_width, whole_width], inside, &mut top)
    };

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
    let buttons = [above].into_iter().chain(below).filter(|_| has_choice);
    for ((name, press), place) in buttons.zip(places.by_ref()) {
        let look = if press.is_some() {
            Look::Other
        } else {
            Look::Dim
        };
        let button = draw::small_button(&mut part(ui, place, name), name, look);
        stops.push(button.id);
        pressed.extend(press.filter(|_| draw::is_pressed(ui, &button)));
    }
    if let Some(place) = places.next() {
        let mut place = part(ui, place, WHOLE_FILE);
        let checkbox = draw::small_checkbox(&mut place, WHOLE_FILE, is_whole_file);
        stops.push(checkbox.id);
        pressed.extend(draw::is_pressed(ui, &checkbox).then_some(Pressed::WholeFile));
    }
    if has_choice {
        let row = Rect::from_min_size(pos2(inside.min.x, top), vec2(inside.width(), ROW));
        // Each has an id of its own, so that the first is said also where the second stood (D-118).
        if let Some(named) = choice.only_name() {
            let id = write_name(&mut part(ui, row, "name"), letters, named);
            ui.ctx().accesskit_node_builder(id, |node| {
                node.set_live(Live::Polite);
            });
        } else if let Some(named) = diff.selected.as_ref().and_then(|id| choice.name_of(id)) {
            write_name(&mut part(ui, row, "selected"), letters, named);
        }
        top += ROW + GAP;
    }
    top + SIDE - GAP
}

/// What two texts together can be wider than each by itself, since egui rounds both.
const ROUNDED: f32 = 1.0;

/// A name in the letters and colours of its own row (D-112), after its picture and with what is
/// said of it. Gives the id of its text.
fn write_name(ui: &mut Ui, letters: &mut Letters, named: &Named) -> Id {
    let Named {
        picture,
        name,
        said,
    } = named;
    let row = ui.max_rect();
    draw::picture(
        ui,
        *picture,
        row.min + vec2(0.0, (ROW - pictures::SIZE) / 2.0),
    );
    let beside = row.with_min_x(row.min.x + draw::BESIDE_PICTURE);
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(beside));
    let width = ui.available_width();
    let said_job = plain(said, look::code(SIZE), look::SECONDARY_TEXT);
    let left = width - ui.painter().layout_job(said_job).size().x - ROUNDED;
    let mut job = letters.end(ui, name, look::TEXT, left);
    let format = TextFormat::simple(look::code(SIZE), look::SECONDARY_TEXT);
    job.append(said, 0.0, format);
    ui.add_space(2.0);
    let line = write(
        ui,
        fit(job, width, 1),
        &format!("{} {}{said}", picture.name(), told_start(name)),
    );
    line.id
}

/// A place in the bar with an id of its own, so that what has the focus in it keeps that.
fn part(ui: &mut Ui, place: Rect, name: &str) -> Ui {
    let id = Id::unique(("above the diff", name));
    ui.new_child(UiBuilder::new().scope_id(id).max_rect(place))
}

/// Places for things of these widths beside each other. What doesn't fit in a row begins another
/// one. If all fit in one, the last stands at its right end.
fn in_rows(widths: &[f32], room: Rect, top: &mut f32) -> Vec<Rect> {
    let mut left = room.min.x;
    let all = widths.iter().sum::<f32>() + GAP * (widths.len() as f32 - 1.0);
    let at_the_end = (all <= room.width()).then_some(widths.len() - 1);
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
