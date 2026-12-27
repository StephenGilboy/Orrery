//! Opening a Repository, and its trees, blobs and short ids.
//!
//! Somebody else wrote what is read here. Nothing it names is run or followed, and every object
//! is compared with its id (D-67).

mod blob;
mod error;
mod objects;
mod open;
mod short_id;
mod tree;

pub use blob::Blob;
pub use error::RepoError;
pub use objects::ByteCount;
pub use open::Repository;
pub use tree::{FileMode, LeftOut, Tree, TreeFile};
