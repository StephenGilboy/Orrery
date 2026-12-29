//! Following what goes into a Function, one press at a time (D-184): where you are on its way and what
//! the card says there. It knows neither the map nor the diff.

mod card;
mod walk;

pub use card::{Card, Piece, Row};
pub use walk::{Main, NoStop, Walk};
