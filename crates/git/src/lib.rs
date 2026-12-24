//! Reads a Repository's objects directly. It never runs git (D-35).

pub mod changes;
pub mod commits;
#[cfg(feature = "fixtures")]
pub mod fixtures;
pub mod repo;
