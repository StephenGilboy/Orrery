use std::error::Error;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, Transaction, TransactionBehavior};

use super::{StateError, aside, read_slots, unavailable};
use crate::file::{self, Fault, Locked, Schema};

pub(super) const FILE: &str = "state.sqlite";
/// Where SQLite puts it.
pub(super) const JOURNAL: &str = "state.sqlite-journal";

const EVENTS: &str = "CREATE TABLE events (
    id INTEGER PRIMARY KEY,
    base TEXT NOT NULL,
    head TEXT NOT NULL,
    subject TEXT,
    event TEXT NOT NULL
) STRICT";
const EVENTS_BY_PULL_REQUEST: &str = "CREATE INDEX events_by_pull_request ON events (base, head)";
/// The file itself holds one row for each subject.
const EVENTS_BY_SUBJECT: &str =
    "CREATE UNIQUE INDEX events_by_subject ON events (base, head, subject)
    WHERE subject IS NOT NULL";
const SLOTS: &str = "CREATE TABLE slots (
    parent TEXT NOT NULL,
    child TEXT NOT NULL,
    slot INTEGER NOT NULL,
    PRIMARY KEY (parent, child),
    UNIQUE (parent, slot)
) STRICT";
/// One row, for a person who looks at the folder. Nothing reads it.
const REPOSITORY: &str = "CREATE TABLE repository (path TEXT NOT NULL) STRICT";

const FIRST: Schema = Schema {
    version: 1,
    parts: &[EVENTS, EVENTS_BY_PULL_REQUEST, EVENTS_BY_SUBJECT, SLOTS],
};
/// A change to a table or to the JSON of an event is a new version, with a migration (D-84).
const SCHEMA: Schema = Schema {
    version: 2,
    parts: &[
        EVENTS,
        EVENTS_BY_PULL_REQUEST,
        EVENTS_BY_SUBJECT,
        SLOTS,
        REPOSITORY,
    ],
};

/// The state file as this app opened it.
#[derive(Debug)]
pub(super) struct InUse {
    folder: PathBuf,
    /// Its device and its number there. No other file has them while this one is open.
    id: (u64, u64),
    pub(super) connection: Connection,
}

impl InUse {
    fn new(locked: &Locked, connection: Connection) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            folder: locked.at(""),
            id: id_of(locked)?,
            connection,
        })
    }

    /// Fails if the file was set aside in the meantime, and keeps that from happening for as long
    /// as the lock is there.
    ///
    /// SQLite must not even read a file that lost its name. It would take the journal of the new
    /// one for its own, play it into the old one and delete it.
    pub(super) fn hold(&self) -> Result<Locked, Box<dyn Error>> {
        let locked = Locked::enter(&self.folder)?;
        if id_of(&locked)? != self.id {
            return Err("another Orrery set the file aside".into());
        }
        Ok(locked)
    }
}

fn id_of(locked: &Locked) -> std::io::Result<(u64, u64)> {
    let file = fs::symlink_metadata(locked.at(FILE))?;
    Ok((file.dev(), file.ino()))
}

/// What a file that is there turns out to be.
enum Found {
    Sound(Connection),
    Newer(i64),
    Unusable(Fault),
}

/// Opens the state file in this folder, and makes it if there is none. One that can't be used is
/// set aside first. All that were ever set aside come with it.
pub(super) fn open(folder: &Path, repository: &Path) -> Result<(InUse, Vec<PathBuf>), StateError> {
    let fail = |error| unavailable(folder, error);
    let repository = repository.to_string_lossy();
    let locked = Locked::enter(folder).map_err(fail)?;
    let file = locked.at(FILE);
    file::is_there(&locked.at(JOURNAL)).map_err(fail)?;
    let mut moved = None;
    if file::is_there(&file).map_err(fail)? {
        match look_at(&file, &repository).map_err(fail)? {
            Found::Sound(connection) => {
                let all = aside::all(&locked).map_err(|error| fail(error.into()))?;
                return Ok((InUse::new(&locked, connection).map_err(fail)?, all));
            }
            Found::Newer(version) => return Err(StateError::NewerSchema { file, version }),
            Found::Unusable(fault) => {
                let to = aside::set_aside(&locked).map_err(fail)?;
                log::warn!(
                    folder:? = folder, moved_to:? = to, reason:? = fault;
                    "the state file is damaged and was set aside"
                );
                moved = Some(to);
            }
        }
    }
    // What is set aside is looked for first: once the new file is there, nothing may fail.
    let made = aside::all(&locked)
        .map_err(Into::into)
        .and_then(|all| Ok((InUse::new(&locked, make(&file, &repository)?)?, all)));
    made.map_err(|error| match moved {
        Some(to) => fail(format!("{error}; the damaged file is now {}", to.display()).into()),
        None => fail(error),
    })
}

fn look_at(file: &Path, repository: &str) -> Result<Found, Box<dyn Error>> {
    // SQLite throws away the journal beside an empty file, and it can hold the only pages left.
    if fs::metadata(file)?.len() == 0 {
        return Ok(Found::Unusable(Fault::Damaged));
    }
    // This comes before anything is changed. An error here can have to do with the mode, and
    // comes again below if it hasn't.
    if let Ok(version) = connect(file).and_then(|connection| version_of(&connection))
        && version > i64::from(SCHEMA.version)
    {
        return Ok(Found::Newer(version));
    }
    file::close_to_others(file)?;
    match judge(connect(file)?, file, repository) {
        Err(error) if file::is_damage(error.as_ref()) => Ok(Found::Unusable(Fault::Damaged)),
        found => found,
    }
}

fn judge(
    mut connection: Connection,
    file: &Path,
    repository: &str,
) -> Result<Found, Box<dyn Error>> {
    let version = version_of(&connection)?;
    if version > i64::from(SCHEMA.version) {
        return Ok(Found::Newer(version));
    }
    let is_first = version == i64::from(FIRST.version);
    let schema = if is_first { &FIRST } else { &SCHEMA };
    if let Some(fault) = file::fault(&mut connection, file, schema)? {
        return Ok(Found::Unusable(fault));
    }
    if !has_readable_slots(&connection)? {
        return Ok(Found::Unusable(Fault::Damaged));
    }
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if is_first {
        transaction.execute_batch(REPOSITORY)?;
        transaction.pragma_update(None, "user_version", SCHEMA.version)?;
        name_repository(&transaction, repository)?;
    } else {
        let rename = "UPDATE repository SET path = ?1 WHERE path != ?1";
        transaction.execute(rename, [repository])?;
    }
    transaction.commit()?;
    Ok(Found::Sound(connection))
}

fn version_of(connection: &Connection) -> rusqlite::Result<i64> {
    connection.query_row("PRAGMA user_version", [], |row| row.get(0))
}

/// One that can't be read can't be passed over, because its place would be given away.
fn has_readable_slots(connection: &Connection) -> Result<bool, Box<dyn Error>> {
    let Err(error) = read_slots(connection) else {
        return Ok(true);
    };
    // What SQLite itself says can be about the disk.
    let of_sqlite = error.downcast_ref().and_then(rusqlite::Error::sqlite_error);
    if of_sqlite.is_some() {
        return Err(error);
    }
    Ok(false)
}

/// Makes the file, whole or not at all.
fn make(file: &Path, repository: &str) -> Result<Connection, Box<dyn Error>> {
    file::create(file)?;
    let made = fill(file, repository);
    if made.is_err() {
        // An empty one would pass for damaged. The first error is the one to tell.
        let _ = fs::remove_file(file);
    }
    Ok(made?)
}

fn fill(file: &Path, repository: &str) -> rusqlite::Result<Connection> {
    let mut connection = connect(file)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    file::lay_out(&transaction, &SCHEMA)?;
    name_repository(&transaction, repository)?;
    transaction.commit()?;
    Ok(connection)
}

fn name_repository(transaction: &Transaction, path: &str) -> rusqlite::Result<usize> {
    transaction.execute("INSERT INTO repository (path) VALUES (?1)", [path])
}

/// On macOS a plain sync leaves what was written in the disk's own cache, where a power cut
/// would tear it. Elsewhere this changes nothing.
fn connect(file: &Path) -> rusqlite::Result<Connection> {
    let connection = file::connect(file)?;
    connection.pragma_update(None, "fullfsync", true)?;
    Ok(connection)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Under the first name that no other run has taken.
    fn new_folder() -> PathBuf {
        (0..)
            .map(|n| std::env::temp_dir().join(format!("orrery-state-{n}")))
            .find(|folder| match fs::create_dir(folder) {
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
                made => made.map(|()| true).unwrap(),
            })
            .unwrap()
    }

    /// `open` would refuse this folder earlier, so it stands for a disk that is full.
    #[test]
    fn given_a_file_that_cant_be_made_then_no_empty_one_is_left() {
        let folder = new_folder();
        let file = folder.join(FILE);
        fs::create_dir(folder.join(JOURNAL)).unwrap();
        assert!(make(&file, "/repo").is_err());
        assert!(!file.exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    /// Nothing outside shows it.
    #[test]
    fn every_write_goes_through_the_disks_own_cache() {
        let folder = new_folder();
        // The first makes the file, and the second finds it.
        for _ in 0..2 {
            let (file, _) = open(&folder, Path::new("/repo")).unwrap();
            let on = file
                .connection
                .query_row("PRAGMA fullfsync", [], |row| row.get::<_, bool>(0));
            assert!(on.unwrap());
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}
