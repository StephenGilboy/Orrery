use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, Transaction, TransactionBehavior};

use super::{StateError, aside, read_slots, unavailable};
use crate::file::{self, Fault, InUse, Locked, Schema};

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
/// One row for each explanation of a Function.
const EXPLANATIONS: &str = "CREATE TABLE explanations (
    base TEXT NOT NULL,
    head TEXT NOT NULL,
    path TEXT NOT NULL,
    name TEXT NOT NULL,
    explanation TEXT NOT NULL,
    PRIMARY KEY (base, head, path, name)
) STRICT";
/// One row, for a person who looks at the folder. Nothing reads it.
const REPOSITORY: &str = "CREATE TABLE repository (path TEXT NOT NULL) STRICT";

const FIRST: Schema = Schema {
    version: 1,
    parts: &[EVENTS, EVENTS_BY_PULL_REQUEST, EVENTS_BY_SUBJECT, SLOTS],
};
const SECOND: Schema = Schema {
    version: 2,
    parts: &[
        EVENTS,
        EVENTS_BY_PULL_REQUEST,
        EVENTS_BY_SUBJECT,
        SLOTS,
        REPOSITORY,
    ],
};
/// Its slots can have a group and its events can be a Tour.
const THIRD: Schema = Schema {
    version: 3,
    parts: SECOND.parts,
};
/// Its Narrations can have Annotations, which the version before would leave out without a word.
const FOURTH: Schema = Schema {
    version: 4,
    parts: SECOND.parts,
};
/// It has the explanations of Functions (D-204). Whatever the version before can't read in full is
/// a new version, with a migration (D-84, D-144).
const SCHEMA: Schema = Schema {
    version: 5,
    parts: &[
        EVENTS,
        EVENTS_BY_PULL_REQUEST,
        EVENTS_BY_SUBJECT,
        SLOTS,
        REPOSITORY,
        EXPLANATIONS,
    ],
};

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
                return Ok((InUse::new(&locked, FILE, connection).map_err(fail)?, all));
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
        .and_then(|all| Ok((InUse::new(&locked, FILE, make(&file, &repository)?)?, all)));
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
    let older = [FIRST, SECOND, THIRD, FOURTH]
        .into_iter()
        .find(|schema| version == i64::from(schema.version));
    let schema = older.unwrap_or(SCHEMA);
    if let Some(fault) = file::fault(&mut connection, file, &schema)? {
        return Ok(Found::Unusable(fault));
    }
    if !has_readable_slots(&connection)? {
        return Ok(Found::Unusable(Fault::Damaged));
    }
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if schema.version < SECOND.version {
        transaction.execute_batch(REPOSITORY)?;
        name_repository(&transaction, repository)?;
    } else {
        let rename = "UPDATE repository SET path = ?1 WHERE path != ?1";
        transaction.execute(rename, [repository])?;
    }
    if schema.version < SCHEMA.version {
        transaction.execute_batch(EXPLANATIONS)?;
        transaction.pragma_update(None, "user_version", SCHEMA.version)?;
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
