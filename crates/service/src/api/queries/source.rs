//! The source of a Function.

use core_rules::change::lines::changed_within;
use core_rules::inside::Sides;
use core_rules::map::BlockId;
use core_rules::model::{
    Function, FunctionId, FunctionLines, LineNumber, LineRange, PullRequestId, RepoPath, Side,
    Snapshot,
};
use core_rules::world::function_in_commits;
use git::repo::{Blob, RepoError, Repository};

use super::ReadError;
use crate::api::inside::OpenFunctionError;
use crate::api::{PullRequestState, Service};

/// A Function as one of the two Commits has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionSource {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// In which of its Commits.
    pub side: Side,
    /// Which Function, and where it stands in its File.
    pub function: Function,
    /// Its lines, from the first of its doc comment to its last, with their newlines. It is text
    /// from the Repository. Bytes that are not UTF-8 are replacement characters.
    pub text: String,
    /// Those of its lines that only this Commit has, from the top down, numbered as in its File.
    pub changed: Vec<LineRange>,
}

impl Service {
    /// The text of a Function of the open Pull request, whether it changed or not.
    ///
    /// It is looked up in what was read of this side when the Pull request was opened, and
    /// nowhere else. A File that was renamed has its old path in the base.
    pub fn function_source(
        &self,
        side: Side,
        function: &FunctionId,
    ) -> Result<FunctionSource, ReadError> {
        let (checkout, state) = self.open_now()?;
        let snapshot = state.snapshot(side);
        let found = snapshot.function(function);
        let found = found.ok_or_else(|| ReadError::UnknownFunction {
            side,
            function: function.clone(),
        })?;
        let repository = Repository::open(&checkout)?;
        Ok(state.source_of(&repository, side, found)?)
    }

    /// The text of the Function with this id on the map in each Commit that has it, whether it
    /// changed or not. It is there for each Function that [`Self::inside`] opens, also if that says
    /// that it can't be taken apart. A new Function that came from another has that one's text for
    /// the base, also where [`Self::inside`] couldn't compare the two.
    pub fn function_sources(
        &self,
        function: &BlockId,
    ) -> Result<Sides<FunctionSource>, OpenFunctionError> {
        let (checkout, state) = self.shown().open().ok_or(OpenFunctionError::NotOpen)?;
        let opened = &state.opened;
        let found = function_in_commits(function, &opened.base, &opened.head, &opened.steps);
        let found = found.ok_or_else(|| OpenFunctionError::UnknownFunction(function.clone()))?;
        let repository = Repository::open(&checkout)?;
        let source = |side, function| state.source_of(&repository, side, function);
        Ok(match found {
            Sides::Base(base) => Sides::Base(source(Side::Base, base)?),
            Sides::Head(head) => match opened.origin_of(function) {
                Some((_, base)) => Sides::Both {
                    base: source(Side::Base, base)?,
                    head: source(Side::Head, head)?,
                },
                None => Sides::Head(source(Side::Head, head)?),
            },
            Sides::Both { base, head } => Sides::Both {
                base: source(Side::Base, base)?,
                head: source(Side::Head, head)?,
            },
        })
    }
}

impl PullRequestState {
    /// Reads a Function of this side.
    fn source_of(
        &self,
        repository: &Repository,
        side: Side,
        function: &Function,
    ) -> Result<FunctionSource, RepoError> {
        let path = &function.id.path;
        let bytes = bytes_of(repository, self.snapshot(side), path)?;
        let files = self.opened.steps.as_slice().iter();
        let mut changes = files.flat_map(|step| step.files()).map(|it| it.change());
        let change = changes.find(|change| match side {
            Side::Base => change.base_path() == Some(path),
            Side::Head => change.path() == path,
        });
        let lines = function.lines;
        let whole = LineRange::new(lines.first().get(), lines.last().get()).ok();
        let changed = change
            .zip(whole)
            .map(|(change, lines)| changed_within(change, side, lines));
        Ok(FunctionSource {
            pull_request: self.id().clone(),
            side,
            function: function.clone(),
            text: text_of(&bytes, lines),
            changed: changed.unwrap_or_default(),
        })
    }
}

/// The bytes of the File at this path. None at all if the Snapshot doesn't have it.
pub(in crate::api) fn bytes_of(
    repository: &Repository,
    snapshot: &Snapshot,
    path: &RepoPath,
) -> Result<Vec<u8>, RepoError> {
    let Some(file) = snapshot.file(path) else {
        return Ok(Vec::new());
    };
    match repository.blob(file.blob())? {
        Blob::Bytes(bytes) => Ok(bytes),
        // It wasn't when the Pull request was opened.
        Blob::TooLarge(_) => Err(RepoError::Damaged(file.blob().to_string())),
    }
}

fn text_of(bytes: &[u8], lines: FunctionLines) -> String {
    String::from_utf8_lossy(own_bytes(bytes, lines)).into_owned()
}

/// The lines of a Function in the bytes of its File, from the first of its doc comment to its last,
/// with their newlines.
pub(in crate::api) fn own_bytes(bytes: &[u8], lines: FunctionLines) -> &[u8] {
    bytes_from(bytes, lines.first(), lines.last())
}

/// The same without its doc comment.
pub(in crate::api) fn code_of(bytes: &[u8], lines: FunctionLines) -> &[u8] {
    let code = lines.signature().or(lines.body());
    let first = code.map_or(lines.first(), LineRange::first);
    bytes_from(bytes, first, lines.last())
}

fn bytes_from(bytes: &[u8], first: LineNumber, last: LineNumber) -> &[u8] {
    let before = first.get() - 1;
    let count = last.get() - before;
    let mut rows = bytes
        .split_inclusive(|byte| *byte == b'\n')
        .map(<[u8]>::len);
    let start: usize = rows.by_ref().take(before as usize).sum();
    let length: usize = rows.take(count as usize).sum();
    bytes.get(start..start + length).unwrap_or_default()
}
