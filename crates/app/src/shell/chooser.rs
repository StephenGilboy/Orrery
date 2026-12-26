use std::path::PathBuf;

use thiserror::Error;

/// Only macOS has a folder chooser that starts no program (D-97).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("There is no folder chooser on this system.")]
pub struct NoChooser;

/// Shows the system's folder chooser until you choose one or close it, which gives none.
///
/// The app has to be running: called from another thread than the main one before that, it panics.
#[cfg(target_os = "macos")]
pub fn choose_folder() -> Result<Option<PathBuf>, NoChooser> {
    let chooser = rfd::FileDialog::new().set_title("Open a git checkout");
    Ok(Some(chooser.pick_folder().unwrap()))
}

/// There is none.
#[cfg(not(target_os = "macos"))]
pub fn choose_folder() -> Result<Option<PathBuf>, NoChooser> {
    Err(NoChooser)
}
