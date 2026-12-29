//! The names of Functions and of what they stand in, for any language.

use std::borrow::Cow;

use tree_sitter::Node;

/// No name is longer, in bytes. Nested scopes could otherwise make the names of a File many times
/// as long as the File (D-77). The service counts on it for what a step can weigh (D-198).
const LONGEST: usize = 1_000;

/// The source text of a node.
pub(super) fn text<'a>(node: Node, bytes: &'a [u8]) -> Cow<'a, str> {
    String::from_utf8_lossy(bytes.get(node.byte_range()).unwrap_or_default())
}

/// The text of a node without comments, and without spaces but for those between two words.
/// It breaks off once it is too long for a name.
pub(super) fn in_short(node: Node, bytes: &[u8]) -> String {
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
    matches!(node.kind(), "comment" | "line_comment" | "block_comment")
}

fn in_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// A name with the scope it is in and what joins the two, or none if that is too long.
pub(super) fn inside(scope: &str, joint: &str, name: &str) -> Option<String> {
    let joint = if scope.is_empty() { "" } else { joint };
    short_enough([scope, joint, name].concat())
}

/// The name, or none if it is too long.
pub(super) fn short_enough(name: String) -> Option<String> {
    (name.len() <= LONGEST).then_some(name)
}
