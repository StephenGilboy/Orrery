//! The contents that are parsed and stored together, and what is held of them meanwhile.

use std::collections::BTreeMap;

use core_rules::model::{Indexer, ParsedFile, RepoPath};
use git::repo::{Blob, ByteCount};
use store::cache::{Cache, CacheError, CacheKey};

use super::limits::size_of;
use super::threads;

/// The most contents in a batch.
const MOST: usize = 64;

/// What a parsed File may take for each byte of its text. The most found was 22, for a TypeScript
/// interface with a method on each line (D-88).
const FOR_A_BYTE: u64 = 25;

/// The Files with the same bytes that the same Indexer knows, or that none does.
pub(super) struct SameContent<'a> {
    pub(super) indexer: Option<&'a (dyn Indexer + Sync)>,
    pub(super) paths: Vec<&'a RepoPath>,
}

/// What is known of a content, and the Files that have it.
pub(super) struct Known<'a> {
    pub(super) paths: Vec<&'a RepoPath>,
    pub(super) file: ParsedFile,
    /// False if its Indexer had no answer. Then there are only its lines, and nothing is stored.
    pub(super) is_whole: bool,
}

struct Unparsed<'a> {
    key: CacheKey,
    content: SameContent<'a>,
    blob: Blob,
}

/// Contents that wait to be parsed, stored and handed on.
#[derive(Default)]
pub(super) struct Batch<'a> {
    known: BTreeMap<CacheKey, Known<'a>>,
    unparsed: Vec<Unparsed<'a>>,
    held: u64,
}

impl<'a> Batch<'a> {
    /// Adds a content as the cache had it.
    pub(super) fn add_known(&mut self, key: CacheKey, content: SameContent<'a>, file: ParsedFile) {
        self.held += size_of(&file);
        let known = Known {
            paths: content.paths,
            file,
            is_whole: true,
        };
        self.known.insert(key, known);
    }

    /// Adds a content that is to be parsed. Says whether an Indexer will be given it.
    pub(super) fn add_blob(&mut self, key: CacheKey, content: SameContent<'a>, blob: Blob) -> bool {
        let bytes = match &blob {
            Blob::Bytes(bytes) => Some(bytes.len() as u64),
            Blob::TooLarge(_) => None,
        };
        self.held += FOR_A_BYTE * bytes.unwrap_or_default();
        let is_parsed = content.indexer.is_some() && bytes.is_some();
        self.unparsed.push(Unparsed { key, content, blob });
        is_parsed
    }

    pub(super) fn is_full(&self, limit: ByteCount) -> bool {
        self.known.len() + self.unparsed.len() >= MOST || self.held >= limit.get()
    }

    /// Parses what is to be parsed and stores the answers. All contents come back by key, so that
    /// nothing after this depends on which of them the cache had.
    pub(super) fn finish(
        self,
        cache: &mut Result<Cache, CacheError>,
    ) -> impl Iterator<Item = (CacheKey, Known<'a>)> {
        let Self {
            mut known,
            unparsed,
            ..
        } = self;
        let parsed = threads::for_each(&unparsed, Unparsed::parse);
        let answers = unparsed.iter().zip(&parsed);
        let new: Vec<_> = answers
            .filter(|(_, (_, is_whole))| *is_whole)
            .map(|(one, (file, _))| (&one.key, file))
            .collect();
        if !new.is_empty() {
            use_cache(cache, |cache| cache.put(new));
        }
        for (Unparsed { key, content, .. }, (file, is_whole)) in unparsed.into_iter().zip(parsed) {
            let paths = content.paths;
            let one = Known {
                paths,
                file,
                is_whole,
            };
            known.insert(key, one);
        }
        known.into_iter()
    }
}

impl Unparsed<'_> {
    /// The File, and whether that is all there is to know of it. The tag is the same at each
    /// path, so any of them will do.
    fn parse(&self) -> (ParsedFile, bool) {
        let bytes = match &self.blob {
            Blob::Bytes(bytes) => bytes,
            Blob::TooLarge(_) => return (ParsedFile::too_large(), true),
        };
        let (Some(indexer), Some(path)) = (self.content.indexer, self.content.paths.first()) else {
            return (ParsedFile::plain(bytes), true);
        };
        match indexer.parse(path, bytes) {
            Some(file) => (file, true),
            None => (ParsedFile::plain(bytes), false),
        }
    }
}

/// Asks something of the cache. One that fails is given up, and its error takes its place, so that
/// nobody waits for it again (D-88).
pub(super) fn use_cache<T>(
    cache: &mut Result<Cache, CacheError>,
    ask: impl FnOnce(&mut Cache) -> Result<T, CacheError>,
) -> Option<T> {
    match ask(cache.as_mut().ok()?) {
        Ok(answer) => Some(answer),
        Err(error) => {
            *cache = Err(error);
            None
        }
    }
}
