//! The Strata layout: where every Block sits in the Scene.

mod error;
mod grid;
mod id;
mod layout;
mod scene;
mod slots;

pub use error::MapError;
pub use id::BlockId;
pub use layout::{Change, lay_out};
pub use scene::{Block, BlockState, Kinds, Label, PackageState, Plate, PlateName, Scene, Sheet};
pub use slots::{Slot, SlotEntry, SlotTable};
