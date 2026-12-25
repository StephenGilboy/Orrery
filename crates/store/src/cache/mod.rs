//! Parsed Files, keyed by blob id. It can be rebuilt.

mod error;
mod file;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};

use core_rules::model::{BlobId, IndexerTag, ParsedFile};
use rusqlite::{OptionalExtension, params};

pub use error::CacheError;

use crate::file::InUse;

/// What an entry is found by: the bytes, and the Indexer that read them (D-45).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CacheKey {
    /// The id of the File's bytes.
    pub blob: BlobId,
    /// The Indexer and its version.
    pub tag: IndexerTag,
}

/// The parsed Files of one Repository, in a file that can be deleted at any time (D-32).
#[derive(Debug)]
pub struct Cache {
    folder: PathBuf,
    file: InUse,
}

impl Cache {
    /// Opens the cache in this folder, and makes it if there is none. The folder has to be there.
    pub fn open(folder: &Path) -> Result<Self, CacheError> {
        let file = file::open(folder).map_err(|error| unavailable(folder, error))?;
        Ok(Self {
            folder: folder.to_owned(),
            file,
        })
    }

    /// The entries that are there. A key that is not in the answer is a miss, and so is an entry
    /// that can no longer be read: parse the File and store it again.
    ///
    /// A cache that another Orrery moved aside can't be used any more, here and in
    /// [`Cache::put`].
    pub fn get<'a>(
        &self,
        keys: impl IntoIterator<Item = &'a CacheKey>,
    ) -> Result<BTreeMap<CacheKey, ParsedFile>, CacheError> {
        self.read(keys)
            .map_err(|error| unavailable(&self.folder, error))
    }

    /// Stores all of these, or none if one can't be. An entry takes the place of the one that
    /// its blob had from another version of the same Indexer.
    pub fn put<'a>(
        &mut self,
        entries: impl IntoIterator<Item = (&'a CacheKey, &'a ParsedFile)>,
    ) -> Result<(), CacheError> {
        self.write(entries)
            .map_err(|error| unavailable(&self.folder, error))
    }

    fn read<'a>(
        &self,
        keys: impl IntoIterator<Item = &'a CacheKey>,
    ) -> Result<BTreeMap<CacheKey, ParsedFile>, Box<dyn Error>> {
        // The caller's own code runs before the lock is taken, so that it can't wait for itself.
        let keys: Vec<_> = keys.into_iter().collect();
        let _locked = self.file.hold()?;
        // One transaction for all of them, which saves a lock for each.
        let transaction = self.file.connection.unchecked_transaction()?;
        let mut select = transaction.prepare(
            "SELECT parsed FROM entries WHERE blob = ?1 AND indexer = ?2 AND version = ?3",
        )?;
        let mut found = BTreeMap::new();
        for key in keys {
            let place = params![key.blob.as_str(), key.tag.name(), key.tag.version()];
            let parsed = select.query_row(place, |row| {
                let text = row.get_ref(0)?.as_bytes()?;
                Ok(serde_json::from_slice(text).ok())
            });
            if let Some(Some(parsed)) = parsed.optional()? {
                found.insert(key.clone(), parsed);
            }
        }
        Ok(found)
    }

    fn write<'a>(
        &mut self,
        entries: impl IntoIterator<Item = (&'a CacheKey, &'a ParsedFile)>,
    ) -> Result<(), Box<dyn Error>> {
        // As above.
        let mut rows = Vec::new();
        for (key, parsed) in entries {
            rows.push((key, serde_json::to_string(parsed)?));
        }
        let _locked = self.file.hold()?;
        let transaction = self.file.connection.transaction()?;
        let mut insert = transaction.prepare(
            "INSERT OR REPLACE INTO entries (blob, indexer, version, parsed)
             VALUES (?1, ?2, ?3, ?4)",
        )?;
        for (key, parsed) in rows {
            insert.execute(params![
                key.blob.as_str(),
                key.tag.name(),
                key.tag.version(),
                parsed
            ])?;
        }
        drop(insert);
        Ok(transaction.commit()?)
    }
}

fn unavailable(folder: &Path, reason: impl ToString) -> CacheError {
    CacheError::CacheUnavailable {
        folder: folder.to_owned(),
        reason: reason.to_string(),
    }
}
