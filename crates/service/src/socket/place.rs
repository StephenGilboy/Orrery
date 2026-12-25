use std::fs::{self, File, FileType, OpenOptions, Permissions, TryLockError};
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

use super::SocketError;
use crate::folder::DataFolder;

/// Its name in the data folder (D-52).
const SOCKET: &str = "narrator.sock";
/// The name of the file that says who listens.
const LOCK: &str = "narrator.lock";
const OWNER_ONLY: u32 = 0o600;

/// Where the socket is, whether or not anybody listens.
pub fn path_in(data: &DataFolder) -> PathBuf {
    data.path().join(SOCKET)
}

/// The socket, bound and nobody else's. Whoever connects waits until it is served.
///
/// When it is dropped, its file goes.
#[derive(Debug)]
pub struct Socket {
    // Dropped in this order. While the listener is open no other file can have its inode, so
    // the file at the path can be told from one that took its place.
    file: SocketFile,
    listener: UnixListener,
}

impl Socket {
    /// The most bytes its path can have. It is what macOS takes, and the same everywhere.
    pub const LONGEST_PATH: usize = 103;

    /// Listens in this folder, unless another Orrery does. A socket that a crash left there is
    /// replaced, and anything else that stands in its place is left as it is.
    ///
    /// The folder is looked at first, and never changed: from the moment that the socket is there
    /// everybody who can enter the folder can connect, on some systems whatever its own mode.
    pub fn bind(data: &DataFolder) -> Result<Self, SocketError> {
        let path = path_in(data);
        let bytes = path.as_os_str().as_bytes().len();
        if bytes > Self::LONGEST_PATH {
            return Err(SocketError::PathTooLong { path, bytes });
        }
        data.refuse_unless_closed()?;
        let lock = lock(data.path().join(LOCK))?;
        match type_of(&path)? {
            None => {}
            // Whoever made it doesn't listen any more, or the lock would be theirs. Only a program
            // that runs as you can remove a lock that is held, or listen here without one.
            Some(found) if found.is_socket() => {
                fs::remove_file(&path).map_err(|error| SocketError::at(&path, &error))?;
            }
            Some(_) => return Err(SocketError::InTheWay(path)),
        }
        let listener = UnixListener::bind(&path).map_err(|error| SocketError::at(&path, &error))?;
        let fail = |error| SocketError::at(&path, &error);
        let file = SocketFile {
            made: identity(&path).map_err(fail)?,
            path: path.clone(),
            _lock: lock,
        };
        // Some systems don't look at it. The folder is what keeps others out.
        fs::set_permissions(&path, Permissions::from_mode(OWNER_ONLY)).map_err(fail)?;
        Ok(Self { file, listener })
    }

    pub(super) fn path(&self) -> &Path {
        &self.file.path
    }

    pub(super) fn listener(&self) -> &UnixListener {
        &self.listener
    }
}

/// The file of a socket of ours, and the right to have it there.
#[derive(Debug)]
struct SocketFile {
    path: PathBuf,
    /// Its device and its inode.
    made: (u64, u64),
    /// Held until the file is gone. The lock's own file stays: without it two could hold a lock,
    /// each on a file of that name.
    _lock: File,
}

impl Drop for SocketFile {
    fn drop(&mut self) {
        if identity(&self.path).is_ok_and(|found| found == self.made)
            && let Err(error) = fs::remove_file(&self.path)
        {
            let reason = error.to_string();
            log::warn!(reason:?; "the file of the Narrator's socket can't be removed");
        }
    }
}

/// Holds the lock, or says that somebody else does. It ends with the file, after a crash too.
fn lock(path: PathBuf) -> Result<File, SocketError> {
    // What a link leads to is not ours, and opening a pipe can block.
    if type_of(&path)?.is_some_and(|found| !found.is_file()) {
        return Err(SocketError::InTheWay(path));
    }
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    let file = options.mode(OWNER_ONLY).open(&path);
    let file = file.map_err(|error| SocketError::at(&path, &error))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(SocketError::AlreadyListening),
        Err(TryLockError::Error(error)) => Err(SocketError::at(&path, &error)),
    }
}

/// What stands there, the link itself if it is one. None if nothing does.
fn type_of(path: &Path) -> Result<Option<FileType>, SocketError> {
    match fs::symlink_metadata(path) {
        Ok(found) => Ok(Some(found.file_type())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(SocketError::at(path, &error)),
    }
}

fn identity(path: &Path) -> std::io::Result<(u64, u64)> {
    let found = fs::symlink_metadata(path)?;
    Ok((found.dev(), found.ino()))
}
