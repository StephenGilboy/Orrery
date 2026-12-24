use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hasher};

use core_rules::model::{BlobId, Content};
use gix::ObjectId;

use super::{DiffLimits, LOOK};
use crate::repo::{Blob, FileMode, RepoError, Repository, TreeFile};

/// How much two equal Files are alike. Every other likeness is a part of it.
pub(super) const ALL: u64 = 60_000;

/// A longer line counts in pieces of this many bytes.
const PIECE: usize = 64;

/// Why the search for renames ends early.
pub(super) enum Stop {
    /// It has reached a limit.
    Limit,
    /// A File can't be read.
    Unreadable(RepoError),
}

impl From<RepoError> for Stop {
    fn from(error: RepoError) -> Self {
        Self::Unreadable(error)
    }
}

/// Says how much two Files are alike, and what that may still take.
pub(super) struct Likeness<'a> {
    repository: &'a Repository,
    bytes: u64,
    steps: u64,
    /// By the word of their headers, which nothing has checked.
    sizes: HashMap<&'a BlobId, u64>,
    pieces: HashMap<&'a BlobId, Vec<Piece>>,
}

/// A line, or a part of one, that a File holds.
struct Piece {
    /// Stands for its text. Two texts with one number would count as equal, so a wrong rename
    /// could be found, but no wrong Hunk.
    number: u64,
    /// The bytes of all pieces with this text.
    bytes: u64,
}

impl<'a> Likeness<'a> {
    pub(super) fn new(repository: &'a Repository, limits: DiffLimits) -> Self {
        Self {
            repository,
            bytes: limits.rename_bytes.get(),
            steps: limits.rename_steps,
            sizes: HashMap::new(),
            pieces: HashMap::new(),
        }
    }

    /// The bytes in lines that both have, as a part of the larger File. It is 0 for anything
    /// but Files, for a File that is too large, and wherever the sizes alone keep it under half.
    pub(super) fn of(&mut self, old: &'a TreeFile, new: &'a TreeFile) -> Result<u64, Stop> {
        let is_file =
            |file: &TreeFile| matches!(file.mode, FileMode::Regular | FileMode::Executable);
        if !is_file(old) || !is_file(new) {
            return Ok(0);
        }
        let (old_size, new_size) = (self.size(&old.blob)?, self.size(&new.blob)?);
        let (small, large) = (old_size.min(new_size), old_size.max(new_size));
        if Content::is_too_large(large) || small * 2 < large {
            return Ok(0);
        }
        self.read(&old.blob)?;
        self.read(&new.blob)?;
        let pieces = |file: &TreeFile| self.pieces.get(&file.blob).map_or(&[][..], |all| all);
        let (old, new) = (pieces(old), pieces(new));
        spend(&mut self.steps, (old.len() + new.len()) as u64)?;
        Ok(in_both(old, new) * ALL / large.max(1))
    }

    fn size(&mut self, blob: &'a BlobId) -> Result<u64, Stop> {
        if let Some(size) = self.sizes.get(blob) {
            return Ok(*size);
        }
        spend(&mut self.bytes, LOOK)?;
        let missing = || RepoError::MissingObject(blob.to_string());
        let id = ObjectId::from_hex(blob.as_str().as_bytes()).map_err(|_| missing())?;
        let size = self.repository.header(id)?.ok_or_else(missing)?.size.get();
        self.sizes.insert(blob, size);
        Ok(size)
    }

    fn read(&mut self, blob: &'a BlobId) -> Result<(), Stop> {
        if self.pieces.contains_key(blob) {
            return Ok(());
        }
        // One that is too large has a size that says so, and is never asked for.
        if let Blob::Bytes(bytes) = self.repository.blob(blob)? {
            spend(&mut self.bytes, bytes.len() as u64)?;
            self.pieces.insert(blob, pieces_of(&bytes));
        }
        Ok(())
    }
}

/// Takes something off what is left, if there is enough.
fn spend(left: &mut u64, taken: u64) -> Result<(), Stop> {
    *left = left.checked_sub(taken).ok_or(Stop::Limit)?;
    Ok(())
}

/// The pieces of a File, by number. The CR of a CRLF doesn't count in a text.
fn pieces_of(bytes: &[u8]) -> Vec<Piece> {
    let is_text = Content::of(bytes) == Content::Text;
    let mut pieces = Vec::new();
    for line in bytes.split_inclusive(|byte| *byte == b'\n') {
        let without_cr = line.strip_suffix(b"\r\n").filter(|_| is_text);
        let line = without_cr.map_or(line.to_vec(), |line| [line, b"\n"].concat());
        for piece in line.chunks(PIECE) {
            let mut hasher = DefaultHasher::new();
            hasher.write(piece);
            pieces.push(Piece {
                number: hasher.finish(),
                bytes: piece.len() as u64,
            });
        }
    }
    pieces.sort_unstable_by_key(|piece| piece.number);
    pieces.dedup_by(|next, kept| {
        let same = next.number == kept.number;
        if same {
            kept.bytes += next.bytes;
        }
        same
    });
    // Many equal lines leave much room unused, and every File is kept.
    pieces.shrink_to_fit();
    pieces
}

/// How many bytes two Files have in common.
fn in_both(one: &[Piece], other: &[Piece]) -> u64 {
    let (mut one, mut other) = (one.iter().peekable(), other.iter().peekable());
    let mut bytes = 0;
    while let (Some(left), Some(right)) = (one.peek(), other.peek()) {
        match left.number.cmp(&right.number) {
            Ordering::Less => _ = one.next(),
            Ordering::Greater => _ = other.next(),
            Ordering::Equal => {
                bytes += left.bytes.min(right.bytes);
                one.next();
                other.next();
            }
        }
    }
    bytes
}
