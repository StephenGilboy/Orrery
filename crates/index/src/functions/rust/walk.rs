//! The walk through the syntax tree. It never calls itself, however deep the tree is.

use std::mem::take;

use tree_sitter::{Node, Tree};

use super::attributes::{is_cfg_test, is_test};
use super::names::of_impl;
use crate::functions::found::{Found, Rows};
use crate::functions::names::{inside, text};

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
    functions_and_nodes(tree, bytes, |_, _| {})
}

/// The same, and tells of each name that it gives to which node.
pub(super) fn functions_and_nodes<'t>(
    tree: &'t Tree,
    bytes: &[u8],
    mut named: impl FnMut(&str, Node<'t>),
) -> Found {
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
        found.look_for_an_error(node);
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
                opened = open(
                    node,
                    bytes,
                    scope,
                    &take(&mut level.above),
                    &mut found,
                    &mut named,
                );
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
fn open<'t>(
    node: Node<'t>,
    bytes: &[u8],
    scope: &Scope,
    above: &Above,
    found: &mut Found,
    named: &mut impl FnMut(&str, Node<'t>),
) -> Option<Scope> {
    let is_module = node.kind() == "mod_item";
    let name = match node.kind() {
        "impl_item" => of_impl(node, bytes),
        "function_item" | "function_signature_item" | "mod_item" | "trait_item" => {
            text(node.child_by_field_name("name")?, bytes).into_owned()
        }
        _ => return None,
    };
    let path = scope
        .path
        .as_ref()
        .and_then(|path| inside(path, "::", &name));
    if matches!(node.kind(), "function_item" | "function_signature_item") {
        let is_test = above.is_test || scope.in_tests;
        if let Some(name) = found.add(path.as_deref(), &rows(node, above), is_test) {
            named(&name, node);
        }
    }
    Some(Scope {
        path,
        in_tests: scope.in_tests || (is_module && above.is_cfg_test),
    })
}

fn rows(function: Node, above: &Above) -> Rows {
    let start = function.start_position().row;
    let body = function.child_by_field_name("body");
    Rows {
        doc: above.doc,
        first: above.first_attribute.unwrap_or(start),
        start,
        brace: body.map(|body| body.start_position().row),
        end: function.end_position().row,
    }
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
