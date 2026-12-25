//! What stands above a Function: its decorators, its doc comment and the start of its statement.

use tree_sitter::Node;

use crate::functions::found::Rows;

/// What was seen so far above the next thing. Rows count from 0.
#[derive(Default)]
pub(super) struct Above {
    /// Where the thing before it ends.
    before: Option<usize>,
    first_decorator: Option<usize>,
    /// The nearest doc comment, both ends included.
    doc: Option<(usize, usize)>,
    /// Whether nothing has come after that yet.
    doc_is_last: bool,
    /// Where the statement starts that the thing is in, such as one with `export`.
    statement: Option<usize>,
}

impl Above {
    /// Nothing yet but the thing before.
    pub(super) fn after(before: Node) -> Self {
        Self {
            before: Some(before.end_position().row),
            ..Self::default()
        }
    }

    /// Notes a comment, a decorator or a word such as `export`. False for anything else.
    pub(super) fn takes(&mut self, node: Node, bytes: &[u8]) -> bool {
        let (row, end) = (node.start_position().row, node.end_position().row);
        match node.kind() {
            "comment" => {
                // One that starts where the thing before it ends says something about that.
                let is_doc = is_doc(node, bytes) && self.before != Some(row);
                if is_doc {
                    self.doc = Some((row, end));
                } else if self.doc_is_last {
                    self.doc = None;
                }
                self.doc_is_last = is_doc;
            }
            "decorator" => {
                self.end_doc(row);
                self.first_decorator.get_or_insert(row);
            }
            _ => return !node.is_named(),
        }
        true
    }

    /// What of this counts for the first thing in a node: all of it in a statement that only
    /// adds a word to it, and nothing in any other.
    pub(super) fn passed_on(mut self, node: Node) -> Self {
        if !matches!(
            node.kind(),
            "export_statement"
                | "ambient_declaration"
                | "lexical_declaration"
                | "variable_declaration"
        ) {
            return Self::default();
        }
        let row = node.start_position().row;
        self.end_doc(row);
        self.statement.get_or_insert(row);
        self
    }

    /// The rows of a Function that this stands above. Its body opens at one of them. The value is
    /// the function itself, if what has the name is something around it.
    pub(super) fn rows(
        mut self,
        function: Node,
        value: Node,
        brace: Option<usize>,
        bytes: &[u8],
    ) -> Rows {
        let is_expression = matches!(
            function.kind(),
            "function_expression" | "generator_function"
        );
        if is_expression && self.statement.is_some() {
            // It is bound to nothing, so the statement around it is not its own.
            self = Self::default();
        }
        let mut row = function.start_position().row;
        if function.kind() == "public_field_definition" {
            // Its decorators are in it, and so are the comments below them.
            let mut cursor = function.walk();
            let mut parts = function.children(&mut cursor);
            let is_above = |part: &Node| matches!(part.kind(), "decorator" | "comment");
            if let Some(start) = parts.find(|part| !(is_above(part) && self.takes(*part, bytes))) {
                row = start.start_position().row;
            }
        }
        self.end_doc(row);
        let start = self.statement.unwrap_or(row);
        let last = last_part(function, value);
        Rows {
            doc: self.doc,
            first: self.first_decorator.unwrap_or(start),
            start,
            brace,
            end: last.end_position().row,
        }
    }

    /// Code comes at this row. The doc stays if it is directly above.
    fn end_doc(&mut self, row: usize) {
        if self.doc_is_last && self.doc.is_some_and(|(_, last)| last + 1 < row) {
            self.doc = None;
        }
        self.doc_is_last = false;
    }
}

/// Where a Function ends: at the brace of its body, or else with its value. A comment behind that
/// can be in the same node. If the value is wrapped, as in `(() => {}) as T`, that is a part of it.
fn last_part<'a>(function: Node<'a>, value: Node<'a>) -> Node<'a> {
    if function != value && function.child_by_field_name("value") != Some(value) {
        return function;
    }
    let Some(body) = value.child_by_field_name("body") else {
        return value;
    };
    let mut cursor = body.walk();
    let mut parts = body.children(&mut cursor);
    parts.find(|part| part.kind() == "}").unwrap_or(value)
}

/// `/** */`, but not `/**/`.
fn is_doc(comment: Node, bytes: &[u8]) -> bool {
    let text = bytes.get(comment.byte_range()).unwrap_or_default();
    text.starts_with(b"/**") && text != b"/**/"
}
