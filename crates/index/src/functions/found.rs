//! What a walk finds in a File, for any language.

use std::collections::HashMap;

use core_rules::model::{LineRange, ModelError, ParsedFunction};
use tree_sitter::Node;

use super::names::short_enough;

/// What a File holds.
#[derive(Default)]
pub(super) struct Found {
    /// In the order of the source, refused ones included.
    pub(super) functions: Vec<Result<ParsedFunction, ModelError>>,
    /// Places that could not be parsed, and Functions whose name is too long.
    pub(super) errors: u32,
    /// How many Functions have each name.
    names: HashMap<String, u32>,
}

/// Where a Function stands. Rows count from 0, and the last one is included.
pub(super) struct Rows {
    /// Its doc comment.
    pub(super) doc: Option<(usize, usize)>,
    /// Where it starts with what stands above it, such as an attribute.
    pub(super) first: usize,
    /// Where it starts without that.
    pub(super) start: usize,
    /// Where its body opens, if it has one.
    pub(super) brace: Option<usize>,
    /// Where it ends.
    pub(super) end: usize,
}

impl Found {
    /// Counts a node that stands for a place that could not be parsed.
    pub(super) fn look_for_an_error(&mut self, node: Node) {
        if node.is_error() || node.is_missing() {
            self.errors = self.errors.saturating_add(1);
        }
    }

    /// Adds a Function under its name, or one more error if that is too long.
    pub(super) fn add(&mut self, name: Option<&str>, rows: &Rows, is_test: bool) {
        match name.and_then(|name| self.numbered(name)) {
            Some(name) => self.functions.push(function(&name, rows, is_test)),
            None => self.errors = self.errors.saturating_add(1),
        }
    }

    /// The name as it is for the first Function that has it, `name#2` for the second. A number
    /// that makes a name which is there already is passed over. None if the number makes it too
    /// long.
    fn numbered(&mut self, name: &str) -> Option<String> {
        loop {
            let nth = self.names.entry(name.to_owned()).or_default();
            *nth += 1;
            if *nth == 1 {
                return Some(name.to_owned());
            }
            let numbered = short_enough(format!("{name}#{nth}"))?;
            if !self.names.contains_key(&numbered) {
                self.names.insert(numbered.clone(), 1);
                return Some(numbered);
            }
        }
    }
}

/// The signature runs to the line with the opening brace, and the body is the rest. A Function
/// that is written on one line with its body is all body (D-47).
fn function(name: &str, rows: &Rows, is_test: bool) -> Result<ParsedFunction, ModelError> {
    let Rows {
        first, start, end, ..
    } = *rows;
    let doc = rows.doc.map(|(first, last)| lines(first, last));
    let (signature, body) = match rows.brace {
        Some(_) if start == end => (None, Some(lines(first, end)?)),
        Some(brace) if brace < end => (Some(lines(first, brace)?), Some(lines(brace + 1, end)?)),
        _ => (Some(lines(first, end)?), None),
    };
    ParsedFunction::new(name, doc.transpose()?, signature, body, is_test)
}

/// The lines from one row to another.
fn lines(first: usize, last: usize) -> Result<LineRange, ModelError> {
    let line = |row: usize| u32::try_from(row + 1).unwrap_or(u32::MAX);
    LineRange::new(line(first), line(last))
}
