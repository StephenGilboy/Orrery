use std::path::PathBuf;

use thiserror::Error;

/// Why there is no folder to keep things in.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FolderError {
    /// The path given for the data folder could mean another place for each program that reads it.
    #[error("the data folder has to be an absolute path, and {0:?} is not one")]
    NotAbsolute(PathBuf),
    /// No path was given, and the system doesn't know the home folder.
    #[error("there is no home folder to keep the data in")]
    NoHome,
    /// A file or a link stands where the folder should be.
    #[error("{} is not a folder", .0.display())]
    NotAFolder(PathBuf),
    /// It can't be made, looked at or closed to others.
    #[error("the folder {} can't be used: {reason}", folder.display())]
    Unavailable {
        /// The folder.
        folder: PathBuf,
        /// What stands in the way, in the words of the system.
        reason: String,
    },
}
