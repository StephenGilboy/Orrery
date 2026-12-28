//! How the text of a Narration or of a message is drawn, by its marks (D-126, D-132).

use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat};
use egui::{CornerRadius, FontId, Galley, Margin, Pos2, Rect, Ui, Vec2, pos2, vec2};

use super::draw::{ROUND, fit};
use super::letters::Letters;
use super::marks::{self, Block, Look, Piece, told_of};
use crate::look;

/// How high the letters and the rows are.
const HEADLINE: (f32, f32) = (18.0, 25.0);
const LABEL: (f32, f32) = (13.0, 18.0);
const TEXT: (f32, f32) = (15.0, 23.0);
/// How much smaller code is than the text around it, and how high the rows of a block are.
const CODE_LESS: f32 = 1.5;
const CODE_ROW: f32 = 20.0;

/// What is free in place of blank lines.
const FREE: f32 = 14.0;
/// What is free above an item and a label without a blank line there.
const ABOVE: f32 = 4.0;
/// How far in the text of an item starts at least, and what is free after a long number.
const ITEM: f32 = 16.0;
const AFTER_NUMBER: f32 = 4.0;
/// What of the grey is free around the code of a block.
const IN_BLOCK: Vec2 = vec2(8.0, 6.0);
/// The same at the sides of code in a line.
const BESIDE_CODE: f32 = 3.0;

/// The fonts of one kind of line.
struct Style {
    row: f32,
    plain: Letters,
    bold: Letters,
    code: Letters,
}

impl Style {
    fn new((size, row): (f32, f32), plain: fn(f32) -> FontId) -> Self {
        Self {
            row,
            plain: Letters::new(plain(size)),
            bold: Letters::new(look::semibold(size)),
            code: Letters::new(look::code(size - CODE_LESS)),
        }
    }

    /// The pieces of a line, one after the other.
    fn line(&mut self, ui: &Ui, pieces: &[Piece]) -> LayoutJob {
        let mut job = LayoutJob::default();
        let mut free = 0.0;
        for (i, piece) in pieces.iter().enumerate() {
            let is_code = piece.look == Look::Code;
            // The first letter stands at the edge, as on the rows below, and the grey goes over it.
            if is_code && i > 0 {
                free += BESIDE_CODE;
            }
            let letters = match piece.look {
                Look::Plain => &mut self.plain,
                Look::Bold => &mut self.bold,
                Look::Code => &mut self.code,
            };
            let mut format = letters.format(look::TEXT);
            format.line_height = Some(self.row);
            if is_code {
                format = on_grey(format);
            }
            letters.add(ui, &mut job, &piece.text, free, &format);
            free = if is_code { BESIDE_CODE } else { 0.0 };
        }
        job
    }
}

/// The grey takes no room, so it is one shape behind all sections of a piece.
fn on_grey(format: TextFormat) -> TextFormat {
    TextFormat {
        background: look::CODE,
        background_corner_radius: CornerRadius::same(ROUND),
        expand_bg: BESIDE_CODE,
        // Above and below it grows by less, or it would reach the next row.
        background_margin: Margin::symmetric(0, -2),
        ..format
    }
}

/// A line or a block of code, ready for egui, which keeps it laid out.
struct Part {
    job: LayoutJob,
    /// Where it starts, from the left.
    left: f32,
    /// What is free above it.
    above: f32,
    /// What stands before the text of an item.
    mark: Option<LayoutJob>,
    is_block: bool,
}

/// The text that was drawn last, and what was made of it.
struct Made {
    text: String,
    width: f32,
    pixels_per_point: f32,
    parts: Vec<Part>,
    told: String,
}

/// Draws the text of a Narration, or of a message. What it makes of it stays until the text, the
/// width or the scale is another.
pub(super) struct Explanation {
    headline: Style,
    label: Style,
    text: Style,
    read: fn(&str) -> Vec<Block>,
    made: Option<Made>,
}

/// Where everything stands, from the top left corner.
pub(super) struct Laid {
    texts: Vec<(Pos2, Arc<Galley>)>,
    greys: Vec<Rect>,
    /// How large all of it is.
    pub(super) size: Vec2,
    /// What a screen reader is told.
    pub(super) told: String,
}

impl Laid {
    /// Draws what is in view of it, with its corner here. None of it can be pressed or get the
    /// focus.
    pub(super) fn draw(self, ui: &Ui, at: Pos2) {
        let painter = ui.painter();
        for grey in self.greys {
            let grey = grey.translate(at.to_vec2());
            if ui.is_rect_visible(grey) {
                painter.rect_filled(grey, ROUND, look::CODE);
            }
        }
        for (place, text) in self.texts {
            let place = at + place.to_vec2();
            if ui.is_rect_visible(Rect::from_min_size(place, text.size())) {
                painter.galley(place, text, look::TEXT);
            }
        }
    }
}

impl Explanation {
    /// Of a Narration. Nothing is made yet.
    pub(super) fn new() -> Self {
        Self::by(marks::blocks)
    }

    /// Of the message of a Commit, or a section of it.
    pub(super) fn of_message() -> Self {
        Self::by(marks::message)
    }

    fn by(read: fn(&str) -> Vec<Block>) -> Self {
        Self {
            headline: Style::new(HEADLINE, look::semibold),
            label: Style::new(LABEL, look::semibold),
            text: Style::new(TEXT, look::text),
            read,
            made: None,
        }
    }

    /// Lays the text out in this width.
    pub(super) fn lay_out(&mut self, ui: &Ui, text: &str, width: f32) -> Laid {
        let pixels_per_point = ui.pixels_per_point();
        let made = self.made.take().filter(|made| {
            made.text == text && made.width == width && made.pixels_per_point == pixels_per_point
        });
        let made = made.unwrap_or_else(|| {
            let blocks = (self.read)(text);
            Made {
                text: text.to_owned(),
                width,
                pixels_per_point,
                parts: self.parts(ui, &blocks, width),
                told: told_of(&blocks),
            }
        });
        place(ui, self.made.insert(made))
    }

    /// A line of text by itself, such as a note.
    pub(super) fn line(&mut self, ui: &Ui, pieces: &[Piece]) -> LayoutJob {
        self.text.line(ui, pieces)
    }

    fn parts(&mut self, ui: &Ui, blocks: &[Block], width: f32) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut free = None;
        for block in blocks {
            let mut left = 0.0;
            let mut mark = None;
            let job = match block {
                Block::Free => {
                    free = Some(FREE);
                    continue;
                }
                Block::Headline(pieces) => self.headline.line(ui, pieces),
                Block::Label(pieces) => self.label.line(ui, pieces),
                Block::Text(pieces) => self.text.line(ui, pieces),
                Block::Item(its, pieces) => {
                    let its = [Piece {
                        look: Look::Plain,
                        text: its.clone(),
                    }];
                    let its = self.text.line(ui, &its);
                    let its_width = ui.painter().layout_job(its.clone()).size().x;
                    left = ITEM.max(its_width + AFTER_NUMBER);
                    mark = Some(its);
                    self.text.line(ui, pieces)
                }
                Block::Code(lines) => {
                    left = IN_BLOCK.x;
                    self.block(ui, lines)
                }
            };
            let is_block = matches!(block, Block::Code(_));
            let is_apart = matches!(block, Block::Label(_) | Block::Item(..)) && !parts.is_empty();
            let above = free.take();
            let room = width - left - if is_block { IN_BLOCK.x } else { 0.0 };
            parts.push(Part {
                job: fit(job, room, usize::MAX),
                left,
                above: above.unwrap_or(if is_apart { ABOVE } else { 0.0 }),
                mark,
                is_block,
            });
        }
        parts
    }

    /// Lines of code, whose breaks stay.
    fn block(&mut self, ui: &Ui, lines: &str) -> LayoutJob {
        let letters = &mut self.text.code;
        let mut format = letters.format(look::TEXT);
        format.line_height = Some(CODE_ROW);
        let mut job = LayoutJob::default();
        for (i, line) in lines.split('\n').enumerate() {
            if i > 0 {
                job.append("\n", 0.0, format.clone());
            }
            letters.add(ui, &mut job, line, 0.0, &format);
        }
        job
    }
}

/// Puts the parts below each other. egui has them laid out since the last frame, and does it
/// again by itself when it has thrown its letters away, so what it gives isn't kept here.
fn place(ui: &Ui, made: &Made) -> Laid {
    let painter = ui.painter();
    let mut texts = Vec::new();
    let mut greys = Vec::new();
    let mut y = 0.0;
    for part in &made.parts {
        y += part.above;
        let around = if part.is_block { IN_BLOCK.y } else { 0.0 };
        let text = painter.layout_job(part.job.clone());
        let end = y + text.size().y + 2.0 * around;
        if part.is_block {
            greys.push(Rect::from_min_max(pos2(0.0, y), pos2(made.width, end)));
        }
        if let Some(mark) = &part.mark {
            texts.push((pos2(0.0, y), painter.layout_job(mark.clone())));
        }
        texts.push((pos2(part.left, y + around), text));
        y = end;
    }
    Laid {
        texts,
        greys,
        size: vec2(made.width, y),
        told: made.told.clone(),
    }
}

#[cfg(test)]
mod tests;
