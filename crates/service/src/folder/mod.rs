//! The app's own data folder (D-52, D-91).
//!
//! The window and the server for the Narrator both ask here, so that they agree on where it is.
//! Nobody but its owner can enter a folder that comes from here.

mod error;

use std::env;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, Permissions};
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

pub use error::FolderError;

/// The variable that names another data folder, for a rehearsal.
pub const VARIABLE: &str = "ORRERY_DATA_FOLDER";
/// Below the home folder.
const USUAL: &str = "Library/Application Support/Orrery";
const REPOSITORIES: &str = "repositories";
const OWNER_ONLY: u32 = 0o700;
/// Of the SHA-256 of a checkout's path. Each is two digits.
const KEY_BYTES: usize = 16;

/// The folder that holds all that Orrery keeps. It is there, and only its owner can enter it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataFolder(PathBuf);

impl DataFolder {
    /// The one that `ORRERY_DATA_FOLDER` names, or else the usual one in the home folder. It is
    /// made if it isn't there.
    pub fn find() -> Result<Self, FolderError> {
        Self::choose(env::var_os(VARIABLE), env::home_dir())
    }

    /// The same for this value of the variable and this home folder.
    pub fn choose(variable: Option<OsString>, home: Option<PathBuf>) -> Result<Self, FolderError> {
        match (variable, home) {
            (Some(named), _) => Self::at(Path::new(&named)),
            (None, Some(home)) => Self::at(&home.join(USUAL)),
            (None, None) => Err(FolderError::NoHome),
        }
    }

    /// The one with this path, made if it isn't there. Refuses a path that isn't absolute.
    pub fn at(folder: &Path) -> Result<Self, FolderError> {
        if !folder.is_absolute() {
            return Err(FolderError::NotAbsolute(folder.to_owned()));
        }
        let fail = |error| unavailable(folder, &error);
        let mut builder = DirBuilder::new();
        let made = builder.recursive(true).mode(OWNER_ONLY).create(folder);
        made.map_err(fail)?;
        // It may be a link, and what counts is the folder behind it.
        let real = folder.canonicalize().map_err(fail)?;
        close_to_others(&real)?;
        Ok(Self(real))
    }

    /// Its real path, with no link in it.
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The folder for the files that are kept of the Repository in this checkout, made if it
    /// isn't there. A checkout has the same one whichever path leads to it.
    pub fn of_repository(&self, checkout: &Path) -> Result<PathBuf, FolderError> {
        let real = checkout.canonicalize();
        let real = real.map_err(|error| unavailable(checkout, &error))?;
        let all = folder_in(&self.0, REPOSITORIES)?;
        folder_in(&all, &key(&real))
    }
}

fn key(checkout: &Path) -> String {
    let digest = Sha256::digest(checkout.as_os_str().as_bytes());
    let bytes = digest.iter().take(KEY_BYTES);
    bytes.map(|byte| format!("{byte:02x}")).collect()
}

/// Makes a folder in one that is closed to others already. Refuses anything else that stands
/// there, a link too: it could have been put there while the folder around it was open.
fn folder_in(parent: &Path, name: &str) -> Result<PathBuf, FolderError> {
    let folder = parent.join(name);
    match DirBuilder::new().mode(OWNER_ONLY).create(&folder) {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => {
            return Err(unavailable(&folder, &error));
        }
        _ => {}
    }
    close_to_others(&folder)?;
    Ok(folder)
}

/// Follows no link.
fn close_to_others(folder: &Path) -> Result<(), FolderError> {
    let fail = |error| unavailable(folder, &error);
    let found = fs::symlink_metadata(folder).map_err(fail)?;
    if !found.is_dir() {
        return Err(FolderError::NotAFolder(folder.to_owned()));
    }
    if found.permissions().mode() & 0o7777 != OWNER_ONLY {
        fs::set_permissions(folder, Permissions::from_mode(OWNER_ONLY)).map_err(fail)?;
    }
    Ok(())
}

fn unavailable(folder: &Path, error: &std::io::Error) -> FolderError {
    FolderError::Unavailable {
        folder: folder.to_owned(),
        reason: error.to_string(),
    }
}
