use crate::inside::Symbol;
use crate::world::{FLOOR_DEPTH, FLOOR_WIDTH, Place, Rectangle};

/// How wide a sheet is, and what holds the answer of a band.
const SIDE: f64 = 12.0;
/// What is left free beside either.
const GAP: f64 = 2.0;
/// The part of its share that a sheet is deep, and the most it is.
const SHEET_PART: f64 = 0.52;
const DEEPEST_SHEET: f64 = 9.0;
const SHEET_HEIGHT: f64 = 2.0;

/// So many steps stand in one row, of at least so many columns.
const ONE_ROW: usize = 6;
const FEWEST_COLUMNS: usize = 3;
/// The part of its cell that a symbol can take each way.
const SYMBOL_PART: f64 = 0.7;
/// How deep a symbol is, as a part of its width, so that it has the shape of a floor.
const DEEP: f64 = FLOOR_DEPTH / FLOOR_WIDTH;
/// How high a symbol is, as a part of its width.
const DIAMOND_HEIGHT: f64 = 0.2;
const SYMBOL_HEIGHT: f64 = 0.3;

const WHOLE: Rectangle = Rectangle {
    x: 0.0,
    y: 0.0,
    width: FLOOR_WIDTH,
    depth: FLOOR_DEPTH,
};

/// Where the steps of a Function stand, between what goes in and what comes out.
pub(super) const BETWEEN_SHEETS: Rectangle = Rectangle {
    x: SIDE + GAP,
    width: FLOOR_WIDTH - 2.0 * (SIDE + GAP),
    ..WHOLE
};
/// Where the steps inside another step stand, if it has no ways.
pub(super) const WHOLE_FLOOR: Rectangle = WHOLE;

/// The places of what goes in, along the left edge.
pub(super) fn inputs(count: usize) -> impl Iterator<Item = Place> {
    sheets(0.0, count)
}

/// The place of what comes out, at the right edge.
pub(super) fn output() -> Option<Place> {
    sheets(FLOOR_WIDTH - SIDE, 1).next()
}

fn sheets(x: f64, count: usize) -> impl Iterator<Item = Place> {
    let share = FLOOR_DEPTH / count as f64;
    let depth = (SHEET_PART * share).min(DEEPEST_SHEET);
    (0..count).map(move |at| Place {
        x,
        y: at as f64 * share + (share - depth) / 2.0,
        width: SIDE,
        depth,
        height: SHEET_HEIGHT,
    })
}

/// A piece of a diamond's floor.
pub(super) struct Room {
    pub(super) band: Rectangle,
    pub(super) answer: Rectangle,
    pub(super) steps: Rectangle,
}

/// So many bands, from the back to the front.
pub(super) fn bands(count: usize) -> impl Iterator<Item = Room> {
    let depth = FLOOR_DEPTH / count as f64;
    (0..count).map(move |at| {
        let band = Rectangle {
            y: at as f64 * depth,
            depth,
            ..WHOLE
        };
        Room {
            band,
            answer: Rectangle {
                width: SIDE,
                ..band
            },
            steps: Rectangle {
                x: SIDE + GAP,
                width: FLOOR_WIDTH - SIDE - GAP,
                ..band
            },
        }
    })
}

/// The places of steps with these symbols, in rows that are read like text (D-137).
pub(super) fn in_rows(
    symbols: impl ExactSizeIterator<Item = Symbol>,
    on: Rectangle,
) -> impl Iterator<Item = Place> {
    let count = symbols.len();
    let columns = if count <= ONE_ROW {
        count.max(FEWEST_COLUMNS)
    } else {
        (count as f64 * on.width / on.depth).sqrt().ceil() as usize
    };
    let cell_width = on.width / columns as f64;
    let cell_depth = on.depth / count.div_ceil(columns) as f64;
    let width = SYMBOL_PART * cell_width.min(cell_depth / DEEP);
    let depth = DEEP * width;
    symbols.enumerate().map(move |(at, symbol)| Place {
        x: on.x + (at % columns) as f64 * cell_width + (cell_width - width) / 2.0,
        y: on.y + (at / columns) as f64 * cell_depth + (cell_depth - depth) / 2.0,
        width,
        depth,
        height: width
            * match symbol {
                Symbol::Diamond => DIAMOND_HEIGHT,
                _ => SYMBOL_HEIGHT,
            },
    })
}
