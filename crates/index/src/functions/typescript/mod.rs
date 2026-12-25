//! Functions in TypeScript Files.

mod above;
mod names;
mod walk;

use core_rules::model::{Indexer, IndexerTag, ParsedFile, RepoPath};
use tree_sitter_typescript::{LANGUAGE_TSX, LANGUAGE_TYPESCRIPT};

use super::syntax::read;

/// What the errors of a File may cost. It is twice as much as for Rust, because the grammar knows
/// less of its language: a published File that is sound costs 78.6 million. The most memory
/// seen for a text is about 2,310 MB, and the limit has no part in that one (D-83).
const HIGHEST_COST: usize = 100_000_000;

/// Finds the Functions of a TypeScript File with tree-sitter (D-12, D-83).
#[derive(Debug, Clone, Copy, Default)]
pub struct TypeScriptIndexer;

/// The two grammars. They read `<A>(b)` in different ways: as a type or as markup.
#[derive(Clone, Copy)]
enum Dialect {
    TypeScript,
    Tsx,
}

impl Dialect {
    fn of(path: &RepoPath) -> Option<Self> {
        let (_, ending) = path.as_str().rsplit_once('.')?;
        match ending {
            "ts" | "mts" | "cts" => Some(Self::TypeScript),
            "tsx" => Some(Self::Tsx),
            _ => None,
        }
    }
}

impl Indexer for TypeScriptIndexer {
    fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
        let name = match Dialect::of(path)? {
            Dialect::TypeScript => "typescript",
            Dialect::Tsx => "tsx",
        };
        IndexerTag::new(name, 1).ok()
    }

    fn parse(&self, path: &RepoPath, bytes: &[u8]) -> ParsedFile {
        let language = match Dialect::of(path) {
            Some(Dialect::TypeScript) => LANGUAGE_TYPESCRIPT,
            Some(Dialect::Tsx) => LANGUAGE_TSX,
            None => return ParsedFile::plain(bytes),
        };
        read(bytes, &language.into(), HIGHEST_COST, walk::functions)
    }
}
