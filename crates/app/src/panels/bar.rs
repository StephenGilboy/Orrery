//! The bar above the diff: how many changes are folded, and the buttons to fold them and to go
//! through them.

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
const NOTES: &str = "Notes";

/// Draws it at the top of the room and gives where it ends. In a Step with fewer than two changes
/// it has only the checkboxes, and says when its diff is read anew or its change is folded. In any
/// other there is room for a name, whether or not one stands there, so that nothing below it moves.
pub(super) fn show(
    ui: &mut Ui,
    room: Rect,
    diff: &DiffPane,
    has_notes: bool,
    letters: &mut Letters,
    stops: &mut Vec<Id>,
    pressed: &mut Vec<Pressed>,
) -> f32 {
    let choice = &diff.choice;
    let is_whole_file = diff.is_whole_file;
    let is_reading = diff.is_awaited() && matches!(diff.diff, Read::Done { .. });
    let has_choice = choice.is_there();
    let (folded, all) = (choice.folded().len(), choice.count());
    let count = if has_choice || folded > 0 {
        words::folded(folded, all)
    } else {
        String::new()
    };
    let sentence = if is_reading { words::READING } else { &count };
    let wide = |text: &str| {
        let text = plain(text, look::text(13.0), look::TEXT);
        ui.painter().layout_job(text).size().x
    };
    // As wide as any that it can say, so that nothing moves when it says another.
    let sentence_width = sentences(all).into_iter().map(|text| wide(&text));
    let sentence_width = sentence_width.fold(0.0, f32::max).ceil();

    let only = |id: Option<&_>| id.cloned().map(Pressed::Only);
    let above = [
        ("Fold all", (folded < all).then_some(Pressed::FoldAll)),
        ("Unfold all", (folded > 0).then_some(Pressed::UnfoldAll)),
    ];
    let below = [
        ("Previous change", only(choice.previous())),
        ("Next change", only(choice.next())),
    ];
    let width_of = |name: &str| draw::small_width(ui, name);
    // Those of the explanation, if it has some, and then the whole File.
    let notes = (NOTES, !diff.notes.is_off, Pressed::Notes);
    let whole = (WHOLE_FILE, is_whole_file, Pressed::WholeFile);
    let checkboxes = has_notes.then_some(notes).into_iter().chain([whole]);
    let checkboxes: Vec<_> = checkboxes.collect();
    let widths = checkboxes.iter();
    let widths = widths.map(|(name, ..)| draw::small_checkbox_width(ui, name));
    let widths: Vec<_> = widths.collect();
    let count_of_boxes = widths.len();
    let mut top = room.min.y + SIDE;
    let inside = room.shrink2(vec2(SIDE, 0.0));
    let places = if has_choice {
        let [fold, unfold] = above.each_ref().map(|(name, _)| width_of(name));
        let mut places = in_rows(&[sentence_width, fold, unfold], 2, inside, &mut top);
        let [previous, next] = below.each_ref().map(|(name, _)| width_of(name));
        let widths = [vec![previous, next], widths].concat();
        places.extend(in_rows(&widths, count_of_boxes, inside, &mut top));
        places
    } else {
        let widths = [vec![sentence_width], widths].concat();
        in_rows(&widths, count_of_boxes, inside, &mut top)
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
    let buttons = above.into_iter().chain(below).filter(|_| has_choice);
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
    for ((name, is_on, press), place) in checkboxes.into_iter().zip(places) {
        let mut place = part(ui, place, name);
        let checkbox = draw::small_checkbox(&mut place, name, is_on);
        stops.push(checkbox.id);
        pressed.extend(draw::is_pressed(ui, &checkbox).then_some(press));
    }
    if has_choice {
        let row = Rect::from_min_size(pos2(inside.min.x, top), vec2(inside.width(), ROW));
        // Each has an id of its own, so that the first is said also where the second stood (D-118).
        if let Some(named) = choice.only_name() {
            let id = write_name(&mut part(ui, row, "name"), letters, named);
            ui.ctx().accesskit_node_builder(id, |node| {
                node.set_live(Live::Polite);
            });
        } else if let Some(named) = diff.led_to.as_ref().and_then(|id| choice.name_of(id)) {
            write_name(&mut part(ui, row, "led to"), letters, named);
        }
        top += ROW + GAP;
    }
    top + SIDE - GAP
}

/// All that the bar of a Step with so many changes can say. For how many are folded it has numbers
/// that are at least as wide as any.
fn sentences(changes: usize) -> Vec<String> {
    let digits = changes.to_string().len();
    let numbers = ('0'..='9').map(|digit| digit.to_string().repeat(digits));
    let some = numbers.map(|number| words::some_folded(&number, changes));
    let ends = [0, changes].map(|folded| words::folded(folded, changes));
    let reading = words::READING.to_owned();
    some.chain(ends).chain([reading]).collect()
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
/// one. If all fit in one, so many of the last stand at its right end.
fn in_rows(widths: &[f32], last: usize, room: Rect, top: &mut f32) -> Vec<Rect> {
    let mut left = room.min.x;
    let width_of = |widths: &[f32]| widths.iter().sum::<f32>() + GAP * (widths.len() as f32 - 1.0);
    let (_, at_the_end) = widths.split_at(widths.len().saturating_sub(last));
    let is_one_row = width_of(widths) <= room.width();
    let mut places = Vec::new();
    for (i, width) in widths.iter().enumerate() {
        if is_one_row && i + last == widths.len() {
            left = room.max.x - width_of(at_the_end);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Whichever letter is the widest.
    #[test]
    fn nothing_that_it_says_is_wider_than_the_room_it_keeps_for_it() {
        for widest in ('0'..='9').chain("aelnoR".chars()) {
            let width = |text: &str| text.len() + 9 * text.matches(widest).count();
            for changes in [1, 2, 10, 999, 1000] {
                let kept = sentences(changes).iter().map(|text| width(text)).max();
                let said = (0..=changes).map(|folded| words::folded(folded, changes));
                for text in said.chain([words::READING.to_owned()]) {
                    assert!(Some(width(&text)) <= kept, "{text}, wide {widest}");
                }
            }
        }
    }
}
