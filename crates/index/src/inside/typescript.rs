//! The steps inside a TypeScript Function.

use std::collections::HashSet;
use std::ops::Range;

use core_rules::inside::{Inside, NotOpened, Opener};
use core_rules::model::{Content, QualifiedName, RepoPath};
use tree_sitter::Node;

use super::grammar::{
    CallNode, Callee, Form, Grammar, Link, ListCall, OnAValue, Statement, TokenKind, parts,
};
use super::hand_over::{Signature, open};
use super::mend::mend;
use super::tokens::Tokens;
use crate::functions::typescript::{Opened, with_function};

/// Takes a Function of a TypeScript File apart (D-119, D-151).
#[derive(Debug, Clone, Copy, Default)]
pub struct TypeScriptOpener;

impl Opener for TypeScriptOpener {
    fn open(
        &self,
        path: &RepoPath,
        bytes: &[u8],
        name: &QualifiedName,
    ) -> Option<Result<Inside, NotOpened>> {
        if Content::of(bytes) != Content::Text {
            return Some(Err(NotOpened::NoSuchFunction));
        }
        let opened = with_function(path, bytes, name.as_str(), |opened| read(opened, bytes))?;
        Some(match opened {
            None => Err(NotOpened::NotUnderstood),
            Some(None) => Err(NotOpened::NoSuchFunction),
            Some(Some(inside)) => inside,
        })
    }
}

/// Reads the Function in the File as it is, or with what misleads the grammar taken out. Its texts
/// come from the File as it is either way.
fn read(opened: &Opened, bytes: &[u8]) -> Result<Inside, NotOpened> {
    let function = opened.function;
    let parse = |bytes: &[u8]| opened.parse(bytes);
    let mended = mend(function, bytes, parse).ok_or(NotOpened::NotUnderstood)?;
    let Some(mended) = &mended else {
        let tokens = Tokens::of::<TypeScript>(function, bytes);
        return TypeScript::of(opened, bytes, &tokens).open(function);
    };
    let tokens = Tokens::without::<TypeScript>(function, bytes, &mended.taken);
    let place = Place::of(function, &tokens);
    let again = place.find(mended.tree.root_node(), &tokens);
    let again = again.ok_or(NotOpened::NotUnderstood)?;
    let tokens = tokens.again::<TypeScript>(again, &mended.taken);
    TypeScript::of(opened, bytes, &tokens).open(again)
}

/// By what a Function is known in two trees: its kind and its tokens, which are those of the File
/// as it is, so that what was taken out behind it still belongs to it.
#[derive(PartialEq, Eq, Hash)]
struct Place {
    kind: u16,
    tokens: Range<usize>,
}

impl Place {
    fn of(function: Node, tokens: &Tokens) -> Self {
        Self {
            kind: function.kind_id(),
            tokens: tokens.within(&function.byte_range()),
        }
    }

    fn find<'t>(&self, root: Node<'t>, tokens: &Tokens) -> Option<Node<'t>> {
        let start = tokens.all.get(self.tokens.start)?.bytes.start;
        let mut cursor = root.walk();
        while cursor.node().start_byte() != start || Self::of(cursor.node(), tokens) != *self {
            cursor.goto_first_child_for_byte(start)?;
        }
        Some(cursor.node())
    }
}

/// The grammar of tree-sitter-typescript, for one Function.
struct TypeScript<'a> {
    source: &'a [u8],
    tokens: &'a Tokens<'a>,
    /// The Functions of the File, so that one is known that has its name from what it is given to.
    named: HashSet<Place>,
}

impl<'a> TypeScript<'a> {
    fn of(opened: &Opened, source: &'a [u8], tokens: &'a Tokens<'a>) -> Self {
        Self {
            source,
            tokens,
            named: opened
                .functions
                .iter()
                .map(|it| Place::of(*it, tokens))
                .collect(),
        }
    }

    fn open(&self, function: Node) -> Result<Inside, NotOpened> {
        open(self, &self.signature(function), self.tokens)
    }

    fn signature<'t>(&self, function: Node<'t>) -> Signature<'t> {
        let field = |name| function.child_by_field_name(name);
        let body = field("body");
        let mut takes = vec![];
        let mut defaults = vec![];
        let mut apart = vec![];
        // `x => …` has one that is only a name.
        takes.extend(field("parameter").map(|name| (name, None)));
        for parameter in field("parameters").map(parts).unwrap_or_default() {
            let field = |name| parameter.child_by_field_name(name);
            if let Some(name) = field("pattern") {
                takes.push((name, field("type").and_then(written_type)));
                defaults.extend(field("value"));
                apart.push(parameter);
            }
        }
        if !takes.iter().any(|(name, _)| name.kind() == "this")
            && let Some(this) = body.and_then(this_in)
        {
            takes.insert(0, (this, None));
        }
        Signature {
            function,
            takes,
            defaults,
            apart,
            gives: field("return_type").and_then(written_type),
            body,
        }
    }

    fn text(&self, node: Node) -> &str {
        let text = self.source.get(node.byte_range()).unwrap_or_default();
        std::str::from_utf8(text).unwrap_or_default()
    }

    /// What is called. A `!` or type arguments around it change nothing about that.
    fn callee<'t>(&self, called: Node<'t>) -> Callee<'t> {
        let called = without_signs(called);
        match called.kind() {
            "identifier" | "import" | "super" => Callee::Free(called),
            "member_expression" => {
                let field = |name| called.child_by_field_name(name);
                match (field("object"), field("property")) {
                    (Some(on), Some(_)) if self.is_free(without_signs(on)) => Callee::Free(called),
                    (Some(on), Some(name)) => Callee::OnValue { on, name },
                    _ => Callee::Unnamed(called),
                }
            }
            _ => Callee::Unnamed(called),
        }
    }

    /// Whether a call on this is one of a path, as in `Object.keys`. A name without a small letter
    /// is a constant, but for some that the language has.
    fn is_free(&self, on: Node) -> bool {
        let name = self.text(on);
        on.kind() == "identifier"
            && name.starts_with(char::is_uppercase)
            && (name.contains(char::is_lowercase) || matches!(name, "JSON" | "URL" | "CSS"))
    }

    fn call<'t>(&self, node: Node<'t>) -> Option<CallNode<'t>> {
        let field = |name| node.child_by_field_name(name);
        let callee = match node.kind() {
            "new_expression" => Callee::Made {
                word: node.child(0)?,
                what: without_signs(field("constructor")?),
            },
            _ => self.callee(field("function")?),
        };
        let given = field("arguments");
        let arguments = match given {
            // What a tag stands before is one thing that it is given.
            Some(given) if given.kind() == "template_string" => vec![given],
            Some(given) => parts(given),
            None => vec![],
        };
        Some(CallNode {
            node,
            callee,
            // No type has a call in it.
            type_arguments: None,
            given: arguments.len(),
            arguments,
            opening: given.unwrap_or(node),
        })
    }
}

impl Grammar for TypeScript<'_> {
    fn form<'t>(&self, node: Node<'t>) -> Form<'t> {
        let field = |name| node.child_by_field_name(name);
        match node.kind() {
            "function_declaration"
            | "generator_function_declaration"
            | "function_signature"
            | "method_definition" => Form::Nothing,
            "arrow_function" | "function_expression" | "generator_function" => {
                if self.named.contains(&Place::of(node, self.tokens)) {
                    return Form::Nothing;
                }
                Form::Closure {
                    apart: field("parameters").into_iter().collect(),
                    body: field("body"),
                }
            }
            "statement_block" => Form::Block {
                statements: parts(node).into_iter().map(Statement::ended).collect(),
                end: None,
            },
            // It has a `;`, whether one is written or not.
            "expression_statement" => Form::Block {
                statements: parts(node).into_iter().map(Statement::ended).collect(),
                end: None,
            },
            "variable_declarator" => match field("name") {
                Some(pattern) => Form::Bind {
                    pattern,
                    written_type: None,
                    value: field("value"),
                    otherwise: None,
                },
                None => Form::Parts,
            },
            "assignment_expression" | "augmented_assignment_expression" => {
                let mut cursor = node.walk();
                let mut signs = node.children(&mut cursor).filter(|part| !part.is_named());
                match (field("left"), signs.next(), field("right")) {
                    (Some(pattern), Some(sign), value) if sign.kind() == "using" => Form::Bind {
                        pattern,
                        written_type: None,
                        value,
                        otherwise: None,
                    },
                    (Some(left), Some(sign), right) => Form::Assign {
                        left,
                        name: left.start_byte()..sign.end_byte(),
                        right,
                        binds: sign.kind() == "=",
                    },
                    _ => Form::Parts,
                }
            }
            "update_expression" => changed(node),
            "unary_expression" if is_delete(node) => changed(node),
            "binary_expression" => Form::Operator,
            "sequence_expression" => Form::Sequence,
            "throw_statement" => match parts(node)[..] {
                [value] => Form::Throw(value),
                _ => Form::Parts,
            },
            "return_statement" | "yield_expression" => {
                Form::GiveBack(parts(node).into_iter().next())
            }
            "call_expression"
            | "new_expression"
            | "member_expression"
            | "subscript_expression"
            | "await_expression"
            | "non_null_expression"
            | "parenthesized_expression"
            | "as_expression"
            | "satisfies_expression"
            | "type_assertion"
            | "instantiation_expression"
            | "unary_expression" => Form::Chain,
            kind if is_type(kind) => Form::Nothing,
            kind if is_apart(kind) => Form::Apart,
            _ => Form::Parts,
        }
    }

    fn link<'t>(&self, node: Node<'t>) -> Option<Link<'t>> {
        let field = |name| node.child_by_field_name(name);
        let first = || parts(node).into_iter().next();
        let on = match node.kind() {
            "call_expression" | "new_expression" => return self.call(node).map(Link::Call),
            "subscript_expression" => {
                return Some(Link::Index {
                    on: field("object")?,
                    index: field("index")?,
                });
            }
            "await_expression" => return Some(Link::Await { on: first()? }),
            "member_expression" => field("object")?,
            "unary_expression" if !is_delete(node) => field("argument")?,
            "type_assertion" => parts(node).pop()?,
            "parenthesized_expression"
            | "non_null_expression"
            | "as_expression"
            | "satisfies_expression"
            | "instantiation_expression" => first()?,
            _ => return None,
        };
        Some(Link::Around {
            on,
            written_type: None,
        })
    }

    fn is_self(&self, node: Node) -> bool {
        matches!(without_signs(node).kind(), "this" | "super")
    }

    fn is_assignment_a_value(&self) -> bool {
        true
    }

    fn on_a_value(&self, name: &str) -> OnAValue {
        match name {
            "filter" => OnAValue::ListAlways(ListCall::Filter),
            "map" | "flatMap" | "forEach" => OnAValue::ListAlways(ListCall::Each),
            "reduce" | "reduceRight" | "some" | "every" | "find" | "findIndex" | "findLast"
            | "findLastIndex" | "join" => OnAValue::ListAlways(ListCall::Reduce),
            _ => OnAValue::Other,
        }
    }

    fn is_wrapper(&self, path: &str) -> bool {
        matches!(
            path,
            "Promise.all" | "Promise.allSettled" | "Promise.resolve"
        )
    }

    fn is_call_or_closure(kind: &str) -> bool {
        matches!(
            kind,
            "call_expression"
                | "new_expression"
                | "arrow_function"
                | "function_expression"
                | "generator_function"
        )
    }

    fn is_one_token(kind: &str) -> bool {
        matches!(kind, "string" | "regex")
    }

    fn is_loose_text(kind: &str) -> bool {
        matches!(kind, "jsx_text" | "html_character_reference")
    }

    fn token(text: &[u8], parent: &str) -> TokenKind {
        let is_of_types = matches!(parent, "type_arguments" | "type_parameters");
        let is_of_markup = parent.starts_with("jsx_");
        match text {
            b"(" | b"[" | b"${" => TokenKind::Opening,
            b"<" if is_of_types => TokenKind::Opening,
            b"<" | b"</" | b"{" if is_of_markup => TokenKind::TagStart,
            b")" | b"]" => TokenKind::Closing,
            b">" if is_of_types => TokenKind::Closing,
            b">" | b"/>" | b"}" if is_of_markup => TokenKind::TagEnd,
            b"}" if parent == "template_substitution" => TokenKind::Closing,
            b"}" => TokenKind::ClosingBrace,
            b"." | b"?." => TokenKind::Dot,
            b"," if matches!(parent, "array" | "array_pattern") => TokenKind::CommaOfArray,
            b"," => TokenKind::Comma,
            _ => TokenKind::Other,
        }
    }
}

/// `i++`, `--i` or `delete a[b]`: it changes what it stands at.
fn changed(node: Node) -> Form {
    match node.child_by_field_name("argument") {
        Some(left) => Form::Assign {
            left,
            name: node.byte_range(),
            right: None,
            binds: false,
        },
        None => Form::Parts,
    }
}

fn is_delete(node: Node) -> bool {
    let sign = node.child_by_field_name("operator");
    sign.is_some_and(|sign| sign.kind() == "delete")
}

/// What a `!` stands around.
fn without_signs(mut node: Node) -> Node {
    while node.kind() == "non_null_expression"
        && let Some(inner) = parts(node).into_iter().next()
    {
        node = inner;
    }
    node
}

/// The type without the `:` before it.
fn written_type(annotation: Node) -> Option<Node> {
    parts(annotation).into_iter().next()
}

/// The first `this` that is the one of the Function with this body.
fn this_in(body: Node) -> Option<Node> {
    let mut cursor = body.walk();
    loop {
        let node = cursor.node();
        let has_its_own = matches!(
            node.kind(),
            "function_declaration"
                | "generator_function_declaration"
                | "function_expression"
                | "generator_function"
                | "method_definition"
                | "class_body"
        );
        if node.kind() == "this" {
            return Some(node);
        }
        if !has_its_own && !is_type(node.kind()) && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return None;
            }
        }
    }
}

/// Nothing in a type runs.
fn is_type(kind: &str) -> bool {
    kind.ends_with("_type")
        || matches!(
            kind,
            "type_annotation" | "type_arguments" | "type_query" | "interface_declaration"
        )
}

/// What doesn't run with the Function: items and patterns.
fn is_apart(kind: &str) -> bool {
    matches!(
        kind,
        "class"
            | "class_declaration"
            | "abstract_class_declaration"
            | "enum_declaration"
            | "internal_module"
            | "module"
            | "array_pattern"
            | "object_pattern"
    )
}
