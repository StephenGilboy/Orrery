//! The whole System in place: every floor of the zoom above the inside of a Function (D-137,
//! D-140).
//!
//! Each open thing has a floor of its own, [`FLOOR_WIDTH`] by [`FLOOR_DEPTH`], and what is in it
//! has its place on that. So a level can be laid out without knowing how deep it is.

mod error;
mod files;
mod floor;
mod folded;
mod functions;
mod pairs;
mod sides;
mod system;
mod thing;

pub use error::WorldError;
pub use floor::{FLOOR_DEPTH, FLOOR_WIDTH, Floor, Place, Rectangle};
pub use folded::folded_things;
pub use sides::{function_in_commits, named_function};
pub use system::place_world;
pub use thing::{Area, Changed, File, Function, Group, LeftOut, Opened, Presence, Thing, World};
