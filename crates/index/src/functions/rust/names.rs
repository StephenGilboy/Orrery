//! The names of what a Function stands in.

use std::borrow::Cow;

use tree_sitter::Node;

/// No name is longer, in bytes. Nested scopes could otherwise make the names of a File many times
/// as long as the File (D-77).
const LONGEST: usize = 1_000;

/// The source text of a node.
pub(super) fn text<'a>(node: Node, bytes: &'a [u8]) -> Cow<'a, str> {
    String::from_utf8_lossy(bytes.get(node.byte_range()).unwrap_or_default())
}

/// What an `impl` block adds to the names in it: `Type`, or `<Type as Trait>` (D-47).
pub(super) fn of_impl(item: Node, bytes: &[u8]) -> String {
    let of = |field| item.child_by_field_name(field);
    let own = of("type").map_or_else(String::new, |own| {
        // Vec<T> is Vec, but &Vec<T> stays as it is.
        let bare = match own.kind() {
            "generic_type" => own.child_by_field_name("type"),
            _ => None,
        };
        in_short(bare.unwrap_or(own), bytes)
    });
    match of("trait") {
        Some(of) => format!("<{own} as {}>", in_short(of, bytes)),
        None => own,
    }
}

/// The text of a type without comments, and without spaces but for those between two words.
/// It breaks off once it is too long for a name.
fn in_short(node: Node, bytes: &[u8]) -> String {
    let mut short = String::new();
    let mut cursor = node.walk();
    loop {
        let node = cursor.node();
        if !is_comment(node) && cursor.goto_first_child() {
            continue;
        }
        if !is_comment(node) {
            let part = text(node, bytes);
            if short.ends_with(in_a_word) && part.starts_with(in_a_word) {
                short.push(' ');
            }
            short.push_str(&part);
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return short;
            }
        }
        if short.len() > LONGEST {
            return short;
        }
    }
}

pub(super) fn is_comment(node: Node) -> bool {
    matches!(node.kind(), "line_comment" | "block_comment")
}

fn in_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// A name with the scope it is in, or none if that is too long.
pub(super) fn inside(scope: &str, name: &str) -> Option<String> {
    let joint = if scope.is_empty() { "" } else { "::" };
    short_enough([scope, joint, name].concat())
}

/// The name, or none if it is too long.
pub(super) fn short_enough(name: String) -> Option<String> {
    (name.len() <= LONGEST).then_some(name)
}
