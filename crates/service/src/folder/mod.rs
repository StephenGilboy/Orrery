//! The app's own data folder (D-52, D-91).
//!
//! The window and the server for the Narrator both ask here, so that they agree on where it is.
//! Nobody but its owner can enter a folder that comes from here, and its owner is whoever runs
//! Orrery.

mod error;

use std::env;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, Metadata, Permissions};
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use rustix::process::geteuid;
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
pub struct DataFolder {
    path: PathBuf,
    /// Whose it is, by number: whoever runs Orrery.
    user: u32,
}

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
        let user = geteuid().as_raw();
        close_to_others(&real, user)?;
        Ok(Self { path: real, user })
    }

    /// Its real path, with no link in it.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Looks again, and changes nothing: somebody may have opened it up since, or put another in
    /// its place.
    pub fn refuse_unless_closed(&self) -> Result<(), FolderError> {
        if is_closed(&folder_of(self.user, &self.path)?) {
            return Ok(());
        }
        Err(FolderError::OpenToOthers(self.path.clone()))
    }

    /// The folder for the files that are kept of the Repository in this checkout, made if it
    /// isn't there. A checkout has the same one whichever path leads to it.
    pub fn of_repository(&self, checkout: &Path) -> Result<PathBuf, FolderError> {
        let real = checkout.canonicalize();
        let real = real.map_err(|error| unavailable(checkout, &error))?;
        // Somebody may have opened it up since, or put another in its place.
        close_to_others(&self.path, self.user)?;
        let all = self.folder_in(&self.path, REPOSITORIES)?;
        self.folder_in(&all, &key(&real))
    }

    /// Makes a folder in one that is closed to others already. Refuses anything else that stands
    /// there, a link too: it could have been put there while the folder around it was open.
    fn folder_in(&self, parent: &Path, name: &str) -> Result<PathBuf, FolderError> {
        let folder = parent.join(name);
        match DirBuilder::new().mode(OWNER_ONLY).create(&folder) {
            Err(error) if error.kind() != ErrorKind::AlreadyExists => {
                return Err(unavailable(&folder, &error));
            }
            _ => {}
        }
        close_to_others(&folder, self.user)?;
        Ok(folder)
    }
}

fn key(checkout: &Path) -> String {
    let digest = Sha256::digest(checkout.as_os_str().as_bytes());
    let bytes = digest.iter().take(KEY_BYTES);
    bytes.map(|byte| format!("{byte:02x}")).collect()
}

fn close_to_others(folder: &Path, user: u32) -> Result<(), FolderError> {
    if is_closed(&folder_of(user, folder)?) {
        return Ok(());
    }
    let closed = fs::set_permissions(folder, Permissions::from_mode(OWNER_ONLY));
    closed.map_err(|error| unavailable(folder, &error))
}

/// What is known of this folder. Refuses one that isn't this user's and anything that is no folder,
/// and follows no link.
fn folder_of(user: u32, folder: &Path) -> Result<Metadata, FolderError> {
    let found = fs::symlink_metadata(folder).map_err(|error| unavailable(folder, &error))?;
    if !found.is_dir() {
        return Err(FolderError::NotAFolder(folder.to_owned()));
    }
    // The superuser could close it, and its owner could open it again.
    if found.uid() != user {
        return Err(FolderError::NotYours(folder.to_owned()));
    }
    Ok(found)
}

fn is_closed(folder: &Metadata) -> bool {
    folder.permissions().mode() & 0o7777 == OWNER_ONLY
}

fn unavailable(folder: &Path, error: &std::io::Error) -> FolderError {
    FolderError::Unavailable {
        folder: folder.to_owned(),
        reason: error.to_string(),
    }
}

/// Only the superuser can give a folder away, and the gate need not run as one. So here the
/// folders are ours, and it is somebody else who asks.
#[cfg(test)]
mod tests {
    use super::*;

    /// A new one. An earlier run may have left others.
    fn data_folder() -> DataFolder {
        let names = (0..).map(|at| env::temp_dir().join(format!("orrery-u{at}")));
        let mut new = names.filter(|path| match fs::create_dir(path) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => false,
            made => {
                made.unwrap();
                true
            }
        });
        DataFolder::at(&new.next().unwrap()).unwrap()
    }

    #[test]
    fn a_folder_with_the_right_mode_is_refused_to_anybody_but_its_owner() {
        let owner = data_folder();
        for user in [owner.user.wrapping_add(1), owner.user.wrapping_sub(1)] {
            refused_to(user, &owner);
        }
        fs::remove_dir_all(&owner.path).unwrap();
    }

    fn refused_to(user: u32, owner: &DataFolder) {
        let path = owner.path.clone();
        let other = DataFolder {
            user,
            ..owner.clone()
        };
        let refused = |folder: &Path| FolderError::NotYours(folder.to_owned());
        assert_eq!(other.refuse_unless_closed(), Err(refused(&path)));
        assert_eq!(close_to_others(&path, user), Err(refused(&path)));
        let checkout = Path::new("/");
        let all = path.join(REPOSITORIES);
        assert_eq!(other.of_repository(checkout), Err(refused(&path)));
        assert!(!all.exists());

        // Those inside, as if the data folder itself were theirs.
        let own = owner.of_repository(checkout).unwrap();
        let error = other.folder_in(&path, REPOSITORIES).unwrap_err();
        assert_eq!(error, refused(&all));
        let error = other.folder_in(&all, &key(checkout)).unwrap_err();
        assert_eq!(error, refused(&own));

        // With another mode it is refused as well, and not closed.
        for folder in [&own, &all, &path] {
            fs::set_permissions(folder, Permissions::from_mode(0o755)).unwrap();
            assert_eq!(close_to_others(folder, user), Err(refused(folder)));
            let mode = folder.metadata().unwrap().mode() & 0o7777;
            assert_eq!(mode, 0o755);
        }
        assert_eq!(owner.of_repository(checkout), Ok(own));
        fs::remove_dir_all(&all).unwrap();
    }

    /// Some folder of the system has an owner and a group with two numbers.
    #[test]
    fn the_owner_counts_and_not_the_group() {
        let var = fs::read_dir("/var").unwrap();
        let folders = var.map(|entry| entry.unwrap().path());
        let mut found = folders.map(|path| (path.symlink_metadata().unwrap(), path));
        let of_two = found.find(|(found, _)| found.is_dir() && found.uid() != found.gid());
        let (found, path) = of_two.unwrap();
        assert!(folder_of(found.uid(), &path).is_ok());
        let error = folder_of(found.gid(), &path).unwrap_err();
        assert_eq!(error, FolderError::NotYours(path));
    }
}
