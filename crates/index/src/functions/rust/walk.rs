//! The walk through the syntax tree. It never calls itself, however deep the tree is.

use std::collections::HashMap;
use std::mem::take;

use core_rules::model::{LineRange, ModelError, ParsedFunction};
use tree_sitter::{Node, Tree};

use super::attributes::{is_cfg_test, is_test};
use super::names::{inside, of_impl, short_enough, text};

/// The attributes and the doc comment seen so far above the next item. Rows count from 0.
#[derive(Default)]
struct Above {
    first_attribute: Option<usize>,
    /// The last run of `///` lines, both ends included.
    doc: Option<(usize, usize)>,
    /// Whether nothing has come after that run yet.
    doc_is_last: bool,
    is_test: bool,
    is_cfg_test: bool,
}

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

/// A module, trait, `impl` block or Function that we are in, or the File.
struct Scope {
    /// What the names in it start with. None if that is too long for a name.
    path: Option<String>,
    /// Whether it is there only for tests.
    in_tests: bool,
}

/// A node that we are in.
struct Level {
    is_scope: bool,
    /// Whether it is a module or the File, so that an attribute inside speaks for all of it.
    is_module: bool,
    above: Above,
}

/// Goes through the tree from the top.
pub(super) fn functions(tree: &Tree, bytes: &[u8]) -> Found {
    let mut found = Found::default();
    let mut scopes = vec![Scope {
        path: Some(String::new()),
        in_tests: false,
    }];
    let mut levels = vec![Level {
        is_scope: false,
        is_module: true,
        above: Above::default(),
    }];
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.is_error() || node.is_missing() {
            found.errors = found.errors.saturating_add(1);
        }
        let mut opened = None;
        let mut is_module = false;
        if let (Some(scope), Some(level)) = (scopes.last_mut(), levels.last_mut()) {
            is_module = match node.kind() {
                "mod_item" => true,
                "source_file" | "declaration_list" => level.is_module,
                _ => false,
            };
            if node.kind() == "inner_attribute_item" {
                scope.in_tests |= level.is_module && is_cfg_test(node, bytes);
            } else if !level.above.takes(node, bytes) {
                opened = open(node, bytes, scope, &take(&mut level.above), &mut found);
            }
        }
        if cursor.goto_first_child() {
            levels.push(Level {
                is_scope: opened.is_some(),
                is_module,
                above: Above::default(),
            });
            scopes.extend(opened);
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return found;
            }
            if levels.pop().is_some_and(|level| level.is_scope) {
                scopes.pop();
            }
        }
    }
}

/// The scope that a node opens, or none. A Function is added to what was found.
fn open(
    node: Node,
    bytes: &[u8],
    scope: &Scope,
    above: &Above,
    found: &mut Found,
) -> Option<Scope> {
    let is_module = node.kind() == "mod_item";
    let name = match node.kind() {
        "impl_item" => of_impl(node, bytes),
        "function_item" | "function_signature_item" | "mod_item" | "trait_item" => {
            text(node.child_by_field_name("name")?, bytes).into_owned()
        }
        _ => return None,
    };
    let path = scope.path.as_ref().and_then(|path| inside(path, &name));
    if matches!(node.kind(), "function_item" | "function_signature_item") {
        match path.as_ref().and_then(|path| found.numbered(path)) {
            Some(name) => {
                let is_test = above.is_test || scope.in_tests;
                let function = function(node, &name, above, is_test);
                found.functions.push(function);
            }
            None => found.errors = found.errors.saturating_add(1),
        }
    }
    Some(Scope {
        path,
        in_tests: scope.in_tests || (is_module && above.is_cfg_test),
    })
}

impl Found {
    /// The name as it is for the first Function that has it, `name#2` for the second. None if
    /// the number makes it too long.
    fn numbered(&mut self, name: &str) -> Option<String> {
        let nth = self.names.entry(name.to_owned()).or_default();
        *nth += 1;
        short_enough(match *nth {
            1 => name.to_owned(),
            nth => format!("{name}#{nth}"),
        })
    }
}

/// The signature runs from the first attribute or the item to the line with the opening brace,
/// and the body is the rest. One that is written on one line with its body is all body (D-47).
fn function(
    node: Node,
    name: &str,
    above: &Above,
    is_test: bool,
) -> Result<ParsedFunction, ModelError> {
    let (start, end) = (node.start_position().row, node.end_position().row);
    let first = above.first_attribute.unwrap_or(start);
    let doc = above.doc.map(|(first, last)| lines(first, last));
    let body = node.child_by_field_name("body");
    let (signature, body) = match body.map(|body| body.start_position().row) {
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

impl Above {
    /// Notes an attribute or a comment. False for anything else, which ends what stands above.
    fn takes(&mut self, node: Node, bytes: &[u8]) -> bool {
        let row = node.start_position().row;
        let is_doc = node.kind() == "line_comment" && node.child_by_field_name("outer").is_some();
        match node.kind() {
            // The node of a doc comment holds the newline too, so where it ends is no help.
            _ if is_doc => {
                let above = self.doc.filter(|(_, last)| last + 1 == row);
                self.doc = Some((above.map_or(row, |(first, _)| first), row));
            }
            "line_comment" | "block_comment" if self.doc_is_last => self.doc = None,
            "line_comment" | "block_comment" => {}
            "attribute_item" => {
                self.end_doc(row);
                self.first_attribute.get_or_insert(row);
                self.is_test |= is_test(node, bytes);
                self.is_cfg_test |= is_cfg_test(node, bytes);
            }
            _ => {
                self.end_doc(row);
                return false;
            }
        }
        self.doc_is_last = is_doc;
        true
    }

    /// Code comes at this row. The doc stays if it is directly above.
    fn end_doc(&mut self, row: usize) {
        if self.doc_is_last && self.doc.is_some_and(|(_, last)| last + 1 < row) {
            self.doc = None;
        }
    }
}
