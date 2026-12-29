//! The steps inside a TypeScript Function.

use std::collections::HashSet;
use std::mem::take;
use std::ops::Range;

use core_rules::inside::{Inside, NotOpened, Opener};
use core_rules::model::{Content, QualifiedName, RepoPath};
use tree_sitter::Node;

use super::called::{Around, Binding, By, Means, Scopes};
use super::grammar::{
    Answer, BlockKind, CallNode, Callee, ClosureNode, DecideKind, Form, Grammar, Guard, Leap, Link,
    ListCall, LoopEnd, OnAValue, Pair, SideBySide, Statement, TokenKind, WayNode, is_comment,
    parts,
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
        return TypeScript::of(opened, bytes, &tokens).open(opened, function);
    };
    let tokens = Tokens::without::<TypeScript>(function, bytes, &mended.taken);
    let place = Place::of(function, &tokens);
    let again = place.find(mended.tree.root_node(), &tokens);
    let again = again.ok_or(NotOpened::NotUnderstood)?;
    let tokens = tokens.again::<TypeScript>(again, &mended.taken);
    TypeScript::of(opened, bytes, &tokens).open(opened, again)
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
                .map(|(it, _)| Place::of(*it, tokens))
                .collect(),
        }
    }

    fn open(&self, opened: &Opened, function: Node) -> Result<Inside, NotOpened> {
        let Opened {
            file, functions, ..
        } = opened;
        let around = Around::of(
            self,
            self.source,
            *file,
            opened.function,
            function,
            functions,
        );
        let called = |by: &By| around.called(self, self.source, by);
        open(self, &called, &self.signature(function), self.tokens)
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
            names: body.map(known_in_all).unwrap_or_default(),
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
    fn by(&self, callee: &Callee) -> By {
        match *callee {
            Callee::Free(name) if name.kind() == "identifier" => By::Name(name.byte_range()),
            Callee::Made { what, .. } if what.kind() == "identifier" => {
                By::Through(what.byte_range())
            }
            _ => By::Other,
        }
    }

    fn form<'t>(&self, node: Node<'t>) -> Form<'t> {
        let field = |name| node.child_by_field_name(name);
        match node.kind() {
            "function_declaration"
            | "generator_function_declaration"
            | "function_signature"
            | "method_definition"
            | "jsx_closing_element"
            | "jsx_namespace_name" => Form::Nothing,
            "identifier" | "this" | "shorthand_property_identifier" => Form::Name,
            "arrow_function" | "function_expression" | "generator_function" => {
                if self.named.contains(&Place::of(node, self.tokens)) {
                    return Form::Nothing;
                }
                let taken = field("parameters").map(parts).unwrap_or_default();
                let taken = taken
                    .iter()
                    .filter_map(|it| it.child_by_field_name("pattern"));
                Form::Closure(ClosureNode {
                    own_word: (node.kind() != "arrow_function").then_some(b"this"),
                    takes: field("parameter").into_iter().chain(taken).collect(),
                    names: field("body").map(known_in_all).unwrap_or_default(),
                    apart: field("parameters").into_iter().collect(),
                    body: field("body"),
                })
            }
            // An expression statement has a `;`, whether one is written or not.
            "statement_block" | "expression_statement" => {
                let statements = parts(node);
                Form::Block {
                    around: None,
                    names: known_in_block(&statements),
                    statements: statements.into_iter().map(Statement::ended).collect(),
                    end: None,
                }
            }
            "jsx_opening_element" | "jsx_self_closing_element" => {
                let is_word = |name: &Node| {
                    name.kind() == "identifier" && self.text(*name).starts_with(char::is_lowercase)
                };
                let word = field("name").filter(is_word);
                let parts = parts(node).into_iter().filter(|it| Some(*it) != word);
                Form::These(parts.collect())
            }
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
                        binds: matches!(sign.kind(), "=" | "??=" | "||=" | "&&="),
                        when: sign.kind().strip_suffix('=').and_then(answer),
                    },
                    _ => Form::Parts,
                }
            }
            "update_expression" => changed(node),
            "unary_expression" if is_delete(node) => changed(node),
            "binary_expression" => {
                let answer = field("operator").and_then(|sign| answer(sign.kind()));
                let when = match (field("left"), answer, field("right")) {
                    (Some(left), Some(answer), Some(right)) => Some((left, answer, right)),
                    _ => None,
                };
                Form::Operator {
                    may_stop: when.is_some(),
                    when,
                }
            }
            "if_statement" => match field("condition") {
                Some(asks) => {
                    let no = field("alternative").and_then(|no| parts(no).pop());
                    decide(in_brackets(asks), field("consequence"), no)
                }
                None => Form::Parts,
            },
            "ternary_expression" => match field("condition") {
                Some(asks) => decide(asks, field("consequence"), field("alternative")),
                None => Form::Parts,
            },
            "switch_statement" => match (field("value"), field("body")) {
                (Some(asks), Some(body)) => decide_by_case(in_brackets(asks), body),
                _ => Form::Parts,
            },
            "catch_clause" => match (node.child(0), field("body")) {
                (Some(word), Some(body)) => Form::Decide {
                    name: Some("try"),
                    asks: word,
                    also: vec![],
                    apart: field("parameter").into_iter().collect(),
                    names: vec![],
                    ways: vec![WayNode {
                        names: field("parameter").into_iter().collect(),
                        ..WayNode::new("catch", leaves(&[body], false), Some(body))
                    }],
                    kind: DecideKind::One,
                },
                _ => Form::Parts,
            },
            "try_statement" => match field("body") {
                Some(body) => Form::Try {
                    body,
                    catch: field("handler"),
                    finally: field("finalizer"),
                },
                None => Form::Parts,
            },
            "for_in_statement" | "for_statement" | "while_statement" | "do_statement" => {
                repeat(node, vec![]).unwrap_or(Form::Parts)
            }
            "labeled_statement" => labelled(node),
            "sequence_expression" => Form::Sequence,
            "throw_statement" => match parts(node)[..] {
                [value] => Form::Throw(value),
                _ => Form::Parts,
            },
            "yield_expression" => Form::GiveBack(parts(node).into_iter().next()),
            "return_statement" => Form::Leave {
                leap: Leap::Return,
                value: parts(node).into_iter().next(),
            },
            "break_statement" => Form::Leave {
                leap: Leap::Break(field("label")),
                value: None,
            },
            "continue_statement" => Form::Leave {
                leap: Leap::Continue(field("label")),
                value: None,
            },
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

    fn is_known_ahead(&self) -> bool {
        true
    }

    /// Also those in the brackets of an index, and in a call that isn't followed. A closure there
    /// has names of its own, so it is left out.
    fn names_called<'t>(&self, path: Node<'t>) -> Vec<Node<'t>> {
        let mut names = vec![];
        let mut waiting = vec![path];
        while let Some(node) = waiting.pop() {
            match self.form(node) {
                Form::Name => names.push(node),
                Form::Nothing | Form::Apart | Form::Closure(_) => {}
                // What stands behind is a Type.
                _ if matches!(node.kind(), "as_expression" | "satisfies_expression") => {
                    waiting.extend(parts(node).into_iter().next());
                }
                _ => waiting.extend(parts(node)),
            }
        }
        names
    }

    /// Also that of a class, which has one like a Type's.
    fn names_in<'t>(&self, pattern: Node<'t>) -> Vec<Node<'t>> {
        let mut names = vec![];
        let mut waiting = vec![pattern];
        while let Some(node) = waiting.pop() {
            match node.kind() {
                "identifier"
                | "this"
                | "type_identifier"
                | "shorthand_property_identifier_pattern" => names.push(node),
                "pair_pattern" => waiting.extend(node.child_by_field_name("value")),
                "assignment_pattern" | "object_assignment_pattern" => {
                    waiting.extend(node.child_by_field_name("left"));
                }
                "type_assertion" => waiting.extend(parts(node).pop()),
                "as_expression"
                | "satisfies_expression"
                | "non_null_expression"
                | "parenthesized_expression"
                | "rest_pattern" => waiting.extend(parts(node).into_iter().next()),
                "array_pattern" | "object_pattern" => waiting.extend(parts(node)),
                _ => {}
            }
        }
        names
    }

    fn assigned<'t>(&self, left: Node<'t>) -> Vec<Node<'t>> {
        self.names_in(left)
    }

    fn side_by_side<'t>(&self, pattern: Node<'t>, value: Node<'t>) -> Option<SideBySide<'t>> {
        if pattern.kind() != "array_pattern" {
            return None;
        }
        let (value, is_awaited) = same_value(value);
        if !is_awaited || value.kind() != "call_expression" {
            return None;
        }
        let CallNode {
            callee: Callee::Free(path),
            arguments,
            ..
        } = self.call(value)?
        else {
            return None;
        };
        let name = self.tokens.path(&path.byte_range());
        if !matches!(name.as_str(), "Promise.all" | "Promise.allSettled") {
            return None;
        }
        let by = path.child_by_field_name("object")?;
        let [given] = arguments[..] else { return None };
        let (list, is_awaited) = same_value(given);
        if is_awaited || list.kind() != "array" {
            return None;
        }
        let (targets, entries) = (places(pattern), places(list));
        let is_one = |place: &Option<Node>, many| place.is_none_or(|it| it.kind() != many);
        let pairs_up = targets.len() == entries.len()
            && targets.iter().any(Option::is_some)
            && targets.iter().all(|it| is_one(it, "rest_pattern"))
            && entries.iter().all(|it| is_one(it, "spread_element"));
        let without_default = |target: Node<'t>| match target.kind() {
            "assignment_pattern" => left(target).unwrap_or(target),
            _ => target,
        };
        let pairs = entries.into_iter().zip(targets);
        pairs_up.then(|| SideBySide {
            by,
            list,
            pairs: pairs
                .map(|(entry, target)| Pair {
                    entry,
                    target: target.map(without_default),
                })
                .collect(),
        })
    }

    fn is_assignment_a_value(&self) -> bool {
        true
    }

    fn is_way_ended(&self) -> bool {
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

impl Scopes for TypeScript<'_> {
    fn binds<'t>(&self, node: Node<'t>) -> Vec<Binding<'t>> {
        let field = |name| node.child_by_field_name(name);
        let means = |means, names: Vec<Node<'t>>| {
            let names = names.into_iter();
            names.map(|it| Binding::of(it, means)).collect()
        };
        let name = || {
            field("name")
                .map(|it| self.names_in(it))
                .unwrap_or_default()
        };
        match node.kind() {
            "function_declaration" | "generator_function_declaration" => {
                means(Means::Function(node, 0), name())
            }
            "function_signature"
            | "class_declaration"
            | "abstract_class_declaration"
            | "enum_declaration"
            | "internal_module" => means(Means::Other, name()),
            "lexical_declaration" => {
                let is_const = field("kind").is_some_and(|word| word.kind() == "const");
                let each = parts(node).into_iter().flat_map(|it| {
                    let Some(name) = it.child_by_field_name("name") else {
                        return vec![];
                    };
                    let value = it.child_by_field_name("value").map(same_value);
                    match value {
                        Some((value, false))
                            if is_const && name.kind() == "identifier" && is_a_function(value) =>
                        {
                            vec![Binding::of(name, Means::Function(value, 0))]
                        }
                        _ => means(Means::Other, self.names_in(name)),
                    }
                });
                each.collect()
            }
            "variable_declaration" => means(
                Means::Other,
                declared(node).flat_map(|it| self.names_in(it)).collect(),
            ),
            "import_alias" => means(Means::Other, parts(node).into_iter().take(1).collect()),
            "import_statement" => imported(node),
            _ => vec![],
        }
    }

    /// At each `=`, `++`, `--` and `for`, but not at a `==` or a `=>`, which are many.
    fn may_assign_at(&self, source: &[u8]) -> impl Iterator<Item = usize> {
        let places = source.iter().enumerate();
        places.filter_map(|(at, byte)| {
            let is_one = match byte {
                b'=' => {
                    let before = at.checked_sub(1).and_then(|it| source.get(it));
                    let next = source.get(at + 1);
                    before != Some(&b'=') && !matches!(next, Some(b'=' | b'>'))
                }
                b'+' | b'-' => source.get(at + 1) == Some(byte),
                b'f' => source.get(at..at + 3) == Some(b"for"),
                _ => false,
            };
            is_one.then_some(at)
        })
    }

    fn assigns<'t>(&self, node: Node<'t>) -> Vec<Node<'t>> {
        let to = match node.kind() {
            // `using a = b` comes as one too.
            "assignment_expression" | "augmented_assignment_expression" => left(node),
            "for_in_statement" if node.child_by_field_name("kind").is_none() => left(node),
            "update_expression" => node.child_by_field_name("argument"),
            _ => None,
        };
        to.map(|it| self.names_in(it)).unwrap_or_default()
    }

    fn binds_inside<'t>(&self, node: Node<'t>) -> Vec<Binding<'t>> {
        let field = |name| node.child_by_field_name(name);
        let mut patterns = vec![];
        match node.kind() {
            "class" => patterns.extend(field("name")),
            "catch_clause" => patterns.extend(field("parameter")),
            "for_in_statement" => {
                patterns.extend(field("left").filter(|_| field("kind").is_some()))
            }
            _ if self.is_function(node) => {
                if is_a_function(node) {
                    patterns.extend(field("name"));
                }
                patterns.extend(field("parameter"));
                let takes = field("parameters").map(parts).unwrap_or_default();
                patterns.extend(
                    takes
                        .iter()
                        .filter_map(|it| it.child_by_field_name("pattern")),
                );
            }
            _ => {}
        }
        let names = patterns.into_iter().flat_map(|it| self.names_in(it));
        names.map(|it| Binding::of(it, Means::Other)).collect()
    }

    fn is_scope(&self, node: Node) -> bool {
        matches!(
            node.kind(),
            "statement_block" | "switch_body" | "for_statement"
        ) || self.is_function(node)
    }

    fn is_function(&self, node: Node) -> bool {
        is_a_function(node)
            || matches!(
                node.kind(),
                "function_declaration" | "generator_function_declaration" | "method_definition"
            )
    }

    fn has_members(&self, _: Node) -> bool {
        false
    }

    fn is_module(&self, node: Node) -> bool {
        matches!(node.kind(), "program" | "internal_module" | "module")
    }

    fn declared<'t>(&self, statement: Node<'t>) -> Node<'t> {
        let mut node = statement;
        loop {
            let inner = match node.kind() {
                "export_statement" => node.child_by_field_name("declaration"),
                "ambient_declaration" => node.named_child(0),
                // A namespace.
                "expression_statement" => node
                    .named_child(0)
                    .filter(|it| it.kind() == "internal_module"),
                _ => None,
            };
            match inner {
                Some(inner) => node = inner,
                None => return node,
            }
        }
    }

    /// One with an escape in it can be the same as one without.
    fn is_plain(&self, name: &[u8]) -> bool {
        !name.contains(&b'\\')
    }
}

fn is_a_function(node: Node) -> bool {
    matches!(
        node.kind(),
        "arrow_function" | "function_expression" | "generator_function"
    )
}

/// The names that an `import` brings in.
fn imported(statement: Node<'_>) -> Vec<Binding<'_>> {
    // What is only imported as a Type is never what a call reaches. That is a global of the same
    // name, if there is one.
    let means = |is_type| match is_type {
        true => Means::Other,
        false => Means::Imported,
    };
    let is_type = is_for_types(statement);
    let mut names = vec![];
    let mut waiting = parts(statement);
    while let Some(node) = waiting.pop() {
        match node.kind() {
            "identifier" => names.push(Binding::of(node, means(is_type))),
            "import_specifier" => {
                let field = |name| node.child_by_field_name(name);
                let is_type = is_type || is_for_types(node);
                let name = field("alias").or(field("name"));
                names.extend(name.map(|it| Binding::of(it, means(is_type))));
            }
            "import_clause" | "namespace_import" | "named_imports" | "import_require_clause" => {
                waiting.extend(parts(node));
            }
            _ => {}
        }
    }
    names
}

/// Whether an import, or a name in its list, has the word `type` before it.
fn is_for_types(import: Node) -> bool {
    let mut cursor = import.walk();
    import.children(&mut cursor).any(|it| it.kind() == "type")
}

/// On which way the right side of this operator runs, if it may not.
fn answer(sign: &str) -> Option<&'static str> {
    match sign {
        "&&" => Some("yes"),
        "||" => Some("no"),
        "??" => Some("missing"),
        _ => None,
    }
}

/// What gives this value, without the brackets and Types around it and without an `await`, and
/// whether there was one.
fn same_value(mut node: Node<'_>) -> (Node<'_>, bool) {
    let mut is_awaited = false;
    loop {
        let inner = match node.kind() {
            "await_expression" => {
                is_awaited = true;
                parts(node).into_iter().next()
            }
            "parenthesized_expression"
            | "as_expression"
            | "satisfies_expression"
            | "non_null_expression" => parts(node).into_iter().next(),
            "type_assertion" => parts(node).pop(),
            _ => None,
        };
        match inner {
            Some(inner) => node = inner,
            None => return (node, is_awaited),
        }
    }
}

/// What stands between the commas of a list or a pattern. None at a gap; there is none behind the
/// last comma.
fn places(list: Node<'_>) -> Vec<Option<Node<'_>>> {
    let mut places = vec![];
    let mut place = None;
    let mut cursor = list.walk();
    for part in list.children(&mut cursor) {
        if part.kind() == "," {
            places.push(place.take());
        } else if part.is_named() && !is_comment(part) {
            place = Some(part);
        }
    }
    places.extend(place.map(Some));
    places
}

/// What stands in the brackets of an `if` or a `switch`.
fn in_brackets(node: Node) -> Node {
    parts(node).into_iter().next().unwrap_or(node)
}

fn decide<'t>(asks: Node<'t>, yes: Option<Node<'t>>, no: Option<Node<'t>>) -> Form<'t> {
    let way = |answer, body: Option<Node<'t>>| {
        WayNode::new(answer, body.and_then(|body| leaves(&[body], false)), body)
    };
    Form::Decide {
        name: None,
        asks,
        also: vec![],
        apart: vec![],
        names: vec![],
        ways: vec![way("yes", yes), way("no", no)],
        kind: DecideKind::One,
    }
}

/// A `switch`. Without cases it is only its value. A case without statements is one way with the
/// next.
fn decide_by_case<'t>(asks: Node<'t>, body: Node<'t>) -> Form<'t> {
    let (mut also, mut names, mut ways, mut answers) = (vec![], vec![], vec![], vec![]);
    let mut cases = parts(body).into_iter().peekable();
    while let Some(case) = cases.next() {
        let value = case.child_by_field_name("value");
        also.extend(value.map(|condition| Guard {
            pattern: None,
            condition,
        }));
        answers.push(value.map_or(Answer::Word("default"), Answer::Written));
        let statements = parts(case).into_iter().filter(|it| Some(*it) != value);
        let body: Vec<_> = statements.collect();
        names.extend(known_in_block(&body));
        if body.is_empty() && cases.peek().is_some() {
            continue;
        }
        ways.push(WayNode {
            patterns: vec![],
            names: vec![],
            answers: take(&mut answers),
            leaves: leaves(&body, true),
            body,
        });
    }
    if ways.is_empty() {
        return Form::Only(asks);
    }
    let is_default = |answer: &Answer| matches!(answer, Answer::Word(_));
    let has_default = ways.iter().any(|way| way.answers.iter().any(is_default));
    Form::Decide {
        name: None,
        asks,
        also,
        apart: vec![],
        names,
        ways,
        kind: DecideKind::Switch { has_default },
    }
}

/// A statement with one label or more. Those of a loop belong to it, since a `continue` can have
/// one.
fn labelled(mut node: Node<'_>) -> Form<'_> {
    let mut labels = vec![];
    while node.kind() == "labeled_statement"
        && let Some(body) = node.child_by_field_name("body")
    {
        labels.extend(node.child_by_field_name("label"));
        node = body;
    }
    let is_loop = matches!(
        node.kind(),
        "for_in_statement" | "for_statement" | "while_statement" | "do_statement"
    );
    let body = is_loop.then(|| repeat(node, labels.clone())).flatten();
    body.unwrap_or(Form::Block {
        around: Some(BlockKind::Labelled(labels)),
        names: vec![],
        statements: vec![Statement::ended(node)],
        end: None,
    })
}

/// A loop with these labels.
fn repeat<'t>(node: Node<'t>, labels: Vec<Node<'t>>) -> Option<Form<'t>> {
    let field = |name| node.child_by_field_name(name);
    let body = field("body");
    let word = node.child(0)?;
    if node.kind() == "do_statement" {
        let condition = field("condition")?;
        return Some(Form::Loop {
            name: condition.byte_range(),
            start: Some("do … while"),
            header: condition.byte_range(),
            goes_through: None,
            names: vec![],
            first: vec![],
            held: vec![],
            apart: vec![],
            patterns: vec![],
            assigns: None,
            body,
            behind: vec![condition],
            assigns_behind: assigned_in(condition),
            labels,
            ends: match is_true(condition) {
                true => LoopEnd::Never,
                false => LoopEnd::BehindBody,
            },
        });
    }
    let mut cursor = node.walk();
    let mut children = node.children(&mut cursor);
    let end = match field("condition") {
        Some(condition) if node.kind() == "while_statement" => condition.end_byte(),
        _ => children.find(|it| it.kind() == ")")?.end_byte(),
    };
    let (first, left, behind) = (field("initializer"), field("left"), field("increment"));
    let kind = field("kind").map(|word| word.kind());
    Some(Form::Loop {
        name: word.start_byte()..end,
        start: None,
        header: word.end_byte()..end,
        goes_through: field("right"),
        names: known_in_block(first.as_slice()),
        first: first.into_iter().collect(),
        held: field("condition").into_iter().collect(),
        apart: left.into_iter().chain(field("value")).collect(),
        patterns: left
            .filter(|_| matches!(kind, Some("let" | "const")))
            .into_iter()
            .collect(),
        assigns: left.filter(|_| matches!(kind, None | Some("var"))),
        body,
        behind: behind.into_iter().collect(),
        assigns_behind: behind.map(assigned_in).unwrap_or_default(),
        labels,
        ends: match field("condition") {
            Some(condition) if is_true(condition) || condition.kind() == "empty_statement" => {
                LoopEnd::Never
            }
            _ => LoopEnd::BeforeBody,
        },
    })
}

/// Whether a condition is only the word `true`.
fn is_true(mut condition: Node) -> bool {
    while condition.kind() == "parenthesized_expression"
        && let Some(inner) = parts(condition).into_iter().next()
    {
        condition = inner;
    }
    condition.kind() == "true"
}

/// What gets a value in this, but not in the closures in it.
fn assigned_in(node: Node<'_>) -> Vec<Node<'_>> {
    let mut found = vec![];
    let mut waiting = vec![node];
    while let Some(node) = waiting.pop() {
        found.extend(match node.kind() {
            kind if is_of_its_own(kind) || is_type(kind) => continue,
            "assignment_expression" | "augmented_assignment_expression" => left(node),
            "update_expression" => node.child_by_field_name("argument"),
            _ => None,
        });
        waiting.extend(parts(node));
    }
    found
}

/// The patterns whose names mean something in all of a block with these statements.
fn known_in_block<'t>(statements: &[Node<'t>]) -> Vec<Node<'t>> {
    let mut names = vec![];
    for statement in statements {
        match statement.kind() {
            "lexical_declaration" => names.extend(declared(*statement)),
            // `using x = …` and `await using x = …`
            "expression_statement" => {
                let mut inner = parts(*statement).pop();
                if let Some(awaited) = inner.filter(|it| it.kind() == "await_expression") {
                    inner = parts(awaited).pop();
                }
                names.extend(inner.filter(|it| is_using(*it)).and_then(left));
            }
            "function_declaration"
            | "generator_function_declaration"
            | "class_declaration"
            | "abstract_class_declaration"
            | "enum_declaration" => names.extend(statement.child_by_field_name("name")),
            _ => {}
        }
    }
    names
}

/// The patterns whose names mean something in all of a Function with this body: those of each `var`
/// in it that isn't in another Function.
fn known_in_all(body: Node) -> Vec<Node> {
    let mut names = vec![];
    if body.kind() != "statement_block" {
        return names;
    }
    let mut cursor = body.walk();
    loop {
        let node = cursor.node();
        let is_var = |word: Node| word.kind() == "var";
        match node.kind() {
            "variable_declaration" => names.extend(declared(node)),
            "for_in_statement" if node.child_by_field_name("kind").is_some_and(is_var) => {
                names.extend(left(node));
            }
            _ => {}
        }
        if !is_of_its_own(node.kind()) && !is_type(node.kind()) && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return names;
            }
        }
    }
}

/// The patterns of a declaration.
fn declared(declaration: Node) -> impl Iterator<Item = Node> {
    let each = parts(declaration).into_iter();
    each.filter_map(|it| it.child_by_field_name("name"))
}

fn left(node: Node) -> Option<Node> {
    node.child_by_field_name("left")
}

fn is_using(node: Node) -> bool {
    node.child(0).is_some_and(|word| word.kind() == "using")
}

/// Whether a `var` in it means nothing outside.
fn is_of_its_own(kind: &str) -> bool {
    has_its_own_this(kind) || kind == "arrow_function"
}

/// Whether `this` in it isn't the one outside.
fn has_its_own_this(kind: &str) -> bool {
    matches!(
        kind,
        "function_declaration"
            | "generator_function_declaration"
            | "function_expression"
            | "generator_function"
            | "method_definition"
            | "class_body"
    )
}

/// The jump that a way with these statements ends with. A `break` that ends a `case` only says where
/// that ends. A `finally` runs behind its `try`, so its jump counts first (D-179).
fn leaves<'t>(statements: &[Node<'t>], is_case: bool) -> Option<Leap<Node<'t>>> {
    let is_there = |node: &&Node| {
        let kind = node.kind();
        kind != "empty_statement" && !kind.ends_with("function_declaration")
    };
    let mut last: Vec<_> = statements
        .iter()
        .rfind(is_there)
        .copied()
        .into_iter()
        .collect();
    while let Some(node) = last.pop() {
        match node.kind() {
            "return_statement" => return Some(Leap::Return),
            "throw_statement" => return Some(Leap::Throw),
            "continue_statement" => return Some(Leap::Continue(parts(node).pop())),
            "break_statement" => {
                let label = parts(node).pop();
                return (label.is_some() || !is_case).then_some(Leap::Break(label));
            }
            "statement_block" => last.extend(parts(node).iter().rfind(is_there)),
            "try_statement" => {
                let field = |name| node.child_by_field_name(name);
                last.extend(field("body").filter(|_| field("handler").is_none()));
                last.extend(field("finalizer").and_then(|it| it.child_by_field_name("body")));
            }
            _ => {}
        }
    }
    None
}

/// `i++`, `--i` or `delete a[b]`: it changes what it stands at.
fn changed(node: Node) -> Form {
    match node.child_by_field_name("argument") {
        Some(left) => Form::Assign {
            left,
            name: node.byte_range(),
            right: None,
            binds: false,
            when: None,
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
        if node.kind() == "this" {
            return Some(node);
        }
        if !has_its_own_this(node.kind()) && !is_type(node.kind()) && cursor.goto_first_child() {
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
            "type_annotation"
                | "type_arguments"
                | "type_query"
                | "interface_declaration"
                | "type_alias_declaration"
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
