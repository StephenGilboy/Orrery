//! What happened to each Function: its Function change.
//!
//! A changed line counts for the innermost Function that has it in its doc, signature or body:
//! a removed line for one of the base, an added one for one of the head. It stays with its File
//! if there is none (D-75).

mod error;
mod file;
pub(super) mod holders;
mod unread;

pub use error::FunctionsError;
pub use file::{FileFunctions, function_changes};
pub use unread::leave_out_unread;
