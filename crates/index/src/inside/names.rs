//! What a name means where it stands (D-172): by the scopes of the language, and by which of the
//! values that it was given can still be there.

use std::collections::{BTreeMap, HashMap};

use core_rules::inside::{Leaves, NotOpened};

use super::flow::{FlowAt, Flows, MOST_MOVES, Origin};
use super::grammar::Leap;

/// How much handing on one value counts as. It takes the memory of so many moves, or less.
const HANDED_ON: usize = 8;

/// A name in its scope, by its place in [`Names::values`].
pub(super) type Bound = usize;

/// What a name leads to.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Value {
    flow: FlowAt,
    /// When it was assigned, by [`Names::clock`]. If there are several, the earliest of them.
    since: usize,
}

/// What names have at the end of one or more paths through the code, which all start and end in
/// the same place.
#[derive(Default)]
struct Paths {
    count: usize,
    /// The names that got a value on any of them, and on how many. A path that isn't counted for a
    /// name left it as it was.
    values: BTreeMap<Bound, (usize, Value)>,
}

/// What part of the code has more than one path through it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Around {
    /// The ways of a decision, or what may not run.
    Ways,
    /// A block that a `break` with its label leaves, and where the value goes that it gives.
    Block(Option<FlowAt>),
    Loop,
    /// The body of the loop around, if that has something behind it. A `continue` ends it.
    Body,
    /// The ways of a `switch`, which a `break` leaves.
    Switch,
    /// A `try` with all that belongs to it.
    Try {
        has_catch: bool,
    },
    /// The body of a closure.
    Closure,
}

/// What is behind a `try` with a `finally`, but for what that one assigns.
struct Behind {
    /// How many changes there were when the `finally` began.
    changes: usize,
    is_reached: bool,
    values: Vec<(Bound, Value)>,
}

/// Part of the code that is being read and that has more than one path through it.
struct Part<'t> {
    around: Around,
    labels: Vec<&'t [u8]>,
    /// How many changes there were when it began.
    changes: usize,
    /// How many names there were. Those that came later mean nothing behind it.
    names: usize,
    began: usize,
    is_reached: bool,
    /// The paths that go on behind it.
    ends: Paths,
    /// Those that go back to the start of a loop.
    rounds: Paths,
    /// Those that leave this loop for a part around it. Each such part, by its place, and whether
    /// they start its next round.
    further: BTreeMap<(usize, bool), Paths>,
    /// The innermost closure and the innermost loop that are open here, this part among them, and
    /// what a `break` leaves. A jump finds its way with them, since looking through all parts takes
    /// time by their number.
    closure: Option<usize>,
    in_loop: Option<usize>,
    to_leave: Option<usize>,
    /// The innermost `try` that is open here, also around a closure.
    in_try: Option<usize>,
    /// The innermost `try` with a `catch` whose body is read here, also around a closure.
    is_caught_by: Option<usize>,
    /// For a `try`, all that the names got in it, since it may stop anywhere.
    noted: BTreeMap<Bound, FlowAt>,
    /// For a `try` whose `finally` is read.
    behind: Option<Behind>,
}

#[derive(Default)]
struct Scope<'t> {
    /// How many names there were when it began.
    began: usize,
    /// Those that it has bound so far.
    names: Vec<&'t [u8]>,
}

/// The names of a Function while it is read from its start to its end.
pub(super) struct Names<'t> {
    /// What each name means, the nearest one last.
    bound: HashMap<&'t [u8], Vec<Bound>>,
    /// The scopes around that place, the innermost one last.
    scopes: Vec<Scope<'t>>,
    /// What each has where the reading stands.
    values: Vec<Value>,
    /// What was assigned on the way there, and what was there before.
    changes: Vec<(Bound, Value)>,
    parts: Vec<Part<'t>>,
    /// The open parts with each label, the innermost one last.
    labels: HashMap<&'t [u8], Vec<usize>>,
    /// Whether the code that is read can be reached.
    pub(super) is_reached: bool,
    clock: usize,
    /// How often a value was handed on (D-173).
    pub(super) moves: usize,
}

impl<'t> Names<'t> {
    /// With the one scope that the whole Function is in.
    pub(super) fn new() -> Self {
        Self {
            bound: HashMap::new(),
            scopes: vec![Scope::default()],
            values: vec![],
            changes: vec![],
            parts: vec![],
            labels: HashMap::new(),
            is_reached: true,
            clock: 0,
            moves: 0,
        }
    }

    pub(super) fn open_scope(&mut self) {
        self.scopes.push(Scope {
            began: self.values.len(),
            names: vec![],
        });
    }

    /// What was bound in the innermost scope means nothing from here on.
    pub(super) fn close_scope(&mut self) {
        for name in self.scopes.pop().unwrap_or_default().names {
            if let Some(bound) = self.bound.get_mut(name) {
                bound.pop();
            }
        }
    }

    /// From here on the name leads to this, until the innermost scope ends.
    pub(super) fn bind(&mut self, name: &'t [u8], flow: FlowAt) {
        let since = self.clock;
        self.bound.entry(name).or_default().push(self.values.len());
        self.values.push(Value { flow, since });
        if let Some(scope) = self.scopes.last_mut() {
            scope.names.push(name);
        }
    }

    /// The same, unless the innermost scope has the name already.
    pub(super) fn bind_ahead(&mut self, name: &'t [u8], flow: FlowAt) {
        let began = self.scopes.last().map_or(0, |scope| scope.began);
        if self.bound(name).is_none_or(|bound| bound < began) {
            self.bind(name, flow);
        }
    }

    /// None if nothing in the Function binds it here.
    pub(super) fn bound(&self, name: &[u8]) -> Option<Bound> {
        self.bound.get(name)?.last().copied()
    }

    /// What the name leads to. None if nothing in the Function binds it here.
    pub(super) fn get(&self, name: &[u8]) -> Option<FlowAt> {
        self.bound(name).map(|bound| self.values[bound].flow)
    }

    /// The name, if it is bound, gets another value.
    pub(super) fn assign(&mut self, flows: &mut Flows, name: &[u8], flow: FlowAt) {
        if let Some(bound) = self.bound(name) {
            self.clock += 1;
            let since = self.clock;
            self.change(bound, Value { flow, since });
            if self.is_reached {
                self.note(flows, bound, flow);
            }
        }
    }

    /// The innermost `try` may stop with this.
    fn note(&mut self, flows: &mut Flows, bound: Bound, flow: FlowAt) {
        let in_try = self.parts.last().and_then(|part| part.in_try);
        if let Some(part) = in_try.and_then(|at| self.parts.get_mut(at)) {
            let noted = part.noted.entry(bound).or_insert_with(|| flows.flow());
            flows.add(*noted, Origin::Flow(flow));
        }
    }

    fn change(&mut self, bound: Bound, value: Value) {
        self.changes.push((bound, self.values[bound]));
        self.values[bound] = value;
    }

    /// From here on there is more than one path, until [`close`](Self::close).
    pub(super) fn open(&mut self, around: Around, labels: Vec<&'t [u8]>) {
        let here = self.parts.len();
        let outer = self.parts.last();
        let closure = match around {
            Around::Closure => Some(here),
            _ => outer.and_then(|part| part.closure),
        };
        let in_loop = match around {
            Around::Loop => Some(here),
            _ => outer.and_then(|part| part.in_loop),
        };
        let to_leave = match around {
            Around::Loop | Around::Switch => Some(here),
            _ => outer.and_then(|part| part.to_leave),
        };
        let in_try = match around {
            Around::Try { .. } => Some(here),
            _ => outer.and_then(|part| part.in_try),
        };
        let is_caught_by = match around {
            Around::Try { has_catch: true } => Some(here),
            _ => outer.and_then(|part| part.is_caught_by),
        };
        for label in &labels {
            self.labels.entry(label).or_default().push(here);
        }
        self.parts.push(Part {
            around,
            labels,
            changes: self.changes.len(),
            names: self.values.len(),
            began: self.clock,
            is_reached: self.is_reached,
            ends: Paths::default(),
            rounds: Paths::default(),
            further: BTreeMap::new(),
            closure,
            in_loop,
            to_leave,
            in_try,
            is_caught_by,
            noted: BTreeMap::new(),
            behind: None,
        });
    }

    /// One of the paths goes on from here behind the innermost part, and what is read next too.
    pub(super) fn may_end(&mut self, flows: &mut Flows) -> Result<(), NotOpened> {
        match self.parts.len().checked_sub(1) {
            Some(part) if self.is_reached => self.arrive(flows, part, false, vec![]),
            _ => Ok(()),
        }
    }

    /// A path through the innermost part ends here, and what is read next starts at its start.
    pub(super) fn end(&mut self, flows: &mut Flows) -> Result<(), NotOpened> {
        self.may_end(flows)?;
        self.go_back();
        Ok(())
    }

    /// The body of a loop ends here and starts again. Only [`close`](Self::close) comes next.
    pub(super) fn end_round(&mut self, flows: &mut Flows) -> Result<(), NotOpened> {
        if let Some(part) = self.parts.len().checked_sub(1).filter(|_| self.is_reached) {
            self.arrive(flows, part, true, vec![])?;
        }
        Ok(())
    }

    /// A way of a `switch` ends here and runs on into the next one, which is read next. That starts
    /// with what was there before the `switch` too.
    pub(super) fn run_on(&mut self, flows: &mut Flows) -> Result<(), NotOpened> {
        let Some(at) = self.parts.len().checked_sub(1) else {
            return Ok(());
        };
        if !self.is_reached {
            self.go_back();
            return Ok(());
        }
        let mut paths = Paths::default();
        self.add(flows, &mut paths, at, vec![])?;
        self.go_back();
        paths.count += 1;
        let began = self.parts[at].began;
        for (bound, value) in self.joined(flows, paths, &Paths::default(), began)? {
            self.change(bound, value);
        }
        Ok(())
    }

    /// The name may have this too from here on, as if it had it before.
    pub(super) fn may_have(&mut self, flows: &mut Flows, bound: Bound, origin: Origin) {
        let before = self.values[bound];
        let flow = flows.flow_of(Origin::Flow(before.flow));
        flows.add(flow, origin);
        self.change(bound, Value { flow, ..before });
    }

    /// To the start of the innermost part.
    fn go_back(&mut self) {
        let Some(part) = self.parts.last() else {
            return;
        };
        self.is_reached = part.is_reached;
        for (bound, value) in self.changes.drain(part.changes..).rev() {
            self.values[bound] = value;
        }
    }

    /// The innermost part is a `try`, and what was read of it ends here. Its `catch` is next.
    pub(super) fn catch(&mut self, flows: &mut Flows) -> Result<(), NotOpened> {
        self.end(flows)?;
        // Nor does it catch what is thrown in there.
        let around = self.parts.iter().rev().nth(1);
        let around = around.and_then(|part| part.is_caught_by);
        if let Some(part) = self.parts.last_mut() {
            part.is_caught_by = around;
        }
        self.stop_anywhere(flows);
        Ok(())
    }

    /// The same, but its `finally` is next, and then only [`close`](Self::close).
    pub(super) fn finally(&mut self, flows: &mut Flows) -> Result<(), NotOpened> {
        self.end(flows)?;
        let Some(part) = self.parts.last_mut() else {
            return Ok(());
        };
        let (ends, began) = (std::mem::take(&mut part.ends), part.began);
        let is_reached = ends.count > 0;
        let values = self.joined(flows, ends, &Paths::default(), began)?;
        self.stop_anywhere(flows);
        let changes = self.changes.len();
        if let Some(part) = self.parts.last_mut() {
            part.behind = Some(Behind {
                changes,
                is_reached,
                values,
            });
        }
        Ok(())
    }

    /// From the start of the innermost part, a `try`, to where it may have stopped: each name has
    /// what it had before, or any of what it got in there.
    fn stop_anywhere(&mut self, flows: &mut Flows) {
        let Some(part) = self.parts.last_mut() else {
            return;
        };
        let mut got = vec![];
        for (bound, noted) in part.noted.range_mut(..part.names) {
            got.push((*bound, *noted));
            // What it gets from here on doesn't belong to that.
            *noted = flows.flow_of(Origin::Flow(*noted));
        }
        for (bound, noted) in got {
            self.may_have(flows, bound, Origin::Flow(noted));
        }
    }

    /// The `finally` of the innermost part ends. A name has what that gave it, or else what it had
    /// where the `try` or the `catch` came to its end.
    fn close_finally(&mut self, behind: Behind) -> Result<(), NotOpened> {
        // What was bound in it means nothing behind it, and many `finally` in each other would hand
        // it on again and again.
        let names = self.parts.last().map_or(0, |part| part.names);
        let own = &self.changes[behind.changes..];
        self.moves += HANDED_ON * own.len();
        if self.moves > MOST_MOVES {
            return Err(NotOpened::TooMuchUsed);
        }
        let own = own.iter().map(|(bound, _)| *bound).filter(|it| *it < names);
        let mut values: BTreeMap<_, _> = behind.values.into_iter().collect();
        values.extend(own.map(|bound| (bound, self.values[bound])));
        let is_reached = self.is_reached && behind.is_reached;
        self.go_back();
        self.is_reached = is_reached;
        if is_reached {
            for (bound, value) in values {
                self.change(bound, value);
            }
        }
        Ok(())
    }

    /// The innermost part ends, and its paths come together. What is read next is behind it.
    pub(super) fn close(&mut self, flows: &mut Flows) -> Result<(), NotOpened> {
        let behind = self.parts.last_mut().and_then(|part| part.behind.take());
        if let Some(behind) = behind {
            self.close_finally(behind)?;
            return match self.parts.pop() {
                Some(part) => self.hand_out(flows, part.noted, part.names),
                None => Ok(()),
            };
        }
        self.go_back();
        let Some(part) = self.parts.pop() else {
            return Ok(());
        };
        for label in &part.labels {
            if let Some(open) = self.labels.get_mut(label) {
                open.pop();
            }
        }
        for ((to, is_round), paths) in part.further {
            let values = self.joined(flows, paths, &part.rounds, part.began)?;
            self.leap(flows, to, is_round, values)?;
        }
        self.is_reached = part.ends.count > 0;
        for (bound, value) in self.joined(flows, part.ends, &part.rounds, part.began)? {
            self.change(bound, value);
        }
        self.hand_out(flows, part.noted, part.names)
    }

    /// What the names got in a `try` that ended, they got in the one around it too. This counts for
    /// what its `catch` and its `finally` started with as well, which was no more.
    fn hand_out(
        &mut self,
        flows: &mut Flows,
        noted: BTreeMap<Bound, FlowAt>,
        names: usize,
    ) -> Result<(), NotOpened> {
        self.moves += HANDED_ON * noted.len();
        if self.moves > MOST_MOVES {
            return Err(NotOpened::TooMuchUsed);
        }
        for (bound, flow) in noted.into_iter().take_while(|(bound, _)| *bound < names) {
            self.note(flows, bound, flow);
        }
        Ok(())
    }

    /// The code goes on somewhere else, and what is read next isn't reached.
    pub(super) fn leave(&mut self, flows: &mut Flows, leap: Leap<&[u8]>) -> Result<(), NotOpened> {
        self.may_leave(flows, leap)?;
        self.is_reached = false;
        Ok(())
    }

    /// The same, but what is read next may be reached, as behind a `?`.
    pub(super) fn may_leave(
        &mut self,
        flows: &mut Flows,
        leap: Leap<&[u8]>,
    ) -> Result<(), NotOpened> {
        match self.target(leap).filter(|_| self.is_reached) {
            Some(to) => {
                // Behind the body of a loop there can be more that belongs to the round.
                let is_round = matches!(leap, Leap::Continue(_));
                let body = self.parts.get(to + 1).map(|part| part.around);
                match is_round && body == Some(Around::Body) {
                    true => self.leap(flows, to + 1, false, vec![]),
                    false => self.leap(flows, to, is_round, vec![]),
                }
            }
            None => Ok(()),
        }
    }

    /// The part that this leaves or, for `continue`, starts again. None if it is the Function.
    pub(super) fn target(&self, leap: Leap<&[u8]>) -> Option<usize> {
        let here = self.parts.last()?;
        let to = match leap {
            Leap::Return => return here.closure,
            Leap::Throw => None,
            Leap::Break(Some(label)) | Leap::Continue(Some(label)) => {
                self.labels.get(label)?.last().copied()
            }
            Leap::Break(None) => here.to_leave,
            Leap::Continue(None) => here.in_loop,
        };
        // No jump leaves a closure but `return`.
        to.filter(|to| Some(*to) > here.closure)
    }

    /// What a jump from here leaves. None if it goes nowhere, as a `break` without a loop.
    pub(super) fn leaves(&self, leap: Leap<&[u8]>) -> Option<Leaves> {
        let closure = self.parts.last().and_then(|here| here.closure);
        let caught = self.parts.last().and_then(|here| here.is_caught_by);
        let to = |leap| Some(self.parts[self.target(leap)?].around);
        match (leap, closure) {
            (Leap::Throw, _) if caught > closure => Some(Leaves::Catch),
            (Leap::Throw | Leap::Return, Some(_)) => Some(Leaves::Callback),
            (Leap::Throw | Leap::Return, None) => Some(Leaves::Call),
            (Leap::Continue(_), _) => match to(leap)? {
                Around::Loop => Some(Leaves::Round),
                _ => None,
            },
            (Leap::Break(_), _) => match to(leap)? {
                Around::Loop => Some(Leaves::Loop),
                Around::Switch => Some(Leaves::Switch),
                Around::Block(_) => Some(Leaves::Block),
                _ => None,
            },
        }
    }

    /// Where the value goes that a `break` gives this part.
    pub(super) fn given_to(&self, part: usize) -> Option<FlowAt> {
        match self.parts[part].around {
            Around::Block(flow) => flow,
            _ => None,
        }
    }

    /// Goes from here to that part around, and has these values besides what was changed on the way
    /// here. If a loop lies between, it waits there until it is known what its rounds end with.
    fn leap(
        &mut self,
        flows: &mut Flows,
        to: usize,
        is_round: bool,
        values: Vec<(Bound, Value)>,
    ) -> Result<(), NotOpened> {
        let in_loop = self.parts.last().and_then(|part| part.in_loop);
        let Some(first) = in_loop.filter(|first| *first > to) else {
            return self.arrive(flows, to, is_round, values);
        };
        let mut further = std::mem::take(&mut self.parts[first].further);
        let paths = further.entry((to, is_round)).or_default();
        let added = self.add(flows, paths, first, values);
        self.parts[first].further = further;
        added
    }

    /// Adds a path from here to the ends or the rounds of that part.
    fn arrive(
        &mut self,
        flows: &mut Flows,
        to: usize,
        is_round: bool,
        values: Vec<(Bound, Value)>,
    ) -> Result<(), NotOpened> {
        let of = |part: &mut Part<'t>| match is_round {
            true => std::mem::take(&mut part.rounds),
            false => std::mem::take(&mut part.ends),
        };
        let mut paths = of(&mut self.parts[to]);
        let added = self.add(flows, &mut paths, to, values);
        match is_round {
            true => self.parts[to].rounds = paths,
            false => self.parts[to].ends = paths,
        }
        added
    }

    /// Adds the path that leads from the start of that part to here, and has these values besides.
    fn add(
        &mut self,
        flows: &mut Flows,
        paths: &mut Paths,
        part: usize,
        values: Vec<(Bound, Value)>,
    ) -> Result<(), NotOpened> {
        let part = &self.parts[part];
        let changes = &self.changes[part.changes..];
        // The path itself counts too: one that hands nothing on may wait at each of many loops.
        self.moves += HANDED_ON * (1 + changes.len() + values.len());
        if self.moves > MOST_MOVES {
            return Err(NotOpened::TooMuchUsed);
        }
        let mut all: BTreeMap<Bound, Value> = values.into_iter().collect();
        for (bound, _) in changes {
            all.entry(*bound).or_insert(self.values[*bound]);
        }
        paths.count += 1;
        for (bound, value) in all.range(..part.names) {
            let new = || {
                (
                    0,
                    Value {
                        flow: flows.flow(),
                        ..*value
                    },
                )
            };
            let (count, joined) = paths.values.entry(*bound).or_insert_with(new);
            *count += 1;
            joined.since = joined.since.min(value.since);
            flows.add(joined.flow, Origin::Flow(value.flow));
        }
        Ok(())
    }

    /// What the names have behind these paths, if it can be another value than before the part.
    /// The start of a round is where each name has what it had before or at the end of a round, so
    /// a path on which it may still have that has all of those.
    fn joined(
        &mut self,
        flows: &mut Flows,
        paths: Paths,
        rounds: &Paths,
        began: usize,
    ) -> Result<Vec<(Bound, Value)>, NotOpened> {
        self.moves += HANDED_ON * (paths.values.len() + rounds.values.len());
        if self.moves > MOST_MOVES {
            return Err(NotOpened::TooMuchUsed);
        }
        let Paths { count, mut values } = paths;
        if count == 0 {
            return Ok(vec![]);
        }
        for bound in rounds.values.keys() {
            values.entry(*bound).or_insert_with(|| {
                let before = self.values[*bound];
                (
                    0,
                    Value {
                        flow: flows.flow(),
                        ..before
                    },
                )
            });
        }
        let joined = values.into_iter().map(|(bound, (on, mut value))| {
            if on < count {
                let before = self.values[bound];
                flows.add(value.flow, Origin::Flow(before.flow));
                value.since = value.since.min(before.since);
            }
            if let Some((_, round)) = rounds.values.get(&bound).filter(|_| value.since <= began) {
                flows.add(value.flow, Origin::Flow(round.flow));
            }
            (bound, value)
        });
        Ok(joined.collect())
    }
}
