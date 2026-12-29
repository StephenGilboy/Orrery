//! What the open Pull request touched, as a list that opens and closes (D-181).
//!
//! It knows neither the diff nor the map. The window tells it where the diff was led to.

mod draw;
mod list;
mod opened;
mod rows;
mod words;

pub use list::{LedTo, List, Pressed};
pub use opened::Opened;
pub use rows::{Key, Row, Rows, Thing, others, rows, way_to};
