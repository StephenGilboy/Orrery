//! Where a pane is scrolled to. Keys take it there at once (D-54).

use egui::containers::scroll_area::ScrollAreaOutput;
use egui::{Key, ScrollArea, Ui};

/// The height of a row of the diff, by which both panes are scrolled.
pub(crate) const ROW: f32 = 18.0;
/// How many rows Up and Down go.
const ROWS: f32 = 3.0;
/// How many rows of a page are seen again on the next one.
const AGAIN: f32 = 2.0;

/// How far a pane is scrolled down, as it was last drawn, and where it goes next.
pub(crate) struct Scroll {
    offset: f32,
    /// The offset at the end.
    end: f32,
    height: f32,
    next: Option<f32>,
}

/// At the top. egui knows a pane by its name, and would go on where the last one with it was, such
/// as that of another Pull request.
impl Default for Scroll {
    fn default() -> Self {
        Self {
            offset: 0.0,
            end: 0.0,
            height: 0.0,
            next: Some(0.0),
        }
    }
}

impl Scroll {
    /// Scrolls if it is a key for that.
    pub(crate) fn press(&mut self, key: Key) {
        let page = (self.height - AGAIN * ROW).max(ROW);
        let by = match key {
            Key::ArrowUp => -ROWS * ROW,
            Key::ArrowDown => ROWS * ROW,
            Key::PageUp => -page,
            Key::PageDown => page,
            _ => return,
        };
        self.next = Some((self.at() + by).clamp(0.0, self.end));
    }

    /// Goes to where this is in view, from its top to its end, if it isn't.
    pub(crate) fn show(&mut self, top: f32, end: f32) {
        if top < self.offset {
            self.next = Some(top);
        } else if end > self.offset + self.height {
            self.next = Some((end - self.height).min(top));
        }
    }

    /// The same in a pane of this height, which can be another than the last one.
    pub(crate) fn bring(&mut self, top: f32, end: f32, height: f32) {
        self.height = height;
        let at = self.at();
        if top < at {
            self.next = Some(top);
        } else if end > at + height {
            self.next = Some((end - height).min(top));
        }
    }

    /// Goes to where this is at the top, or as near to it as the pane scrolls.
    pub(crate) fn go_to(&mut self, top: f32) {
        self.next = Some(top.clamp(0.0, self.end));
    }

    /// How far down it is, or goes next.
    pub(crate) fn at(&self) -> f32 {
        self.next.unwrap_or(self.offset)
    }

    /// Takes note of how high all of it is and how high the pane is, before it is drawn.
    pub(crate) fn fit(&mut self, all: f32, height: f32) {
        self.end = (all - height).max(0.0);
    }

    pub(crate) fn back_to_top(&mut self) {
        self.next = Some(0.0);
    }

    /// The area to draw the pane in, in this Ui.
    pub(crate) fn area(&mut self, ui: &mut Ui, name: &str) -> ScrollArea {
        if self.next.is_some() {
            // egui takes the end of the last frame for that of this one, and would spring back to
            // it from further down.
            ui.spacing_mut().scroll.kinetic.rubber_band = false;
        }
        let area = ScrollArea::vertical()
            .id_salt(name)
            .auto_shrink(false)
            .min_scrolled_height(0.0);
        match self.next.take() {
            Some(offset) => area.vertical_scroll_offset(offset),
            None => area,
        }
    }

    /// Takes note of how it was drawn.
    pub(crate) fn drawn<T>(&mut self, output: &ScrollAreaOutput<T>) {
        self.offset = output.state.clamped_offset().y;
        self.height = output.inner_rect.height();
        self.end = (output.content_size.y - self.height).max(0.0);
    }
}
