//! The use cases, and the queries that the window and the Narrator read.

pub mod api;
#[cfg(feature = "fixtures")]
pub mod fixtures;
pub mod folder;
pub mod log;
pub mod open;
pub mod snapshot;
pub mod socket;

/// The finished Scene and what it is made of. The Core makes it, and the window only draws it
/// (D-11): it makes none of these itself, but for the id it asks for a Block by.
pub mod map {
    pub use core_rules::map::{
        Block, BlockId, BlockState, Kinds, Label, PackageState, Plate, PlateName, Scene, Sheet,
    };
    pub use core_rules::model::{FunctionEdit, Kind};
}

/// The number of a Step, as the window is given it (FU-0037).
pub mod steps {
    pub use core_rules::steps::StepNumber;
}
