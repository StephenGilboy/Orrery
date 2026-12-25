//! Walkthrough events, the slot each Package keeps, and what was opened last. They are never
//! rebuilt.
//!
//! What an event replaces and what a slot table may hold is the Core's to say (D-10, D-82).

mod error;
mod file;
mod recent;

use std::error::Error;
use std::path::{Path, PathBuf};

use core_rules::map::{BlockId, Slot, SlotEntry, SlotTable};
use core_rules::model::PullRequestId;
use core_rules::walk::Event;
use rusqlite::{Connection, Row, TransactionBehavior, params};

pub use error::StateError;
pub use recent::Recent;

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

    /// Every slot that was ever given.
    pub fn slots(&self) -> Result<SlotTable, StateError> {
        read_slots(&self.connection).map_err(|error| unavailable(&self.folder, error))
    }

    /// Adds the slots that are new in this table, all of them or none. One that is there is
    /// never changed or taken away.
    ///
    /// A table that disagrees with what is there is [`StateError::SlotsChanged`].
    pub fn keep_slots(&mut self, table: &SlotTable) -> Result<(), StateError> {
        match self.write_slots(table) {
            Ok(true) => Ok(()),
            Ok(false) => Err(StateError::SlotsChanged),
            Err(error) => Err(unavailable(&self.folder, error)),
        }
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

    /// Whether the table fits the stored one. If it doesn't, nothing is written.
    fn write_slots(&mut self, table: &SlotTable) -> Result<bool, Box<dyn Error>> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let stored = read_slots(&transaction)?;
        let is_new =
            |one: &SlotEntry| stored.slot(one.parent.as_ref(), &one.child) != Some(one.slot);
        let new: Vec<_> = table.entries().filter(is_new).collect();
        // The Core refuses a child or a slot that is then there twice.
        if SlotTable::new(stored.entries().chain(new.iter().cloned()).collect()).is_err() {
            return Ok(false);
        }
        let mut insert =
            transaction.prepare("INSERT INTO slots (parent, child, slot) VALUES (?1, ?2, ?3)")?;
        for one in new {
            let parent = one
                .parent
                .map_or(NO_PARENT.to_owned(), |parent| parent.to_string());
            insert.execute(params![parent, one.child.to_string(), one.slot.get()])?;
        }
        drop(insert);
        transaction.commit()?;
        Ok(true)
    }
}

/// What stands in the file for no parent. SQLite takes no two NULLs for the same, so a child
/// without a parent could have two slots. No Block has this id.
const NO_PARENT: &str = "";

fn read_slots(connection: &Connection) -> Result<SlotTable, Box<dyn Error>> {
    let mut select = connection.prepare("SELECT parent, child, slot FROM slots")?;
    let mut rows = select.query([])?;
    let mut entries = Vec::new();
    while let Some(row) = rows.next()? {
        entries.push(entry_of(row).ok_or(UNREADABLE_SLOT)?);
    }
    Ok(SlotTable::new(entries).map_err(|_| UNREADABLE_SLOT)?)
}

/// The Core's own errors quote the id, and a reason holds nothing of what is stored.
const UNREADABLE_SLOT: &str = "a slot can't be read";

fn entry_of(row: &Row) -> Option<SlotEntry> {
    let id = |column| BlockId::parse(row.get_ref(column).ok()?.as_str().ok()?).ok();
    let has_parent = row.get_ref(0).ok()?.as_str() != Ok(NO_PARENT);
    Some(SlotEntry {
        parent: if has_parent { Some(id(0)?) } else { None },
        child: id(1)?,
        slot: Slot::new(row.get(2).ok()?),
    })
}

fn unavailable(folder: &Path, reason: impl ToString) -> StateError {
    StateError::Unavailable {
        folder: folder.to_owned(),
        reason: reason.to_string(),
    }
}
