//! What the TypeScript grammar misreads without an error, put right (D-151).
//!
//! It takes a `!` and type arguments for something around all that stands before them, so
//! `await f<T>(a)` comes as a call of `await f`, and it takes some comparisons for type arguments
//! and some type arguments for comparisons. What misleads it is written over with spaces, or a `<`
//! as a `>`, and the File is parsed again, so that every other byte keeps its place.

use std::ops::Range;

use tree_sitter::{Node, Tree};

use super::grammar::is_comment;

/// After so many parses beside the first one the Function is given up. Real Files need one, and each
/// can take as long as that of the Indexer.
const MOST_PARSES: usize = 3;

/// The File parsed again, and the parts that were taken out for that, in order.
pub(super) struct Mended {
    pub(super) tree: Tree,
    pub(super) taken: Vec<Range<usize>>,
}

/// Reads a Function again until nothing in it is misread. None if it is given up, and then none if
/// it was read rightly at once.
pub(super) fn mend(
    function: Node,
    source: &[u8],
    parse: impl Fn(&[u8]) -> Option<Tree>,
) -> Option<Option<Mended>> {
    let within = function.byte_range();
    let mut text = source.to_vec();
    let mut mended: Option<Mended> = None;
    let mut parses = 0;
    loop {
        let (root, taken) = match &mended {
            Some(mended) => (mended.tree.root_node(), &mended.taken[..]),
            None => (function, &[][..]),
        };
        let found = Search::of(root, &within, taken).changes(source, &parse);
        if found.is_none() {
            return Some(mended);
        }
        if parses == MOST_PARSES {
            return None;
        }
        parses += 1;
        for part in &found.taken {
            for byte in text.get_mut(part.clone()).unwrap_or_default() {
                if !matches!(byte, b'\n' | b'\r') {
                    *byte = b' ';
                }
            }
        }
        for &sign in &found.compared {
            text[sign] = b'>';
        }
        let mut taken = [taken, &found.taken].concat();
        taken.sort_unstable_by_key(|part| part.start);
        mended = Some(Mended {
            tree: parse(&text)?,
            taken,
        });
    }
}

/// What is changed before the next parse.
struct Changes {
    taken: Vec<Range<usize>>,
    /// Each `<` that starts no type arguments.
    compared: Vec<usize>,
}

impl Changes {
    fn is_none(&self) -> bool {
        self.taken.is_empty() && self.compared.is_empty()
    }
}

/// A `<` or a bracket that is open.
#[derive(Clone, Copy)]
enum Open {
    Bracket,
    /// Where it is, and whether the grammar took it for a comparison.
    Less {
        at: usize,
        is_compared: bool,
    },
}

/// A `<…>` that was just closed.
struct Closed {
    bytes: Range<usize>,
    is_compared: bool,
}

/// One pass over a Function.
struct Search<'a> {
    /// The `!`s and type arguments that were taken out before.
    gone: &'a [Range<usize>],
    taken: Vec<Range<usize>>,
    compared: Vec<usize>,
    /// Each `<…>` that holds types if the grammar says so. No two lie in each other.
    maybe_types: Vec<Range<usize>>,
    /// Each `import("…")`.
    imports: Vec<Range<usize>>,
    open: Vec<Open>,
    /// So many of those hold something that is a value and no type.
    with_value: usize,
    /// The `<` of the type arguments that we are in.
    types: Vec<usize>,
    /// The `<…>` that the last token closed.
    closed: Option<Closed>,
    /// Where the last `&` or `|` ended.
    joint: usize,
}

impl<'a> Search<'a> {
    fn of(root: Node, within: &Range<usize>, gone: &'a [Range<usize>]) -> Self {
        let mut search = Self {
            gone,
            taken: vec![],
            compared: vec![],
            maybe_types: vec![],
            imports: vec![],
            open: vec![],
            with_value: 0,
            types: vec![],
            closed: None,
            joint: 0,
        };
        let mut cursor = root.walk();
        let mut around = vec![];
        loop {
            let node = cursor.node();
            let is_in = node.start_byte() < within.end && node.end_byte() > within.start;
            if is_in && !is_comment(node) {
                search.look_at(node, &around);
                if cursor.goto_first_child() {
                    around.push(node);
                    continue;
                }
                search.token(node, around.last().copied());
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return search;
                }
                around.pop();
            }
        }
    }

    /// What was found, with the grammar asked about each `<…>` whether it holds types.
    fn changes(self, source: &[u8], parse: impl Fn(&[u8]) -> Option<Tree>) -> Changes {
        let Self {
            mut taken,
            mut compared,
            maybe_types,
            imports,
            ..
        } = self;
        taken.extend(maybe_types.into_iter().filter(|part| {
            let text = type_of(part, &imports, source);
            parse(&text).is_some_and(|tree| !tree.root_node().has_error())
        }));
        compared.sort_unstable();
        // What starts a comparison takes nothing out.
        taken.retain(|part| {
            let first = compared.partition_point(|sign| *sign < part.start);
            compared.get(first).is_none_or(|sign| *sign >= part.end)
        });
        Changes { taken, compared }
    }

    /// Looks for a `!` or type arguments around something that can't stand there without brackets.
    fn look_at(&mut self, node: Node, around: &[Node]) {
        match node.kind() {
            "non_null_expression" => {
                if let Some(on) = node.named_child(0)
                    && (!stands_alone(on) || is_new_without_brackets(on))
                {
                    self.take_out(node, around);
                }
            }
            "call_expression" => {
                let called = node.child_by_field_name("function");
                match called.map(|called| called.kind()) {
                    Some("import") => self.imports.push(node.byte_range()),
                    // The grammar takes one behind a `typeof` for a type.
                    Some(_) => self.has_value(),
                    None => {}
                }
                if called.is_some_and(|called| !stands_alone(called)) {
                    self.take_out(node, around);
                }
            }
            "meta_property" => self.has_value(),
            "template_string" => {
                if let Some(closed) = self.closed.take() {
                    self.maybe_types.push(closed.bytes);
                    self.with_value = self.open.len();
                }
            }
            _ => {}
        }
    }

    /// Takes out the `!` or the type arguments of this, and of all that is called or read on it:
    /// what the first is misread for, the others are too.
    fn take_out(&mut self, node: Node, around: &[Node]) {
        self.taken.extend(sign_of(node));
        let outer = around.iter().rev().take_while(|outer| is_chain(**outer));
        self.taken.extend(outer.filter_map(|outer| sign_of(*outer)));
    }

    fn token(&mut self, node: Node, around: Option<Node>) {
        let bytes = node.byte_range();
        let is_compared = around.is_some_and(|around| around.kind() == "binary_expression");
        let types = around.filter(|around| around.kind() == "type_arguments");
        let kind = node.kind();
        if bytes.is_empty() {
            // The grammar puts a `>` in to get past an error, too.
            if types.is_some() {
                self.close_types(true, bytes.start);
            }
            return;
        }
        let closed = self.closed.take();
        match kind {
            "(" | "[" | "{" | "${" => {
                if kind == "("
                    && let Some(closed) = closed
                {
                    // So no part that is tried lies in another, and each byte is tried once.
                    self.with_value = self.open.len();
                    let is_compared = closed.is_compared;
                    self.maybe_types.extend(is_compared.then_some(closed.bytes));
                }
                self.open.push(Open::Bracket);
            }
            ")" | "]" | "}" => {
                while self
                    .open
                    .pop()
                    .is_some_and(|open| !matches!(open, Open::Bracket))
                {}
            }
            "<" => {
                self.types.extend(types.map(|_| bytes.start));
                self.open.push(Open::Less {
                    at: bytes.start,
                    is_compared,
                });
            }
            ">" | ">>" | ">>>" => {
                if let Some(types) = types {
                    self.close_types(types.has_error(), bytes.start);
                }
                self.closed = kind.bytes().fold(None, |_, _| self.close(bytes.end));
            }
            "&" | "|" => {
                // `&&` in type arguments: they are two comparisons.
                if self.joint == bytes.start {
                    self.has_value();
                }
                self.joint = bytes.end;
            }
            // The grammar would take them for two of the signs between types.
            "&&" | "||" | "super" => self.has_value(),
            _ => {}
        }
        self.with_value = self.with_value.min(self.open.len());
    }

    /// Here is something that no type has, so each `<` that is open is a comparison.
    fn has_value(&mut self) {
        self.compared.append(&mut self.types);
        self.with_value = self.open.len();
    }

    /// The end of one `<`, if it may hold types.
    fn close(&mut self, end: usize) -> Option<Closed> {
        let has_value = self.open.len() <= self.with_value;
        let last = self.open.pop_if(|open| matches!(open, Open::Less { .. }))?;
        match last {
            Open::Less { at, is_compared } if !has_value && !self.lost_a_sign(at..end) => {
                Some(Closed {
                    bytes: at..end,
                    is_compared,
                })
            }
            _ => None,
        }
    }

    /// The end of type arguments. With an error or a `!` in them they are two comparisons.
    fn close_types(&mut self, has_error: bool, end: usize) {
        if let Some(start) = self.types.pop()
            && (has_error || self.lost_a_sign(start..end))
        {
            self.compared.push(start);
        }
    }

    /// Whether something was taken out here that starts behind the first byte. In a `<…>` that can
    /// only be a `!`, or type arguments behind a value.
    fn lost_a_sign(&self, part: Range<usize>) -> bool {
        let first = self.gone.partition_point(|gone| gone.start <= part.start);
        self.gone
            .get(first)
            .is_some_and(|gone| gone.start < part.end)
    }
}

/// The `!` or the type arguments of a part of a chain.
fn sign_of(node: Node) -> Option<Range<usize>> {
    let sign = match node.kind() {
        "non_null_expression" => node.child(node.child_count().saturating_sub(1)),
        _ => node.child_by_field_name("type_arguments"),
    };
    // To get past an error the grammar can put in a `!` without bytes, so there is nothing to take
    // out. Seen in Files of `effect`, where it changed no answer.
    sign.filter(|sign| !sign.is_missing())
        .map(|sign| sign.byte_range())
}

/// Whether it is one of what stands behind a value in a chain, so that it starts where that does.
fn is_chain(node: Node) -> bool {
    matches!(
        node.kind(),
        "non_null_expression" | "call_expression" | "member_expression" | "subscript_expression"
    )
}

/// Whether a `!` or type arguments can stand right behind it. A kind that is missing here only costs
/// another parse, since what is taken out changes nothing.
fn stands_alone(node: Node) -> bool {
    matches!(
        node.kind(),
        "identifier"
            | "undefined"
            | "this"
            | "super"
            | "import"
            | "null"
            | "true"
            | "false"
            | "number"
            | "string"
            | "regex"
            | "template_string"
            | "array"
            | "object"
            | "class"
            | "function_expression"
            | "generator_function"
            | "meta_property"
            | "member_expression"
            | "subscript_expression"
            | "call_expression"
            | "new_expression"
            | "non_null_expression"
            | "parenthesized_expression"
            | "jsx_element"
            | "jsx_self_closing_element"
    )
}

/// `new X`, for which the grammar reads `new X!(a)` as a call.
fn is_new_without_brackets(node: Node) -> bool {
    node.kind() == "new_expression" && node.child_by_field_name("arguments").is_none()
}

/// A text that has no error if these are type arguments. The grammar has no `import("…")` in a
/// type, so a name stands in for each.
fn type_of(part: &Range<usize>, imports: &[Range<usize>], source: &[u8]) -> Vec<u8> {
    let mut text = b"let x: F".to_vec();
    let mut at = part.start;
    let first = imports.partition_point(|import| import.start < part.start);
    let inside = imports[first..].iter();
    for import in inside.take_while(|import| import.end <= part.end) {
        text.extend(source.get(at..import.start).unwrap_or_default());
        text.push(b'x');
        at = import.end;
    }
    text.extend(source.get(at..part.end).unwrap_or_default());
    text.push(b';');
    text
}
