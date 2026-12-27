//! The ids of what the map shows, and the slots that keep a thing at its place.

mod error;
mod id;
mod slots;

pub use error::MapError;
pub use id::BlockId;
pub use slots::{Slot, SlotEntry, SlotTable};
