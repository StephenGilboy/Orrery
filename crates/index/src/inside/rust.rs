//! The steps inside a Rust Function.

use core_rules::inside::{Inside, NotOpened, Opener};
use core_rules::model::{Content, QualifiedName, RepoPath};
use tree_sitter::Node;

use super::called::{Around, Binding, By, Glob, Made, Means, Scopes, Seen};
use super::grammar::{
    Alone, Answer, BlockKind, CallNode, Callee, ClosureNode, DecideKind, Form, Grammar, Guard,
    Leap, Link, ListCall, LoopEnd, OnAValue, Statement, TokenKind, WayNode, is_comment, parts,
};
use super::hand_over::{Signature, open};
use super::tokens::Tokens;
use crate::functions::rust::with_function;

/// Takes a Function of a Rust File apart (D-119). Code made by a macro, or written inside the call
/// of one, is not seen.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustOpener;

impl Opener for RustOpener {
    fn open(
        &self,
        path: &RepoPath,
        bytes: &[u8],
        name: &QualifiedName,
    ) -> Option<Result<Inside, NotOpened>> {
        if !path.as_str().ends_with(".rs") {
            return Some(Err(NotOpened::NotUnderstood));
        }
        if Content::of(bytes) != Content::Text {
            return Some(Err(NotOpened::NoSuchFunction));
        }
        let opened = with_function(bytes, name.as_str(), |opened| {
            let function = opened.function;
            let tokens = Tokens::of::<Rust>(function, bytes);
            let around = Around::of(
                &Rust,
                bytes,
                opened.file,
                function,
                function,
                &opened.functions,
            );
            let called = |by: &By| around.called(&Rust, bytes, by);
            open(&Rust, &called, &signature(function), &tokens)
        })?;
        Some(match opened {
            None => Err(NotOpened::NotUnderstood),
            Some(None) => Err(NotOpened::NoSuchFunction),
            Some(Some(inside)) => inside,
        })
    }
}

fn signature(function: Node) -> Signature {
    let takes = function.child_by_field_name("parameters");
    let takes = takes.map(parts).unwrap_or_default();
    Signature {
        function,
        takes: takes
            .into_iter()
            .filter(|node| node.kind() != "attribute_item")
            .map(parameter)
            .collect(),
        defaults: vec![],
        apart: vec![],
        names: vec![],
        gives: function.child_by_field_name("return_type"),
        body: function.child_by_field_name("body"),
    }
}

/// Its name or pattern, and its Type.
fn parameter(node: Node) -> (Node, Option<Node>) {
    match node.kind() {
        "self_parameter" => {
            let own = parts(node).into_iter().find(|part| part.kind() == "self");
            // `self` and `mut self` have no Type.
            let is_reference = node.child(0).is_some_and(|first| first.kind() == "&");
            (own.unwrap_or(node), is_reference.then_some(node))
        }
        _ => (
            node.child_by_field_name("pattern").unwrap_or(node),
            node.child_by_field_name("type"),
        ),
    }
}

/// A chain with a call of one of these names is one over many things.
const OVER_MANY: [&str; 46] = [
    "iter",
    "iter_mut",
    "into_iter",
    "keys",
    "values",
    "values_mut",
    "into_keys",
    "into_values",
    "chars",
    "char_indices",
    "bytes",
    "lines",
    "drain",
    "windows",
    "chunks",
    "chunks_exact",
    "split",
    "split_whitespace",
    "splitn",
    "rsplit",
    "split_terminator",
    "zip",
    "enumerate",
    "rev",
    "chain",
    "cloned",
    "copied",
    "peekable",
    "flatten",
    "collect",
    "sum",
    "product",
    "count",
    "fold",
    "try_fold",
    "for_each",
    "try_for_each",
    "all",
    "any",
    "unzip",
    "partition",
    "max_by",
    "min_by",
    "max_by_key",
    "min_by_key",
    "position",
];

/// The grammar of tree-sitter-rust.
struct Rust;

impl Grammar for Rust {
    fn by(&self, callee: &Callee) -> By {
        let Callee::Free(path) = *callee else {
            return By::Other;
        };
        if path.kind() == "identifier" {
            return By::Name(path.byte_range());
        }
        let mut first = path;
        loop {
            let inner = match first.kind() {
                "scoped_identifier" => first.child_by_field_name("path"),
                "generic_type" => first.child_by_field_name("type"),
                "identifier" | "type_identifier" => return By::Through(first.byte_range()),
                "crate" => return By::Package,
                _ => None,
            };
            match inner {
                Some(inner) => first = inner,
                None => return By::Other,
            }
        }
    }

    fn form<'t>(&self, node: Node<'t>) -> Form<'t> {
        let field = |name| node.child_by_field_name(name);
        match node.kind() {
            "function_item"
            | "function_signature_item"
            | "label"
            | "string_literal"
            | "raw_string_literal"
            | "macro_definition" => Form::Nothing,
            "identifier" | "self" => Form::Name,
            "block" => {
                let label = label(node).map(|it| BlockKind::Labelled(vec![it]));
                block(node, label)
            }
            "unsafe_block" | "async_block" | "gen_block" | "try_block" | "const_block" => {
                let inner = parts(node).into_iter().find(|part| part.kind() == "block");
                let around = matches!(node.kind(), "async_block" | "gen_block");
                let around = around.then_some(BlockKind::LikeAClosure);
                inner.map_or(Form::Nothing, |inner| block(inner, around))
            }
            "let_declaration" => match field("pattern") {
                Some(pattern) => Form::Bind {
                    pattern,
                    otherwise: field("alternative")
                        .map(|body| WayNode::new("else", leaves(body), Some(body))),
                    written_type: field("type"),
                    value: field("value"),
                },
                None => Form::Parts,
            },
            "assignment_expression" | "compound_assignment_expr" => {
                let mut cursor = node.walk();
                let mut signs = node.children(&mut cursor).filter(|part| !part.is_named());
                match (field("left"), signs.next(), field("right")) {
                    (Some(left), Some(sign), Some(right)) => Form::Assign {
                        left,
                        name: left.start_byte()..sign.end_byte(),
                        right: Some(right),
                        binds: sign.kind() == "=",
                        when: None,
                    },
                    _ => Form::Parts,
                }
            }
            "binary_expression" => Form::Operator {
                may_stop: field("operator").is_some_and(|it| matches!(it.kind(), "&&" | "||")),
                when: None,
            },
            "range_expression" if parts(node).len() == 2 => Form::Operator {
                may_stop: false,
                when: None,
            },
            "let_chain" => Form::Conditions,
            "macro_invocation" => match field("macro").and_then(|name| name.next_sibling()) {
                Some(mark) => Form::Macro {
                    name: mark.end_byte(),
                },
                None => Form::Nothing,
            },
            "let_condition" => match (field("pattern"), field("value")) {
                (Some(pattern), Some(value)) => Form::Let { pattern, value },
                _ => Form::Parts,
            },
            "closure_expression" => Form::Closure(ClosureNode {
                own_word: None,
                names: vec![],
                takes: field("parameters").into_iter().collect(),
                apart: ["parameters", "return_type"]
                    .into_iter()
                    .filter_map(field)
                    .collect(),
                body: field("body"),
            }),
            "return_expression" => Form::Leave {
                leap: Leap::Return,
                value: parts(node).pop(),
            },
            "break_expression" => Form::Leave {
                leap: Leap::Break(label(node)),
                value: parts(node).into_iter().find(|part| part.kind() != "label"),
            },
            "continue_expression" => Form::Leave {
                leap: Leap::Continue(label(node)),
                value: None,
            },
            "yield_expression" => Form::GiveBack(parts(node).pop()),
            "call_expression" if is_break(node) => Form::Leave {
                leap: Leap::Break(field("function").and_then(label)),
                value: field("arguments").and_then(|given| match parts(given)[..] {
                    [] => None,
                    [value] => Some(value),
                    _ => Some(given),
                }),
            },
            "call_expression" if is_misread(node) => Form::Parts,
            "call_expression"
            | "field_expression"
            | "index_expression"
            | "try_expression"
            | "await_expression"
            | "parenthesized_expression"
            | "reference_expression"
            | "unary_expression"
            | "type_cast_expression" => Form::Chain,
            "if_expression" => match field("condition") {
                Some(asks) => Form::Decide {
                    name: None,
                    asks,
                    also: vec![],
                    apart: vec![],
                    names: vec![],
                    ways: vec![
                        WayNode {
                            patterns: with_let(asks),
                            ..way("yes", field("consequence"))
                        },
                        way("no", field("alternative").and_then(|no| parts(no).pop())),
                    ],
                    kind: DecideKind::One,
                },
                None => Form::Parts,
            },
            "match_expression" => match (field("value"), field("body")) {
                (Some(asks), Some(body)) => decide_by_pattern(asks, body),
                _ => Form::Parts,
            },
            "for_expression" => match (field("pattern"), field("value")) {
                (Some(pattern), Some(value)) => Form::Loop {
                    name: word(node, "for").start_byte()..value.end_byte(),
                    start: None,
                    header: pattern.start_byte()..value.end_byte(),
                    goes_through: Some(value),
                    names: vec![],
                    first: vec![],
                    assigns: None,
                    held: vec![],
                    apart: vec![pattern],
                    patterns: vec![pattern],
                    body: field("body"),
                    behind: vec![],
                    assigns_behind: vec![],
                    labels: label(node).into_iter().collect(),
                    ends: LoopEnd::BeforeBody,
                },
                _ => Form::Parts,
            },
            "while_expression" => match field("condition") {
                Some(condition) => Form::Loop {
                    name: word(node, "while").start_byte()..condition.end_byte(),
                    start: None,
                    header: condition.byte_range(),
                    goes_through: None,
                    names: vec![],
                    first: vec![],
                    assigns: None,
                    held: vec![condition],
                    apart: vec![],
                    patterns: with_let(condition),
                    body: field("body"),
                    behind: vec![],
                    assigns_behind: vec![],
                    labels: label(node).into_iter().collect(),
                    ends: LoopEnd::BeforeBody,
                },
                None => Form::Parts,
            },
            "loop_expression" => {
                let word = word(node, "loop");
                Form::Loop {
                    name: word.byte_range(),
                    start: None,
                    header: word.end_byte()..word.end_byte(),
                    goes_through: None,
                    names: vec![],
                    first: vec![],
                    assigns: None,
                    held: vec![],
                    apart: vec![],
                    patterns: vec![],
                    body: field("body"),
                    behind: vec![],
                    assigns_behind: vec![],
                    labels: label(node).into_iter().collect(),
                    ends: LoopEnd::Never,
                }
            }
            kind if is_apart(kind) => Form::Apart,
            _ => Form::Parts,
        }
    }

    fn link<'t>(&self, node: Node<'t>) -> Option<Link<'t>> {
        let field = |name| node.child_by_field_name(name);
        let first = || parts(node).into_iter().next();
        Some(match node.kind() {
            "call_expression" if !is_misread(node) => Link::Call(call(node)?),
            "index_expression" => match parts(node)[..] {
                [on, index] => Link::Index { on, index },
                _ => return None,
            },
            "try_expression" => Link::Try { on: first()? },
            "await_expression" => Link::Await { on: first()? },
            "field_expression" | "reference_expression" | "type_cast_expression" => Link::Around {
                on: field("value")?,
                written_type: field("type"),
            },
            "parenthesized_expression" | "unary_expression" => Link::Around {
                on: first()?,
                written_type: None,
            },
            _ => return None,
        })
    }

    /// From a condition those that a `let` in it binds, also from the guard in a pattern of a
    /// `match`.
    fn names_in<'t>(&self, pattern: Node<'t>) -> Vec<Node<'t>> {
        let mut names = vec![];
        let mut waiting = vec![pattern];
        while let Some(node) = waiting.pop() {
            match node.kind() {
                "identifier" | "self" | "shorthand_field_identifier" => names.push(node),
                "let_condition" | "parameter" => {
                    waiting.extend(node.child_by_field_name("pattern"));
                }
                "let_chain" => {
                    let conditions = parts(node).into_iter();
                    waiting.extend(conditions.filter(|it| it.kind() == "let_condition"));
                }
                "match_pattern" => {
                    let guard = node.child_by_field_name("condition");
                    waiting.extend(parts(node).into_iter().next());
                    waiting.extend(guard.into_iter().flat_map(with_let));
                }
                "tuple_struct_pattern" | "struct_pattern" => {
                    let called = node.child_by_field_name("type");
                    let inner = parts(node).into_iter();
                    waiting.extend(inner.filter(|it| Some(*it) != called));
                }
                "tuple_pattern" | "slice_pattern" | "field_pattern" | "captured_pattern"
                | "ref_pattern" | "mut_pattern" | "reference_pattern" | "or_pattern"
                | "closure_parameters" => waiting.extend(parts(node)),
                _ => {}
            }
        }
        names
    }

    fn is_bound_by_pattern(&self, name: &[u8]) -> bool {
        let name = String::from_utf8_lossy(name);
        !name.trim_start_matches('_').starts_with(char::is_uppercase)
    }

    fn assigned<'t>(&self, left: Node<'t>) -> Vec<Node<'t>> {
        let mut names = vec![];
        let mut waiting = vec![left];
        while let Some(node) = waiting.pop() {
            match node.kind() {
                "identifier" => names.push(node),
                "field_initializer" => waiting.extend(node.child_by_field_name("value")),
                "struct_expression" => waiting.extend(node.child_by_field_name("body")),
                "call_expression" => waiting.extend(node.child_by_field_name("arguments")),
                "tuple_expression"
                | "array_expression"
                | "parenthesized_expression"
                | "field_initializer_list"
                | "shorthand_field_initializer"
                | "arguments" => waiting.extend(parts(node)),
                _ => {}
            }
        }
        names
    }

    fn is_range(&self, root: Node) -> bool {
        root.kind() == "range_expression"
    }

    fn is_self(&self, node: Node) -> bool {
        node.kind() == "self"
    }

    fn on_a_value(&self, name: &str) -> OnAValue {
        match name {
            "filter" | "filter_map" | "skip" | "skip_while" | "take" | "take_while" | "step_by"
            | "partition" => OnAValue::List(ListCall::Filter),
            "retain" | "dedup" | "dedup_by" | "dedup_by_key" => {
                OnAValue::ListAlways(ListCall::Filter)
            }
            "map" | "flat_map" | "for_each" | "try_for_each" => OnAValue::List(ListCall::Each),
            "fold" | "try_fold" | "reduce" | "sum" | "product" | "count" | "min" | "max"
            | "min_by" | "max_by" | "min_by_key" | "max_by_key" | "all" | "any" | "find"
            | "find_map" | "position" | "last" => OnAValue::List(ListCall::Reduce),
            "expect" | "unwrap_or" | "unwrap_or_else" | "unwrap_or_default" | "map_err" | "zip"
            | "enumerate" | "chain" => OnAValue::Wrapper,
            "ok_or" | "ok_or_else" => OnAValue::OkOr,
            _ => OnAValue::Other,
        }
    }

    fn is_over_many(&self, name: &str) -> bool {
        OVER_MANY.contains(&name)
    }

    fn is_wrapper(&self, path: &str) -> bool {
        let last = path.rsplit("::").next().unwrap_or(path);
        last.starts_with(char::is_uppercase)
            || matches!(
                path,
                "Box::new" | "Rc::new" | "Arc::new" | "Vec::from" | "String::from"
            )
    }

    fn gives_many(&self, path: &str) -> bool {
        path.rsplit("::").nth(1) == Some("iter")
    }

    fn is_call_or_closure(kind: &str) -> bool {
        matches!(kind, "call_expression" | "closure_expression")
    }

    fn is_one_token(kind: &str) -> bool {
        matches!(
            kind,
            "string_literal" | "raw_string_literal" | "char_literal" | "lifetime" | "label"
        )
    }

    fn is_left_alone<'f>(
        parent: &str,
        child: Node,
        field: impl Fn() -> Option<&'f str>,
    ) -> Option<Alone> {
        let is_closure = match parent {
            "closure_expression" => field() == Some("body"),
            "function_item" => return Some(Alone::Function),
            "async_block" | "gen_block" => child.kind() == "block",
            _ => false,
        };
        is_closure.then_some(Alone::Closure)
    }

    fn is_loose_text(_: &str) -> bool {
        false
    }

    fn token(text: &[u8], parent: &str) -> TokenKind {
        let is_of_types = matches!(parent, "type_arguments" | "type_parameters");
        match text {
            b"(" | b"[" => TokenKind::Opening,
            b"<" if is_of_types => TokenKind::Opening,
            b")" | b"]" => TokenKind::Closing,
            b">" if is_of_types => TokenKind::Closing,
            b"}" => TokenKind::ClosingBrace,
            b"." => TokenKind::Dot,
            b"," if matches!(parent, "tuple_expression" | "tuple_pattern" | "tuple_type") => {
                TokenKind::CommaOfTuple
            }
            b"," => TokenKind::Comma,
            b"mut"
                if matches!(
                    parent,
                    "let_declaration" | "mut_pattern" | "parameter" | "field_pattern"
                ) =>
            {
                TokenKind::Dropped
            }
            _ => TokenKind::Other,
        }
    }
}

impl Scopes for Rust {
    fn binds<'t>(&self, node: Node<'t>) -> Vec<Binding<'t>> {
        let field = |name| node.child_by_field_name(name);
        let other = |names: Vec<Node<'t>>| {
            let names = names.into_iter();
            names.map(|it| Binding::of(it, Means::Other)).collect()
        };
        match node.kind() {
            "function_item" => {
                // Such as `#![cfg(…)]`, which is about the Function too.
                let is_told_more = field("body").is_some_and(starts_with_attribute);
                let means = match is_told_more {
                    true => Means::Other,
                    false => Means::Function(node, 0),
                };
                let name = field("name").into_iter();
                name.map(|it| Binding::of(it, means)).collect()
            }
            "foreign_mod_item" => {
                let items = field("body").map(parts).unwrap_or_default().into_iter();
                other(
                    items
                        .filter_map(|it| it.child_by_field_name("name"))
                        .collect(),
                )
            }
            "extern_crate_declaration" => {
                other(field("alias").or(field("name")).into_iter().collect())
            }
            "use_declaration" => field("argument").map(imported).unwrap_or_default(),
            "let_declaration" => {
                let Some(pattern) = field("pattern") else {
                    return vec![];
                };
                match field("value") {
                    Some(value)
                        if value.kind() == "closure_expression"
                            && pattern.kind() == "identifier"
                            && field("type").is_none() =>
                    {
                        vec![Binding::of(
                            pattern,
                            Means::Function(value, node.end_byte()),
                        )]
                    }
                    _ => other(self.names_in(pattern)),
                }
            }
            "let_condition" | "for_expression" => other(
                field("pattern")
                    .map(|it| self.names_in(it))
                    .unwrap_or_default(),
            ),
            "match_pattern" => other(self.names_in(node)),
            "const_item" | "static_item" | "struct_item" | "enum_item" | "union_item"
            | "type_item" | "trait_item" => other(field("name").into_iter().collect()),
            "mod_item" => {
                let body = field("body").filter(|it| !starts_with_attribute(*it));
                let means = body.map_or(Means::Other, Means::Module);
                let name = field("name").into_iter();
                name.map(|it| Binding::of(it, means)).collect()
            }
            _ => vec![],
        }
    }

    fn binds_inside<'t>(&self, node: Node<'t>) -> Vec<Binding<'t>> {
        let field = |name| node.child_by_field_name(name);
        let types = field("type_parameters").map(parts).unwrap_or_default();
        let types = types
            .into_iter()
            .filter_map(|it| it.child_by_field_name("name"));
        let takes = field("parameters").filter(|_| self.is_function(node));
        let takes = takes.map(parts).unwrap_or_default();
        let takes = takes.into_iter().flat_map(|it| self.names_in(it));
        types
            .chain(takes)
            .map(|it| Binding::of(it, Means::Other))
            .collect()
    }

    fn is_scope(&self, node: Node) -> bool {
        node.kind() == "block" || self.is_function(node)
    }

    fn is_function(&self, node: Node) -> bool {
        matches!(node.kind(), "function_item" | "closure_expression")
    }

    fn has_members(&self, node: Node) -> bool {
        node.kind() == "declaration_list"
    }

    fn is_module(&self, node: Node) -> bool {
        matches!(node.kind(), "source_file" | "mod_item")
    }

    fn declared<'t>(&self, statement: Node<'t>) -> Node<'t> {
        statement
    }

    fn globs<'t>(&self, statement: Node<'t>) -> Vec<Glob<'t>> {
        let argument = match statement.kind() {
            "use_declaration" => statement.child_by_field_name("argument"),
            _ => None,
        };
        argument.map(globs).unwrap_or_default()
    }

    fn made<'t>(&self, statement: Node<'t>, source: &[u8]) -> Made<'t> {
        if statement.kind() == "foreign_mod_item" {
            // What is declared in it belongs to the module.
            let body = statement.child_by_field_name("body");
            let mut items = body.map(parts).unwrap_or_default().into_iter();
            return match items.any(|it| macro_called(it).is_some()) {
                true => Made::Anything,
                false => Made::Names(vec![]),
            };
        }
        let Some(called) = macro_called(statement) else {
            return Made::Names(vec![]);
        };
        let name = called.child_by_field_name("macro");
        match name.and_then(|it| source.get(it.byte_range())) {
            Some(b"proptest" | b"proptest::proptest") => Made::Names(functions_given_to(called)),
            _ => Made::Anything,
        }
    }

    fn is_seen_outside(&self, statement: Node, source: &[u8]) -> Seen {
        if statement.kind() == "foreign_mod_item" {
            // Each of the Functions in it has a word of its own.
            return Seen::NotKnown;
        }
        let mut cursor = statement.walk();
        let mut children = statement.children(&mut cursor);
        let Some(word) = children.find(|it| it.kind() == "visibility_modifier") else {
            return Seen::No;
        };
        match source.get(word.byte_range()) {
            Some(b"pub" | b"pub(crate)" | b"pub(super)") => Seen::Yes,
            _ => Seen::NotKnown,
        }
    }

    fn is_same_everywhere(&self, condition: Node, source: &[u8]) -> bool {
        let name = condition.named_child(0).and_then(|it| it.child(0));
        name.and_then(|it| source.get(it.byte_range())) == Some(b"cfg")
    }

    fn is_always_there(&self, name: &[u8]) -> bool {
        ALWAYS_THERE.contains(&name)
    }

    /// Every attribute counts that isn't known to leave what it is about as it is: others hold a
    /// condition too, as `cfg_attr` and `test` do, and a macro can put anything in its place.
    fn is_condition(&self, node: Node, source: &[u8]) -> Option<bool> {
        if is_comment(node) {
            return None;
        }
        if node.kind() != "attribute_item" {
            return Some(false);
        }
        let attribute = node.named_child(0);
        let name = attribute.and_then(|it| it.child(0));
        let name = name.and_then(|name| source.get(name.byte_range()));
        let changes_nothing = name.is_some_and(|name| CHANGE_NOTHING.contains(&name));
        (!changes_nothing).then_some(true)
    }

    /// Beyond ASCII two can be the same with other bytes.
    fn is_plain(&self, name: &[u8]) -> bool {
        name.is_ascii()
    }

    fn bare<'n>(&self, name: &'n [u8]) -> &'n [u8] {
        name.strip_prefix(b"r#").unwrap_or(name)
    }
}

/// Attributes of Rust itself that leave a Function where it is, under its name.
const CHANGE_NOTHING: [&[u8]; 13] = [
    b"allow",
    b"cold",
    b"deny",
    b"deprecated",
    b"doc",
    b"expect",
    b"forbid",
    b"inline",
    b"must_use",
    b"no_mangle",
    b"target_feature",
    b"track_caller",
    b"warn",
];

/// What can be called by its bare name without any `use`: what every module of Rust has, in any
/// edition, and `Self`.
const ALWAYS_THERE: [&[u8]; 10] = [
    b"Err",
    b"None",
    b"Ok",
    b"Self",
    b"Some",
    b"align_of",
    b"align_of_val",
    b"drop",
    b"size_of",
    b"size_of_val",
];

/// The call of a macro that this item is.
fn macro_called(item: Node<'_>) -> Option<Node<'_>> {
    let called = match item.kind() {
        "expression_statement" => item.named_child(0),
        _ => Some(item),
    };
    called.filter(|it| it.kind() == "macro_invocation")
}

/// The names behind each `fn` that a macro is given, but for those in the bodies.
fn functions_given_to(called: Node<'_>) -> Vec<Node<'_>> {
    let mut names = vec![];
    for given in parts(called) {
        let mut cursor = given.walk();
        let mut is_next = false;
        for token in given.children(&mut cursor).filter(|it| !is_comment(*it)) {
            names.extend(is_next.then_some(token));
            is_next = token.kind() == "fn";
        }
    }
    names
}

/// What a `use` brings in without naming it.
fn globs(argument: Node<'_>) -> Vec<Glob<'_>> {
    let mut found = vec![];
    // Each with the names before it. None if they lead elsewhere, whatever comes behind.
    let mut waiting = vec![(argument, Some(vec![]))];
    while let Some((node, before)) = waiting.pop() {
        match node.kind() {
            "scoped_use_list" => {
                let before = before.and_then(|it| longer(it, node.child_by_field_name("path")));
                waiting.extend(node.child_by_field_name("list").map(|list| (list, before)));
            }
            "use_list" => {
                let parts = parts(node).into_iter();
                waiting.extend(parts.map(|it| (it, before.clone())));
            }
            "use_wildcard" => {
                let path = match parts(node).into_iter().next() {
                    Some(path) => before.and_then(|it| longer(it, Some(path))),
                    None => before,
                };
                found.push(path.map_or(Glob::Elsewhere, |path| leads_to(&path)));
            }
            _ => {}
        }
    }
    found
}

/// The names of a path behind those before it, if it can still lead into this File.
fn longer<'t>(mut before: Vec<Node<'t>>, path: Option<Node<'t>>) -> Option<Vec<Node<'t>>> {
    // At most `self::super::helpers`.
    const MOST: usize = 3;
    let at = before.len();
    let mut path = path?;
    while before.len() < MOST {
        if path.kind() != "scoped_identifier" {
            before.insert(at, path);
            return Some(before);
        }
        before.insert(at, path.child_by_field_name("name")?);
        // Without one it starts with `::`, at a package.
        path = path.child_by_field_name("path")?;
    }
    None
}

/// Where the names behind this path are, as Rust reads one since 2018.
fn leads_to<'t>(path: &[Node<'t>]) -> Glob<'t> {
    let path = match path {
        [first, rest @ ..] if first.kind() == "self" => rest,
        path => path,
    };
    match path {
        [only] if only.kind() == "super" => Glob::Around,
        // No module has a name such as `crate`, so that leads elsewhere.
        [name] => Glob::Within(*name),
        [first, name] if first.kind() == "super" => Glob::Beside(*name),
        _ => Glob::Elsewhere,
    }
}

/// Whether a block has an attribute of its own, which only comments can stand before.
fn starts_with_attribute(block: Node) -> bool {
    let first = parts(block).into_iter().next();
    first.is_some_and(|it| it.kind() == "inner_attribute_item")
}

/// The names that a `use` brings in.
fn imported<'t>(argument: Node<'t>) -> Vec<Binding<'t>> {
    let mut found = vec![];
    // Each with the path before it, whose last name `self` stands for.
    let mut waiting = vec![(argument, None::<Node<'t>>)];
    while let Some((node, before)) = waiting.pop() {
        let field = |name| node.child_by_field_name(name);
        let name = match node.kind() {
            "use_wildcard" => {
                found.push(Binding {
                    name: None,
                    means: Means::Other,
                });
                None
            }
            "use_as_clause" => field("alias"),
            "scoped_use_list" => {
                waiting.extend(field("list").map(|list| (list, field("path"))));
                None
            }
            "use_list" => {
                waiting.extend(parts(node).into_iter().map(|it| (it, before)));
                None
            }
            "scoped_identifier" => field("name"),
            "self" => before.map(|it| it.child_by_field_name("name").unwrap_or(it)),
            "identifier" => Some(node),
            _ => None,
        };
        found.extend(name.map(|it| Binding::of(it, Means::Imported)));
    }
    found
}

/// What doesn't run with the Function: Types, patterns, attributes and items.
fn is_apart(kind: &str) -> bool {
    kind.ends_with("_type")
        || kind.ends_with("_pattern")
        || kind.ends_with("_item")
        || matches!(
            kind,
            "scoped_identifier"
                | "generic_function"
                | "scoped_type_identifier"
                | "type_arguments"
                | "closure_parameters"
                | "use_declaration"
        )
}

/// The condition if a `let` in it can bind names, and nothing otherwise.
fn with_let(condition: Node<'_>) -> Vec<Node<'_>> {
    let has_let = matches!(condition.kind(), "let_condition" | "let_chain");
    has_let.then_some(condition).into_iter().collect()
}

fn way<'t>(answer: &'static str, body: Option<Node<'t>>) -> WayNode<'t> {
    WayNode::new(answer, body.and_then(leaves), body)
}

/// A `match`. Without arms it is only its value.
fn decide_by_pattern<'t>(asks: Node<'t>, body: Node<'t>) -> Form<'t> {
    let (mut also, mut apart, mut ways) = (vec![], vec![], vec![]);
    for arm in parts(body) {
        let Some(pattern) = arm.child_by_field_name("pattern") else {
            continue;
        };
        let guard = pattern.child_by_field_name("condition");
        also.extend(guard.map(|condition| Guard {
            pattern: parts(pattern).into_iter().next(),
            condition,
        }));
        apart.extend(
            parts(pattern)
                .into_iter()
                .filter(|part| Some(*part) != guard),
        );
        let value = arm.child_by_field_name("value");
        ways.push(WayNode {
            answers: vec![Answer::Written(pattern)],
            patterns: vec![pattern],
            names: vec![],
            leaves: value.and_then(leaves),
            body: value.into_iter().collect(),
        });
    }
    if ways.is_empty() {
        return Form::Only(asks);
    }
    Form::Decide {
        name: None,
        asks,
        also,
        apart,
        names: vec![],
        ways,
        kind: DecideKind::One,
    }
}

/// The word that a loop starts with, behind its label.
fn word<'t>(node: Node<'t>, word: &str) -> Node<'t> {
    let mut cursor = node.walk();
    let mut children = node.children(&mut cursor);
    children.find(|child| child.kind() == word).unwrap_or(node)
}

/// The jump that a way ends with. What a block ends in is looked at, but no way of a decision, no
/// `async` block, which `return` leaves alone, and no block with a label, since the code can go on
/// behind it from anywhere in it (D-179).
fn leaves(mut body: Node<'_>) -> Option<Leap<Node<'_>>> {
    loop {
        let last = match body.kind() {
            "return_expression" => return Some(Leap::Return),
            "break_expression" => return Some(Leap::Break(label(body))),
            "continue_expression" => return Some(Leap::Continue(label(body))),
            "call_expression" => {
                let called = body.child_by_field_name("function");
                return called
                    .filter(|_| is_break(body))
                    .map(|it| Leap::Break(label(it)));
            }
            "block" if label(body).is_some() => None,
            "block" | "unsafe_block" | "try_block" | "expression_statement" => {
                let mut inner = parts(body);
                while inner
                    .pop_if(|last| last.kind() == "empty_statement")
                    .is_some()
                {}
                inner.pop()
            }
            _ => None,
        };
        body = last?;
    }
}

/// The label that it has, or that it goes to.
fn label(node: Node<'_>) -> Option<Node<'_>> {
    parts(node).into_iter().find(|part| part.kind() == "label")
}

fn block<'t>(node: Node<'t>, around: Option<BlockKind<'t>>) -> Form<'t> {
    let mut inner = parts(node);
    let end = inner.pop_if(|last| {
        let is_statement = match last.kind() {
            "expression_statement" => is_ended(*last),
            "let_declaration" | "empty_statement" => true,
            kind => is_apart(kind) && kind.ends_with("_item"),
        };
        !is_statement
    });
    let statements = inner.into_iter().map(|node| Statement {
        is_ended: node.kind() != "expression_statement" || is_ended(node),
        node: held(node),
    });
    Form::Block {
        around,
        names: vec![],
        statements: statements.collect(),
        end: end.map(held),
    }
}

/// The expression of a statement, or the node itself if it is something else.
fn held(node: Node) -> Node {
    let held = parts(node).into_iter().next();
    held.filter(|_| node.kind() == "expression_statement")
        .unwrap_or(node)
}

fn is_ended(statement: Node) -> bool {
    let last = statement.child_count().checked_sub(1);
    let last = last.and_then(|last| statement.child(last));
    last.is_some_and(|last| last.kind() == ";")
}

/// Whether the grammar takes something for a call that is none. In `break (a, b)` and
/// `a = b..(c)` it takes what stands before the bracket for what is called.
fn is_misread(call: Node) -> bool {
    let called = call.child_by_field_name("function");
    called.is_some_and(|called| {
        matches!(
            called.kind(),
            "assignment_expression"
                | "binary_expression"
                | "break_expression"
                | "closure_expression"
                | "compound_assignment_expr"
                | "range_expression"
                | "reference_expression"
                | "return_expression"
                | "type_cast_expression"
                | "unary_expression"
                | "yield_expression"
        )
    })
}

/// Whether that is a `break` with its value in brackets.
fn is_break(call: Node) -> bool {
    let called = call.child_by_field_name("function");
    called.is_some_and(|called| {
        called.kind() == "break_expression" && parts(called).iter().all(|it| it.kind() == "label")
    })
}

fn call(node: Node<'_>) -> Option<CallNode<'_>> {
    let opening = node.child_by_field_name("arguments")?;
    let mut called = node.child_by_field_name("function")?;
    let mut type_arguments = None;
    if called.kind() == "generic_function" {
        type_arguments = called.child_by_field_name("type_arguments");
        called = called.child_by_field_name("function")?;
    }
    let callee = match called.kind() {
        "identifier" | "scoped_identifier" => Callee::Free(called),
        "field_expression" => Callee::OnValue {
            on: called.child_by_field_name("value")?,
            name: called.child_by_field_name("field")?,
        },
        _ => Callee::Unnamed(called),
    };
    let arguments = parts(opening);
    let given = |argument: &&Node| argument.kind() != "attribute_item";
    Some(CallNode {
        node,
        callee,
        type_arguments,
        given: arguments.iter().filter(given).count(),
        arguments,
        opening,
    })
}
