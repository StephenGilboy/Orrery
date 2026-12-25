//! The walk through the syntax tree. It never calls itself, however deep the tree is.

use tree_sitter::{Node, Tree};

use super::names::Named;
use crate::functions::found::{Found, Rows};
use crate::functions::names::inside;

/// Something with a name that we are in, or the File.
struct Scope {
    /// What the names in it start with. None if that is too long for a name.
    path: Option<String>,
    /// The function or class in it that goes by this name and not by its own.
    bound: Option<usize>,
}

/// A node that we are in.
struct Level {
    is_scope: bool,
    /// Whether it is the body of a class or an interface.
    has_members: bool,
}

/// Goes through the tree from the top.
pub(super) fn functions(tree: &Tree, bytes: &[u8]) -> Found {
    let mut found = Found::default();
    let mut scopes = vec![Scope {
        path: Some(String::new()),
        bound: None,
    }];
    let mut levels: Vec<Level> = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        found.look_for_an_error(node);
        let is_member = levels.last().is_some_and(|level| level.has_members);
        let opened = scopes
            .last()
            .and_then(|scope| open(node, is_member, scope, bytes, &mut found));
        if cursor.goto_first_child() {
            levels.push(Level {
                is_scope: opened.is_some(),
                has_members: matches!(node.kind(), "class_body" | "interface_body"),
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
    is_member: bool,
    scope: &Scope,
    bytes: &[u8],
    found: &mut Found,
) -> Option<Scope> {
    if scope.bound == Some(node.id()) {
        return None;
    }
    let named = Named::of(node, is_member, bytes)?;
    let path = scope.path.as_ref();
    let path = path.and_then(|path| inside(path, ".", &named.name));
    if let Some(function) = named.function {
        found.add(path.as_deref(), &rows(node, function), false);
    }
    Some(Scope {
        path,
        bound: named.bound.map(|bound| bound.id()),
    })
}

/// The rows of a Function, and of the node that gives it its name.
fn rows(named: Node, function: Node) -> Rows {
    let start = named.start_position().row;
    let body = function.child_by_field_name("body");
    Rows {
        doc: None,
        first: start,
        start,
        brace: body.map(|body| body.start_position().row),
        end: named.end_position().row,
    }
}
