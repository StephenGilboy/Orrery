//! What the Narrator wrote about the steps of Functions, one explanation for each (D-185, D-204).

use std::error::Error;

use core_rules::model::{FunctionId, PullRequestId};
use core_rules::walk::FunctionExplanation;
use rusqlite::{Connection, TransactionBehavior, params};

use super::{ExplanationNotKept, State, StateError, unavailable};

/// What the state file has for a Function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeptExplanation {
    /// No explanation.
    Missing,
    /// One that can't be read, or that is about another Function. A new one takes its place.
    Unreadable,
    /// This one. Whether it still fits its Function isn't asked here; see
    /// [`FunctionExplanation::fits`].
    Whole(FunctionExplanation),
}

impl State {
    /// How many Functions of one Pull request can have an explanation.
    pub const MOST_EXPLANATIONS: usize = 200;

    /// Keeps the explanation of a Function, in the place of the one that it has. One for a
    /// Function without any is refused if the Pull request has
    /// [`MOST_EXPLANATIONS`](Self::MOST_EXPLANATIONS).
    pub fn keep_explanation(
        &mut self,
        of: &PullRequestId,
        explanation: &FunctionExplanation,
    ) -> Result<(), ExplanationNotKept> {
        match self.write_explanation(of, explanation) {
            Ok(true) => Ok(()),
            Ok(false) => Err(ExplanationNotKept::TooMany),
            Err(error) => Err(unavailable(&self.folder, error).into()),
        }
    }

    /// The explanation of this Function, by its path and its name in the version that is
    /// explained.
    pub fn explanation(
        &self,
        of: &PullRequestId,
        function: &FunctionId,
    ) -> Result<KeptExplanation, StateError> {
        self.read_explanation(of, function)
            .map_err(|error| unavailable(&self.folder, error))
    }

    /// How many Functions of the Pull request have one, also one that can't be read.
    pub fn count_explanations(&self, of: &PullRequestId) -> Result<usize, StateError> {
        let count = self
            .file
            .hold()
            .and_then(|_locked| count(&self.file.connection, of));
        count.map_err(|error| unavailable(&self.folder, error))
    }

    fn read_explanation(
        &self,
        of: &PullRequestId,
        function: &FunctionId,
    ) -> Result<KeptExplanation, Box<dyn Error>> {
        let _locked = self.file.hold()?;
        let mut select = self.file.connection.prepare(
            "SELECT explanation FROM explanations
            WHERE base = ?1 AND head = ?2 AND path = ?3 AND name = ?4",
        )?;
        let (path, name) = (function.path.as_str(), function.name.as_str());
        let mut rows = select.query(params![of.base.as_str(), of.head.as_str(), path, name])?;
        let Some(row) = rows.next()? else {
            return Ok(KeptExplanation::Missing);
        };
        // An error of the JSON can quote the explanation, so nothing is told of it.
        let read = serde_json::from_slice(row.get_ref(0)?.as_bytes()?).ok();
        // A wrong letter would put its lines at the steps of another Function.
        let read = read.filter(|read: &FunctionExplanation| read.function() == function);
        if read.is_none() {
            log::warn!(folder:? = self.folder; "an explanation can't be read");
        }
        Ok(read.map_or(KeptExplanation::Unreadable, KeptExplanation::Whole))
    }

    /// Whether there was room for it. If there wasn't, nothing is written.
    fn write_explanation(
        &mut self,
        of: &PullRequestId,
        explanation: &FunctionExplanation,
    ) -> Result<bool, Box<dyn Error>> {
        let json = serde_json::to_string(explanation)?;
        let FunctionId { path, name } = explanation.function();
        let row = params![
            of.base.as_str(),
            of.head.as_str(),
            path.as_str(),
            name.as_str(),
            json
        ];
        let _locked = self.file.hold()?;
        let transaction = self
            .file
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let replaced = transaction.execute(
            "UPDATE explanations SET explanation = ?5
            WHERE base = ?1 AND head = ?2 AND path = ?3 AND name = ?4",
            row,
        )?;
        if replaced == 0 {
            if count(&transaction, of)? >= Self::MOST_EXPLANATIONS {
                return Ok(false);
            }
            transaction.execute(
                "INSERT INTO explanations (base, head, path, name, explanation)
                VALUES (?1, ?2, ?3, ?4, ?5)",
                row,
            )?;
        }
        transaction.commit()?;
        Ok(true)
    }
}

fn count(connection: &Connection, of: &PullRequestId) -> Result<usize, Box<dyn Error>> {
    let count: i64 = connection.query_row(
        "SELECT count(*) FROM explanations WHERE base = ?1 AND head = ?2",
        [of.base.as_str(), of.head.as_str()],
        |row| row.get(0),
    )?;
    Ok(usize::try_from(count)?)
}
