//! The diff pane: the changed lines of the current Step, File by File.

use egui::accesskit::{Live, Role};
use egui::{Align2, Color32, FontId, Rect, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use service::api::LineMark;
use service::api::queries::StepDiff;

use super::draw::{Look, fit, focus_ring_at, write};
use super::letters::{Letters, told};
use super::rows::{self, Item, LETTERS, Row, Rows, TAB, Widths};
use super::scroll::ROW;
use super::{DiffPane, Panes, Read, draw, is_focus_lost, words};
use crate::look;

/// How high the letters of the diff are.
pub(super) const SIZE: f32 = 11.5;
/// The same for the numbers of the lines.
const NUMBER: f32 = 10.0;
/// What stays free at the sides, and between a number, its sign and the text.
const SIDE: f32 = 5.0;
/// How many letters of one line are in the accessibility tree (D-95).
const TOLD: usize = 10_000;

/// The rows of a diff for one size of the pane.
pub(super) struct Fitted {
    columns: Columns,
    pixels_per_point: f32,
    rows: Rows,
}

/// Where a line has its parts, from the left edge of the pane.
#[derive(Clone, Copy, PartialEq)]
struct Columns {
    /// Where the number ends.
    number: f32,
    sign: f32,
    text: f32,
    widths: Widths,
}

impl Columns {
    fn new(ui: &Ui, letters: &mut Letters, diff: &StepDiff, width: f32) -> Self {
        let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&look::code(NUMBER), '0'));
        let number = SIDE + rows::digits(diff) as f32 * digit;
        let sign = number + SIDE;
        let text = sign + letters.width(ui, '+').unwrap_or_default() + SIDE / 2.0;
        Self {
            number,
            sign,
            text,
            widths: Widths {
                line: width - text - SIDE / 2.0,
                other: width - 2.0 * SIDE,
            },
        }
    }
}

/// Draws the pane. Gives whether to try again to read the diff.
pub(super) fn show(panes: &mut Panes, ui: &mut Ui) -> bool {
    let Panes {
        state, fonts, diff, ..
    } = panes;
    let (room, pane) = ui.allocate_exact_size(ui.available_size(), Sense::click());
    let walk = &state.walkthrough;
    let name = format!("Diff of Step {} of {}", walk.marker(), walk.steps().len());
    pane.widget_info(|| WidgetInfo::labeled(Role::Group, true, &name));
    if pane.clicked() {
        pane.request_focus();
    }
    let mut stops = vec![pane.id];

    let inside = UiBuilder::new().max_rect(room);
    let mut ui = ui.new_child(inside.accessibility_parent(pane.id));
    ui.shrink_clip_rect(room);
    draw::set_up(&mut ui);
    ui.painter().rect_filled(room, 0, look::PANE);
    let mut is_again = false;
    if let Read::Done(_) = diff.diff {
        lines(diff, &mut fonts.code, &mut ui, room);
    } else {
        let inside = UiBuilder::new().max_rect(room.shrink(20.0));
        let mut place = ui.new_child(inside);
        place.spacing_mut().item_spacing.y = 12.0;
        let text = match &diff.diff {
            Read::Failed(reason) => words::unreadable(reason),
            _ => words::READING.to_owned(),
        };
        let job = fonts.text.drawn(&place, &text, look::TEXT);
        let width = place.available_width();
        let line = write(&mut place, fit(job, width, usize::MAX), &told(&text));
        place.ctx().accesskit_node_builder(line.id, |node| {
            node.set_live(Live::Polite);
        });
        if let Read::Failed(_) = diff.diff {
            let name = "Try again";
            let button = draw::button(&mut place, name, name, Look::Other);
            stops.push(button.id);
            is_again = button.clicked();
        }
    }
    if is_focus_lost(&ui, &diff.stops, &stops) {
        pane.request_focus();
    }
    diff.stops = stops;
    focus_ring_at(&ui, &pane, room.shrink(2.0));
    is_again
}

/// Lays out what is in view, and nothing else.
fn lines(pane: &mut DiffPane, letters: &mut Letters, ui: &mut Ui, room: Rect) {
    let Read::Done(diff) = &pane.diff else {
        return;
    };
    let pixels_per_point = ui.pixels_per_point();
    let fitted = pane.rows.take().filter(|fitted| {
        let columns = fitted.columns;
        fitted.pixels_per_point == pixels_per_point
            && columns.widths.other == room.width() - 2.0 * SIDE
    });
    let fitted = fitted.unwrap_or_else(|| {
        let columns = Columns::new(ui, letters, diff, room.width());
        let mut measure = |c| letters.width(ui, c);
        Fitted {
            columns,
            pixels_per_point,
            rows: Rows::new(diff, columns.widths, LETTERS, &mut measure),
        }
    });
    let rows = &fitted.rows;
    let area = pane.scroll.area("diff pane");
    let output = area.show_viewport(ui, |ui, view| {
        ui.set_width(room.width());
        ui.set_height(rows.len() as f32 * ROW);
        // A place in millions of rows is too large a number to draw at. So rows are placed from
        // the edge of the pane.
        let first = (view.min.y / ROW).floor();
        let above = view.min.y - first * ROW;
        let in_view = first as usize..(view.max.y / ROW).ceil() as usize;
        let mut told_of = None;
        for row in rows.get(diff, in_view) {
            let y = room.min.y + (row.number - first as usize) as f32 * ROW - above;
            let place = Rect::from_min_size(pos2(room.min.x, y), vec2(room.width(), ROW));
            let shown = Shown {
                diff,
                rows,
                row: &row,
                columns: fitted.columns,
            };
            shown.draw(ui, letters, place);
            if told_of.replace(row.first) != Some(row.first) {
                shown.tell(ui, place);
            }
        }
    });
    pane.scroll.drawn(&output);
    pane.rows = Some(fitted);
}

/// A row that is in view.
struct Shown<'a> {
    diff: &'a StepDiff,
    rows: &'a Rows,
    row: &'a Row,
    columns: Columns,
}

impl Shown<'_> {
    fn draw(&self, ui: &Ui, letters: &mut Letters, place: Rect) {
        let painter = ui.painter();
        let row = self.row;
        let line = rows::line(self.diff, row.item);
        let (behind, color) = match (row.item, line.map(|line| &line.mark)) {
            (_, Some(LineMark::Added { .. })) => (look::ADDED, look::ADDED_TEXT),
            (_, Some(LineMark::Removed { .. })) => (look::REMOVED, look::REMOVED_TEXT),
            (Item::Path(_), _) => (look::TILE, look::TEXT),
            (Item::Happened(_), _) => (look::TILE, look::SECONDARY_TEXT),
            (Item::Line { .. }, _) => (look::PANE, look::TEXT),
            _ => (look::PANE, look::SECONDARY_TEXT),
        };
        painter.rect_filled(place, 0, behind);
        if row.item == Item::Gap {
            let line = Stroke::new(1.0, look::SECONDARY_TEXT);
            painter.hline(place.x_range().shrink(SIDE), place.center().y, line);
        }
        let write = |x, align, text: &str, font: FontId, color: Color32| {
            painter.text(place.left_center() + vec2(x, 0.0), align, text, font, color);
        };
        let mut left = SIDE;
        if let Some(line) = line {
            left = self.columns.text;
            if row.number == row.first {
                let number = rows::number(line).map(|number| number.to_string());
                let font = look::code(NUMBER);
                let number = number.unwrap_or_default();
                let end = self.columns.number;
                write(
                    end,
                    Align2::RIGHT_CENTER,
                    &number,
                    font,
                    look::SECONDARY_TEXT,
                );
                let font = look::code(SIZE);
                write(
                    self.columns.sign,
                    Align2::LEFT_CENTER,
                    sign(&line.mark),
                    font,
                    color,
                );
            }
        }
        let text = self.rows.text(self.diff, row.item);
        let text = text.get(row.bytes.clone()).unwrap_or_default();
        for (x, piece) in letters.row(ui, text, color) {
            let galley = painter.layout_job(piece);
            let y = (ROW - galley.size().y) / 2.0;
            painter.galley(place.min + vec2(left + x, y), galley, color);
        }
    }

    /// Puts the whole item into the accessibility tree.
    fn tell(&self, ui: &Ui, place: Rect) {
        let text = self.rows.text(self.diff, self.row.item);
        if text.is_empty() && rows::line(self.diff, self.row.item).is_none() {
            return;
        }
        let mut letters = text.chars();
        let start: String = letters.by_ref().take(TOLD).collect();
        let end = if letters.next().is_some() { "…" } else { "" };
        let line = rows::line(self.diff, self.row.item);
        let sign = line.map_or("", |line| sign(&line.mark));
        let told = format!("{sign}{}{end}", told(&start.replace('\t', TAB)));
        let id = ui.scope_id().with(self.row.first);
        let response = ui.interact(place, id, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &told));
    }
}

/// What a line starts with, as text.
fn sign(mark: &LineMark) -> &'static str {
    match mark {
        LineMark::Added { .. } => "+",
        LineMark::Removed { .. } => "-",
        LineMark::Context { .. } => " ",
    }
}
