//! Functions in Rust Files.

mod attributes;
mod names;
mod syntax;
mod walk;

use std::thread;

use core_rules::model::{Content, ErrorCount, Indexer, IndexerTag, ParsedFile, RepoPath};

/// The stack for a File of any size, and for each byte of it. tree-sitter frees its own stack
/// by calling itself, about once for every token, so a small File can end a program that parses
/// it on a usual stack (D-77). What is not used takes no memory.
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
        match on_a_deep_stack(bytes) {
            Some(found) => ParsedFile::read(bytes, found.functions, ErrorCount::new(found.errors)),
            None => ParsedFile::read(bytes, [], ErrorCount::new(1)),
        }
    }
}

/// None if the parser gave up, or if no thread was to be had (FU-0030).
fn on_a_deep_stack(bytes: &[u8]) -> Option<walk::Found> {
    let deep = thread::Builder::new().stack_size(STACK + STACK_PER_BYTE * bytes.len());
    thread::scope(|scope| {
        let parsing = deep.spawn_scoped(scope, || {
            let tree = syntax::parse(bytes)?;
            Some(walk::functions(&tree, bytes))
        });
        parsing.ok()?.join().ok()?
    })
}
