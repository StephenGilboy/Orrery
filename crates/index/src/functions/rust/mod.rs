//! Functions in Rust Files.

mod attributes;
mod names;
mod syntax;
mod walk;

use std::panic::resume_unwind;
use std::thread;

use core_rules::model::{Content, ErrorCount, Indexer, IndexerTag, ParsedFile, RepoPath};

/// The stack for a File of any size, and for each byte of it. tree-sitter frees its own stack
/// by calling itself, about once for every token, so a small File can end a program that parses
/// it on a usual stack (D-77). The limit on errors stops the texts that were found to do so, and
/// this holds for others. What is not used takes no memory.
const STACK: usize = 1 << 20;
const STACK_PER_BYTE: usize = 256;

/// Finds the Functions of a Rust File with tree-sitter (D-12). Code made by a macro, or written
/// inside the call of one, is not seen.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustIndexer;

impl Indexer for RustIndexer {
    fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
        if !path.as_str().ends_with(".rs") {
            return None;
        }
        IndexerTag::new("rust", 1).ok()
    }

    fn parse(&self, path: &RepoPath, bytes: &[u8]) -> ParsedFile {
        if self.tag(path).is_none() || Content::of(bytes) != Content::Text {
            return ParsedFile::plain(bytes);
        }
        let found = on_a_deep_stack(bytes.len(), || {
            let tree = syntax::parse(bytes)?;
            Some(walk::functions(&tree, bytes))
        });
        match found.flatten() {
            Some(found) => ParsedFile::read(bytes, found.functions, ErrorCount::new(found.errors)),
            None => ParsedFile::read(bytes, [], ErrorCount::new(1)),
        }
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
