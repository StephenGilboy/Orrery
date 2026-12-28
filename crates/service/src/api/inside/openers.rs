use core_rules::inside::{Inside, NotOpened, Opener};
use core_rules::model::{Indexer, QualifiedName, RepoPath};
use index::functions::rust::RustIndexer;
use index::inside::rust::RustOpener;
use index::inside::typescript::TypeScriptOpener;

/// The Opener of each language. A File goes to the one whose Indexer gave its Functions.
pub(in crate::api) struct Openers;

impl Opener for Openers {
    fn open(
        &self,
        path: &RepoPath,
        bytes: &[u8],
        name: &QualifiedName,
    ) -> Option<Result<Inside, NotOpened>> {
        match RustIndexer.tag(path) {
            Some(_) => RustOpener.open(path, bytes, name),
            None => TypeScriptOpener.open(path, bytes, name),
        }
    }
}
