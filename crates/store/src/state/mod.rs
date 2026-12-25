//! Walkthrough events, and the slot each Package keeps. They are never rebuilt.
//!
//! What an event replaces and what a slot table may hold is the Core's to say (D-10, D-82).

mod error;
mod file;

use std::error::Error;
use std::path::{Path, PathBuf};

use core_rules::model::PullRequestId;
use core_rules::walk::Event;
use rusqlite::{Connection, TransactionBehavior, params};

pub use error::StateError;

/// What is remembered of one Repository, in a file that is never made again (D-32, D-84).
#[derive(Debug)]
pub struct State {
    folder: PathBuf,
    connection: Connection,
}

impl State {
    /// Opens the state file in this folder, and makes it if there is none. The folder has to be
    /// there.
    pub fn open(folder: &Path) -> Result<Self, StateError> {
        let connection = file::open(folder).map_err(|error| unavailable(folder, error))?;
        Ok(Self {
            folder: folder.to_owned(),
            connection,
        })
    }

    /// The events of a Pull request, in the order they were added.
    pub fn events(&self, of: &PullRequestId) -> Result<Vec<Event>, StateError> {
        self.read(of)
            .map_err(|error| unavailable(&self.folder, error))
    }

    /// Adds all of these in turn, or none if one can't be. Each takes the place of the earlier
    /// event with its subject.
    pub fn add<'a>(
        &mut self,
        to: &PullRequestId,
        events: impl IntoIterator<Item = &'a Event>,
    ) -> Result<(), StateError> {
        self.write(to, events)
            .map_err(|error| unavailable(&self.folder, error))
    }

    fn read(&self, of: &PullRequestId) -> Result<Vec<Event>, Box<dyn Error>> {
        let mut select = self
            .connection
            .prepare("SELECT event FROM events WHERE base = ?1 AND head = ?2 ORDER BY id")?;
        let mut rows = select.query(params![of.base.as_str(), of.head.as_str()])?;
        let mut events = Vec::new();
        while let Some(row) = rows.next()? {
            // The JSON's own error can quote Narration, so it is not passed on.
            let event = serde_json::from_slice(row.get_ref(0)?.as_bytes()?);
            events.push(event.map_err(|_| "an event can't be read")?);
        }
        Ok(events)
    }

    fn write<'a>(
        &mut self,
        to: &PullRequestId,
        events: impl IntoIterator<Item = &'a Event>,
    ) -> Result<(), Box<dyn Error>> {
        let (base, head) = (to.base.as_str(), to.head.as_str());
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut replace = transaction
            .prepare("DELETE FROM events WHERE base = ?1 AND head = ?2 AND subject = ?3")?;
        let mut insert = transaction
            .prepare("INSERT INTO events (base, head, subject, event) VALUES (?1, ?2, ?3, ?4)")?;
        for event in events {
            let subject = event.subject().map(|subject| subject.to_string());
            if let Some(subject) = &subject {
                replace.execute(params![base, head, subject])?;
            }
            let event = serde_json::to_string(event)?;
            insert.execute(params![base, head, subject, event])?;
        }
        drop((replace, insert));
        Ok(transaction.commit()?)
    }
}

fn unavailable(folder: &Path, reason: impl ToString) -> StateError {
    StateError::Unavailable {
        folder: folder.to_owned(),
        reason: reason.to_string(),
    }
}
