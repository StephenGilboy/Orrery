//! The name of an `impl` block.

use tree_sitter::Node;

use crate::functions::names::in_short;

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
