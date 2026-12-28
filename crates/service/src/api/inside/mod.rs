//! The inside of a Function before and after, read when it is opened (D-120, D-164).

mod error;
mod openers;

use std::path::Path;
use std::sync::Arc;

use core_rules::inside::compare;
use core_rules::map::BlockId;
use core_rules::model::{Function, FunctionId, PullRequestId, Side, Snapshot};
use core_rules::world::function_in_commits;
use git::repo::Repository;

use super::Service;
use super::queries::bytes_of;
use crate::open::OpenedPullRequest;

pub(super) use openers::Openers;

pub use core_rules::inside::{
    Call, Change, CodeText, Column, Compared, ComparedInside, ComparedStep, ComparedWay, Each,
    Giver, InnerNumber, Input, Inside, ListedInput, ListedStep, NotOpened, Opener, Place, Sides,
    StepInCommit, Symbol, Use,
};
pub use core_rules::world::Presence;
pub use error::OpenFunctionError;

/// A Function that was opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsideAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// What came of it.
    pub function: Arc<OpenedFunction>,
}

/// What came of opening a Function in each Commit that has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenedFunction {
    /// Its steps in each of them.
    Whole(ComparedInside),
    /// Both have it, and one couldn't be taken apart. The steps are those of the other, and all
    /// say that only this one has them. That doesn't mean that they came or went.
    InPart {
        /// The steps in the other Commit.
        inside: ComparedInside,
        /// The Commit that is missing.
        missing: Side,
        /// Why.
        reason: NotOpened,
    },
    /// Why there are no steps, for each Commit that has the Function.
    Refused(Sides<NotOpened>),
}

impl Service {
    /// The inside of the Function with this id on the map, before and after. Any Function that one
    /// of the two Snapshots has can be opened, whether it changed or not, and whether it is drawn
    /// or not.
    ///
    /// It reads and parses the File in both Commits, which can take ten seconds for a File made
    /// for it. So don't ask on a thread that has to answer.
    pub fn inside(&self, function: &BlockId) -> Result<InsideAnswer, OpenFunctionError> {
        let open = self.open_now();
        let (checkout, state) = open.map_err(|_| OpenFunctionError::NotOpen)?;
        let opened = self.open_function(&checkout, &state.opened, function)?;
        Ok(InsideAnswer {
            pull_request: state.id().clone(),
            function: Arc::new(opened),
        })
    }

    /// Reads the Function in each Commit that has it and takes it apart. No lock is held.
    fn open_function(
        &self,
        checkout: &Path,
        opened: &OpenedPullRequest,
        id: &BlockId,
    ) -> Result<OpenedFunction, OpenFunctionError> {
        let (base, head) = (&opened.base, &opened.head);
        let found = function_in_commits(id, base, head, &opened.steps);
        let found = found.ok_or_else(|| OpenFunctionError::UnknownFunction(id.clone()))?;
        let repository = Repository::open(checkout)?;
        let take_apart = |snapshot: &Snapshot, function: &Function| {
            let FunctionId { path, name } = &function.id;
            let bytes = bytes_of(&repository, snapshot, path)?;
            let inside = self.0.opener.open(path, &bytes, name);
            inside.ok_or(OpenFunctionError::NoThread)
        };
        let file = |snapshot: &Snapshot, function: &Function| {
            let file = snapshot.file(&function.id.path)?;
            Some((file.path().clone(), file.blob().clone()))
        };
        Ok(OpenedFunction::of(match found {
            Sides::Base(old) => Sides::Base(take_apart(base, old)?),
            Sides::Head(new) => Sides::Head(take_apart(head, new)?),
            // Nothing in the File has changed, so it is read once.
            Sides::Both {
                base: old,
                head: new,
            } if file(base, old) == file(head, new) => {
                let inside = take_apart(head, new)?;
                Sides::Both {
                    base: inside.clone(),
                    head: inside,
                }
            }
            Sides::Both {
                base: old,
                head: new,
            } => Sides::Both {
                base: take_apart(base, old)?,
                head: take_apart(head, new)?,
            },
        }))
    }
}

impl OpenedFunction {
    fn of(function: Sides<Result<Inside, NotOpened>>) -> Self {
        let in_part = |inside, missing, reason| Self::InPart {
            inside: compare(inside),
            missing,
            reason,
        };
        match function {
            Sides::Base(Ok(base)) => Self::Whole(compare(Sides::Base(base))),
            Sides::Base(Err(base)) => Self::Refused(Sides::Base(base)),
            Sides::Head(Ok(head)) => Self::Whole(compare(Sides::Head(head))),
            Sides::Head(Err(head)) => Self::Refused(Sides::Head(head)),
            Sides::Both { base, head } => match (base, head) {
                (Ok(base), Ok(head)) => Self::Whole(compare(Sides::Both { base, head })),
                (Ok(base), Err(head)) => in_part(Sides::Base(base), Side::Head, head),
                (Err(base), Ok(head)) => in_part(Sides::Head(head), Side::Base, base),
                (Err(base), Err(head)) => Self::Refused(Sides::Both { base, head }),
            },
        }
    }
}
