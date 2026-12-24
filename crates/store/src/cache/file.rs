use std::error::Error;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::ErrorKind;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use rusqlite::{Connection, OpenFlags, TransactionBehavior, ffi};

const FILE: &str = "cache.sqlite";
/// Where SQLite puts it.
const JOURNAL: &str = "cache.sqlite-journal";
/// Where a file that can't be used goes, in place of an earlier one.
const OLD: &str = "cache.old.sqlite";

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

/// Why a file can't go on as the cache.
#[derive(Debug, Clone, Copy)]
enum Fault {
    /// It is cut short, or SQLite can't make sense of it.
    Damaged,
    /// Another version of the app made it, or another program.
    OtherSchema,
}

/// Opens the cache's file in this folder, and makes it if there is none. One that can't be used
/// is moved aside first, because all of it can be made again.
pub(super) fn open(folder: &Path) -> Result<Connection, Box<dyn Error>> {
    // SQLite is told to follow no link, and on macOS a temporary folder is behind one.
    let real = fs::canonicalize(folder)?;
    let file = real.join(FILE);
    // Until this returns, nobody else moves or makes the file.
    let lock = File::open(&real)?;
    lock.lock()?;
    is_there(&real.join(JOURNAL))?;
    if is_there(&file)? {
        fs::set_permissions(&file, Permissions::from_mode(OWNER_ONLY))?;
        let mut connection = connect(&file)?;
        let Some(fault) = fault(&mut connection, &file)? else {
            return Ok(connection);
        };
        drop(connection);
        fs::rename(&file, real.join(OLD))?;
        log::warn!(
            folder:? = folder, moved_to = OLD, reason:? = fault;
            "the cache can't be used and starts again empty"
        );
    }
    make(&file)
}

/// What is wrong with the file, if anything. An error is one that says nothing about the file
/// itself, such as when somebody else has it locked.
fn fault(connection: &mut Connection, file: &Path) -> Result<Option<Fault>, Box<dyn Error>> {
    match find_fault(connection, file) {
        Err(error) if is_damage(error.as_ref()) => Ok(Some(Fault::Damaged)),
        found => found,
    }
}

fn find_fault(connection: &mut Connection, file: &Path) -> Result<Option<Fault>, Box<dyn Error>> {
    // It keeps every writer out, and fails for a file that could only be read.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let number = |pragma| transaction.query_row(pragma, [], |row| row.get::<_, i64>(0));

    // SQLite itself doesn't notice that a part of the last page is gone.
    let length = number("PRAGMA page_count")? * number("PRAGMA page_size")?;
    if i64::try_from(fs::metadata(file)?.len())? != length {
        return Ok(Some(Fault::Damaged));
    }
    let is_ours = "SELECT count(*) = 1 AND total(sql = ?1) = 1
        FROM sqlite_schema WHERE sql IS NOT NULL";
    if number("PRAGMA user_version")? != i64::from(VERSION)
        || !transaction.query_row(is_ours, [TABLE], |row| row.get(0))?
    {
        return Ok(Some(Fault::OtherSchema));
    }
    // Unlike quick_check, it compares the index with the table, so that no blob leads to the
    // entry of another. It comes last, since it calls into whatever kinds of table there are.
    let check: String = transaction.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))?;
    Ok((check != "ok").then_some(Fault::Damaged))
}

/// Whether SQLite gives up because of what is in the file. A header with a wrong bit can make it
/// say any of these.
fn is_damage(error: &(dyn Error + 'static)) -> bool {
    let error = error.downcast_ref::<rusqlite::Error>();
    let code = error.and_then(rusqlite::Error::sqlite_error);
    code.is_some_and(|error| {
        matches!(
            error.extended_code.get() & 0xff,
            ffi::SQLITE_CORRUPT | ffi::SQLITE_NOTADB | ffi::SQLITE_READONLY | ffi::SQLITE_ERROR
        )
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// No test can make a disk fail, so SQLite's words for it are written here.
    #[test]
    fn only_what_sqlite_says_about_the_content_is_damage() {
        let says = |code| is_damage(&rusqlite::Error::SqliteFailure(ffi::Error::new(code), None));
        for code in [
            ffi::SQLITE_CORRUPT,
            ffi::SQLITE_CORRUPT_INDEX,
            ffi::SQLITE_NOTADB,
            ffi::SQLITE_READONLY,
            ffi::SQLITE_ERROR,
        ] {
            assert!(says(code), "{code}");
        }
        for code in [
            ffi::SQLITE_BUSY,
            ffi::SQLITE_LOCKED,
            ffi::SQLITE_IOERR,
            ffi::SQLITE_IOERR_READ,
            ffi::SQLITE_CANTOPEN,
            ffi::SQLITE_FULL,
            ffi::SQLITE_NOMEM,
            ffi::SQLITE_PERM,
        ] {
            assert!(!says(code), "{code}");
        }
        assert!(!is_damage(&std::io::Error::other("no SQLite error")));
    }
}
