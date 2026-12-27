//! The Strata layout: where every Block sits in the Scene.

mod error;
mod grid;
mod id;
mod label;
mod layout;
mod scene;
mod slots;

pub use error::MapError;
pub use id::BlockId;
pub use label::Label;
pub(crate) use layout::lines_by_package;
pub use layout::{Change, lay_out};
pub use scene::{Block, BlockState, Kinds, PackageState, Plate, PlateName, Scene, Sheet};
pub use slots::{Slot, SlotEntry, SlotTable};
