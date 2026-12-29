//! How text from outside is written in the panes: names and titles from the Repository, what the
//! Narrator says, and the diff (D-95).

use std::collections::BTreeMap;

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Stroke, Ui, Vec2};

use super::draw::fit;
use super::rows::TAB;
use crate::look;
use crate::look::marks;

/// Letters to try a character after. The text font lacks the second, and a mark after such a
/// letter can be dropped though the font has it. The code font drops none for that reason.
const BEFORE: [char; 2] = ['a', 'ℂ'];

/// How many letters of one line are in the accessibility tree (D-95).
pub(crate) const TOLD: usize = 10_000;

/// How many letters at the end of a text are tried on one row. More fit in no pane.
const TRIED: usize = 1_000;

/// Below this are the letters of nearly all languages in use, and the signs. What is above it, such
/// as pictures, is rare in a name.
const COMMON: usize = 0x1_0000;

/// Which characters one font can draw by themselves, and how wide each is.
pub(crate) struct Letters {
    font: FontId,
    pixels_per_point: f32,
    /// By their number, for those below [`COMMON`]. None if it wasn't tried yet. A row can need the
    /// widths of thousands of letters in a frame, and this is much quicker than the other.
    common: Vec<Option<Option<f32>>>,
    rare: BTreeMap<char, Option<f32>>,
}

impl Letters {
    /// Nothing is tried yet.
    pub(crate) fn new(font: FontId) -> Self {
        Self {
            font,
            pixels_per_point: 0.0,
            common: Vec::new(),
            rare: BTreeMap::new(),
        }
    }

    /// The width of a character by itself. None if it stands as its number.
    pub(crate) fn width(&mut self, ui: &Ui, c: char) -> Option<f32> {
        if self.pixels_per_point != ui.pixels_per_point() {
            self.pixels_per_point = ui.pixels_per_point();
            self.common.clear();
            self.rare.clear();
        }
        let font = &self.font;
        let number = u32::from(c) as usize;
        if number >= COMMON {
            let known = self.rare.entry(c);
            return *known.or_insert_with(|| tried(ui, font, c));
        }
        if number >= self.common.len() {
            self.common.resize(number + 1, None);
        }
        let known = self.common.get_mut(number)?;
        *known.get_or_insert_with(|| tried(ui, font, c))
    }

    /// The text on one line, with the number of each character that can't be drawn.
    pub(crate) fn drawn(&mut self, ui: &Ui, text: &str, color: Color32) -> LayoutJob {
        let mut job = LayoutJob::default();
        let format = self.format(color);
        self.add(ui, &mut job, text, 0.0, &format);
        job
    }

    /// How text in this colour looks in the font.
    pub(crate) fn format(&self, color: Color32) -> TextFormat {
        TextFormat::simple(self.font.clone(), color)
    }

    /// Adds the text to a line in this format, which is one of [`Self::format`] with more to it,
    /// and with so much free before it.
    pub(crate) fn add(
        &mut self,
        ui: &Ui,
        job: &mut LayoutJob,
        text: &str,
        mut free: f32,
        format: &TextFormat,
    ) {
        let mut piece = String::new();
        for c in text.chars() {
            if self.width(ui, c).is_some() {
                piece.push(c);
                continue;
            }
            if !piece.is_empty() {
                job.append(&std::mem::take(&mut piece), free, format.clone());
                free = 0.0;
            }
            job.append(&marks::number(c), free, number(format.clone()));
            free = 0.0;
        }
        job.append(&piece, free, format.clone());
    }

    /// The same, but a text that is wider than this loses its start, with `…` in its place: what
    /// tells two long names apart is at their end (D-113). A number is there whole or not at all.
    pub(crate) fn end(&mut self, ui: &Ui, text: &str, color: Color32, width: f32) -> LayoutJob {
        let back: Vec<_> = text.char_indices().rev().take(TRIED + 1).collect();
        // About how many fit, by the width of each. egui moves some of them a little.
        let cell = self.width(ui, '0').unwrap_or_default();
        let mut left = width - self.width(ui, '…').unwrap_or_default();
        let near = back.iter().take(TRIED).take_while(|(_, c)| {
            let wide = self.width(ui, *c);
            left -= wide.unwrap_or_else(|| marks::number(*c).len() as f32 * cell);
            left >= 0.0
        });
        let near = near.count();
        if back.len() <= TRIED && near + 1 >= back.len() / 2 {
            let whole = self.drawn(ui, text, color);
            if is_whole(ui, &whole, width) {
                return whole;
            }
        }
        let mut cut = |letters: usize| {
            let from = letters.checked_sub(1).and_then(|last| back.get(last));
            let end = from.and_then(|(from, _)| text.get(*from..));
            self.drawn(ui, &format!("…{}", end.unwrap_or_default()), color)
        };
        let most = back.len().min(TRIED);
        let mut fits = |letters: usize| is_whole(ui, &cut(letters), width);
        let mut fit = near;
        while fit > 0 && !fits(fit) {
            fit -= 1;
        }
        while fit < most && fits(fit + 1) {
            fit += 1;
        }
        cut(fit)
    }
}

impl Letters {
    /// How long a text is as [`Self::row`] writes it.
    pub(crate) fn length(&mut self, ui: &Ui, text: &str) -> f32 {
        self.length_within(ui, text, f32::INFINITY)
    }

    /// The same, but of a text that is longer than this only so much that it is known to be.
    pub(crate) fn length_within(&mut self, ui: &Ui, text: &str, room: f32) -> f32 {
        let cell = self.width(ui, '0').unwrap_or_default();
        let mut sum = 0.0;
        for c in text.chars() {
            if sum > room {
                break;
            }
            sum += match self.width(ui, c) {
                _ if c == '\t' => TAB.len() as f32 * cell,
                Some(width) => width,
                None => marks::number(c).len() as f32 * cell,
            };
        }
        sum
    }

    /// The pieces of a row of a diff, each with its place from the start of the row. A letter
    /// that the font of the code lacks comes from another one, where two beside each other can be
    /// wider than each alone. So each is a piece by itself.
    pub(super) fn row(&mut self, ui: &Ui, text: &str, color: Color32) -> Vec<(f32, LayoutJob)> {
        let plain = TextFormat::simple(self.font.clone(), color);
        let cell = self.width(ui, '0').unwrap_or_default();
        let mut pieces = Vec::new();
        let (mut at, mut letters) = (0.0, String::new());
        let mut end = 0.0;
        for c in text.chars() {
            let width = self.width(ui, c);
            if c == '\t' {
                letters.push_str(TAB);
                end += TAB.len() as f32 * cell;
                continue;
            }
            if width == Some(cell) {
                letters.push(c);
                end += cell;
                continue;
            }
            let (text, format) = match width {
                Some(_) => (c.to_string(), plain.clone()),
                None => (marks::number(c), number(plain.clone())),
            };
            let before = std::mem::take(&mut letters);
            pieces.push((at, one_piece(before, plain.clone())));
            at = end;
            end += width.unwrap_or(text.len() as f32 * cell);
            pieces.push((at, one_piece(text, format)));
            at = end;
        }
        pieces.push((at, one_piece(letters, plain)));
        pieces.retain(|(_, piece)| !piece.is_empty());
        pieces
    }
}

/// Whether all of it is on one row of this width.
fn is_whole(ui: &Ui, job: &LayoutJob, width: f32) -> bool {
    !ui.painter().layout_job(fit(job.clone(), width, 1)).elided
}

fn one_piece(text: String, format: TextFormat) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.append(&text, 0.0, format);
    job
}

/// How the number of a character looks, so that it isn't taken for the same letters in the text.
fn number(of: TextFormat) -> TextFormat {
    // On the dark of a part of a line the usual colour can hardly be read.
    let color = if of.color == look::PANE {
        look::PANE
    } else {
        look::MAIN_BUTTON
    };
    TextFormat {
        color,
        underline: Stroke::new(1.0, color),
        ..of
    }
}

/// Goes by what egui makes of the character, not by a list: it leaves some marks out that a font
/// has, and draws one box for every letter that none has.
fn tried(ui: &Ui, font: &FontId, c: char) -> Option<f32> {
    if c == ' ' {
        return Some(ui.fonts_mut(|fonts| fonts.glyph_width(font, c)));
    }
    if !ui.fonts_mut(|fonts| fonts.has_glyph(font, c)) {
        return None;
    }
    let widths = BEFORE.map(|before| {
        let text = format!("{before}{c}b");
        let galley = ui.fonts_mut(|fonts| fonts.layout_no_wrap(text, font.clone(), look::TEXT));
        let glyph = galley.rows.first()?.glyphs.get(1)?;
        let is_drawn = glyph.uv_rect.size != Vec2::ZERO && glyph.advance_width > 0.0;
        is_drawn.then_some(glyph.advance_width)
    });
    let [width, others @ ..] = widths;
    others
        .iter()
        .all(Option::is_some)
        .then_some(width)
        .flatten()
}

/// The text for the accessibility tree: with the number of each mark and of each blank that isn't
/// a space, and all other letters as they are.
pub(crate) fn told(text: &str) -> String {
    // The first range is a short cut: none of those has a number.
    let has_number =
        |c: char| !matches!(c, ' '..='~') && (marks::is_mark(c) || (c.is_whitespace() && c != ' '));
    let mut told = String::with_capacity(text.len());
    for piece in text.split_inclusive(has_number) {
        let last = piece.chars().next_back().filter(|c| has_number(*c));
        let before = last.and_then(|c| piece.strip_suffix(c));
        told.push_str(before.unwrap_or(piece));
        told.extend(last.map(marks::number));
    }
    told
}

/// The first letters of a text that has more than are told of one.
pub(crate) fn cut(text: &str) -> Option<&str> {
    // Nearly none is so long, and the length is known.
    let end = (text.len() > TOLD).then(|| text.char_indices().nth(TOLD));
    end.flatten().and_then(|(end, _)| text.get(..end))
}

/// The start of a text for the accessibility tree, or all of it if it isn't too long.
pub(crate) fn told_start(text: &str) -> String {
    let start = cut(text);
    let mut told = told(&start.unwrap_or(text).replace('\t', TAB));
    if start.is_some() {
        told.push('…');
    }
    told
}

#[cfg(test)]
pub(in crate::panels) mod tests;
