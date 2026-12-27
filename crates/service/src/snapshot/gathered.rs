use std::collections::BTreeSet;
use std::num::NonZeroU32;

use core_rules::model::{BlobId, FileEntry, Function, ModelError, Problem, RepoPath};
use git::repo::ByteCount;

use super::batch::Known;
use super::limits::{FOR_EACH, size_of};

/// What the Snapshot is put together from.
pub(super) struct Gathered {
    pub(super) files: Vec<FileEntry>,
    pub(super) functions: Vec<Function>,
    pub(super) problems: Vec<Problem>,
    pub(super) without_functions: BTreeSet<RepoPath>,
    /// Those too, and the Files with a place that could not be parsed.
    pub(super) read_in_part: BTreeSet<RepoPath>,
    /// What Functions and the problems of Files may still take.
    left: u64,
    /// How many Files did not fit into that.
    left_out: usize,
}

impl Gathered {
    pub(super) fn new(problems: Vec<Problem>, limit: ByteCount) -> Self {
        Self {
            files: Vec::new(),
            functions: Vec::new(),
            problems,
            without_functions: BTreeSet::new(),
            read_in_part: BTreeSet::new(),
            left: limit.get(),
            left_out: 0,
        }
    }

    /// Adds every File with this content. One whose Functions and problems don't fit into the
    /// limit has only its lines.
    pub(super) fn add(&mut self, blob: &BlobId, known: &Known) -> Result<(), ModelError> {
        let Known {
            paths,
            file,
            is_whole,
        } = known;
        let errors = NonZeroU32::new(file.parse_errors().get());
        // It is worked out once, since one File can have very many Functions and paths.
        let size = size_of(file);
        let problems = u64::from(errors.is_some()) + u64::from(!is_whole);
        let times = file.functions().len() as u64 + problems;
        for path in paths {
            let entry =
                FileEntry::new((*path).clone(), blob.clone(), file.content(), file.lines())?;
            self.files.push(entry);
            if problems > 0 {
                self.read_in_part.insert((*path).clone());
            }
            let cost = size + problems * FOR_EACH + times * path.as_str().len() as u64;
            let Some(left) = self.left.checked_sub(cost) else {
                self.left_out += 1;
                self.without_functions.insert((*path).clone());
                self.read_in_part.insert((*path).clone());
                continue;
            };
            self.left = left;
            self.functions.extend(file.functions_at(path));
            if let Some(errors) = errors {
                self.tell("places in it could not be parsed", path, errors);
            }
            if !is_whole {
                self.without_functions.insert((*path).clone());
                let what = "its Functions are missing: there was no thread to parse it on";
                self.tell(what, path, NonZeroU32::MIN);
            }
        }
        Ok(())
    }

    /// Says how many Files did not fit.
    pub(super) fn tell_left_out(&mut self) {
        let what = "Files are without their Functions: those of all Files take too much memory";
        self.problems.extend(of_the_commit(what, self.left_out));
    }

    fn tell(&mut self, what: &str, path: &RepoPath, count: NonZeroU32) {
        self.problems.push(Problem {
            what: what.to_owned(),
            place: path.to_string(),
            count,
        });
    }
}

/// A problem of the whole Commit, or none if it never happened.
pub(super) fn of_the_commit(what: &str, times: usize) -> Option<Problem> {
    let count = NonZeroU32::new(u32::try_from(times).unwrap_or(u32::MAX))?;
    Some(Problem {
        what: what.to_owned(),
        place: ".".to_owned(),
        count,
    })
}
