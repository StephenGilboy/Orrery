use serde::{Deserialize, Serialize};

use super::{ModelError, ParsedFile, RepoPath};

/// Which Indexer made a cache entry, and which version of it. Another version is another tag, so
/// that every File is parsed again (D-45).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawIndexerTag")]
pub struct IndexerTag {
    name: String,
    version: u32,
}

impl IndexerTag {
    /// Refuses an empty name. The name `plain` is taken by [`IndexerTag::plain`]: an Indexer that
    /// used it would share cache entries with Files that no Indexer knows.
    pub fn new(name: &str, version: u32) -> Result<Self, ModelError> {
        let name = name.to_owned();
        RawIndexerTag { name, version }.try_into()
    }

    /// The tag of a File that no Indexer knows, which [`ParsedFile::plain`] makes.
    pub fn plain() -> Self {
        Self {
            name: "plain".to_owned(),
            version: 1,
        }
    }

    /// The Indexer's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The Indexer's version.
    pub fn version(&self) -> u32 {
        self.version
    }
}

#[derive(Deserialize)]
struct RawIndexerTag {
    name: String,
    version: u32,
}

impl TryFrom<RawIndexerTag> for IndexerTag {
    type Error = ModelError;

    fn try_from(RawIndexerTag { name, version }: RawIndexerTag) -> Result<Self, ModelError> {
        if name.is_empty() {
            return Err(ModelError::EmptyName);
        }
        Ok(Self { name, version })
    }
}

/// Turns a File's bytes into Functions. It reads nothing itself and runs nothing it is given.
pub trait Indexer {
    /// The tag for a File at this path, or none if this Indexer does not know its language. The
    /// path alone decides.
    fn tag(&self, path: &RepoPath) -> Option<IndexerTag>;

    /// Makes the cache entry for a File. A File with broken text gives what could be parsed and an
    /// error count.
    ///
    /// None if there is no answer this time, such as when the system has no thread to parse on.
    /// That says nothing about the File, so it is not to be stored (D-88).
    ///
    /// Build the result with [`ParsedFile::read`], which also deals with a File that is not
    /// text. For a path without a tag, give [`ParsedFile::plain`].
    fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile>;
}
