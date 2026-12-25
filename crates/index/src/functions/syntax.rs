//! The parse of a File with tree-sitter, and its guards against text that would hurt it (D-77).

use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use core_rules::model::{Content, ErrorCount, ParsedFile};
use tree_sitter::{Language, LogType, ParseOptions, ParseState, Parser, Tree};

use super::found::Found;
use crate::deep_stack::on_a_stack_of;

/// The stack for a File of any size, and for each byte of it. tree-sitter frees its own stack
/// by calling itself, about once for every token, so a small File can end a program that parses
/// it on a usual stack (D-77). So this grows with the File. The deep texts in the tests come back
/// with it, which proves nothing for others. What is not used takes no memory.
const STACK: usize = 1 << 20;
const STACK_PER_BYTE: usize = 256;

/// Parses a File and hands its tree to the walk, unless it isn't text: the Core drops what is found
/// there, and a large one would only take time.
///
/// A File whose errors cost more than the limit is given up. The limit doesn't see every costly
/// text: some still take gigabytes, and a short File made for it can end the app (D-83).
pub(super) fn read(
    bytes: &[u8],
    language: &Language,
    highest_cost: usize,
    walk: impl FnOnce(&Tree, &[u8]) -> Found + Send,
) -> ParsedFile {
    if Content::of(bytes) != Content::Text {
        return ParsedFile::plain(bytes);
    }
    let found = on_a_stack_of(stack_for(bytes.len()), || {
        let tree = parse(bytes, language, highest_cost)?;
        Some(walk(&tree, bytes))
    });
    match found.flatten() {
        Some(found) => ParsedFile::read(bytes, found.functions, ErrorCount::new(found.errors)),
        None => ParsedFile::read(bytes, [], ErrorCount::new(1)),
    }
}

/// The stack for a File of so many bytes.
fn stack_for(bytes: usize) -> usize {
    STACK + STACK_PER_BYTE * bytes
}

/// None if the File was given up. That takes many errors in all that was found, but for one case:
/// in TypeScript, thousands of lines of comment inside a statement cost as much without one (D-83).
fn parse(bytes: &[u8], language: &Language, highest_cost: usize) -> Option<Tree> {
    let cost = Arc::new(AtomicUsize::new(0));
    let mut parser = Parser::new();
    parser.set_language(language).ok()?;
    parser.set_logger(Some(Box::new(add_up(Arc::clone(&cost)))));
    let mut watch = |_: &ParseState| {
        if cost.load(Ordering::Relaxed) > highest_cost {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = ParseOptions::new().progress_callback(&mut watch);
    let mut rest = |at: usize, _| bytes.get(at..).unwrap_or_default();
    parser.parse_with_options(&mut rest, None, Some(options))
}

/// Reads the parser's log, the only place where it says that it met an error. To get past one
/// it may copy all that it has read, so an error costs as many as the tokens before it. Each
/// character that it looks at costs one.
fn add_up(cost: Arc<AtomicUsize>) -> impl FnMut(LogType, &str) {
    let mut tokens = 0;
    move |kind, message| {
        let price = match kind {
            LogType::Lex => 1,
            LogType::Parse if message.starts_with("resume version") => tokens,
            LogType::Parse => {
                tokens += usize::from(message.starts_with("shift"));
                return;
            }
        };
        cost.fetch_add(price, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::{Found, read, stack_for};

    #[test]
    fn the_stack_grows_with_the_file() {
        // A usual thread has 2 MB.
        assert_eq!(stack_for(0), 1 << 20);
        assert_eq!(stack_for(100_000), (1 << 20) + 25_600_000);
    }

    /// Takes at least 256 bytes of stack for each call.
    fn deep(calls: usize) -> usize {
        let kept = std::hint::black_box([calls; 32]);
        if calls == 0 {
            0
        } else {
            deep(calls - 1) + kept.len()
        }
    }

    /// A stack that is too small for this walk ends the test run.
    #[test]
    fn a_file_is_read_on_the_stack_for_its_own_size() {
        let language = tree_sitter_rust::LANGUAGE.into();
        let file = read(&[b' '; 100_000], &language, usize::MAX, |_, _| {
            assert_eq!(deep(40_000), 1_280_000);
            Found::default()
        });
        assert_eq!(file.parse_errors().get(), 0);
    }
}
