//! The whole code of the Function beside the map while something is followed (D-184). The diff
//! leaves out lines that the walk stops at.

use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;

use egui::accesskit::Role;
use egui::{Align2, Color32, FontId, Rect, Sense, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use service::api::LineRange;
use service::api::inside::{InnerPath, places_of};
use service::api::queries::{FunctionSource, Side};

use crate::look;
use crate::panels::letters::{Letters, told, told_start};
use crate::panels::rows::Sizes;
use crate::panels::scroll::{ROW, Scroll};
use crate::panels::words::NO_NEWLINE;
use crate::panels::{
    self,
    draw::{self, fit},
};

/// How large the letters are, and those of the numbers of the lines, as in the diff.
const SIZE: f32 = 11.5;
const NUMBER: f32 = 10.0;
/// What is free at the sides, and between a number, its sign and the text.
const SIDE: f32 = 5.0;
/// How wide the bar is before the lines that are lit.
const BAR: f32 = 3.0;
/// How high the row above the code is, with the name and the path.
const TITLE: f32 = 46.0;
/// Behind a name that counts. Darker than what lights its line.
const NAME: Color32 = Color32::from_rgb(0xFF, 0xCC, 0x33);

/// What stands in the pane.
#[derive(Debug, Clone, Copy)]
pub enum Shown<'a> {
    /// The Function in the version that is shown. The same one in each frame, or its lines are
    /// brought into view again.
    Code(&'a Arc<FunctionSource>),
    /// This version doesn't have it.
    NotIn(Side),
    /// Its code couldn't be read.
    Unreadable,
}

/// The step that the card is about.
#[derive(Debug, Clone, Copy)]
pub struct At<'a> {
    /// Which it is. Two can stand on the same lines.
    pub step: &'a InnerPath,
    /// Its lines, as they count in the File.
    pub lines: LineRange,
    /// The names in them that count.
    pub names: &'a BTreeSet<&'a str>,
}

/// The pane with the code, and where it is scrolled to.
pub struct Code {
    letters: Letters,
    names: Letters,
    scroll: Scroll,
    /// Of the version before and of the one after, as far as they were seen.
    fitted: [Option<Fitted>; 2],
    /// The text that was drawn last.
    last: Option<Arc<FunctionSource>>,
    /// And the step whose lines were brought into view.
    step: Option<InnerPath>,
}

impl Default for Code {
    fn default() -> Self {
        Self {
            letters: Letters::new(look::code(SIZE)),
            names: Letters::new(look::code(13.0)),
            scroll: Scroll::default(),
            fitted: [None, None],
            last: None,
            step: None,
        }
    }
}

/// How the code falls into rows at one width.
struct Fitted {
    source: Arc<FunctionSource>,
    width: f32,
    pixels_per_point: f32,
    /// Where a line has its number, which ends there, its sign and its text.
    number: f32,
    sign: f32,
    text: f32,
    /// The bytes of each line in the text, and its first row.
    lines: Vec<(Range<usize>, usize)>,
    /// At which byte of its line each row starts.
    starts: Vec<usize>,
}

impl Fitted {
    fn new(ui: &Ui, letters: &mut Letters, source: &Arc<FunctionSource>, width: f32) -> Self {
        let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&look::code(NUMBER), '0'));
        let digits = source.function.lines.last().get().to_string().len();
        let number = BAR + SIDE + digits as f32 * digit;
        let sign = number + SIDE;
        let text = sign + letters.width(ui, '+').unwrap_or_default() + SIDE;
        let mut lines = vec![];
        let mut starts = vec![];
        let mut measure = |c| letters.width(ui, c);
        let mut sizes = Sizes::new(&mut measure);
        let mut at = 0;
        // A File from Windows has a carriage return at the end of each line.
        let mut ends = source.text.split_inclusive('\n');
        let is_windows = ends.all(|line| line.ends_with("\r\n") || !line.ends_with('\n'));
        for line in source.text.split_inclusive('\n') {
            let own = line.strip_suffix('\n').unwrap_or(line);
            let own = own.strip_suffix('\r').filter(|_| is_windows).unwrap_or(own);
            lines.push((at..at + own.len(), starts.len()));
            sizes.wrap(own, 0, width - text - SIDE, &mut starts);
            at += line.len();
        }
        Self {
            source: Arc::clone(source),
            width,
            pixels_per_point: ui.pixels_per_point(),
            number,
            sign,
            text,
            lines,
            starts,
        }
    }

    /// Whether it is this Function in this version, laid out for this place.
    fn is_of(&self, ui: &Ui, source: &Arc<FunctionSource>, width: f32) -> bool {
        self.width == width
            && self.pixels_per_point == ui.pixels_per_point()
            && Arc::ptr_eq(&self.source, source)
    }

    /// The rows of a line, which is counted from 0.
    fn rows_of(&self, line: usize) -> Range<usize> {
        let first = |line: usize| self.lines.get(line).map_or(self.starts.len(), |it| it.1);
        first(line)..first(line + 1)
    }

    /// The line with this row.
    fn line_at(&self, row: usize) -> usize {
        let after = self.lines.partition_point(|(_, first)| *first <= row);
        after.saturating_sub(1)
    }

    /// The rows of these lines of the File. None if it has none of them.
    fn rows_of_lines(&self, lines: LineRange) -> Option<Range<usize>> {
        let before = u64::from(self.source.function.lines.first().get());
        let end = before + self.lines.len() as u64;
        let first = u64::from(lines.first().get()).max(before);
        let last = (u64::from(lines.last().get()) + 1).min(end);
        let at = |line: u64| usize::try_from(line - before).ok();
        let rows =
            |first, last| Some(self.rows_of(at(first)?).start..self.rows_of(at(last)?).start);
        (first < last).then(|| rows(first, last)).flatten()
    }

    /// Whether the last line has no newline.
    fn is_cut_off(&self) -> bool {
        !self.source.text.is_empty() && !self.source.text.ends_with('\n')
    }

    /// How high all rows are, with the one that says so.
    fn height(&self) -> f32 {
        (self.starts.len() + usize::from(self.is_cut_off())) as f32 * ROW
    }
}

impl Code {
    /// Draws it in all the room that there is, with the lines of this step lit and in them its names
    /// more strongly. They come into view when it is another step or another text than before, and
    /// nothing else moves the code by itself.
    pub fn show(&mut self, ui: &mut Ui, shown: Shown<'_>, at: Option<At<'_>>) {
        let all = ui.max_rect();
        let id = ui.scope_id().with("code");
        let pane = ui.interact(all, id, Sense::click());
        let mut ui = ui.new_child(UiBuilder::new().max_rect(all).accessibility_parent(id));
        ui.set_clip_rect(all.intersect(ui.clip_rect()));
        ui.painter().rect_filled(all, 0, look::PANE);
        draw::set_up(&mut ui);
        if pane.clicked() {
            pane.request_focus();
        }
        let why = match shown {
            Shown::Code(source) => {
                let its = format!("Code of {}", told(source.function.id.name.as_str()));
                pane.widget_info(|| WidgetInfo::labeled(Role::Group, true, &its));
                for key in panels::keys(&ui, &[pane.id]) {
                    self.scroll.press(key);
                }
                let [title, room] = all.split_top_bottom_at_y(all.min.y + TITLE).into();
                self.title(&mut ui, source, title);
                self.lines(&mut ui, source, room, at);
                None
            }
            Shown::NotIn(Side::Base) => Some("This function isn't in the version before."),
            Shown::NotIn(Side::Head) => Some("This function isn't in the version after."),
            Shown::Unreadable => Some("The code of this function can't be read."),
        };
        if let Some(why) = why {
            pane.widget_info(|| WidgetInfo::labeled(Role::Group, true, "Code"));
            self.last = None;
            let mut place = ui.new_child(UiBuilder::new().max_rect(all.shrink(20.0)));
            let job = draw::plain(why, look::text(14.0), look::TEXT);
            let width = place.available_width();
            draw::write(&mut place, fit(job, width, usize::MAX), why);
        }
        draw::focus_ring_at(&ui, &pane, all.shrink(2.0));
    }

    fn title(&mut self, ui: &mut Ui, source: &FunctionSource, room: Rect) {
        ui.painter().rect_filled(room, 0, look::TILE);
        let width = room.width() - 2.0 * SIDE;
        let id = &source.function.id;
        let texts = [
            (id.name.as_str(), look::TEXT),
            (id.path.as_str(), look::SECONDARY_TEXT),
        ];
        for (at, (text, color)) in texts.into_iter().enumerate() {
            let galley = self.names.end(ui, text, color, width);
            let galley = ui.painter().layout_job(galley);
            let middle = room.min.y + 14.0 + at as f32 * 18.0;
            let at = pos2(room.min.x + SIDE, middle - galley.size().y / 2.0);
            ui.painter().galley(at, galley, color);
        }
        let place = ui.interact(room, ui.scope_id().with("title"), Sense::hover());
        let words = format!("{}, {}", told(id.name.as_str()), told(id.path.as_str()));
        place.widget_info(|| WidgetInfo::labeled(Role::Label, true, words.as_str()));
    }

    /// How this text falls into rows of this width. Each version keeps its own.
    fn fitted(&mut self, ui: &Ui, source: &Arc<FunctionSource>, room: Rect) -> Fitted {
        let [base, head] = &mut self.fitted;
        let kept = match source.side {
            Side::Base => base,
            Side::Head => head,
        };
        let old = match kept.take() {
            Some(old) if old.is_of(ui, source, room.width()) => return old,
            old => old,
        };
        let new = Fitted::new(ui, &mut self.letters, source, room.width());
        // At another width the line at the top stays there.
        let is_shown = |it: &Fitted| {
            let last = self.last.as_ref();
            last.is_some_and(|last| Arc::ptr_eq(last, &it.source) && Arc::ptr_eq(last, source))
        };
        if let Some(old) = old.filter(is_shown) {
            let line = old.line_at((self.scroll.at() / ROW) as usize);
            self.scroll.fit(new.height(), room.height());
            self.scroll.go_to(new.rows_of(line).start as f32 * ROW);
        }
        new
    }

    fn lines(&mut self, ui: &mut Ui, source: &Arc<FunctionSource>, room: Rect, at: Option<At<'_>>) {
        let fitted = self.fitted(ui, source, room);
        self.scroll.fit(fitted.height(), room.height());
        let lit = at.and_then(|at| fitted.rows_of_lines(at.lines));
        let step = at.map(|at| at.step);
        let is_same = self.last.as_ref().is_some_and(|it| Arc::ptr_eq(it, source));
        if !is_same || self.step.as_ref() != step {
            self.last = Some(Arc::clone(source));
            self.step = step.cloned();
            if let Some(rows) = &lit {
                let [top, end] = [rows.start, rows.end].map(|row| row as f32 * ROW);
                self.scroll.bring(top, end, room.height());
            }
        }
        let mut inside = ui.new_child(UiBuilder::new().max_rect(room));
        inside.shrink_clip_rect(room);
        let area = self.scroll.area(&mut inside, "code");
        let letters = &mut self.letters;
        let output = area.show_viewport(&mut inside, |ui, view| {
            ui.set_width(room.width());
            ui.set_height(fitted.height());
            let top = room.min.y - view.min.y;
            let seen = (view.min.y / ROW) as usize..(view.max.y / ROW).ceil() as usize;
            let mut at_line = fitted.line_at(seen.start);
            while let Some((bytes, _)) = fitted.lines.get(at_line) {
                let rows = fitted.rows_of(at_line);
                if rows.start >= seen.end {
                    break;
                }
                let is_lit = lit.as_ref().is_some_and(|lit| lit.contains(&rows.start));
                let place = Rect::from_min_size(
                    pos2(room.min.x, top + rows.start as f32 * ROW),
                    vec2(room.width(), rows.len() as f32 * ROW),
                );
                let its = Line {
                    fitted: &fitted,
                    at: at_line,
                    text: source.text.get(bytes.clone()).unwrap_or_default(),
                    seen: rows.start.max(seen.start)..rows.end.min(seen.end),
                    names: at.filter(|_| is_lit).map(|at| at.names),
                };
                its.draw(ui, letters, place);
                at_line += 1;
            }
            let last = fitted.starts.len();
            if fitted.is_cut_off() && seen.contains(&last) {
                let place = Rect::from_min_size(
                    pos2(room.min.x + fitted.text, top + last as f32 * ROW),
                    vec2(room.width() - fitted.text, ROW),
                );
                let mut place = ui.new_child(UiBuilder::new().max_rect(place));
                let job = draw::plain(NO_NEWLINE, look::text(SIZE), look::SECONDARY_TEXT);
                draw::write(&mut place, job, NO_NEWLINE);
            }
        });
        self.scroll.drawn(&output);
        let [base, head] = &mut self.fitted;
        *match source.side {
            Side::Base => base,
            Side::Head => head,
        } = Some(fitted);
    }
}

/// A line that is in view.
struct Line<'a> {
    fitted: &'a Fitted,
    /// Counted from the first of the Function.
    at: usize,
    text: &'a str,
    /// Its rows that are in view.
    seen: Range<usize>,
    /// The names that count in it, if it is lit.
    names: Option<&'a BTreeSet<&'a str>>,
}

impl Line<'_> {
    fn draw(&self, ui: &Ui, letters: &mut Letters, place: Rect) {
        let source = &self.fitted.source;
        let number = u64::from(source.function.lines.first().get()) + self.at as u64;
        // They are in order, and there can be thousands.
        let ends_before = |lines: &LineRange| u64::from(lines.last().get()) < number;
        let changed = source.changed.partition_point(ends_before);
        let changed = source.changed.get(changed);
        let is_changed = changed.is_some_and(|it| u64::from(it.first().get()) <= number);
        let is_lit = self.names.is_some();
        let (behind, color, sign) = match source.side {
            _ if !is_changed => (look::PANE, look::TEXT, " "),
            Side::Base => (look::REMOVED, look::REMOVED_TEXT, "-"),
            Side::Head => (look::ADDED, look::ADDED_TEXT, "+"),
        };
        let painter = ui.painter();
        // The sign keeps the colour that says whether it is new or gone.
        let of_sign = color;
        let (behind, color) = if is_lit {
            (look::LIT, look::TEXT)
        } else {
            (behind, color)
        };
        painter.rect_filled(place, 0, behind);
        if is_lit {
            painter.rect_filled(place.with_max_x(place.min.x + BAR), 0, look::TEXT);
        }
        let write = |x: f32, align: Align2, text: &str, font: FontId, color: Color32| {
            let at = place.min + vec2(x, ROW / 2.0);
            painter.text(at, align, text, font, color);
        };
        let small = look::code(NUMBER);
        let of_number = number.to_string();
        let fitted = self.fitted;
        write(
            fitted.number,
            Align2::RIGHT_CENTER,
            &of_number,
            small,
            look::SECONDARY_TEXT,
        );
        write(
            fitted.sign,
            Align2::LEFT_CENTER,
            sign,
            look::code(SIZE),
            of_sign,
        );
        self.rows(ui, letters, place, color);
        let told_line = ui.interact(place, ui.scope_id().with(self.at), Sense::hover());
        let of_it = if is_lit { ", of this step" } else { "" };
        let words = format!("{number}{sign} {}{of_it}", told_start(self.text));
        told_line.widget_info(|| WidgetInfo::labeled(Role::Label, true, words.as_str()));
    }

    /// The rows in view, each name that counts with a box behind it.
    fn rows(&self, ui: &Ui, letters: &mut Letters, place: Rect, color: Color32) {
        let fitted = self.fitted;
        let own = fitted.rows_of(self.at);
        let start_of = |row: usize| {
            let start = fitted.starts.get(row).filter(|_| row < own.end);
            start.copied().unwrap_or(self.text.len())
        };
        let seen = start_of(self.seen.start)..start_of(self.seen.end);
        let names = self.names.map(|names| names_in(self.text, seen, names));
        let names = names.unwrap_or_default();
        for row in self.seen.clone() {
            let (start, end) = (start_of(row), start_of(row + 1));
            let corner = place.min + vec2(fitted.text, (row - own.start) as f32 * ROW);
            let text = |bytes: Range<usize>| self.text.get(bytes).unwrap_or_default();
            for name in &names {
                let its = name.start.clamp(start, end)..name.end.clamp(start, end);
                if its.is_empty() {
                    continue;
                }
                let left = letters.length(ui, text(start..its.start));
                let width = letters.length(ui, text(its));
                let behind = corner + vec2(left - 1.0, 1.0);
                let behind = Rect::from_min_size(behind, vec2(width + 2.0, ROW - 2.0));
                ui.painter().rect_filled(behind, 2, NAME);
            }
            for (x, piece) in letters.row(ui, text(start..end), color) {
                let galley = ui.painter().layout_job(piece);
                let y = (ROW - galley.size().y) / 2.0;
                ui.painter().galley(corner + vec2(x, y), galley, color);
            }
        }
    }
}

/// Where these names stand in this part of a line. A line can be a File by itself, so no more of it
/// is looked at than the words that reach into the part, and what tells a field from a range before
/// them.
fn names_in(line: &str, part: Range<usize>, names: &BTreeSet<&str>) -> Vec<Range<usize>> {
    let is_in_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '#');
    let before = line.get(..part.start).unwrap_or_default();
    let start = before.trim_end_matches(is_in_word);
    let start = start.trim_end_matches('.').len();
    let after = line.get(part.end..).unwrap_or_default();
    let end = part.end + after.find(|c| !is_in_word(c)).unwrap_or(after.len());
    let its = line.get(start..end).unwrap_or_default();
    let places = places_of(names, its).into_iter();
    places.map(|it| start + it.start..start + it.end).collect()
}
