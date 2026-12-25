use std::error::Error;
use std::fs;
use std::path::Path;

use rusqlite::TransactionBehavior;

use crate::file::{self, InUse, Locked, Schema};

const FILE: &str = "cache.sqlite";
/// Where SQLite puts it.
const JOURNAL: &str = "cache.sqlite-journal";
/// Where a file that can't be used goes, in place of an earlier one.
const OLD: &str = "cache.old.sqlite";

/// The version is one more whenever the table or the JSON of an entry changes (D-79). The
/// Indexer's version is no part of the key, so a new one takes the old one's place.
const SCHEMA: Schema = Schema {
    version: 1,
    parts: &["CREATE TABLE entries (
    blob TEXT NOT NULL,
    indexer TEXT NOT NULL,
    version INTEGER NOT NULL,
    parsed TEXT NOT NULL,
    PRIMARY KEY (blob, indexer)
) STRICT"],
};

/// Opens the cache's file in this folder, and makes it if there is none. One that can't be used
/// is moved aside first, because all of it can be made again.
pub(super) fn open(folder: &Path) -> Result<InUse, Box<dyn Error>> {
    let locked = Locked::enter(folder)?;
    let file = locked.at(FILE);
    file::is_there(&locked.at(JOURNAL))?;
    if file::is_there(&file)? {
        file::close_to_others(&file)?;
        let mut connection = file::connect(&file)?;
        let Some(fault) = file::fault(&mut connection, &file, &SCHEMA)? else {
            return InUse::new(&locked, FILE, connection);
        };
        drop(connection);
        fs::rename(&file, locked.at(OLD))?;
        log::warn!(
            folder:? = folder, moved_to = OLD, reason:? = fault;
            "the cache can't be used and starts again empty"
        );
    }
    file::create(&file)?;
    let mut connection = file::connect(&file)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    file::lay_out(&transaction, &SCHEMA)?;
    transaction.commit()?;
    InUse::new(&locked, FILE, connection)
}
