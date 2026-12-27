//! The tokens of a Function, and the Function as written (D-131).

use std::ops::Range;

use core_rules::inside::CodeText;
use tree_sitter::Node;

use super::grammar::{Grammar, TokenKind};

/// A name of a call that is longer than this many bytes keeps its type arguments.
const LONGEST_WITHOUT_TYPES: usize = 1_000;

/// One token.
pub(super) struct Token {
    /// Where it stands in the File.
    pub(super) bytes: Range<usize>,
    /// The rows that it is on, counted from 0.
    pub(super) rows: (usize, usize),
    kind: TokenKind,
    /// In how many closures it is, or other things that `?` leaves alone.
    pub(super) alone: u32,
    /// In how many type arguments it is.
    types: u32,
    /// Whether it is a `?` that may leave.
    pub(super) may_leave: bool,
    /// Whether it is a comma before a closing bracket.
    pub(super) is_needless: bool,
    /// Where it is in the Function as written. Empty if it isn't there.
    written: Range<usize>,
}

/// All tokens of a Function in their order, without comments.
pub(super) struct Tokens<'a> {
    source: &'a [u8],
    pub(super) all: Vec<Token>,
    written: CodeText,
    /// Where each call and each closure ends, in order.
    ends: Vec<usize>,
}

/// A node that the walk is in.
struct Level<'t> {
    kind: &'t str,
    alone: u32,
    types: u32,
    commas: u32,
}

impl<'a> Tokens<'a> {
    pub(super) fn of<G: Grammar>(function: Node, source: &'a [u8]) -> Self {
        let mut tokens = Self {
            source,
            all: vec![],
            written: CodeText::new(""),
            ends: vec![],
        };
        tokens.walk::<G>(function);
        tokens.write_down();
        tokens
    }

    fn walk<'t, G: Grammar>(&mut self, function: Node<'t>) {
        let mut cursor = function.walk();
        let mut levels = vec![Level {
            kind: "",
            alone: 0,
            types: 0,
            commas: 0,
        }];
        let mut at = function.start_byte();
        loop {
            let node = cursor.node();
            let kind = node.kind();
            if let Some(level) = levels.last_mut() {
                let is_alone = G::is_left_alone(level.kind, node, cursor.field_name());
                let inside = Level {
                    kind,
                    alone: level.alone + u32::from(is_alone),
                    types: level.types + u32::from(kind == "type_arguments"),
                    commas: 0,
                };
                if G::is_call_or_closure(kind) {
                    self.ends.push(node.end_byte());
                }
                let is_whole = node.is_extra() || G::is_one_token(kind);
                if !is_whole && cursor.goto_first_child() {
                    levels.push(inside);
                    continue;
                }
                self.hidden(at..node.start_byte(), node, level);
                if !node.is_extra() {
                    self.push::<G>(node, level, &inside);
                }
                at = at.max(node.end_byte());
            }
            while !cursor.goto_next_sibling() {
                levels.pop();
                if !cursor.goto_parent() {
                    self.ends.sort_unstable();
                    return;
                }
            }
        }
    }

    /// What the grammar doesn't show between two tokens is one too, or a change of it would go
    /// unseen, such as that of the `,` in the `$(…),*` of a macro's rules.
    fn hidden(&mut self, between: Range<usize>, next: Node, level: &Level) {
        let text = self.source.get(between.clone()).unwrap_or_default();
        let trimmed = text.trim_ascii();
        if trimmed.is_empty() {
            return;
        }
        let start = between.start + (text.len() - text.trim_ascii_start().len());
        let row = next.start_position().row;
        let after = self.all.last().map_or(row, |last| last.rows.1);
        self.all.push(Token {
            bytes: start..start + trimmed.len(),
            rows: (after, row),
            kind: TokenKind::Other,
            alone: level.alone,
            types: level.types,
            may_leave: false,
            is_needless: false,
            written: 0..0,
        });
    }

    fn push<G: Grammar>(&mut self, node: Node, level: &mut Level, inside: &Level) {
        let bytes = node.byte_range();
        if bytes.is_empty() {
            return;
        }
        let text = self.source.get(bytes.clone()).unwrap_or_default();
        let mut kind = G::token(text, level.kind);
        if kind == TokenKind::CommaOfTuple {
            level.commas += 1;
            if level.commas > 1 {
                kind = TokenKind::Comma;
            }
        }
        if let Some(comma) = self.all.last_mut()
            && comma.kind == TokenKind::Comma
            && matches!(kind, TokenKind::Closing | TokenKind::ClosingBrace)
        {
            comma.is_needless = true;
        }
        self.all.push(Token {
            bytes,
            rows: (node.start_position().row, node.end_position().row),
            kind,
            alone: inside.alone,
            types: level.types,
            may_leave: text == b"?" && level.kind == "try_expression",
            is_needless: false,
            written: 0..0,
        });
    }

    /// Writes down the Function on one line.
    fn write_down(&mut self) {
        let mut line = Line::default();
        for token in &mut self.all {
            let is_kept = token.kind != TokenKind::Dropped && !token.is_needless;
            token.written = line.add(token, self.source, is_kept);
        }
        self.written = CodeText::new(&line.text);
    }

    /// The tokens that lie in this part of the File.
    pub(super) fn within(&self, bytes: &Range<usize>) -> Range<usize> {
        let first = self
            .all
            .partition_point(|token| token.bytes.start < bytes.start);
        let last = self
            .all
            .partition_point(|token| token.bytes.start < bytes.end);
        first..last.max(first)
    }

    /// The text of a token.
    pub(super) fn text(&self, token: &Token) -> std::borrow::Cow<'a, str> {
        String::from_utf8_lossy(self.source.get(token.bytes.clone()).unwrap_or_default())
    }

    /// A part of the File as it is written, which shares its text with all others.
    pub(super) fn written(&self, bytes: &Range<usize>) -> CodeText {
        let tokens = self.all.get(self.within(bytes)).unwrap_or_default();
        let mut shown = tokens.iter().filter(|token| !token.written.is_empty());
        let part = shown.next().map(|first| {
            let last = shown.next_back().unwrap_or(first);
            first.written.start..last.written.end
        });
        part.and_then(|part| self.written.part(part))
            .unwrap_or_else(|| CodeText::new(""))
    }

    /// A part of the File as own text, with one space between any two tokens.
    pub(super) fn without_gaps(&self, bytes: &Range<usize>) -> CodeText {
        let tokens = self.all.get(self.within(bytes)).unwrap_or_default();
        let kept = tokens.iter().filter(|token| !token.is_needless);
        let texts: Vec<_> = kept.map(|token| self.text(token)).collect();
        CodeText::new(&texts.join(" "))
    }

    /// The path of a call without its type arguments, unless it is very long (D-131).
    pub(super) fn path(&self, bytes: &Range<usize>) -> CodeText {
        let tokens = self.all.get(self.within(bytes)).unwrap_or_default();
        let depth = tokens.first().map_or(0, |first| first.types);
        let has_types = tokens
            .iter()
            .take(LONGEST_WITHOUT_TYPES)
            .any(|token| token.types > depth);
        if !has_types || bytes.len() > LONGEST_WITHOUT_TYPES {
            return self.written(bytes);
        }
        let mut path = Line::default();
        for (at, token) in tokens.iter().enumerate() {
            let is_type = |token: &Token| token.types > depth;
            let next = tokens.get(at + 1);
            let is_before_types = next.is_some_and(is_type) && self.text(token) == "::";
            path.add(token, self.source, !is_type(token) && !is_before_types);
        }
        CodeText::new(&path.text)
    }

    /// Whether there is a call or a closure in this part of the File.
    pub(super) fn has_call_or_closure(&self, bytes: &Range<usize>) -> bool {
        let first = self.ends.partition_point(|end| *end <= bytes.start);
        self.ends.get(first).is_some_and(|end| *end <= bytes.end)
    }
}

/// Tokens in one line of text.
#[derive(Default)]
struct Line {
    text: String,
    /// The last token that is in it.
    before: Option<TokenKind>,
    /// Where the last token ended in the File, also one that isn't in it.
    end: usize,
    /// Whether the last token isn't in it.
    is_past: bool,
    /// Whether something was beside a token that is in it since then.
    has_gap: bool,
}

impl Line {
    /// Adds a token, or passes over it. Gives where it is in the text.
    fn add(&mut self, token: &Token, source: &[u8], is_kept: bool) -> Range<usize> {
        let is_between_others = self.is_past && !is_kept;
        self.has_gap |= token.bytes.start > self.end && !is_between_others;
        self.end = token.bytes.end;
        self.is_past = !is_kept;
        if !is_kept {
            return 0..0;
        }
        let before = self.before.replace(token.kind);
        if self.has_gap && before.is_some_and(|before| has_space(before, token.kind)) {
            self.text.push(' ');
        }
        self.has_gap = false;
        let start = self.text.len();
        let text = source.get(token.bytes.clone()).unwrap_or_default();
        self.text.push_str(&String::from_utf8_lossy(text));
        start..self.text.len()
    }
}

/// Whether a run of white space or comments between these two is kept as a space.
fn has_space(before: TokenKind, after: TokenKind) -> bool {
    !matches!(before, TokenKind::Opening | TokenKind::Dot)
        && !matches!(
            after,
            TokenKind::Closing | TokenKind::Dot | TokenKind::Comma | TokenKind::CommaOfTuple
        )
}
