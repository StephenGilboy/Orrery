use std::error::Error;
use std::fs::{self, OpenOptions, Permissions};
use std::io::ErrorKind;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use rusqlite::{Connection, OpenFlags};

const FILE: &str = "cache.sqlite";
/// Where SQLite puts it.
const JOURNAL: &str = "cache.sqlite-journal";

const OWNER_ONLY: u32 = 0o600;

/// One more whenever the table or the JSON of an entry changes (D-79).
const VERSION: u32 = 1;

/// The Indexer's version is no part of the key, so a new one takes the old one's place.
const TABLE: &str = "CREATE TABLE entries (
    blob TEXT NOT NULL,
    indexer TEXT NOT NULL,
    version INTEGER NOT NULL,
    parsed TEXT NOT NULL,
    PRIMARY KEY (blob, indexer)
) STRICT";

/// Opens the cache's file in this folder, and makes it if there is none.
pub(super) fn open(folder: &Path) -> Result<Connection, Box<dyn Error>> {
    // SQLite is told to follow no link, and on macOS a temporary folder is behind one.
    let folder = fs::canonicalize(folder)?;
    let file = folder.join(FILE);
    is_there(&folder.join(JOURNAL))?;
    if is_there(&file)? {
        fs::set_permissions(&file, Permissions::from_mode(OWNER_ONLY))?;
        let connection = connect(&file)?;
        let version: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version != VERSION {
            return Err(format!("its schema version is {version} and not {VERSION}").into());
        }
        Ok(connection)
    } else {
        make(&file)
    }
}

/// Whether there is a file. Anything else at its path is refused before it is touched: a link
/// would lead elsewhere, and opening a pipe may never end.
fn is_there(path: &Path) -> Result<bool, Box<dyn Error>> {
    match fs::symlink_metadata(path) {
        Ok(found) if found.is_file() => Ok(true),
        Ok(_) => Err(format!("{} is not a file", path.display()).into()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// Makes an empty cache in place. A journal that a crash left there belongs to no new file, and
/// SQLite removes it only beside an empty one (D-79).
fn make(file: &Path) -> Result<Connection, Box<dyn Error>> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).mode(OWNER_ONLY);
    drop(options.open(file)?);
    let connection = connect(file)?;
    connection.execute_batch(&format!(
        "BEGIN IMMEDIATE; {TABLE}; PRAGMA user_version = {VERSION}; COMMIT"
    ))?;
    Ok(connection)
}

fn connect(file: &Path) -> rusqlite::Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_NOFOLLOW
        | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    Connection::open_with_flags(file, flags)
}
