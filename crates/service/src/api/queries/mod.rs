//! What only reads. No query waits for a command, for an opening or for another query (D-92,
//! D-94).

mod commits;
mod error;

pub use error::CommitsError;
