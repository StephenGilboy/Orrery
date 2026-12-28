//! The use cases, and the queries that the window and the Narrator read.

pub mod api;
#[cfg(feature = "fixtures")]
pub mod fixtures;
pub mod folder;
pub mod log;
pub mod open;
pub mod snapshot;
pub mod socket;

/// The id that the window asks for a thing by, and what is said of one.
pub mod map {
    pub use core_rules::map::BlockId;
    pub use core_rules::model::{FunctionEdit, Kind};
}

/// The whole System in place and what it is made of, for the window to draw (D-11). The rest of what
/// stands in it, such as a path or a name, is in [`api`].
pub mod world {
    pub use core_rules::map::BlockId;
    pub use core_rules::model::{GroupKind, Kind};
    pub use core_rules::world::{
        Area, Changed, FLOOR_DEPTH, FLOOR_WIDTH, File, Floor, Function, Group, LeftOut, Place,
        Presence, Rectangle, Thing, World, folded_things,
    };
}

/// What a Pull request touched, for the window to list. The rest of what stands in it, such as a
/// path, a number of lines or what happened to a File, is in [`api`].
pub mod touched {
    pub use core_rules::map::BlockId;
    pub use core_rules::model::{FunctionEdit, Kind};
    pub use core_rules::touched::{
        ChangedLines, Folder, PackageName, StepFiles, Touched, TouchedFile, TouchedFunction,
        TouchedPackage,
    };
    pub use core_rules::world::Presence;
}

/// The number of a Step, as the window is given it (FU-0037).
pub mod steps {
    pub use core_rules::steps::StepNumber;
}
