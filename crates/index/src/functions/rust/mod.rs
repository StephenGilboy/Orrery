//! Functions in Rust Files.

mod attributes;
mod names;
mod walk;

use core_rules::model::{Indexer, IndexerTag, ParsedFile, RepoPath};

use super::syntax::read;

/// What the errors of a File may cost. Texts that stay below this take about 1 GB at most (D-77).
const HIGHEST_COST: usize = 50_000_000;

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
        if self.tag(path).is_none() {
            return ParsedFile::plain(bytes);
        }
        read(
            bytes,
            &tree_sitter_rust::LANGUAGE.into(),
            HIGHEST_COST,
            walk::functions,
        )
    }
}
