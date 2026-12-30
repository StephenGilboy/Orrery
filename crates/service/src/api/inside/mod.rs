//! The inside of a Function before and after with everything in its place, read when it is opened
//! and then kept (D-120, D-164, D-165, D-171).

mod error;
mod gate;
mod kept;
mod openers;
mod said;
mod steps;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use core_rules::inside::{Written, compare, place_inside};
use core_rules::map::BlockId;
use core_rules::model::{Function, FunctionId, PullRequestId, Side, Snapshot};
use core_rules::world::function_in_commits;
use git::repo::Repository;

use super::queries::{bytes_of, own_bytes};
use super::{PullRequestState, Service};
use crate::open::{OpenedPullRequest, ms};
use kept::{Known, Size};

pub(super) use kept::Kept;
pub(super) use openers::Openers;

// `Place` is where a call stands in its File. Where a thing stands on a floor is in `crate::world`.
pub use core_rules::inside::{
    Band, BandKind, Call, Called, CanEnd, Change, CodeText, Column, Compared, ComparedInside,
    ComparedStep, ComparedWay, Each, End, Followed, Giver, InnerNumber, Input, Inside, Leaves,
    Line, ListedInput, ListedStep, NotOpened, Opener, Place, PlacedInside, PlacedStep, Sheet,
    Sides, StepFloor, StepInCommit, Symbol, Use, places_of,
};
pub use core_rules::walk::{CalledFunction, InnerPath, ToldBy};
pub use core_rules::world::Presence;
pub use error::{OpenFunctionError, StepsError};
pub use said::{Explaining, SaidOfFunction};
pub use steps::StepsOfFunction;

/// A Function that was opened.
#[derive(Debug, Clone, PartialEq)]
pub struct InsideAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// What came of it. As long as it is kept, each answer about it shares the same one.
    pub function: Arc<OpenedFunction>,
    /// For a new Function that came from one of the base: the one whose steps stand there as those
    /// of this one before. None if the base has this Function itself, and if one of the two can't
    /// be taken apart, since then all is as for a new one (D-206).
    pub compared_with: Option<Arc<ComparedWith>>,
    /// Its explanation, as it is once the Function is read, and which Functions its steps call.
    pub said: Arc<SaidOfFunction>,
}

/// The Function of the base that a new one was compared with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparedWith {
    /// Which one, under the path that the File has in the base.
    pub function: Arc<FunctionId>,
    /// Whether the two differ in something that isn't drawn, but for the name (D-183, D-192).
    pub hides_a_change: bool,
}

/// What came of opening a Function in each Commit that has it.
#[derive(Debug, Clone, PartialEq)]
pub enum OpenedFunction {
    /// Its steps in each of them. One in a File that isn't text any more in one Commit is only in
    /// the other for Orrery, and its steps look as if they had come or gone.
    Whole(InsideInPlace),
    /// Both have it, and one couldn't be taken apart. The steps are those of the other, and all
    /// say that only this one has them. That doesn't mean that they came or went.
    InPart {
        /// The steps in the other Commit.
        inside: InsideInPlace,
        /// The Commit that is missing.
        missing: Side,
        /// Why.
        reason: NotOpened,
    },
    /// Why there are no steps, for each Commit that has the Function.
    Refused(Sides<NotOpened>),
}

/// What is inside a Function, and where all of it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct InsideInPlace {
    /// What there is, with its names, texts and lines, from both Commits together.
    pub list: ComparedInside,
    /// Its floors. [`ComparedInside::step_at`] leads from a step here to the same one in the list.
    pub placed: PlacedInside,
}

/// What is open, and what is kept of its Functions, all of one moment.
pub(in crate::api) struct Open {
    pub(in crate::api) checkout: PathBuf,
    pub(in crate::api) state: PullRequestState,
    kept: Arc<Kept>,
}

/// A Function that was read just now.
struct Read {
    function: OpenedFunction,
    compared_with: Option<Arc<ComparedWith>>,
    /// How many there are in the base and in the head.
    steps: [usize; 2],
    size: Size,
}

impl Service {
    /// The inside of the Function with this id on the map, before and after. Any Function that one
    /// of the two Snapshots has can be opened, whether it changed or not, and whether it is drawn
    /// or not.
    ///
    /// The first time it reads and parses the File in both Commits, which can take ten seconds for
    /// a File made for it. So don't ask on a thread that has to answer. After that the answer is
    /// kept while the Pull request is open, until too many others were asked for (D-165). An error
    /// is not kept.
    ///
    /// Each time it reads, it writes one line to the log.
    pub fn inside(&self, function: &BlockId) -> Result<InsideAnswer, OpenFunctionError> {
        let open = self.open().ok_or(OpenFunctionError::NotOpen)?;
        let known = match open.kept.get(function) {
            Some(known) => known,
            None => self.read(&open, function)?,
        };
        let OpenedPullRequest {
            base, head, steps, ..
        } = &*open.state.opened;
        let unknown = || OpenFunctionError::UnknownFunction(function.clone());
        let in_commits = function_in_commits(function, base, head, steps).ok_or_else(unknown)?;
        let said = SaidOfFunction::of(
            in_commits.map(|function| function.id.clone()),
            known.function.clone(),
            known.compared_with.clone(),
            &self.newest(&open),
        );
        Ok(InsideAnswer {
            pull_request: open.state.id().clone(),
            said: Arc::new(said),
            function: known.function,
            compared_with: known.compared_with,
        })
    }

    /// The state as it is now, or as it was if something else was opened since. Something may have
    /// been said while a Function was read or waited for.
    fn newest(&self, open: &Open) -> PullRequestState {
        let now = self.pull_request();
        let now = now.filter(|now| Arc::ptr_eq(&now.opened, &open.state.opened));
        now.unwrap_or_else(|| open.state.clone())
    }

    pub(in crate::api) fn open(&self) -> Option<Open> {
        let shown = self.shown();
        let (checkout, state) = shown.open()?;
        let kept = Arc::clone(&shown.functions);
        Some(Open {
            checkout,
            state,
            kept,
        })
    }

    /// Reads the Function, whether it is kept or not, and keeps it.
    fn read(&self, open: &Open, function: &BlockId) -> Result<Known, OpenFunctionError> {
        let since = Instant::now();
        let read = self.read_function(&open.checkout, &open.state.opened, function);
        log(function, since, &read);
        let read = read?;
        let known = Known {
            function: Arc::new(read.function),
            compared_with: read.compared_with,
        };
        open.kept.keep(function.clone(), known.clone(), read.size);
        Ok(known)
    }

    /// Reads the Function in each Commit that has it and takes it apart. No lock is held.
    fn read_function(
        &self,
        checkout: &Path,
        opened: &OpenedPullRequest,
        id: &BlockId,
    ) -> Result<Read, OpenFunctionError> {
        let (base, head) = (&opened.base, &opened.head);
        let found = function_in_commits(id, base, head, &opened.steps);
        let found = found.ok_or_else(|| OpenFunctionError::UnknownFunction(id.clone()))?;
        let repository = Repository::open(checkout)?;
        let in_file = |bytes: &[u8], function: &Function| {
            let FunctionId { path, name } = &function.id;
            let inside = self.0.opener.open(path, bytes, name);
            let inside = inside.ok_or(OpenFunctionError::NoThread)?;
            Ok::<_, OpenFunctionError>((inside, own_bytes(bytes, function.lines).len()))
        };
        let take_apart = |snapshot: &Snapshot, function: &Function| {
            in_file(
                &bytes_of(&repository, snapshot, &function.id.path)?,
                function,
            )
        };
        let file = |snapshot: &Snapshot, function: &Function| {
            let file = snapshot.file(&function.id.path)?;
            Some((file.path().clone(), file.blob().clone()))
        };
        Ok(Read::of(match found {
            Sides::Base(old) => Sides::Base(take_apart(base, old)?),
            Sides::Head(new) => {
                let text = bytes_of(&repository, head, &new.id.path)?;
                let after = in_file(&text, new)?;
                let origin = opened.origin_of(id).filter(|_| after.0.is_ok());
                let Some((from, old)) = origin else {
                    return Ok(Read::of(Sides::Head(after)));
                };
                let old_text = bytes_of(&repository, base, &old.id.path)?;
                let before = in_file(&old_text, old)?;
                if before.0.is_err() {
                    return Ok(Read::of(Sides::Head(after)));
                }
                let written = |function, text| Written { function, text };
                let ends = [written(old, &old_text), written(new, &text)];
                let both = Sides::Both {
                    base: before,
                    head: after,
                };
                return Ok(Read::of(both).compared_with(from, ends));
            }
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

impl Read {
    /// From what the Opener said of each side, and how many bytes the Function has there.
    fn of(function: Sides<(Result<Inside, NotOpened>, usize)>) -> Self {
        let [base, head] = [function.base(), function.head()].map(|side| {
            let inside = side.and_then(|(inside, _)| inside.as_ref().ok());
            let steps = inside.map_or(0, |it| it.in_order().count());
            (steps, side.map_or(0, |(_, bytes)| *bytes), calls(inside))
        });
        let function = OpenedFunction::of(function.map(|(inside, _)| inside));
        let uses = match &function {
            OpenedFunction::Whole(inside) | OpenedFunction::InPart { inside, .. } => {
                inside.list.uses.len()
            }
            OpenedFunction::Refused(_) => 0,
        };
        Self {
            function,
            compared_with: None,
            steps: [base.0, head.0],
            size: Size {
                bytes: base.1 + head.1,
                steps: base.0 + head.0,
                calls: base.2 + head.2,
                uses,
            },
        }
    }

    /// The same, of a new Function and the one that it came from, with both as they are written.
    fn compared_with(mut self, from: &Arc<FunctionId>, [base, head]: [Written<'_>; 2]) -> Self {
        if let OpenedFunction::Whole(inside) = &self.function {
            self.compared_with = Some(Arc::new(ComparedWith {
                function: Arc::clone(from),
                hides_a_change: inside.list.moved_hides_a_change(base, head),
            }));
        }
        self
    }
}

/// How many calls it has, those that belong to no step too.
fn calls(inside: Option<&Inside>) -> usize {
    let Some(inside) = inside else {
        return 0;
    };
    let of_steps = inside.in_order().map(|step| step.calls.len());
    of_steps.sum::<usize>() + inside.left_out().len()
}

/// The id is quoted, so that a path with a line break in it stays on the one line.
fn log(id: &BlockId, since: Instant, read: &Result<Read, OpenFunctionError>) {
    let (id, ms) = (id.to_string(), ms(since.elapsed()));
    match read {
        Ok(read) => {
            let [base_steps, head_steps] = read.steps;
            let outcome = match read.function {
                OpenedFunction::Whole(_) => "opened",
                OpenedFunction::InPart { .. } => "opened in part",
                OpenedFunction::Refused(_) => "refused",
            };
            log::info!(function:? = id, ms, base_steps, head_steps, outcome; "a Function");
        }
        Err(error) => {
            let reason = error.to_string();
            log::info!(function:? = id, ms, outcome = "failed", reason:?; "a Function");
        }
    }
}

impl InsideInPlace {
    /// Two lists that can have room for twice what is in them give it back, since the answer is
    /// kept (D-171).
    fn of(function: Sides<Inside>) -> Self {
        let mut list = compare(function);
        let mut placed = place_inside(&list);
        list.takes.shrink_to_fit();
        placed.lines.shrink_to_fit();
        Self { list, placed }
    }
}

impl OpenedFunction {
    fn of(function: Sides<Result<Inside, NotOpened>>) -> Self {
        let in_part = |inside, missing, reason| Self::InPart {
            inside: InsideInPlace::of(inside),
            missing,
            reason,
        };
        match function {
            Sides::Base(Ok(base)) => Self::Whole(InsideInPlace::of(Sides::Base(base))),
            Sides::Base(Err(base)) => Self::Refused(Sides::Base(base)),
            Sides::Head(Ok(head)) => Self::Whole(InsideInPlace::of(Sides::Head(head))),
            Sides::Head(Err(head)) => Self::Refused(Sides::Head(head)),
            Sides::Both { base, head } => match (base, head) {
                (Ok(base), Ok(head)) => Self::Whole(InsideInPlace::of(Sides::Both { base, head })),
                (Ok(base), Err(head)) => in_part(Sides::Base(base), Side::Head, head),
                (Err(base), Ok(head)) => in_part(Sides::Head(head), Side::Base, base),
                (Err(base), Err(head)) => Self::Refused(Sides::Both { base, head }),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use core_rules::inside::{InnerStep, InputNumber, InsideParts, Source, Way};
    use core_rules::model::{LineNumber, LineRange};

    use super::*;

    /// So many steps, of which the first has all others inside. Each uses what goes in and all
    /// before it.
    fn inside(steps: u32) -> Inside {
        let text = CodeText::new("a");
        let lines = LineRange::new(1, 1).unwrap();
        let step = |number| {
            let above = (1..number).map(|above| Source::Step(InnerNumber::new(above).unwrap()));
            let input = Source::Input(InputNumber::new(1).unwrap());
            InnerStep {
                number: InnerNumber::new(number).unwrap(),
                symbol: Symbol::Cube,
                name: text.clone(),
                bound_to: None,
                text: text.clone(),
                lines,
                may_leave: None,
                only_in_closures: BTreeSet::new(),
                calls: vec![],
                called: None,
                uses: above.chain([input]).collect(),
                ways: vec![],
                inside: vec![],
            }
        };
        let input = Input {
            name: text.clone(),
            written_type: None,
        };
        let mut first = step(1);
        first.inside = (2..=steps).map(step).collect();
        let parts = InsideParts {
            takes: vec![input],
            gives: None,
            steps: vec![first],
            left_out: vec![],
            text: text.clone(),
        };
        Inside::new(lines, parts).unwrap()
    }

    #[test]
    fn a_size_has_the_bytes_and_steps_of_both_commits_and_the_lines_of_use_in_the_answer() {
        let size = |bytes, steps, uses| Size {
            bytes,
            steps,
            uses,
            calls: 0,
        };
        let of = |function| {
            let read = Read::of(function);
            (read.steps, read.size)
        };
        let both = |base, head| Sides::Both { base, head };
        // The first use is in both Commits.
        let whole = both((Ok(inside(1)), 10), (Ok(inside(2)), 20));
        assert_eq!(of(whole), ([1, 2], size(30, 3, 3)));
        let in_part = both((Ok(inside(2)), 10), (Err(NotOpened::TooDeep), 20));
        assert_eq!(of(in_part), ([2, 0], size(30, 2, 3)));
        let refused = Sides::Head((Err(NotOpened::NoBody), 20));
        assert_eq!(of(refused), ([0, 0], size(20, 0, 0)));
    }

    /// Each can name a Function, in either Commit (D-213).
    #[test]
    fn a_size_has_the_calls_of_both_commits_with_those_that_belong_to_no_step() {
        let with = |of_steps: u32, left_out: u32| {
            let call = |line: u32, column| Call {
                place: Place {
                    line: LineNumber::new(line).unwrap(),
                    column: Column::new(column),
                },
                name: CodeText::new("f"),
                text: CodeText::new("f"),
                called: Called::Imported,
            };
            let mut steps = inside(2).steps().to_vec();
            steps[0].inside[0].calls = (0..of_steps).map(|at| call(1, at)).collect();
            let parts = InsideParts {
                takes: inside(1).takes().to_vec(),
                gives: None,
                steps,
                left_out: (0..left_out).map(|at| call(2, at)).collect(),
                text: CodeText::new("a"),
            };
            Inside::new(LineRange::new(1, 2).unwrap(), parts).unwrap()
        };
        let calls = |function| Read::of(function).size.calls;
        let both = |base, head| Sides::Both { base, head };
        assert_eq!(calls(both((Ok(with(1, 2)), 1), (Ok(with(10, 20)), 1))), 33);
        assert_eq!(
            calls(both((Err(NotOpened::NoBody), 1), (Ok(with(3, 0)), 1))),
            3
        );
        assert_eq!(calls(Sides::Base((Ok(with(0, 4)), 1))), 4);
    }

    /// On the floor the lines to all ways that one band stands for are one (D-161).
    #[test]
    fn a_size_has_the_lines_of_use_in_the_list_and_not_those_on_the_floor() {
        let mut steps = inside(10).steps().to_vec();
        let ways = std::mem::take(&mut steps[0].inside)
            .into_iter()
            .map(|step| Way {
                answer: CodeText::new(&format!("a{}", step.number)),
                leaves: None,
                steps: vec![step],
            });
        steps[0].ways = ways.collect();
        steps[0].symbol = Symbol::Diamond;
        let parts = InsideParts {
            takes: inside(1).takes().to_vec(),
            gives: None,
            steps,
            left_out: vec![],
            text: CodeText::new("a"),
        };
        let function = Inside::new(LineRange::new(1, 1).unwrap(), parts).unwrap();
        let read = Read::of(Sides::Head((Ok(function), 1)));
        let OpenedFunction::Whole(InsideInPlace { list, placed }) = read.function else {
            panic!("it opens");
        };
        assert_eq!((list.uses.len(), placed.lines.len()), (55, 45));
        assert_eq!(read.size.uses, 55);
    }

    /// The numbers are ones that a list which doubles its room goes past.
    #[test]
    fn no_list_whose_length_can_be_anything_keeps_room_that_it_does_not_use() {
        let mut parts = InsideParts {
            takes: vec![],
            gives: None,
            steps: inside(91).steps().to_vec(),
            left_out: vec![],
            text: CodeText::new("a"),
        };
        let input = |number| Input {
            name: CodeText::new(&format!("a{number}")),
            written_type: None,
        };
        parts.takes = (0..1_025).map(input).collect();
        let function = Inside::new(LineRange::new(1, 1).unwrap(), parts).unwrap();
        let read = Read::of(Sides::Head((Ok(function), 1)));
        let OpenedFunction::Whole(InsideInPlace { list, placed }) = read.function else {
            panic!("it opens");
        };
        assert_eq!((list.takes.len(), list.takes.capacity()), (1_025, 1_025));
        assert_eq!((list.uses.len(), list.uses.capacity()), (4_186, 4_186));
        let lines = &placed.lines;
        assert_eq!((lines.len(), lines.capacity()), (4_186, 4_186));
    }
}
