//! The Strata layout: where every Block sits in the Scene.

mod error;
mod id;
mod slots;

pub use error::MapError;
pub use id::BlockId;
pub use slots::{Slot, SlotEntry, SlotTable};
