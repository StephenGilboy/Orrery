//! The walk through the syntax tree. It never calls itself, however deep the tree is.

use std::mem::take;

use tree_sitter::{Node, Tree};

use super::above::Above;
use super::names::Named;
use crate::functions::found::Found;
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
    /// What stands above the next thing in it.
    above: Above,
}

/// Goes through the tree from the top.
pub(super) fn functions(tree: &Tree, bytes: &[u8]) -> Found {
    functions_and_nodes(tree, bytes, |_, _| {})
}

/// The same, and tells of each Function which name it has, or that there was no room for one.
pub(super) fn functions_and_nodes<'t>(
    tree: &'t Tree,
    bytes: &[u8],
    mut named: impl FnMut(Option<&str>, Node<'t>),
) -> Found {
    let mut found = Found::default();
    let mut scopes = vec![Scope {
        path: Some(String::new()),
        bound: None,
    }];
    let mut levels = vec![Level {
        is_scope: false,
        has_members: false,
        above: Above::default(),
    }];
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        found.look_for_an_error(node);
        let mut opened = None;
        let mut passed_on = Above::default();
        if let (Some(scope), Some(level)) = (scopes.last(), levels.last_mut())
            && !level.above.takes(node, bytes)
        {
            let above = take(&mut level.above);
            level.above = Above::after(node);
            let name = Named::of(node, level.has_members, bytes);
            match name.filter(|_| scope.bound != Some(node.id())) {
                Some(name) => {
                    let (inner, given) = open(node, &name, above, scope, bytes, &mut found);
                    if let Some(function) = name.function {
                        named(given.as_deref(), function);
                    }
                    opened = Some(inner);
                }
                None => passed_on = above.passed_on(node),
            }
        }
        if cursor.goto_first_child() {
            levels.push(Level {
                is_scope: opened.is_some(),
                has_members: matches!(node.kind(), "class_body" | "interface_body"),
                above: passed_on,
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

/// The scope that a node with a name opens. If it is a Function, that is added to what was found,
/// and the name that it got there comes with it.
fn open(
    node: Node,
    named: &Named,
    above: Above,
    scope: &Scope,
    bytes: &[u8],
    found: &mut Found,
) -> (Scope, Option<String>) {
    let path = scope.path.as_ref();
    let path = path.and_then(|path| inside(path, ".", &named.name));
    let given = named.function.and_then(|function| {
        let rows = above.rows(node, function, body(function), bytes);
        found.add(path.as_deref(), &rows, false)
    });
    let scope = Scope {
        path,
        bound: named.bound.map(|bound| bound.id()),
    };
    (scope, given)
}

/// The row of the brace of a Function, or of its arrow if there is no brace.
fn body(function: Node) -> Option<usize> {
    let body = function.child_by_field_name("body")?;
    let mut cursor = function.walk();
    let mut arrows = function.children(&mut cursor);
    let opens = match body.kind() {
        "statement_block" => None,
        _ => arrows.find(|child| child.kind() == "=>"),
    };
    Some(opens.unwrap_or(body).start_position().row)
}
