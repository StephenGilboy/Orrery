//! Functions in TypeScript Files.

mod above;
mod names;
mod walk;

use core_rules::model::{Indexer, IndexerTag, ParsedFile, RepoPath};
use tree_sitter::{Language, Node, Tree};
use tree_sitter_typescript::{LANGUAGE_TSX, LANGUAGE_TYPESCRIPT};

use super::syntax::{parse, read, with_tree};

/// What the errors of a File may cost. It is twice as much as for Rust, because the grammar knows
/// less of its language: a published File that is sound costs 78.6 million. What a text that
/// stays below this can take is in D-83.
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

    fn language(self) -> Language {
        match self {
            Self::TypeScript => LANGUAGE_TYPESCRIPT,
            Self::Tsx => LANGUAGE_TSX,
        }
        .into()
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

    fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
        let Some(dialect) = Dialect::of(path) else {
            return Some(ParsedFile::plain(bytes));
        };
        read(bytes, &dialect.language(), HIGHEST_COST, walk::functions)
    }
}

/// A Function of a File, with what is needed to take it apart.
pub(crate) struct Opened<'t> {
    pub(crate) function: Node<'t>,
    pub(crate) file: Node<'t>,
    /// All Functions of the File, by the names that [`TypeScriptIndexer`] gives. None if there was
    /// no room for one.
    pub(crate) functions: Vec<(Node<'t>, Option<String>)>,
    language: Language,
}

impl Opened<'_> {
    /// Parses a changed text of the File in the same way. None if it was given up.
    pub(crate) fn parse(&self, bytes: &[u8]) -> Option<Tree> {
        parse(bytes, &self.language, HIGHEST_COST)
    }
}

/// Hands the Function with this name to the work, by the names that [`TypeScriptIndexer`] gives.
///
/// None if there is no thread to parse on, then none if the File was given up or isn't one of
/// TypeScript, and then none if it has no such Function.
pub(crate) fn with_function<T: Send>(
    path: &RepoPath,
    bytes: &[u8],
    name: &str,
    work: impl FnOnce(&Opened) -> T + Send,
) -> Option<Option<Option<T>>> {
    let Some(dialect) = Dialect::of(path) else {
        return Some(None);
    };
    let language = dialect.language();
    with_tree(bytes, &dialect.language(), HIGHEST_COST, |tree| {
        let mut found = None;
        let mut functions = vec![];
        walk::functions_and_nodes(tree, bytes, |given, node| {
            if given == Some(name) {
                found = Some(node);
            }
            functions.push((node, given.map(str::to_owned)));
        });
        found.map(|function| {
            work(&Opened {
                function,
                file: tree.root_node(),
                functions,
                language,
            })
        })
    })
}
