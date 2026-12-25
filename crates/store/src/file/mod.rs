//! What both files need from SQLite and the disk (D-79, D-84). What becomes of a file that can't
//! be used is up to each of them.

use std::error::Error;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::ErrorKind;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior, ffi};

const OWNER_ONLY: u32 = 0o600;

/// The folder of a Repository, locked. For as long as this is there, nobody else moves or makes
/// one of its files.
pub(crate) struct Locked {
    real: PathBuf,
    lock: File,
}

impl Locked {
    /// Waits until nobody else has it. The folder has to be there.
    pub(crate) fn enter(folder: &Path) -> Result<Self, Box<dyn Error>> {
        // SQLite is told to follow no link, and on macOS a temporary folder is behind one.
        let real = fs::canonicalize(folder)?;
        let lock = File::open(&real)?;
        lock.lock()?;
        Ok(Self { real, lock })
    }

    /// The path of a file in it.
    pub(crate) fn at(&self, name: &str) -> PathBuf {
        self.real.join(name)
    }

    /// Returns once the names in it are on the disk as they are now.
    pub(crate) fn sync(&self) -> std::io::Result<()> {
        self.lock.sync_all()
    }
}

/// One of the files as this app opened it.
#[derive(Debug)]
pub(crate) struct InUse {
    folder: PathBuf,
    name: &'static str,
    /// Its device and its number there. No other file has them while this one is open.
    id: (u64, u64),
    pub(crate) connection: Connection,
}

impl InUse {
    /// The file that stands at this name now, and the connection to it.
    pub(crate) fn new(
        locked: &Locked,
        name: &'static str,
        connection: Connection,
    ) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            folder: locked.at(""),
            name,
            id: id_of(&locked.at(name))?,
            connection,
        })
    }

    /// Fails if the file was moved aside in the meantime, and keeps that from happening for as
    /// long as the lock is there.
    ///
    /// SQLite must not even read a file that lost its name. It would take the journal of the new
    /// one for its own, play it into the old one and delete it.
    pub(crate) fn hold(&self) -> Result<Locked, Box<dyn Error>> {
        let locked = Locked::enter(&self.folder)?;
        if id_of(&locked.at(self.name))? != self.id {
            return Err("another Orrery set the file aside".into());
        }
        Ok(locked)
    }
}

fn id_of(file: &Path) -> std::io::Result<(u64, u64)> {
    let file = fs::symlink_metadata(file)?;
    Ok((file.dev(), file.ino()))
}

/// The tables and indexes of one version of a file.
pub(crate) struct Schema {
    /// What `user_version` says.
    pub(crate) version: u32,
    /// The text of each, as SQLite keeps it.
    pub(crate) parts: &'static [&'static str],
}

/// Why a file can't go on as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    /// It is cut short, or SQLite can't make sense of it.
    Damaged,
    /// Another version of the app made it, or another program.
    OtherSchema,
}

/// What is wrong with the file, if anything. An error is one that says nothing about the file
/// itself, such as when somebody else has it locked.
pub(crate) fn fault(
    connection: &mut Connection,
    file: &Path,
    schema: &Schema,
) -> Result<Option<Fault>, Box<dyn Error>> {
    match find_fault(connection, file, schema) {
        Err(error) if is_damage(error.as_ref()) => Ok(Some(Fault::Damaged)),
        found => found,
    }
}

fn find_fault(
    connection: &mut Connection,
    file: &Path,
    schema: &Schema,
) -> Result<Option<Fault>, Box<dyn Error>> {
    // It keeps every writer out, and fails for a file that could only be read.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let number = |pragma| transaction.query_row(pragma, [], |row| row.get::<_, i64>(0));

    // SQLite itself doesn't notice that a part of the last page is gone.
    let length = number("PRAGMA page_count")? * number("PRAGMA page_size")?;
    if i64::try_from(fs::metadata(file)?.len())? != length {
        return Ok(Some(Fault::Damaged));
    }
    if number("PRAGMA user_version")? != i64::from(schema.version)
        || !has_parts(&transaction, schema.parts)?
    {
        return Ok(Some(Fault::OtherSchema));
    }
    // Unlike quick_check, it compares each index with its table. It comes last, since it calls
    // into whatever kinds of table there are.
    let check: String = transaction.query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))?;
    Ok((check != "ok").then_some(Fault::Damaged))
}

/// Whether these and no others are there. The indexes that SQLite makes itself have no text.
fn has_parts(transaction: &Transaction, parts: &[&str]) -> rusqlite::Result<bool> {
    let all = "SELECT count(*) FROM sqlite_schema WHERE sql IS NOT NULL";
    let mut left: i64 = transaction.query_row(all, [], |row| row.get(0))?;
    for part in parts {
        let one = "SELECT count(*) FROM sqlite_schema WHERE sql = ?1";
        if transaction.query_row(one, [part], |row| row.get::<_, i64>(0))? != 1 {
            return Ok(false);
        }
        left -= 1;
    }
    Ok(left == 0)
}

/// Whether SQLite gives up because of what is in the file. A header with a wrong bit can make it
/// say any of these.
pub(crate) fn is_damage(error: &(dyn Error + 'static)) -> bool {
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
pub(crate) fn is_there(path: &Path) -> Result<bool, Box<dyn Error>> {
    match fs::symlink_metadata(path) {
        Ok(found) if found.is_file() => Ok(true),
        Ok(_) => Err(format!("{} is not a file", path.display()).into()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// Lays empty tables out in a file that was just created, in place. A journal that a crash left
/// there belongs to no new file, and SQLite removes it only beside an empty one (D-79).
pub(crate) fn lay_out(transaction: &Transaction, schema: &Schema) -> rusqlite::Result<()> {
    let (parts, version) = (schema.parts.join("; "), schema.version);
    transaction.execute_batch(&format!("{parts}; PRAGMA user_version = {version}"))
}

/// Creates an empty file that only its owner can read. Refuses a path where anything stands.
pub(crate) fn create(file: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).mode(OWNER_ONLY);
    options.open(file)
}

/// Keeps everybody but the owner out of it. It has to be a file, because a link is followed.
pub(crate) fn close_to_others(file: &Path) -> std::io::Result<()> {
    fs::set_permissions(file, Permissions::from_mode(OWNER_ONLY))
}

/// Opens a file that is there. A write waits five seconds for another one to end.
pub(crate) fn connect(file: &Path) -> rusqlite::Result<Connection> {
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
