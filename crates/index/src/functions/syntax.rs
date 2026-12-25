//! The parse of a File with tree-sitter, and its guards against text that would hurt it (D-77).

use std::ops::ControlFlow;
use std::panic::resume_unwind;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use core_rules::model::{Content, ErrorCount, ParsedFile};
use tree_sitter::{Language, LogType, ParseOptions, ParseState, Parser, Tree};

use super::found::Found;

/// The stack for a File of any size, and for each byte of it. tree-sitter frees its own stack
/// by calling itself, about once for every token, so a small File can end a program that parses
/// it on a usual stack (D-77). The limit on errors stops the texts that were found to do so, and
/// this holds for others. What is not used takes no memory.
const STACK: usize = 1 << 20;
const STACK_PER_BYTE: usize = 256;

/// How much the parser may keep open, for any language. Where a text can be read in several ways,
/// it follows them side by side, and at the end of the File it copies all that it has read for each
/// place where two of them met. That can take gigabytes for 100 KB, in one step that can't be
/// called off, so it is worked out before: tokens times such places. The most seen in a published
/// File is 4.7 million (D-83).
const MOST_OPEN: usize = 500_000_000;

/// Parses a File and hands its tree to the walk, unless it isn't text: the Core drops what is found
/// there, and a large one would only take time.
///
/// A File whose errors cost more than the limit is given up, and so is one with too much open.
/// Some texts would take all the memory there is.
pub(super) fn read(
    bytes: &[u8],
    language: &Language,
    highest_cost: usize,
    walk: impl FnOnce(&Tree, &[u8]) -> Found + Send,
) -> ParsedFile {
    if Content::of(bytes) != Content::Text {
        return ParsedFile::plain(bytes);
    }
    let found = on_a_deep_stack(bytes.len(), || {
        let tree = parse(bytes, language, highest_cost)?;
        Some(walk(&tree, bytes))
    });
    match found.flatten() {
        Some(found) => ParsedFile::read(bytes, found.functions, ErrorCount::new(found.errors)),
        None => ParsedFile::read(bytes, [], ErrorCount::new(1)),
    }
}

/// Does the work for a File of so many bytes on a thread of its own, and panics if it does.
/// None if no thread was to be had (FU-0030).
fn on_a_deep_stack<T: Send>(bytes: usize, work: impl FnOnce() -> T + Send) -> Option<T> {
    let deep = thread::Builder::new().stack_size(STACK + STACK_PER_BYTE * bytes);
    thread::scope(|scope| {
        let working = deep.spawn_scoped(scope, work).ok()?;
        Some(working.join().unwrap_or_else(|panic| resume_unwind(panic)))
    })
}

/// None if the File was given up. One in which the parser finds no error costs 4 million at most at
/// 2 MB, the most that is parsed. It is given up only if thousands of lines on end can be read in
/// several ways until the last one (D-83).
fn parse(bytes: &[u8], language: &Language, highest_cost: usize) -> Option<Tree> {
    let is_too_much = Arc::new(AtomicBool::new(false));
    let mut parser = Parser::new();
    parser.set_language(language).ok()?;
    let mut spent = Spent::default();
    let tell = Arc::clone(&is_too_much);
    parser.set_logger(Some(Box::new(move |kind, message| {
        spent.add(kind, message);
        if spent.cost > highest_cost || spent.open() > MOST_OPEN {
            tell.store(true, Ordering::Relaxed);
        }
    })));
    let mut watch = |_: &ParseState| {
        if is_too_much.load(Ordering::Relaxed) {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = ParseOptions::new().progress_callback(&mut watch);
    let mut rest = |at: usize, _| bytes.get(at..).unwrap_or_default();
    parser.parse_with_options(&mut rest, None, Some(options))
}

/// What a parse has taken so far. It is read from the parser's log, the only place where it says
/// that it met an error or reads the text in several ways.
#[derive(Default)]
struct Spent {
    /// What the errors cost. To get past one the parser may copy all that it has read, so an error
    /// costs as many as the tokens before it. Each character that it looks at costs one.
    cost: usize,
    tokens: usize,
    /// How often it had to choose between two ways to read a part with errors in it.
    choices: usize,
    /// The tokens since there was last a single way to read the text, and how often two ways met.
    tokens_since: usize,
    meetings_since: usize,
}

impl Spent {
    fn add(&mut self, kind: LogType, message: &str) {
        if matches!(kind, LogType::Lex) {
            self.cost += 1;
        } else if message.starts_with("shift") {
            self.tokens += 1;
            self.tokens_since += 1;
        } else if message.starts_with("resume version") {
            self.cost += self.tokens;
        } else if message.starts_with("select_smaller_error") {
            self.choices += 1;
        } else if message == "condense" {
            self.meetings_since += 1;
        } else if message.starts_with("process") && message.contains("version_count:1,") {
            self.tokens_since = 0;
            self.meetings_since = 0;
        }
    }

    /// See `MOST_OPEN`.
    fn open(&self) -> usize {
        let meetings = self.tokens_since.saturating_mul(self.meetings_since);
        meetings.max(self.tokens.saturating_mul(self.choices))
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use super::on_a_deep_stack;

    /// Takes at least 256 bytes of stack for each call.
    fn deep(calls: usize) -> usize {
        let kept = black_box([calls; 32]);
        if calls == 0 {
            0
        } else {
            deep(calls - 1) + kept.len()
        }
    }

    #[test]
    fn the_stack_grows_with_the_file() {
        // At least 10 MB, where a usual thread has 2.
        assert_eq!(on_a_deep_stack(100_000, || deep(40_000)), Some(1_280_000));
    }

    #[test]
    #[should_panic(expected = "a fault in the walk")]
    fn a_panic_on_the_deep_stack_reaches_the_caller() {
        on_a_deep_stack(0, || panic!("a fault in the walk"));
    }
}
