use std::error::Error;
use std::path::Path;

use rusqlite::Connection;

use crate::file::{self, Locked, Schema};

const FILE: &str = "state.sqlite";
/// Where SQLite puts it.
const JOURNAL: &str = "state.sqlite-journal";

/// The ids of an event's Pull request and its subject are all in an index, so that a check of the
/// file sees one that changed. Of one subject there is one event (D-84).
const SCHEMA: Schema = Schema {
    version: 1,
    parts: &[
        "CREATE TABLE events (
    id INTEGER PRIMARY KEY,
    base TEXT NOT NULL,
    head TEXT NOT NULL,
    subject TEXT,
    event TEXT NOT NULL
) STRICT",
        "CREATE INDEX events_by_pull_request ON events (base, head)",
        "CREATE UNIQUE INDEX events_by_subject ON events (base, head, subject)
    WHERE subject IS NOT NULL",
        "CREATE TABLE slots (
    parent TEXT NOT NULL,
    child TEXT NOT NULL,
    slot INTEGER NOT NULL,
    PRIMARY KEY (parent, child),
    UNIQUE (parent, slot)
) STRICT",
    ],
};

/// Opens the state file in this folder, and makes it if there is none.
pub(super) fn open(folder: &Path) -> Result<Connection, Box<dyn Error>> {
    let locked = Locked::enter(folder)?;
    let file = locked.at(FILE);
    file::is_there(&locked.at(JOURNAL))?;
    if !file::is_there(&file)? {
        file::create(&file)?;
        let connection = connect(&file)?;
        file::lay_out(&connection, &SCHEMA)?;
        return Ok(connection);
    }
    file::close_to_others(&file)?;
    let mut connection = connect(&file)?;
    match file::fault(&mut connection, &file, &SCHEMA)? {
        None => Ok(connection),
        Some(fault) => Err(format!("it isn't sound: {fault:?}").into()),
    }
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

    /// Nothing outside shows it.
    #[test]
    fn every_write_goes_through_the_disks_own_cache() {
        // The first name that no other run has taken.
        let folder = (0..)
            .map(|n| std::env::temp_dir().join(format!("orrery-fullfsync-{n}")))
            .find(|folder| match std::fs::create_dir(folder) {
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
                made => made.map(|()| true).unwrap(),
            })
            .unwrap();
        // The first makes the file, and the second finds it.
        for _ in 0..2 {
            let connection = open(&folder).unwrap();
            let on = connection.query_row("PRAGMA fullfsync", [], |row| row.get::<_, bool>(0));
            assert!(on.unwrap());
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
