//! How text from outside is written in the panes: names and titles from the Repository, what the
//! Narrator says, and the diff (D-95).

use std::collections::BTreeMap;

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Stroke, Ui, Vec2};

use crate::look;
use crate::strata::marks;

/// Letters to try a character after. The text font lacks the second and the code font the third,
/// and a mark after such a letter can be dropped though the font has it.
const BEFORE: [char; 3] = ['a', 'ℂ', 'ḯ'];

/// Which characters one font can draw by themselves, and how wide each is.
pub(super) struct Letters {
    font: FontId,
    pixels_per_point: f32,
    known: BTreeMap<char, Option<f32>>,
}

impl Letters {
    /// Nothing is tried yet.
    pub(super) fn new(font: FontId) -> Self {
        Self {
            font,
            pixels_per_point: 0.0,
            known: BTreeMap::new(),
        }
    }

    /// The width of a character by itself. None if it stands as its number.
    pub(super) fn width(&mut self, ui: &Ui, c: char) -> Option<f32> {
        if self.pixels_per_point != ui.pixels_per_point() {
            self.pixels_per_point = ui.pixels_per_point();
            self.known.clear();
        }
        let font = &self.font;
        let known = self.known.entry(c);
        *known.or_insert_with(|| tried(ui, font, c))
    }

    /// The text on one line, with the number of each character that can't be drawn.
    pub(super) fn drawn(&mut self, ui: &Ui, text: &str, color: Color32) -> LayoutJob {
        let mut job = LayoutJob::default();
        let plain = TextFormat::simple(self.font.clone(), color);
        let mut piece = String::new();
        for c in text.chars() {
            if self.width(ui, c).is_some() {
                piece.push(c);
            } else {
                job.append(&std::mem::take(&mut piece), 0.0, plain.clone());
                job.append(&marks::number(c), 0.0, number(self.font.clone()));
            }
        }
        job.append(&piece, 0.0, plain);
        job
    }
}

/// How the number of a character looks, so that it isn't taken for the same letters in the text.
fn number(font: FontId) -> TextFormat {
    TextFormat {
        underline: Stroke::new(1.0, look::MAIN_BUTTON),
        ..TextFormat::simple(font, look::MAIN_BUTTON)
    }
}

/// Goes by what egui makes of the character, not by a list: it leaves some marks out that a font
/// has, and draws one box for every letter that none has.
fn tried(ui: &Ui, font: &FontId, c: char) -> Option<f32> {
    if c == ' ' {
        return Some(ui.fonts_mut(|fonts| fonts.glyph_width(font, c)));
    }
    if marks::is_mark(c) || !ui.fonts_mut(|fonts| fonts.has_glyph(font, c)) {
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
pub(super) fn told(text: &str) -> String {
    let told = |c: char| {
        if marks::is_mark(c) || (c.is_whitespace() && c != ' ') {
            marks::number(c)
        } else {
            c.to_string()
        }
    };
    text.chars().map(told).collect()
}

#[cfg(test)]
mod tests;
