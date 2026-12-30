//! The colours of the new map that nothing else in the window has (D-138).

use egui::Color32;
use service::api::queries::Side;

use super::parts::{CallTo, Part, Shape};
use super::things::Stands;
use crate::look;

/// The cube of a group of Packages.
const GROUP: Color32 = Color32::from_rgb(0x4A, 0x7A, 0xC4);
/// The floor in one.
const GROUP_FLOOR: Color32 = Color32::from_rgb(0x18, 0x2C, 0x4C);
const FILE_FLOOR: Color32 = Color32::from_rgb(0x34, 0x40, 0x52);
const FUNCTION_FLOOR: Color32 = Color32::from_rgb(0x12, 0x38, 0x3C);
/// The ground of a Package on the floor of its group. It lets the floor through.
pub(super) const AREA: Color32 = Color32::from_rgba_unmultiplied_const(0xFF, 0xFF, 0xFF, 0x0D);

/// And that of a band on the floor of a diamond.
pub(super) const BAND: Color32 = Color32::from_rgba_unmultiplied_const(0xFF, 0xFF, 0xFF, 0x18);

/// What goes in and out of a Function.
const SHEET: Color32 = Color32::from_rgb(0x9B, 0x82, 0xDC);
pub(super) const CUBE: Color32 = Color32::from_rgb(0x68, 0x80, 0xA0);
/// One that calls code which isn't known to be in the same File (D-203).
pub(super) const CALL: Color32 = Color32::from_rgb(0x5B, 0x93, 0xE8);
const DIAMOND: Color32 = Color32::from_rgb(0xD6, 0x6C, 0xA0);
/// A step that does something with each of many things.
const ON_MANY: Color32 = Color32::from_rgb(0x54, 0xB8, 0xE2);
/// The arrows from one step to the next.
pub(super) const ARROW: Color32 = Color32::from_rgb(0x7F, 0x9C, 0xC2);
/// What a part's value is bound to, or its Type, below its name.
pub(super) const BOUND_TO: Color32 = Color32::from_rgb(0xA9, 0xBB, 0xD1);
/// Below that, that the call can end there.
pub(super) const CAN_END: Color32 = Color32::from_rgb(0xF0, 0xA6, 0xC8);
/// The sign on a step in which the call can end, and the bar in it.
pub(super) const END: Color32 = look::ON_MAP;
pub(super) const BAR: Color32 = look::MAP;
/// How bright the opening of a funnel is.
const OPENING: f32 = 0.42;

/// The pin of what you left out.
pub(super) const LEFT_OUT: Color32 = Color32::from_rgb(0x8E, 0x9B, 0xAB);

/// How bright a side is that looks to the front, and one that looks to the right (D-138).
const FRONT: f32 = 0.72;
const RIGHT: f32 = 0.56;
/// How bright the floor in a step is.
const FLOOR_IN_STEP: f32 = 0.34;
/// How bright the edge around a top is.
const EDGE: f32 = 1.25;

/// The top of a thing's solid.
pub(super) fn top(of: Stands<'_>) -> Color32 {
    match of {
        Stands::Group(_) => GROUP,
        Stands::File(_) => look::FILE,
        Stands::Function(_) => look::FUNCTION,
    }
}

/// The top of a part's symbol in the Commit on this side.
pub(super) fn symbol(of: &Part, side: Side) -> Color32 {
    match of.kind.shape() {
        Shape::Cube if of.calls(side).is_some_and(CallTo::is_elsewhere) => CALL,
        Shape::Sheet => SHEET,
        Shape::Cube => CUBE,
        Shape::Diamond => DIAMOND,
        Shape::Funnel | Shape::Hexagon | Shape::Wedge => ON_MANY,
    }
}

/// The opening in the top of a funnel.
pub(super) fn opening(top: Color32) -> Color32 {
    shaded(top, OPENING)
}

/// The sign on the top of one.
pub(super) fn sign(of: Stands<'_>) -> Color32 {
    match of {
        Stands::Group(_) | Stands::File(_) => look::SECONDARY_TEXT,
        Stands::Function(_) => Color32::WHITE,
    }
}

/// The floor in a thing.
pub(super) fn floor(of: Stands<'_>) -> Color32 {
    match of {
        Stands::Group(_) => GROUP_FLOOR,
        Stands::File(_) => FILE_FLOOR,
        Stands::Function(_) => FUNCTION_FLOOR,
    }
}

/// The floor in a step: that of the Function in the colour of the step's own top.
pub(super) fn floor_in(of: &Part, side: Side) -> Color32 {
    shaded(symbol(of, side), FLOOR_IN_STEP)
}

/// A side of a solid with a top of this colour. `front` is 1 for one that looks to the front, 0
/// for one that looks to the right, and between them on a round corner.
pub(super) fn side(top: Color32, front: f32) -> Color32 {
    shaded(top, RIGHT + (FRONT - RIGHT) * front)
}

/// The edge around a top.
pub(super) fn edge(top: Color32) -> Color32 {
    shaded(top, EDGE)
}

fn shaded(colour: Color32, by: f32) -> Color32 {
    let [r, g, b, _] = colour.to_array();
    let [r, g, b] = [r, g, b].map(|part| (f32::from(part) * by).round() as u8);
    Color32::from_rgb(r, g, b)
}
