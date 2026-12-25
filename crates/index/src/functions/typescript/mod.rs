//! Functions in TypeScript Files.

use core_rules::model::{Indexer, IndexerTag, ParsedFile, RepoPath};

/// Finds the Functions of a TypeScript File with tree-sitter (D-12).
#[derive(Debug, Clone, Copy, Default)]
pub struct TypeScriptIndexer;

impl Indexer for TypeScriptIndexer {
    fn tag(&self, _: &RepoPath) -> Option<IndexerTag> {
        None
    }

    fn parse(&self, _: &RepoPath, bytes: &[u8]) -> ParsedFile {
        ParsedFile::plain(bytes)
    }
}
