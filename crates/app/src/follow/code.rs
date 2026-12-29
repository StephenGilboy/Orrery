//! The whole code of the Function beside the map while something is followed (D-184). The diff
//! leaves out lines that the walk stops at.

use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;

use egui::accesskit::Role;
use egui::{Align2, Color32, FontId, Rect, Sense, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use service::api::LineRange;
use service::api::inside::places_of;
use service::api::queries::{FunctionSource, Side};

use crate::look;
use crate::panels::letters::{Letters, told, told_start};
use crate::panels::rows::Sizes;
use crate::panels::scroll::{ROW, Scroll};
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
    /// The Function in the version that is shown.
    Code(&'a Arc<FunctionSource>),
    /// It has none, for this reason in a sentence.
    None(&'a str),
}

/// The pane with the code, and where it is scrolled to.
pub struct Code {
    letters: Letters,
    names: Letters,
    scroll: Scroll,
    fitted: Option<Fitted>,
    /// The lines that were lit last, with the version that has them.
    lit: Option<(Side, LineRange)>,
}

impl Default for Code {
    fn default() -> Self {
        Self {
            letters: Letters::new(look::code(SIZE)),
            names: Letters::new(look::code(13.0)),
            scroll: Scroll::default(),
            fitted: None,
            lit: None,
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

    /// The rows of these lines of the File.
    fn rows_of_lines(&self, lines: LineRange) -> Range<usize> {
        let before = self.source.function.lines.first().get();
        let at = |line: u32| line.saturating_sub(before) as usize;
        let first = self.rows_of(at(lines.first().get())).start;
        first..self.rows_of(at(lines.last().get())).end
    }
}

impl Code {
    /// Draws it in all the room that there is, with these lines lit and in view, and in them these
    /// names more strongly.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        shown: Shown<'_>,
        lit: Option<LineRange>,
        names: &BTreeSet<&str>,
    ) {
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
        match shown {
            Shown::Code(source) => {
                let name = told(source.function.id.name.as_str());
                let its = format!("Code of {name}");
                pane.widget_info(|| WidgetInfo::labeled(Role::Group, true, &its));
                for key in panels::keys(&ui, &[pane.id]) {
                    self.scroll.press(key);
                }
                self.title(&mut ui, source, all.with_max_y(all.min.y + TITLE));
                self.lines(
                    &mut ui,
                    source,
                    all.with_min_y(all.min.y + TITLE),
                    lit,
                    names,
                );
            }
            Shown::None(why) => {
                pane.widget_info(|| WidgetInfo::labeled(Role::Group, true, "Code"));
                self.fitted = None;
                let inside = UiBuilder::new().max_rect(all.shrink(20.0));
                let mut place = ui.new_child(inside);
                let job = draw::plain(why, look::text(14.0), look::TEXT);
                let width = place.available_width();
                draw::write(&mut place, fit(job, width, usize::MAX), why);
            }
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

    fn lines(
        &mut self,
        ui: &mut Ui,
        source: &Arc<FunctionSource>,
        room: Rect,
        lit: Option<LineRange>,
        names: &BTreeSet<&str>,
    ) {
        let old = self.fitted.take();
        let is_fitted = old
            .as_ref()
            .is_some_and(|its| its.is_of(ui, source, room.width()));
        let fitted = match old {
            Some(old) if is_fitted => old,
            old => {
                let new = Fitted::new(ui, &mut self.letters, source, room.width());
                // At another width the line at the top stays there.
                let same = old.filter(|old| Arc::ptr_eq(&old.source, source));
                if let Some(old) = same {
                    let line = old.line_at((self.scroll.at() / ROW) as usize);
                    self.scroll
                        .fit(new.starts.len() as f32 * ROW, room.height());
                    self.scroll.go_to(new.rows_of(line).start as f32 * ROW);
                }
                new
            }
        };
        self.scroll
            .fit(fitted.starts.len() as f32 * ROW, room.height());
        let lit_rows = lit.map(|lit| fitted.rows_of_lines(lit));
        let now = lit.map(|lit| (source.side, lit));
        if now != self.lit {
            self.lit = now;
            if let Some(rows) = &lit_rows {
                self.scroll.bring(
                    rows.start as f32 * ROW,
                    rows.end as f32 * ROW,
                    room.height(),
                );
            }
        }
        let mut inside = ui.new_child(UiBuilder::new().max_rect(room));
        inside.shrink_clip_rect(room);
        let area = self.scroll.area(&mut inside, "code");
        let letters = &mut self.letters;
        let output = area.show_viewport(&mut inside, |ui, view| {
            ui.set_width(room.width());
            ui.set_height(fitted.starts.len() as f32 * ROW);
            let first = (view.min.y / ROW).floor();
            let above = view.min.y - first * ROW;
            let last = (view.max.y / ROW).ceil() as usize;
            let mut line = fitted.line_at(first as usize);
            while let Some((bytes, _)) = fitted.lines.get(line) {
                let rows = fitted.rows_of(line);
                if rows.start >= last {
                    break;
                }
                let top = room.min.y + (rows.start as f32 - first) * ROW - above;
                let place = Rect::from_min_size(
                    pos2(room.min.x, top),
                    vec2(room.width(), rows.len() as f32 * ROW),
                );
                let text = source.text.get(bytes.clone()).unwrap_or_default();
                let is_lit = lit_rows
                    .as_ref()
                    .is_some_and(|lit| lit.contains(&rows.start));
                let its = Line {
                    fitted: &fitted,
                    at: line,
                    text,
                    is_lit,
                };
                its.draw(ui, letters, place, names);
                line += 1;
            }
        });
        self.scroll.drawn(&output);
        self.fitted = Some(fitted);
    }
}

/// A line that is in view.
struct Line<'a> {
    fitted: &'a Fitted,
    /// Counted from the first of the Function.
    at: usize,
    text: &'a str,
    is_lit: bool,
}

impl Line<'_> {
    fn draw(&self, ui: &Ui, letters: &mut Letters, place: Rect, names: &BTreeSet<&str>) {
        let source = &self.fitted.source;
        let number = u64::from(source.function.lines.first().get()) + self.at as u64;
        let is_in = |lines: &LineRange| {
            (u64::from(lines.first().get())..=u64::from(lines.last().get())).contains(&number)
        };
        let is_changed = source.changed.iter().any(is_in);
        let (behind, color, sign) = match source.side {
            _ if !is_changed => (look::PANE, look::TEXT, " "),
            Side::Base => (look::REMOVED, look::REMOVED_TEXT, "-"),
            Side::Head => (look::ADDED, look::ADDED_TEXT, "+"),
        };
        let painter = ui.painter();
        // The sign keeps the colour that says whether it is new or gone.
        let of_sign = color;
        let (behind, color) = if self.is_lit {
            (look::LIT, look::TEXT)
        } else {
            (behind, color)
        };
        painter.rect_filled(place, 0, behind);
        if self.is_lit {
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
        let names = if self.is_lit {
            places_of(names, self.text)
        } else {
            vec![]
        };
        let rows = fitted.rows_of(self.at);
        let starts = fitted.starts.get(rows).unwrap_or_default();
        let ends = starts.iter().skip(1).copied().chain([self.text.len()]);
        for (row, (start, end)) in starts.iter().copied().zip(ends).enumerate() {
            let corner = place.min + vec2(fitted.text, row as f32 * ROW);
            if !ui.is_rect_visible(Rect::from_min_size(corner, vec2(1.0, ROW))) {
                continue;
            }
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
                painter.rect_filled(behind, 2, NAME);
            }
            for (x, piece) in letters.row(ui, text(start..end), color) {
                let galley = painter.layout_job(piece);
                let y = (ROW - galley.size().y) / 2.0;
                painter.galley(corner + vec2(x, y), galley, color);
            }
        }
        let told_line = ui.interact(place, ui.scope_id().with(self.at), Sense::hover());
        let words = format!("{number}{sign} {}", told_start(self.text));
        told_line.widget_info(|| WidgetInfo::labeled(Role::Label, true, words.as_str()));
    }
}
