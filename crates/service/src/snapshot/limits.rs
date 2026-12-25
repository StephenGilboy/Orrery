use core_rules::model::ParsedFile;
use git::repo::ByteCount;

/// What a Function takes beside its path and its name.
pub(super) const FOR_EACH: u64 = 100;

/// How much a Snapshot may take, so that a Repository made for it can't use up the memory (D-88).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The Functions of all Files, and the problems of single Files, with a path for each.
    pub functions: ByteCount,
    /// All manifests, with what the problems found in them may take.
    pub manifests: ByteCount,
    /// What is held at once of the Files that are parsed or come from the cache. A batch ends as
    /// soon as it holds this much, or 64 contents.
    pub batch: ByteCount,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            functions: ByteCount::new(128_000_000),
            manifests: ByteCount::new(32_000_000),
            batch: ByteCount::new(64_000_000),
        }
    }
}

/// What the Functions of a File take without their path.
pub(super) fn size_of(file: &ParsedFile) -> u64 {
    let names = file.functions().iter().map(|f| f.name.as_str().len());
    names.map(|name| name as u64 + FOR_EACH).sum()
}
