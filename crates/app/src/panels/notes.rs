//! The notes of an explanation in the diff, each right above its lines (D-153, D-167): where each
//! stands among the rows, and how one is drawn.

use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;

use egui::accesskit::Role;
use egui::{
    Galley, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2,
    vec2,
};
use service::api::queries::{FileDiff, FileLines, LinesPlace, Side, StepDiff};
use service::api::{Annotation, DiffLine, LineMark, Lines, Narration, NarratorName};
use service::map::BlockId;

use super::draw::{self, Look, ROUND, fit};
use super::letters::told;
use super::marks::{self, Piece};
use super::rows::{self, Item, Rows, Shown, TAB};
use super::scroll::ROW;
use super::{Fonts, words};
use crate::look;

/// What is free around the frame, at its sides and above and below it.
const AROUND: (f32, f32) = (5.0, 4.0);
/// What is free inside it.
const INSIDE: (f32, f32) = (10.0, 7.0);
/// The same above and below the first line of one that is cut.
const IN_CUT: f32 = 2.0;
/// What is free between two texts in it, and between two buttons.
const GAP: f32 = 4.0;
const BETWEEN: f32 = 8.0;

/// How many rows of code below the one you are at have no whole note among them.
const FREE_OF_NOTES: usize = 12;

/// Which notes are in the diff. They are those of the Narration that it was read for, so that each
/// has a place in it: [`StepDiff::annotated`] has them in the same order.
#[derive(Default)]
pub(super) struct Notes {
    shown: Option<Narration>,
    /// Where they stand, if their lines couldn't be read. The diff has the places of those that it
    /// was read for.
    places: Option<Vec<LinesPlace>>,
    /// The Narration whose lines were asked for last. Its notes come with the answer.
    asked: Option<Narration>,
    /// How old each of them is, and the newest one there is.
    shown_since: Since,
    asked_since: Since,
    newest: Since,
    /// The number of the one that you are at.
    at: Option<usize>,
    /// How many changes of the Step none of them is about, and how many it has.
    without: (usize, usize),
    /// Whether you put them away. They stay so until another Step comes.
    pub(super) is_off: bool,
}

/// Counts what came about the current Step, so that of two Narrations it is known which is newer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Since(u64);

/// Where a button of a note leads: to the note with this number, among those that were there when
/// it was pressed or newer ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct To {
    pub(super) note: usize,
    pub(super) since: Since,
}

/// The Annotations of a Narration, if there is one.
pub(super) fn of(narration: Option<&Narration>) -> &[Annotation] {
    narration.map_or(&[], Narration::annotations)
}

/// Their lines, in their order.
pub(super) fn lines_of(narration: Option<&Narration>) -> Vec<Lines> {
    of(narration)
        .iter()
        .map(|one| one.lines().clone())
        .collect()
}

fn have_the_same_lines(one: Option<&Narration>, other: Option<&Narration>) -> bool {
    let [one, other] = [one, other].map(|its| of(its).iter().map(Annotation::lines));
    one.eq(other)
}

impl Notes {
    /// The notes that the diff has, unless you put them away.
    fn all(&self) -> &[Annotation] {
        of(self.shown.as_ref().filter(|_| !self.is_off))
    }

    /// Takes the Narration as it is now. Gives whether its notes take the place of those that are
    /// there, which they do at once if they are at the same lines.
    pub(super) fn follow(&mut self, newest: Option<&Narration>) -> bool {
        self.newest.0 += 1;
        if have_the_same_lines(self.asked.as_ref(), newest) {
            self.asked = newest.cloned();
            self.asked_since = self.newest;
        }
        if !have_the_same_lines(self.shown.as_ref(), newest) {
            return false;
        }
        self.shown_since = self.newest;
        let is_other = self.shown.as_ref() != newest;
        if is_other {
            self.shown = newest.cloned();
        }
        is_other
    }

    /// The first note of the newest explanation.
    pub(super) fn first(&self) -> To {
        To {
            note: 0,
            since: self.newest,
        }
    }

    /// Whether the notes are there that this leads to. None if there is none with its number.
    pub(super) fn is_there(&self, to: To) -> Option<bool> {
        if self.shown_since < to.since {
            return Some(false);
        }
        (to.note < of(self.shown.as_ref()).len()).then_some(true)
    }

    /// You are at this one now, and all of them are there. Gives whether that changes anything.
    pub(super) fn go_to(&mut self, note: usize) -> bool {
        let is_off = std::mem::take(&mut self.is_off);
        self.at.replace(note) != Some(note) || is_off
    }

    /// The lines of this one are asked for.
    pub(super) fn ask_for(&mut self, narration: Option<&Narration>) {
        self.asked = narration.cloned();
        self.asked_since = self.newest;
    }

    /// The lines that were asked for are there. Gives whether the note with this number is still
    /// at the same lines.
    pub(super) fn arrive(&mut self, note: Option<usize>) -> bool {
        let asked = self.asked.clone();
        self.shown_since = self.asked_since;
        self.places = None;
        self.change_to(asked, note)
    }

    /// The notes of this one come without a reading, because there is none or it failed. Those at
    /// lines that the diff was read for have the places from there, and others their File alone.
    /// Gives the same as [`Self::arrive`].
    pub(super) fn come_without_lines(
        &mut self,
        newest: Option<&Narration>,
        file_in: impl Fn(&Lines) -> Option<usize>,
        read: (&[Lines], &[LinesPlace]),
        note: Option<usize>,
    ) -> bool {
        let now = lines_of(newest).into_iter().map(|lines| {
            let same = read.0.iter().position(|one| *one == lines);
            let same = same.and_then(|at| read.1.get(at)).cloned();
            same.unwrap_or_else(|| LinesPlace {
                file: file_in(&lines),
                change: None,
            })
        });
        self.places = Some(now.collect());
        self.shown_since = self.newest;
        self.change_to(newest.cloned(), note)
    }

    /// Whether those that are there are at other lines than those of this one.
    pub(super) fn are_elsewhere(&self, newest: Option<&Narration>) -> bool {
        !have_the_same_lines(self.shown.as_ref(), newest)
    }

    /// You go to another Step. What was asked for can still come, if you are back by then.
    pub(super) fn leave(&mut self) {
        self.shown = None;
        self.places = None;
        self.at = None;
        self.is_off = false;
    }

    /// Where each of those that are there stands.
    fn places<'a>(&'a self, diff: &'a StepDiff) -> &'a [LinesPlace] {
        self.places.as_deref().unwrap_or(&diff.annotated)
    }

    fn change_to(&mut self, narration: Option<Narration>, note: Option<usize>) -> bool {
        let before = std::mem::replace(&mut self.shown, narration);
        let now = self.shown.as_ref();
        let is_same = |note: usize| {
            let [before, now] = [before.as_ref(), now].map(|its| of(its).get(note));
            before.map(Annotation::lines) == now.map(Annotation::lines)
        };
        self.at = self.at.filter(|note| is_same(*note));
        note.is_none_or(is_same)
    }

    /// The changes that are opened to get to a note: the one that it stands under, and each that
    /// has a changed line among its own (D-153).
    pub(super) fn changes_of(
        &self,
        note: usize,
        diff: &StepDiff,
        is_by_change: bool,
        changed_in: impl Fn(&Lines, usize) -> BTreeSet<BlockId>,
    ) -> Option<(BlockId, BTreeSet<BlockId>)> {
        let lines = of(self.shown.as_ref()).get(note)?.lines();
        let place = self.places(diff).get(note)?;
        let file = diff.files.get(place.file?)?;
        let mut own = changed_in(lines, place.file?);
        own.extend(change_of(lines, place, file, is_by_change).cloned());
        Some((BlockId::file(&file.path), own))
    }

    /// Counts the changes of the Step that no note is about. One is about each change that is opened
    /// to get to it.
    pub(super) fn count(
        &mut self,
        diff: &StepDiff,
        is_by_change: bool,
        changed_in: impl Fn(&Lines, usize) -> BTreeSet<BlockId>,
    ) {
        let notes = 0..of(self.shown.as_ref()).len();
        let its = notes.filter_map(|note| self.changes_of(note, diff, is_by_change, &changed_in));
        let its: BTreeSet<_> = its.flat_map(|(_, changes)| changes).collect();
        let all = diff.files.iter().flat_map(|file| &file.changes);
        let without = all.clone().filter(|change| !its.contains(&change.id));
        self.without = (without.count(), all.count());
    }

    /// Puts them among the rows, in place of those that are there. Gives the lines to be lit up,
    /// with their File: those of the note you are at, if it stands among the rows.
    pub(super) fn put(
        &self,
        ui: &Ui,
        fonts: &mut Fonts,
        diff: &StepDiff,
        shown: Shown<'_>,
        rows: &mut Rows,
        width: f32,
    ) -> Option<Lit> {
        let stands = stands(self.all(), self.places(diff), diff, shown, rows);
        let own = self.at.and_then(|at| {
            let its = stands.iter().find(|stand| stand.note == at)?;
            Some((*its, self.all().get(at)?))
        });
        let cut_until = own.map(|(stand, its)| code_below(stand, its.lines(), diff, rows));
        let mut is_below = false;
        let put = stands.into_iter().map(|stand| {
            let how = if Some(stand.note) == self.at {
                is_below = true;
                How::Here
            } else if is_below && cut_until.is_some_and(|until| stand.before <= until) {
                How::Cut
            } else {
                How::Whole
            };
            let Stand { before, note, .. } = stand;
            let is_shown = stand.is_shown;
            let its = self.lay_out(ui, fonts, (note, is_shown), how, width);
            let item = Item::Note {
                note,
                is_shown,
                is_cut: how == How::Cut,
            };
            (before, item, its.map_or(0, |its| its.rows))
        });
        rows.put_notes(&put.collect::<Vec<_>>());
        let (stand, its) = own?;
        let file = self.places(diff).get(stand.note)?.file?;
        // One about a part has one line, which is the item that it stands above. That is looked at
        // here and not in each frame, since a line can be very long.
        let items = rows.items().iter().map(|(_, item)| *item);
        let mut items = items.filter(|item| !matches!(item, Item::Note { .. }));
        let line = items.nth(stand.before);
        let line = line.map(|item| rows.text(diff, item)).unwrap_or_default();
        Some(Lit {
            file,
            lines: its.lines().clone(),
            part: its.part().and_then(|part| once_in(&line, part)),
        })
    }

    fn how(&self, note: usize, is_cut: bool) -> How {
        if is_cut {
            How::Cut
        } else if self.at == Some(note) {
            How::Here
        } else {
            How::Whole
        }
    }

    fn lay_out(
        &self,
        ui: &Ui,
        fonts: &mut Fonts,
        (note, is_shown): (usize, bool),
        how: How,
        width: f32,
    ) -> Option<Laid> {
        let its = self.all().get(note)?;
        let above = if how == How::Cut { IN_CUT } else { INSIDE.1 };
        let corner = vec2(AROUND.0 + INSIDE.0, AROUND.1 + above);
        let inside = (width - 2.0 * corner.x).max(1.0);
        let by = self.shown.as_ref().and_then(Narration::by);
        let by = words::generated(by.map(NarratorName::as_str));
        let (number, all) = (note + 1, self.all().len());
        let head = format!("{number} of {all} · {by}");
        let head = fonts.small.drawn(ui, &head, look::SECONDARY_TEXT);

        // The buttons stand at the right of the first line, or below it if they don't fit there:
        // who wrote it can always be read.
        let buttons = self.buttons(note, how);
        let widths = buttons
            .iter()
            .map(|button| draw::small_width(ui, button.shown));
        let widths: Vec<_> = widths.map(|width| width.min(inside)).collect();
        let gaps = (widths.len() as f32 - 1.0) * BETWEEN;
        let all_wide = widths.iter().sum::<f32>() + gaps;
        let natural = ui.painter().layout_job(head.clone()).size().x;
        let is_beside = natural + BETWEEN + all_wide <= inside;
        let head = ui.painter().layout_job(fit(head, inside, 1));
        let mut texts = Vec::new();
        let mut y = 0.0;
        let mut x = if is_beside { inside - all_wide } else { 0.0 };
        if is_beside {
            texts.push((vec2(0.0, (draw::SMALL - head.size().y) / 2.0), head));
        } else {
            y = head.size().y + GAP;
            texts.push((Vec2::ZERO, head));
        }
        let mut placed = Vec::new();
        for (button, width) in buttons.into_iter().zip(widths) {
            if x > 0.0 && x + width > inside + 0.5 {
                x = 0.0;
                y += draw::SMALL + GAP;
            }
            let place = Rect::from_min_size(pos2(x, y), vec2(width, draw::SMALL));
            placed.push((button, place.translate(corner)));
            x += width + BETWEEN;
        }
        y += draw::SMALL;

        let pieces = pieces(its);
        let text: String = pieces.iter().map(|piece| piece.text.as_str()).collect();
        let mut told_text = told(&text);
        let mut below = Vec::new();
        if !is_shown {
            told_text = format!("{told_text}\n{}", words::NOT_SHOWN);
        }
        let (without, changes) = self.without;
        let left = words::without_a_note(without, changes).filter(|_| number == all);
        if let Some(left) = &left {
            told_text = format!("{told_text}\n{left}");
        }
        // A reader hears all of one that is cut too.
        if how != How::Cut {
            below.push(fonts.explanation.line(ui, &pieces));
            if !is_shown {
                let small = &mut fonts.small;
                below.push(small.drawn(ui, words::NOT_SHOWN, look::SECONDARY_TEXT));
            }
            let left = left.iter();
            below.extend(left.map(|left| fonts.small.drawn(ui, left, look::SECONDARY_TEXT)));
        }
        for text in below {
            let text = ui.painter().layout_job(fit(text, inside, usize::MAX));
            y += GAP;
            let height = text.size().y;
            texts.push((vec2(0.0, y), text));
            y += height;
        }
        Some(Laid {
            texts: texts
                .into_iter()
                .map(|(at, text)| (at + corner, text))
                .collect(),
            buttons: placed,
            name: told(&format!("Note {number} of {all}, {by}")),
            told: told_text,
            rows: ((y + 2.0 * corner.y) / ROW).ceil() as usize,
        })
    }

    /// The buttons of a note from the left to the right.
    fn buttons(&self, note: usize, how: How) -> Vec<Button> {
        let to = |note| To {
            note,
            since: self.shown_since,
        };
        if how != How::Here {
            return vec![Button {
                shown: words::GO_ON,
                told: format!("{}, to note {}", words::GO_ON, note + 1),
                to: Some(to(note)),
                is_next: true,
            }];
        }
        let next = Some(note + 1).filter(|next| *next < self.all().len());
        let both = [
            (words::BACK, note.checked_sub(1), false),
            (words::NEXT, next, true),
        ];
        let both = both.into_iter().map(|(shown, leads_to, is_next)| Button {
            shown,
            told: match leads_to {
                Some(note) => format!("{shown}, to note {}", note + 1),
                None => shown.to_owned(),
            },
            to: leads_to.map(to),
            is_next,
        });
        both.collect()
    }

    /// Draws one over all of its rows, but for its buttons, which it gives. Its words are generated
    /// text: nothing in them can be pressed or have the focus, and nothing in them stands outside
    /// the frame.
    pub(super) fn draw(
        &self,
        ui: &mut Ui,
        fonts: &mut Fonts,
        (note, is_shown, is_cut): (usize, bool, bool),
        place: Rect,
        pane: Id,
    ) -> Option<Buttons> {
        let how = self.how(note, is_cut);
        let laid = self.lay_out(ui, fonts, (note, is_shown), how, place.width())?;
        let frame = place.shrink2(vec2(AROUND.0, AROUND.1));
        let line = if how == How::Here {
            Stroke::new(2.0, look::TEXT)
        } else {
            Stroke::new(1.0, look::SECONDARY_TEXT)
        };
        let painter = ui.painter();
        painter.rect(frame, ROUND, look::TILE, line, StrokeKind::Inside);
        for (at, text) in laid.texts {
            painter.galley(place.min + at, text, look::TEXT);
        }
        let id = pane.with(("note", note));
        let group = ui.interact(place, id, Sense::hover());
        group.widget_info(|| WidgetInfo::labeled(Role::Group, true, &laid.name));
        let of_group = UiBuilder::new().accessibility_parent(group.id);
        let inside = ui.new_child(of_group);
        let label = inside.interact(frame, group.id.with("text"), Sense::hover());
        label.widget_info(|| WidgetInfo::labeled(Role::Label, true, &laid.told));
        let its = laid.buttons.into_iter();
        let its = its.map(|(button, at)| (button, at.translate(place.min.to_vec2())));
        Some(Buttons {
            note,
            id,
            its: its.collect(),
        })
    }
}

/// The buttons of a note in view.
pub(super) struct Buttons {
    pub(super) note: usize,
    /// That of the group.
    id: Id,
    its: Vec<(Button, Rect)>,
}

impl Buttons {
    /// Draws them, and gives each with where it leads. If the note is one to give the focus to, its
    /// `Next` gets it, or its `Back` at the last.
    pub(super) fn show(self, ui: &mut Ui, is_focus_due: bool) -> Vec<(Response, Option<To>)> {
        let ui = ui.new_child(UiBuilder::new().accessibility_parent(self.id));
        let [back, next] = ["back", "next"].map(|name| self.id.with(name));
        let leads_on = self
            .its
            .iter()
            .any(|(button, _)| button.is_next && button.to.is_some());
        // The one of a note that you aren't at has the place of both.
        let is_one = self.its.len() == 1;
        let had_focus = ui.memory(|memory| memory.has_focus(back)) && is_one;
        let its = self.its.into_iter().map(|(button, place)| {
            let look = match button.to {
                None => Look::Dim,
                Some(_) if button.is_next && !is_one => Look::Main,
                Some(_) => Look::Other,
            };
            let id = if button.is_next { next } else { back };
            let words = (button.shown, button.told.as_str());
            let response = draw::small_button_at(&ui, place, id, words, look);
            // Not before it is there: the click that led here takes the focus from all else.
            if had_focus || (is_focus_due && button.is_next == leads_on) {
                response.request_focus();
                ui.ctx().request_repaint();
            }
            (response, button.to)
        });
        its.collect()
    }
}

/// A button of a note.
struct Button {
    shown: &'static str,
    told: String,
    /// None if it does nothing.
    to: Option<To>,
    /// Whether it is `Next`, or the only one of a note that you aren't at.
    is_next: bool,
}

/// How much there is of a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    Whole,
    /// You are at it.
    Here,
    /// Its first line alone, so that the code of the one that you are at isn't pushed away.
    Cut,
}

/// One as it is drawn in a pane of this width.
struct Laid {
    /// Each with its place from the corner of the first row.
    texts: Vec<(Vec2, Arc<Galley>)>,
    buttons: Vec<(Button, Rect)>,
    /// What a screen reader is told of it, and in it.
    name: String,
    told: String,
    rows: usize,
}

/// What it says, in one line: `Line 148, `, the part of that line as code, and the words.
fn pieces(note: &Annotation) -> Vec<Piece> {
    let piece = |look, text| Piece { look, text };
    let at = words::lines_at(note.lines());
    let Some(part) = note.part() else {
        let text = format!("{at}: {}", note.words());
        return vec![piece(marks::Look::Plain, text)];
    };
    vec![
        piece(marks::Look::Plain, format!("{at}, ")),
        // As the line itself has it.
        piece(marks::Look::Code, part.replace('\t', TAB)),
        piece(marks::Look::Plain, format!(": {}", note.words())),
    ]
}

/// Where a note is to stand, before the rows are looked at.
struct Wanted<'a> {
    note: usize,
    file: usize,
    lines: &'a Lines,
    /// The change that it stands under, for the lines by change.
    change: Option<&'a BlockId>,
}

/// What is lit up: the lines of the note that you are at.
pub(super) struct Lit {
    /// The place of their File in the Step.
    file: usize,
    lines: Lines,
    /// Which bytes of the only line are meant, if not all are.
    pub(super) part: Option<Range<usize>>,
}

impl Lit {
    /// Whether this is one of them.
    pub(super) fn has(&self, diff: &StepDiff, item: Item) -> bool {
        let is_of_file = matches!(item, Item::Line { file, .. } if file == self.file);
        is_of_file && rows::line(diff, item).is_some_and(|line| has(&self.lines, &line.mark))
    }
}

/// Which bytes of a line this part is. None if the line hasn't it, or has it twice, as with a
/// stored note that doesn't fit.
fn once_in(line: &str, part: &str) -> Option<Range<usize>> {
    let at = line.find(part)?;
    (line.rfind(part) == Some(at)).then(|| at..at + part.len())
}

/// Where a note stands among the rows.
#[derive(Clone, Copy)]
struct Stand {
    /// Before which item, counted without the notes that are there.
    before: usize,
    note: usize,
    /// Whether any of its lines is there, which that item is then.
    is_shown: bool,
}

/// Where each note stands, from the top down. A note of what is folded isn't among them (D-167).
fn stands(
    notes: &[Annotation],
    places: &[LinesPlace],
    diff: &StepDiff,
    shown: Shown<'_>,
    rows: &Rows,
) -> Vec<Stand> {
    let mut stands = Vec::new();
    let mut wanted = Vec::new();
    for (note, its) in notes.iter().enumerate() {
        let lines = its.lines();
        let place = places.get(note);
        let file = place.and_then(|place| place.file);
        let Some((file, of)) = file.and_then(|at| Some((at, diff.files.get(at)?))) else {
            stands.push(Stand {
                before: 0,
                note,
                is_shown: false,
            });
            continue;
        };
        let change = place.and_then(|place| change_of(lines, place, of, shown.is_by_change));
        if shown.folded_files.contains(&BlockId::file(&of.path))
            || change.is_some_and(|id| shown.folded.contains(id))
        {
            continue;
        }
        wanted.push(Wanted {
            note,
            file,
            lines,
            change: change.filter(|_| shown.is_by_change),
        });
    }
    if !wanted.is_empty() {
        stand_in_files(wanted, diff, rows, &mut stands);
    }
    stands.sort_by_key(|stand| (stand.before, stand.note));
    stands
}

/// The change that a note stands under. The service can't always tell it. By change the lines say it
/// then, also while they are folded.
fn change_of<'a>(
    lines: &Lines,
    place: &'a LinesPlace,
    file: &'a FileDiff,
    is_by_change: bool,
) -> Option<&'a BlockId> {
    let first = || match &file.lines {
        FileLines::Runs(runs) if is_by_change => {
            let mut runs = runs.iter();
            let is_there = |line: &DiffLine| has(lines, &line.mark);
            let run = runs.find(|run| run.lines.iter().any(is_there));
            run.map(|run| &*run.change)
        }
        _ => None,
    };
    place.change.as_deref().or_else(first)
}

/// The last item below this note above which no other is whole: the last of its own lines, or that
/// with the twelfth row of code (D-167).
fn code_below(from: Stand, lines: &Lines, diff: &StepDiff, rows: &Rows) -> usize {
    let mut until = from.before;
    let mut code = 0;
    let mut is_in_file = from.is_shown;
    let items = rows.items().iter().enumerate();
    let items = items.filter(|(_, (_, item))| !matches!(item, Item::Note { .. }));
    for (at, (place, (_, item))) in items.enumerate().skip(from.before) {
        if code < FREE_OF_NOTES {
            until = at;
        }
        match rows::line(diff, *item) {
            Some(line) => {
                code += rows.rows_of(place).map_or(0, |rows| rows.len());
                if is_in_file && has(lines, &line.mark) {
                    until = at;
                }
            }
            // Below its File are lines of others.
            None => is_in_file &= !matches!(item, Item::Space | Item::Path(_)),
        }
        if code >= FREE_OF_NOTES && !is_in_file {
            break;
        }
    }
    until
}

/// Goes once through the rows for all of them.
fn stand_in_files(wanted: Vec<Wanted<'_>>, diff: &StepDiff, rows: &Rows, stands: &mut Vec<Stand>) {
    // Those of the File that aren't above a line yet, each with whether the lines that come are
    // of its change.
    let mut own: Vec<(&Wanted<'_>, bool)> = Vec::new();
    // After the path and what is said of the File.
    let mut below_path = 0;
    let left_out = |own: &mut Vec<(&Wanted<'_>, bool)>, before, stands: &mut Vec<_>| {
        stands.extend(own.drain(..).map(|(its, _)| Stand {
            before,
            note: its.note,
            is_shown: false,
        }));
    };
    let items = rows.items().iter().map(|(_, item)| *item);
    let items = items.filter(|item| !matches!(item, Item::Note { .. }));
    for (at, item) in items.enumerate() {
        match item {
            Item::Path(file) => {
                left_out(&mut own, below_path, stands);
                let its = wanted.iter().filter(|its| its.file == file);
                own.extend(its.map(|its| (its, true)));
                below_path = at + 1;
            }
            Item::Happened(_) | Item::InPart { .. } => below_path = at + 1,
            Item::Change { file, change } if !own.is_empty() => {
                let its = diff.files.get(file).and_then(|its| its.changes.get(change));
                for (wanted, is_of_it) in &mut own {
                    if let Some(id) = wanted.change {
                        *is_of_it = its.is_some_and(|its| its.id == *id);
                    }
                }
            }
            Item::Line { .. } if !own.is_empty() => {
                let Some(line) = rows::line(diff, item) else {
                    continue;
                };
                own.retain(|(its, is_of_it)| {
                    let is_it = *is_of_it && has(its.lines, &line.mark);
                    if is_it {
                        stands.push(Stand {
                            before: at,
                            note: its.note,
                            is_shown: true,
                        });
                    }
                    !is_it
                });
            }
            _ => {}
        }
    }
    left_out(&mut own, below_path, stands);
}

/// Whether this line of their File is one of these.
fn has(lines: &Lines, mark: &LineMark) -> bool {
    let number = match lines.side {
        Side::Base => mark.old_line(),
        Side::Head => mark.new_line(),
    };
    number.is_some_and(|number| (lines.range.first()..=lines.range.last()).contains(&number))
}
