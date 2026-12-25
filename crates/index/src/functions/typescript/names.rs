//! What gives a name, and what the name is bound to.

use tree_sitter::Node;

use crate::functions::names::{in_short, is_comment, text};

/// A node that gives its name to all that is in it.
pub(super) struct Named<'tree> {
    pub(super) name: String,
    /// The Function that has the name, if one does.
    pub(super) function: Option<Node<'tree>>,
    /// The function or class that the name is bound to. Its own name doesn't count.
    pub(super) bound: Option<Node<'tree>>,
}

impl<'tree> Named<'tree> {
    /// None for a node that gives no name. A signature is a method if it is a member of a class
    /// or an interface.
    pub(super) fn of(node: Node<'tree>, is_member: bool, bytes: &[u8]) -> Option<Self> {
        let field = |field| node.child_by_field_name(field);
        match node.kind() {
            "function_declaration"
            | "generator_function_declaration"
            | "function_signature"
            | "function_expression"
            | "generator_function"
            | "method_definition"
            | "abstract_method_signature" => Self::function(node, bytes),
            "method_signature" if is_member => Self::function(node, bytes),
            "class_declaration"
            | "abstract_class_declaration"
            | "class"
            | "interface_declaration"
            | "internal_module"
            | "module" => Some(Self {
                name: written(field("name")?, bytes),
                function: None,
                bound: None,
            }),
            // Any other pattern has several names, or none.
            "variable_declarator" => {
                let name = field("name").filter(|name| name.kind() == "identifier")?;
                Some(Self::binding(written(name, bytes), field("value")))
            }
            "public_field_definition" => {
                let name = written(field("name")?, bytes);
                Some(Self::binding(name, field("value")))
            }
            "pair" => Some(Self::binding(written(field("key")?, bytes), field("value"))),
            // What is declared here, and `export =`, have no value.
            "export_statement" => {
                let value = field("value")?;
                Some(Self::binding("default".to_owned(), Some(value)))
            }
            _ => None,
        }
    }

    fn function(node: Node<'tree>, bytes: &[u8]) -> Option<Self> {
        Some(Self {
            name: written(node.child_by_field_name("name")?, bytes),
            function: Some(node),
            bound: None,
        })
    }

    fn binding(name: String, value: Option<Node<'tree>>) -> Self {
        let value = value.and_then(unwrapped);
        let kind = value.map(|value| value.kind());
        let function = value.filter(|_| {
            matches!(
                kind,
                Some("arrow_function" | "function_expression" | "generator_function")
            )
        });
        Self {
            name,
            function,
            bound: function.or(value.filter(|_| kind == Some("class"))),
        }
    }
}

/// A name without its quotes, unless there is nothing in them, and a computed one in short.
fn written(name: Node, bytes: &[u8]) -> String {
    if name.kind() != "string" {
        return in_short(name, bytes);
    }
    let text = text(name, bytes);
    let quotes = ['"', '\''];
    let inner = text.strip_prefix(quotes).unwrap_or(&text);
    match inner.strip_suffix(quotes).unwrap_or(inner) {
        "" => text.into_owned(),
        inner => inner.to_owned(),
    }
}

/// The value in parentheses, or before or after a type.
fn unwrapped(mut value: Node) -> Option<Node> {
    while matches!(
        value.kind(),
        "parenthesized_expression"
            | "as_expression"
            | "satisfies_expression"
            | "non_null_expression"
            | "type_assertion"
    ) {
        let mut cursor = value.walk();
        let inner = value
            .named_children(&mut cursor)
            .find(|node| !is_comment(*node) && node.kind() != "type_arguments")?;
        value = inner;
    }
    Some(value)
}
