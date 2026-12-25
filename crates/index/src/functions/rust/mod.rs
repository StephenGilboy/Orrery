//! Functions in Rust Files.

mod attributes;
mod names;
mod walk;

use core_rules::model::{Content, Indexer, IndexerTag, ParsedFile, RepoPath};

use super::syntax::read;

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
        read(bytes, &tree_sitter_rust::LANGUAGE.into(), walk::functions)
    }
}
