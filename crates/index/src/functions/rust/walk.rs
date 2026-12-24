//! The walk through the syntax tree. It never calls itself, however deep the tree is.

use std::mem::take;

use core_rules::model::{LineRange, ModelError, ParsedFunction};
use tree_sitter::{Node, Parser};

use super::names::{inside, of_impl, text};

/// The attributes and the doc comment seen so far above the next item. Rows count from 0.
#[derive(Default)]
struct Above {
    first_attribute: Option<usize>,
    /// The last run of `///` lines, both ends included.
    doc: Option<(usize, usize)>,
    /// Whether nothing has come after that run yet.
    doc_is_last: bool,
}

/// The Functions in the order of the source, refused ones included.
pub(super) fn functions(bytes: &[u8]) -> Vec<Result<ParsedFunction, ModelError>> {
    let mut found = Vec::new();
    let mut parser = Parser::new();
    let set = parser.set_language(&tree_sitter_rust::LANGUAGE.into());
    let Some(tree) = set.ok().and_then(|()| parser.parse(bytes, None)) else {
        return found;
    };

    // What the names of the scopes we are in come to, the innermost last.
    let mut scopes = vec![String::new()];
    // For each node we are in: whether it is a scope, and what stands above its next child.
    let mut levels = vec![(false, Above::default())];
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let mut opened = None;
        if let (Some(scope), Some((_, above))) = (scopes.last(), levels.last_mut())
            && !above.takes(node)
        {
            let above = take(above);
            opened = name(node, bytes).map(|name| inside(scope, &name));
            if let ("function_item" | "function_signature_item", Some(name)) =
                (node.kind(), &opened)
            {
                found.push(function(node, name, &above));
            }
        }
        if cursor.goto_first_child() {
            levels.push((opened.is_some(), Above::default()));
            scopes.extend(opened);
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return found;
            }
            if levels.pop().is_some_and(|(is_scope, _)| is_scope) {
                scopes.pop();
            }
        }
    }
}

/// What a node adds to the names in it, or none if it is no scope.
fn name(node: Node, bytes: &[u8]) -> Option<String> {
    match node.kind() {
        "impl_item" => Some(of_impl(node, bytes)),
        "function_item" | "function_signature_item" | "mod_item" | "trait_item" => {
            Some(text(node.child_by_field_name("name")?, bytes).into_owned())
        }
        _ => None,
    }
}

/// The signature runs from the first attribute or the item to the line with the opening brace,
/// and the body is the rest. One that is written on one line with its body is all body (D-47).
fn function(node: Node, name: &str, above: &Above) -> Result<ParsedFunction, ModelError> {
    let (start, end) = (node.start_position().row, node.end_position().row);
    let first = above.first_attribute.unwrap_or(start);
    let doc = above.doc.map(|(first, last)| lines(first, last));
    let body = node.child_by_field_name("body");
    let (signature, body) = match body.map(|body| body.start_position().row) {
        Some(_) if start == end => (None, Some(lines(first, end)?)),
        Some(brace) if brace < end => (Some(lines(first, brace)?), Some(lines(brace + 1, end)?)),
        _ => (Some(lines(first, end)?), None),
    };
    ParsedFunction::new(name, doc.transpose()?, signature, body, false)
}

/// The lines from one row to another.
fn lines(first: usize, last: usize) -> Result<LineRange, ModelError> {
    let line = |row: usize| u32::try_from(row + 1).unwrap_or(u32::MAX);
    LineRange::new(line(first), line(last))
}

impl Above {
    /// Notes an attribute or a comment. False for anything else, which ends what stands above.
    fn takes(&mut self, node: Node) -> bool {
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
