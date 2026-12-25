//! What an attribute says about tests.

use tree_sitter::Node;

use crate::functions::names::{is_comment, text};

/// `#[test]`, or one whose path ends in `::test`, such as `#[tokio::test]`.
pub(super) fn is_test(item: Node, bytes: &[u8]) -> bool {
    path(item).is_some_and(|path| {
        let last = path.child_by_field_name("name").unwrap_or(path);
        text(last, bytes) == "test"
    })
}

/// `#[cfg(test)]`, or an `all(...)` with `test` in it. With any other condition the code may
/// be there without the tests.
pub(super) fn is_cfg_test(item: Node, bytes: &[u8]) -> bool {
    if !path(item).is_some_and(|path| text(path, bytes) == "cfg") {
        return false;
    }
    let arguments = attribute(item).and_then(|it| it.child_by_field_name("arguments"));
    let mut all_of = Vec::from_iter(arguments);
    while let Some(tree) = all_of.pop() {
        let mut cursor = tree.walk();
        let parts = tree.children(&mut cursor);
        let parts: Vec<Node> = parts.filter(|part| !is_comment(*part)).collect();
        for pair in parts.windows(2) {
            match (text(pair[0], bytes).as_ref(), pair[1].kind()) {
                ("test", "," | ")") => return true,
                ("all", "token_tree") => all_of.push(pair[1]),
                _ => {}
            }
        }
    }
    false
}

/// The path of an attribute, which is the first thing in it.
fn path(item: Node) -> Option<Node> {
    attribute(item)?.named_child(0)
}

/// What stands between the brackets, without a comment before it.
fn attribute(item: Node) -> Option<Node> {
    let mut cursor = item.walk();
    item.named_children(&mut cursor)
        .find(|part| !is_comment(*part))
}
