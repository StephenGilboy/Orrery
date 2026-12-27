use std::collections::HashSet;
use std::num::NonZeroU32;

use core_rules::model::{BlobId, CommitId, Problem, RepoPath};
use gix::ObjectId;
use gix::objs::tree::{EntryKind, EntryRef};
use gix::objs::{Kind, TreeRefIter};

use super::{ByteCount, RepoError, Repository};

/// What one listing may take: the trees it reads, each time it reads one, the paths it makes
/// and the problems it names. Linux needs about a tenth of it (D-67).
const BUDGET: ByteCount = ByteCount::new(128_000_000);

/// How git keeps a File.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileMode {
    /// A File.
    Regular,
    /// A File that can be run.
    Executable,
    /// A symbolic link. Its blob holds where it points to.
    Link,
    /// A commit of another repository, whose id stands in the place of the blob's.
    Submodule,
}

/// A File as a Commit lists it. Its size and whether it is binary are known only from its blob.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeFile {
    /// Where it stands.
    pub path: RepoPath,
    /// The id of its bytes.
    pub blob: BlobId,
    /// Whether it is a File, a link or a submodule.
    pub mode: FileMode,
}

/// The Files of a Commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    /// By path.
    pub files: Vec<TreeFile>,
    /// The entries that were left out. Sorted, so that the lists of two Commits are equal if
    /// they leave out the same.
    pub left_out: Vec<LeftOut>,
}

/// An entry that a Commit has under a name that is refused. A folder is left out with all that is
/// in it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LeftOut {
    /// Where it stands, and why it was left out.
    pub problem: Problem,
    /// What it is. It is nowhere else to be had, and only good to be compared.
    kind: EntryKind,
    /// The id of what is in it.
    id: ObjectId,
}

/// A folder that is still to be listed.
struct Folder {
    /// Its path and a `/`, or nothing for the outermost.
    prefix: String,
    tree: ObjectId,
}

impl Repository {
    /// Lists every File of a Commit. No blob is read, and no link or submodule is followed.
    pub fn tree(&self, commit: &CommitId) -> Result<Tree, RepoError> {
        self.tree_within(commit, BUDGET)
    }

    /// The same with another budget than the usual one, for tests. Callers use
    /// [`Repository::tree`].
    pub fn tree_within(&self, commit: &CommitId, budget: ByteCount) -> Result<Tree, RepoError> {
        let mut left = budget.get();
        let mut spend = |bytes: u64| {
            let rest = left.checked_sub(bytes);
            left = rest.ok_or_else(|| RepoError::TreeTooLarge(commit.clone()))?;
            Ok(())
        };
        let mut files = Vec::new();
        let mut left_out = Vec::new();
        let mut folders = vec![Folder {
            prefix: String::new(),
            tree: self.root_of(commit)?,
        }];
        // A list and not a recursion, so that deep folders can't use up the stack.
        while let Some(Folder { prefix, tree }) = folders.pop() {
            let damaged = || RepoError::Damaged(tree.to_string());
            let header = self.header(tree)?;
            let header = header.ok_or_else(|| RepoError::MissingObject(tree.to_string()))?;
            spend(header.size.get())?;
            let bytes = self.read(tree, Kind::Tree)?;
            let mut names = HashSet::new();
            for entry in TreeRefIter::from_bytes(&bytes, tree.kind()) {
                let entry = entry.map_err(|_| damaged())?;
                spend((prefix.len() + entry.filename.len()) as u64)?;
                let path = match path_of(&prefix, &entry, &mut names) {
                    Ok(path) => path,
                    Err(what) => {
                        let what = format!("left out: {what}");
                        let place = escaped(prefix.as_bytes()) + &escaped(entry.filename);
                        spend((what.len() + place.len()) as u64)?;
                        left_out.push(LeftOut {
                            problem: Problem {
                                what,
                                place,
                                count: NonZeroU32::MIN,
                            },
                            kind: entry.mode.kind(),
                            id: entry.oid.to_owned(),
                        });
                        continue;
                    }
                };
                let mode = match entry.mode.kind() {
                    EntryKind::Tree => {
                        folders.push(Folder {
                            prefix: format!("{path}/"),
                            tree: entry.oid.to_owned(),
                        });
                        continue;
                    }
                    EntryKind::Blob => FileMode::Regular,
                    EntryKind::BlobExecutable => FileMode::Executable,
                    EntryKind::Link => FileMode::Link,
                    // Git, too, takes a mode that means nothing for this one.
                    EntryKind::Commit => FileMode::Submodule,
                };
                let blob = BlobId::new(&entry.oid.to_string()).map_err(|_| damaged())?;
                files.push(TreeFile { path, blob, mode });
            }
        }
        files.sort_by(|one, other| one.path.cmp(&other.path));
        left_out.sort();
        Ok(Tree { files, left_out })
    }
}

/// The path of an entry, or why it is left out. No two entries of a folder have one name.
fn path_of<'a>(
    prefix: &str,
    entry: &EntryRef<'a>,
    names: &mut HashSet<&'a [u8]>,
) -> Result<RepoPath, &'static str> {
    let name: &[u8] = entry.filename;
    let text = str::from_utf8(name).map_err(|_| "its path is not UTF-8")?;
    if text.contains('/') {
        return Err("its name holds a /");
    }
    let path = RepoPath::new(&format!("{prefix}{text}"))
        .map_err(|_| "it is not one path inside the Repository")?;
    if !names.insert(name) {
        return Err("another entry has its path");
    }
    Ok(path)
}

/// Text to show for a name that may be anything. What isn't UTF-8, control characters, marks
/// that turn the direction of the text, and backslashes are escaped.
fn escaped(name: &[u8]) -> String {
    let mut text = String::new();
    for chunk in name.utf8_chunks() {
        for letter in chunk.valid().chars() {
            let turns = matches!(letter, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
            if letter.is_control() || turns || letter == '\\' {
                text.extend(letter.escape_default());
            } else {
                text.push(letter);
            }
        }
        text.push_str(&chunk.invalid().escape_ascii().to_string());
    }
    text
}
