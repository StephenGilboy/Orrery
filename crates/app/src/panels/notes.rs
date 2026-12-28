//! The notes of an explanation in the diff, each right above its lines (D-153, D-167): where each
//! stands among the rows, and how one is drawn.

use std::sync::Arc;

use egui::accesskit::Role;
use egui::{Galley, Id, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, vec2};
use service::api::queries::{FileLines, LinesPlace, Side, StepDiff};
use service::api::{Annotation, DiffLine, LineMark, Lines, Narration, NarratorName};
use service::map::BlockId;

use super::draw::{ROUND, fit};
use super::letters::told;
use super::marks::{Look, Piece};
use super::rows::{self, Item, Rows, Shown, TAB};
use super::scroll::ROW;
use super::{Fonts, words};
use crate::look;

/// What is free around the frame, at its sides and above and below it.
const AROUND: (f32, f32) = (5.0, 4.0);
/// What is free inside it.
const INSIDE: (f32, f32) = (10.0, 7.0);
/// What is free between two texts in it.
const GAP: f32 = 4.0;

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
    /// Whether you put them away. They stay so until another Step comes.
    pub(super) is_off: bool,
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
        if have_the_same_lines(self.asked.as_ref(), newest) {
            self.asked = newest.cloned();
        }
        let is_other = self.shown.as_ref() != newest;
        let is_in_place = have_the_same_lines(self.shown.as_ref(), newest);
        if is_other && is_in_place {
            self.shown = newest.cloned();
        }
        is_other && is_in_place
    }

    /// The lines of this one are asked for.
    pub(super) fn ask_for(&mut self, narration: Option<&Narration>) {
        self.asked = narration.cloned();
    }

    /// The lines that were asked for are there. Gives whether the note with this number is still
    /// at the same lines.
    pub(super) fn arrive(&mut self, note: Option<usize>) -> bool {
        let asked = self.asked.clone();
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
        self.is_off = false;
    }

    fn change_to(&mut self, narration: Option<Narration>, note: Option<usize>) -> bool {
        let before = std::mem::replace(&mut self.shown, narration);
        let lines = |its: Option<&Narration>| {
            let one = note.and_then(|note| of(its).get(note));
            one.map(|one| one.lines().clone())
        };
        lines(before.as_ref()) == lines(self.shown.as_ref())
    }

    /// Puts them among the rows, in place of those that are there.
    pub(super) fn put(
        &self,
        ui: &Ui,
        fonts: &mut Fonts,
        diff: &StepDiff,
        shown: Shown<'_>,
        rows: &mut Rows,
        width: f32,
    ) {
        let places = self.places.as_ref().unwrap_or(&diff.annotated);
        let stands = stands(self.all(), places, diff, shown, rows);
        let put = stands.into_iter().map(|(before, note, is_shown)| {
            let item = Item::Note { note, is_shown };
            let its = self.lay_out(ui, fonts, note, is_shown, width);
            (before, item, its.map_or(0, |its| its.rows))
        });
        rows.put_notes(&put.collect::<Vec<_>>());
    }

    fn lay_out(
        &self,
        ui: &Ui,
        fonts: &mut Fonts,
        note: usize,
        is_shown: bool,
        width: f32,
    ) -> Option<Laid> {
        let its = self.all().get(note)?;
        let inside = (width - 2.0 * (AROUND.0 + INSIDE.0)).max(1.0);
        let by = self.shown.as_ref().and_then(Narration::by);
        let by = words::generated(by.map(NarratorName::as_str));
        let (number, all) = (note + 1, self.all().len());
        let head = format!("{number} of {all} · {by}");
        let head = fonts.small.drawn(ui, &head, look::SECONDARY_TEXT);
        let mut told_text = Vec::new();
        let mut texts = vec![ui.painter().layout_job(fit(head, inside, 1))];
        let pieces = pieces(its);
        let text: String = pieces.iter().map(|piece| piece.text.as_str()).collect();
        told_text.push(told(&text));
        let text = fonts.explanation.line(ui, &pieces);
        texts.push(ui.painter().layout_job(fit(text, inside, usize::MAX)));
        if !is_shown {
            told_text.push(words::NOT_SHOWN.to_owned());
            let text = fonts
                .small
                .drawn(ui, words::NOT_SHOWN, look::SECONDARY_TEXT);
            texts.push(ui.painter().layout_job(fit(text, inside, usize::MAX)));
        }
        let height: f32 = texts.iter().map(|text| text.size().y).sum();
        let gaps = (texts.len() as f32 - 1.0) * GAP;
        let height = height + gaps + 2.0 * (AROUND.1 + INSIDE.1);
        Some(Laid {
            texts,
            name: told(&format!("Note {number} of {all}, {by}")),
            told: told_text.join("\n"),
            rows: (height / ROW).ceil() as usize,
        })
    }

    /// Draws one over all of its rows. Its words are generated text: nothing in them can be
    /// pressed or have the focus, and nothing in them stands outside the frame.
    pub(super) fn draw(
        &self,
        ui: &mut Ui,
        fonts: &mut Fonts,
        (note, is_shown): (usize, bool),
        place: Rect,
        pane: Id,
    ) {
        let Some(laid) = self.lay_out(ui, fonts, note, is_shown, place.width()) else {
            return;
        };
        let frame = place.shrink2(vec2(AROUND.0, AROUND.1));
        let line = Stroke::new(1.0, look::SECONDARY_TEXT);
        let painter = ui.painter();
        painter.rect(frame, ROUND, look::TILE, line, StrokeKind::Inside);
        let mut at = frame.min + vec2(INSIDE.0, INSIDE.1);
        for text in laid.texts {
            let height = text.size().y;
            painter.galley(at, text, look::TEXT);
            at.y += height + GAP;
        }
        let group = ui.interact(place, pane.with(("note", note)), Sense::hover());
        group.widget_info(|| WidgetInfo::labeled(Role::Group, true, &laid.name));
        let of_group = UiBuilder::new().accessibility_parent(group.id);
        let inside = ui.new_child(of_group);
        let label = inside.interact(frame, group.id.with("text"), Sense::hover());
        label.widget_info(|| WidgetInfo::labeled(Role::Label, true, &laid.told));
    }
}

/// One as it is drawn in a pane of this width.
struct Laid {
    /// From the top down.
    texts: Vec<Arc<Galley>>,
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
        return vec![piece(Look::Plain, text)];
    };
    vec![
        piece(Look::Plain, format!("{at}, ")),
        // As the line itself has it.
        piece(Look::Code, part.replace('\t', TAB)),
        piece(Look::Plain, format!(": {}", note.words())),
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

/// Which item each note stands before, counted without the notes that are there, and whether any
/// of its lines is there. In the order in which they stand. A note of what is folded isn't among
/// them (D-167).
fn stands(
    notes: &[Annotation],
    places: &[LinesPlace],
    diff: &StepDiff,
    shown: Shown<'_>,
    rows: &Rows,
) -> Vec<(usize, usize, bool)> {
    let mut stands = Vec::new();
    let mut wanted = Vec::new();
    for (note, its) in notes.iter().enumerate() {
        let lines = its.lines();
        let place = places.get(note);
        let file = place.and_then(|place| place.file);
        let Some((file, of)) = file.and_then(|at| Some((at, diff.files.get(at)?))) else {
            stands.push((0, note, false));
            continue;
        };
        // The service can't always tell the change. By change the lines say it then, also while
        // they are folded.
        let first = || match &of.lines {
            FileLines::Runs(runs) if shown.is_by_change => {
                let mut runs = runs.iter();
                let is_there = |line: &DiffLine| has(lines, &line.mark);
                runs.find(|run| run.lines.iter().any(is_there))
                    .map(|run| &*run.change)
            }
            _ => None,
        };
        let change = place.and_then(|place| place.change.as_deref());
        let change = change.or_else(first);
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
    stands.sort_by_key(|(before, note, _)| (*before, *note));
    stands
}

/// Goes once through the rows for all of them.
fn stand_in_files(
    wanted: Vec<Wanted<'_>>,
    diff: &StepDiff,
    rows: &Rows,
    stands: &mut Vec<(usize, usize, bool)>,
) {
    // Those of the File that aren't above a line yet, each with whether the lines that come are
    // of its change.
    let mut own: Vec<(&Wanted<'_>, bool)> = Vec::new();
    // After the path and what is said of the File.
    let mut below_path = 0;
    let left_out = |own: &mut Vec<(&Wanted<'_>, bool)>, below_path, stands: &mut Vec<_>| {
        stands.extend(own.drain(..).map(|(its, _)| (below_path, its.note, false)));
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
                        stands.push((at, its.note, true));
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
