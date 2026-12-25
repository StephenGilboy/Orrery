//! Where a pane is scrolled to. Keys take it there at once (D-54).

use egui::containers::scroll_area::ScrollAreaOutput;
use egui::{Key, ScrollArea};

/// The height of a row of the diff, by which both panes are scrolled.
pub(super) const ROW: f32 = 18.0;
/// How many rows Up and Down go.
const ROWS: f32 = 3.0;
/// How many rows of a page are seen again on the next one.
const AGAIN: f32 = 2.0;

/// How far a pane is scrolled down, as it was last drawn, and where it goes next.
#[derive(Default)]
pub(super) struct Scroll {
    offset: f32,
    /// The offset at the end.
    end: f32,
    height: f32,
    next: Option<f32>,
}

impl Scroll {
    /// Scrolls if it is a key for that.
    pub(super) fn press(&mut self, key: Key) {
        let page = (self.height - AGAIN * ROW).max(ROW);
        let by = match key {
            Key::ArrowUp => -ROWS * ROW,
            Key::ArrowDown => ROWS * ROW,
            Key::PageUp => -page,
            Key::PageDown => page,
            _ => return,
        };
        let from = self.next.unwrap_or(self.offset);
        self.next = Some((from + by).clamp(0.0, self.end));
    }

    /// Goes to where this is in view, from its top to its end, if it isn't.
    pub(super) fn show(&mut self, top: f32, end: f32) {
        if top < self.offset {
            self.next = Some(top);
        } else if end > self.offset + self.height {
            self.next = Some((end - self.height).min(top));
        }
    }

    /// Goes to where this is at the top of a pane so high, or as near to it as its end lets it.
    pub(super) fn go_to(&mut self, top: f32, all: f32, height: f32) {
        self.next = Some(top.min(all - height).max(0.0));
    }

    pub(super) fn back_to_top(&mut self) {
        self.next = Some(0.0);
    }

    /// The area to draw the pane in.
    pub(super) fn area(&mut self, name: &str) -> ScrollArea {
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
    pub(super) fn drawn<T>(&mut self, output: &ScrollAreaOutput<T>) {
        self.offset = output.state.clamped_offset().y;
        self.height = output.inner_rect.height();
        self.end = (output.content_size.y - self.height).max(0.0);
    }
}
