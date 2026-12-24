//! Functions in Rust Files.

use core_rules::model::{Indexer, IndexerTag, ParsedFile, RepoPath};

/// Finds the Functions of a Rust File.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustIndexer;

impl Indexer for RustIndexer {
    fn tag(&self, _: &RepoPath) -> Option<IndexerTag> {
        None
    }

    fn parse(&self, _: &RepoPath, bytes: &[u8]) -> ParsedFile {
        ParsedFile::plain(bytes)
    }
}
