//! The tokens of a Function, and the Function as written (D-131).

use std::borrow::Cow;
use std::ops::Range;

use core_rules::inside::{CodeText, Leaves};
use tree_sitter::Node;

use super::grammar::{Alone, Grammar, TokenKind, is_comment};

/// A name of a call that is longer than this many bytes keeps its type arguments.
const LONGEST_WITHOUT_TYPES: usize = 1_000;

/// One token.
#[derive(Clone)]
pub(super) struct Token {
    /// Where it stands in the File.
    pub(super) bytes: Range<usize>,
    /// The rows that it is on, counted from 0.
    pub(super) rows: (usize, usize),
    kind: TokenKind,
    /// In how many type arguments it is.
    types: u32,
    /// What it may leave if it is a `?`.
    pub(super) may_leave: Option<Leaves>,
    /// Whether it is a comma before a closing bracket, or nothing but layout.
    pub(super) is_needless: bool,
    is_loose: bool,
    /// Where it is in the Function as written. Empty if it isn't there.
    written: Range<usize>,
    /// What it says, if that isn't what stands in the File.
    says: Option<Box<str>>,
    /// The next token that wasn't taken out before the File was parsed again, this one included.
    /// What was taken out belongs to all that ends before it.
    kept: usize,
}

impl Token {
    fn text<'b>(&'b self, source: &'b [u8]) -> Cow<'b, str> {
        match &self.says {
            Some(says) => Cow::Borrowed(says),
            None => String::from_utf8_lossy(source.get(self.bytes.clone()).unwrap_or_default()),
        }
    }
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
    /// The body around it that a `?` leaves alone. That of a Function counts for all in it.
    alone: Option<Alone>,
    types: u32,
    commas: u32,
}

impl<'a> Tokens<'a> {
    /// Those of a Function that was read as it stands in the File.
    pub(super) fn of<G: Grammar>(function: Node, source: &'a [u8]) -> Self {
        Self::with_taken::<G>(function, source, &[], vec![])
    }

    /// The same tokens, now that these parts of the Function are known to have been taken out.
    pub(super) fn without<G: Grammar>(
        function: Node,
        source: &'a [u8],
        taken: &[Range<usize>],
    ) -> Self {
        let mut tokens = Self::of::<G>(function, source);
        tokens.note_what_was_taken(taken);
        tokens
    }

    /// Those of a Function that was read after these parts were taken out. The tokens in them are
    /// known from before, and all others from the later tree.
    pub(super) fn again<G: Grammar>(self, read: Node, taken: &[Range<usize>]) -> Self {
        let mut before: Vec<Token> = vec![];
        for token in self.all.into_iter().filter(|token| is_taken(taken, token)) {
            // The grammar may have had these for signs of comparisons, and `>>` for one.
            match self.source.get(token.bytes.clone()) {
                Some(b"<") => before.push(Token {
                    kind: TokenKind::Opening,
                    ..token
                }),
                Some(b">" | b">>" | b">>>") => {
                    if let Some(comma) = before.last_mut() {
                        comma.is_needless = comma.kind == TokenKind::Comma;
                    }
                    before.extend(token.bytes.clone().map(|at| Token {
                        bytes: at..at + 1,
                        kind: TokenKind::Closing,
                        ..token.clone()
                    }));
                }
                _ => before.push(token),
            }
        }
        Self::with_taken::<G>(read, self.source, taken, before)
    }

    fn with_taken<G: Grammar>(
        read: Node,
        source: &'a [u8],
        taken: &[Range<usize>],
        before: Vec<Token>,
    ) -> Self {
        let mut tokens = Self {
            source,
            all: vec![],
            written: CodeText::new(""),
            ends: vec![],
        };
        tokens.walk::<G>(read);
        // The walk has a part that was taken out as something that the grammar doesn't show.
        tokens.all.retain(|token| !is_taken(taken, token));
        tokens.all.extend(before);
        tokens.all.sort_unstable_by_key(|token| token.bytes.start);
        tokens.note_the_ends::<G>(read);
        tokens.note_what_was_taken(taken);
        tokens.settle_loose_texts();
        tokens.write_down();
        tokens
    }

    fn walk<'t, G: Grammar>(&mut self, function: Node<'t>) {
        let mut cursor = function.walk();
        let mut levels = vec![Level {
            kind: "",
            alone: None,
            types: 0,
            commas: 0,
        }];
        let mut at = function.start_byte();
        loop {
            let node = cursor.node();
            let kind = node.kind();
            // The Function that is taken apart is none of its own in it.
            let is_its_own = levels.len() == 2;
            if let Some(level) = levels.last_mut() {
                let alone = match is_its_own {
                    true => None,
                    false => G::is_left_alone(level.kind, node, || cursor.field_name()),
                };
                let around = level.alone.filter(|it| *it == Alone::Function);
                let inside = Level {
                    kind,
                    alone: around.or(alone).or(level.alone),
                    types: level.types + u32::from(kind == "type_arguments"),
                    commas: 0,
                };
                let is_whole = is_comment(node) || G::is_one_token(kind);
                if !is_whole && cursor.goto_first_child() {
                    levels.push(inside);
                    continue;
                }
                self.hidden(at..node.start_byte(), node, level);
                if G::is_loose_text(kind) {
                    self.add_loose_text(node, level);
                } else if !is_comment(node) {
                    self.push::<G>(node, level);
                }
                at = at.max(node.end_byte());
            }
            while !cursor.goto_next_sibling() {
                levels.pop();
                if !cursor.goto_parent() {
                    return;
                }
            }
        }
    }

    fn note_the_ends<G: Grammar>(&mut self, function: Node) {
        let mut cursor = function.walk();
        loop {
            if G::is_call_or_closure(cursor.node().kind()) {
                self.ends.push(cursor.node().end_byte());
            }
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    self.ends.sort_unstable();
                    return;
                }
            }
        }
    }

    /// The parts that were taken out are in order, and each has whole tokens.
    fn note_what_was_taken(&mut self, taken: &[Range<usize>]) {
        let mut kept = self.all.len();
        for (at, token) in self.all.iter_mut().enumerate().rev() {
            if !is_taken(taken, token) {
                kept = at;
            }
            token.kept = kept;
        }
    }

    /// The first and the last row of the Function.
    pub(super) fn rows(&self) -> (usize, usize) {
        let first = self.all.first().map_or(0, |first| first.rows.0);
        (first, self.all.last().map_or(first, |last| last.rows.1))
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
            types: level.types,
            may_leave: None,
            is_needless: false,
            is_loose: false,
            written: 0..0,
            says: None,
            kept: 0,
        });
    }

    fn push<G: Grammar>(&mut self, node: Node, level: &mut Level) {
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
        if kind == TokenKind::CommaOfArray {
            let before = self.all.last().map(|before| before.kind);
            let is_alone = matches!(
                before,
                Some(TokenKind::Opening | TokenKind::Comma | TokenKind::CommaOfTuple)
            );
            kind = match is_alone {
                true => TokenKind::CommaOfTuple,
                false => TokenKind::Comma,
            };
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
            types: level.types,
            may_leave: match level.alone {
                _ if text != b"?" || level.kind != "try_expression" => None,
                None => Some(Leaves::Call),
                Some(Alone::Closure) => Some(Leaves::Callback),
                Some(Alone::Function) => None,
            },
            is_needless: false,
            is_loose: false,
            written: 0..0,
            says: None,
            kept: 0,
        });
    }

    /// The pieces of a loose text are one token, whatever the grammar cuts it at. It says the same
    /// however it is broken over lines: a gap at an end goes if it has a line break, and any other
    /// is one space.
    fn add_loose_text(&mut self, node: Node, level: &Level) {
        let mut bytes = node.byte_range();
        if let Some(before) = self
            .all
            .pop_if(|last| last.is_loose && last.bytes.end == bytes.start)
        {
            bytes.start = before.bytes.start;
        }
        self.all.push(Token {
            rows: (node.start_position().row, node.end_position().row),
            bytes,
            kind: TokenKind::Other,
            types: level.types,
            may_leave: None,
            is_needless: false,
            is_loose: true,
            written: 0..0,
            says: None,
            kept: 0,
        });
    }

    fn settle_loose_texts(&mut self) {
        for token in self.all.iter_mut().filter(|token| token.is_loose) {
            let text = self.source.get(token.bytes.clone()).unwrap_or_default();
            let says = without_layout(&String::from_utf8_lossy(text));
            token.says = Some(says.into());
        }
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

    /// The tokens that lie in this part of the File, with what was taken out directly behind it.
    pub(super) fn within(&self, bytes: &Range<usize>) -> Range<usize> {
        let tokens = self.exactly(bytes);
        let last = match self.all.get(tokens.end) {
            Some(next) if !tokens.is_empty() => next.kept,
            _ => tokens.end,
        };
        tokens.start..last
    }

    /// The tokens that lie in this part of the File.
    pub(super) fn exactly(&self, bytes: &Range<usize>) -> Range<usize> {
        let first = self
            .all
            .partition_point(|token| token.bytes.start < bytes.start);
        let last = self
            .all
            .partition_point(|token| token.bytes.start < bytes.end);
        first..last.max(first)
    }

    /// This part of the File as it is there.
    pub(super) fn bytes(&self, bytes: &Range<usize>) -> &'a [u8] {
        self.source.get(bytes.clone()).unwrap_or_default()
    }

    /// The text of a token.
    pub(super) fn text<'b>(&'b self, token: &'b Token) -> Cow<'b, str> {
        token.text(self.source)
    }

    /// A part of the File as it is written, which shares its text with all others.
    pub(super) fn written(&self, bytes: &Range<usize>) -> CodeText {
        self.part(self.within(bytes))
    }

    /// The name of what is called, without what was taken out behind it.
    pub(super) fn name(&self, bytes: &Range<usize>) -> CodeText {
        self.part(self.exactly(bytes))
    }

    fn part(&self, tokens: Range<usize>) -> CodeText {
        let tokens = self.all.get(tokens).unwrap_or_default();
        let mut shown = tokens.iter().filter(|token| !token.written.is_empty());
        let part = shown.next().map(|first| {
            let last = shown.next_back().unwrap_or(first);
            first.written.start..last.written.end
        });
        part.and_then(|part| self.written.part(part))
            .unwrap_or_else(|| CodeText::new(""))
    }

    /// Parts of the File as one own text, with one space between any two tokens.
    pub(super) fn without_gaps<'n>(&self, nodes: impl Iterator<Item = &'n Node<'n>>) -> CodeText {
        let tokens = nodes.flat_map(|node| {
            let within = self.within(&node.byte_range());
            self.all.get(within).unwrap_or_default()
        });
        let kept = tokens.filter(|token| !token.is_needless);
        let texts: Vec<_> = kept.map(|token| self.text(token)).collect();
        CodeText::new(&texts.join(" "))
    }

    /// The path of a call without its type arguments, unless it is very long (D-131).
    pub(super) fn path(&self, bytes: &Range<usize>) -> CodeText {
        let tokens = self.all.get(self.exactly(bytes)).unwrap_or_default();
        let depth = tokens.first().map_or(0, |first| first.types);
        let has_types = tokens
            .iter()
            .take(LONGEST_WITHOUT_TYPES)
            .any(|token| token.types > depth);
        if !has_types || bytes.len() > LONGEST_WITHOUT_TYPES {
            return self.name(bytes);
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

/// Whether it lies in one of these parts, which are in order.
fn is_taken(taken: &[Range<usize>], token: &Token) -> bool {
    let after = taken.partition_point(|part| part.end <= token.bytes.start);
    let part = taken.get(after);
    part.is_some_and(|part| part.start <= token.bytes.start)
}

/// A text without the layout around it, and with one space for each other gap.
fn without_layout(text: &str) -> String {
    let mut says = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let word = rest.trim_ascii_start();
        let (gap, _) = rest.split_at(rest.len() - word.len());
        let is_at_an_end = says.is_empty() || word.is_empty();
        if !gap.is_empty() && !(is_at_an_end && gap.contains(['\n', '\r'])) {
            says.push(' ');
        }
        let end = word
            .find(|letter: char| letter.is_ascii_whitespace())
            .unwrap_or(word.len());
        let (word, after) = word.split_at(end);
        says.push_str(word);
        rest = after;
    }
    says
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
        self.text.push_str(&token.text(source));
        start..self.text.len()
    }
}

/// Whether a run of white space or comments between these two is kept as a space.
fn has_space(before: TokenKind, after: TokenKind) -> bool {
    let is_between_tags = before == TokenKind::TagEnd && after == TokenKind::TagStart;
    !is_between_tags
        && !matches!(
            before,
            TokenKind::Opening | TokenKind::TagStart | TokenKind::Dot
        )
        && !matches!(
            after,
            TokenKind::Closing
                | TokenKind::TagEnd
                | TokenKind::Dot
                | TokenKind::Comma
                | TokenKind::CommaOfTuple
                | TokenKind::CommaOfArray
        )
}
