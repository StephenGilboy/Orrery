//! Functions in Rust Files.

mod attributes;
mod names;
mod walk;

use core_rules::model::{Indexer, IndexerTag, ParsedFile, RepoPath};
use tree_sitter::Node;

use super::syntax::{read, with_tree};

/// What the errors of a File may cost (D-77). What a text that stays below this can take is in D-83.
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

    fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
        if self.tag(path).is_none() {
            return Some(ParsedFile::plain(bytes));
        }
        read(
            bytes,
            &tree_sitter_rust::LANGUAGE.into(),
            HIGHEST_COST,
            walk::functions,
        )
    }
}

/// A Function of a File, with what is needed to take it apart.
pub(crate) struct Opened<'t> {
    pub(crate) function: Node<'t>,
    pub(crate) file: Node<'t>,
    /// All Functions of the File that got a name, with it.
    pub(crate) functions: Vec<(Node<'t>, Option<String>)>,
}

/// Hands the Function with this name, by the names that [`RustIndexer`] gives, to the
/// work.
///
/// None if there is no thread to parse on, then none if the File was given up, and then none if
/// it has no such Function.
pub(crate) fn with_function<T: Send>(
    bytes: &[u8],
    name: &str,
    work: impl FnOnce(&Opened) -> T + Send,
) -> Option<Option<Option<T>>> {
    with_tree(
        bytes,
        &tree_sitter_rust::LANGUAGE.into(),
        HIGHEST_COST,
        |tree| {
            let mut found = None;
            let mut functions = vec![];
            walk::functions_and_nodes(tree, bytes, |given, node| {
                if given == name {
                    found = Some(node);
                }
                functions.push((node, Some(given.to_owned())));
            });
            found.map(|function| {
                work(&Opened {
                    function,
                    file: tree.root_node(),
                    functions,
                })
            })
        },
    )
}
