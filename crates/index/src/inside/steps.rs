//! The rule for what counts as a step (D-119, D-131), but for chains.
//!
//! What is left to do is kept in a list, the next thing last, so nothing here calls itself.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use core_rules::inside::{Each, InputNumber, Inside, Leaves, NotOpened, Symbol};
use tree_sitter::Node;

use super::chain::{Chain, ChainCall};
use super::flow::{FlowAt, Flows, LaterAt, Origin};
use super::grammar::{
    Answer, BlockKind, ClosureNode, DecideKind, Form, Grammar, Guard, Leap, Link, LoopEnd, Pair,
    SideBySide, Statement, WayNode, parts,
};
use super::hand_over::Signature;
use super::names::{Around, Bound, Names};
use super::texts::Region;
use super::tokens::Tokens;

/// A list of steps, by its place in [`Rule::lists`].
pub(super) type List = usize;

/// A step, by its place in [`Rule::steps`].
pub(super) type StepAt = usize;

/// An entry of a list that a pattern takes apart, by its place in [`Rule::entries`].
type EntryAt = usize;

/// One of them, with what gets its value (D-197).
#[derive(Clone, Copy)]
struct Entry<'t> {
    pair: Pair<'t>,
    /// The step that gives its value, once it was read.
    step: Option<StepAt>,
    /// What it was read from.
    from: FlowAt,
}

/// What a value is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Purpose {
    /// It is a statement that ends in `;`.
    Statement,
    /// Nothing uses it, but it has no `;` of its own.
    Unused,
    /// It is bound, assigned, given back or all that a closure does.
    Value,
    /// It is thrown. All else is as for a value.
    Thrown,
    /// Anything else, such as what a call is given.
    Part,
}

impl Purpose {
    fn is_value(self) -> bool {
        matches!(self, Self::Value | Self::Thrown)
    }
}

/// Where in the Function something is read.
#[derive(Clone, Copy)]
pub(super) struct Context {
    pub(super) purpose: Purpose,
    /// The step that the runs of calls belong to: a diamond, a loop or an operator.
    pub(super) holder: Option<StepAt>,
    /// The call that a closure is given to.
    pub(super) taker: Option<Taker>,
    /// Where the steps go.
    pub(super) out: List,
    /// How deep these are, from 1.
    pub(super) level: usize,
    /// Where it is noted what is read here. None if nothing gets it.
    pub(super) flow: Option<FlowAt>,
    /// The step that this is read for and that stands behind the steps in it.
    pub(super) read_for: Option<LaterAt>,
}

/// A call that is given something.
#[derive(Clone, Copy)]
pub(super) struct Taker {
    /// Where the steps of its closures go.
    pub(super) steps: List,
    /// The step that it belongs to.
    pub(super) step: LaterAt,
}

impl Context {
    /// For a value that is read for itself: what is around it doesn't matter.
    pub(super) fn alone(self, purpose: Purpose) -> Self {
        Self {
            purpose,
            holder: None,
            taker: None,
            flow: None,
            ..self
        }
    }

    /// The same, with a place for what is read.
    pub(super) fn into(self, flow: FlowAt) -> Self {
        Self {
            flow: Some(flow),
            ..self
        }
    }

    /// For what lies one deeper, in another list.
    fn inside(self, purpose: Purpose, out: List) -> Self {
        Self {
            out,
            level: self.level + 1,
            ..self.alone(purpose)
        }
    }
}

/// What a step is called, before its text is known.
#[derive(Clone)]
pub(super) enum Name {
    /// This part of the File as written.
    Written(Range<usize>),
    /// The names of these of its calls.
    Calls(Vec<ChainCall>),
    Word(&'static str),
    /// All of these, with a comma between.
    List(Vec<Name>),
    /// A word before this part of the File.
    Before(&'static str, Range<usize>),
}

impl Answer<'_> {
    fn name(&self) -> Name {
        match self {
            Self::Word(word) => Name::Word(word),
            Self::Written(node) => Name::Written(node.byte_range()),
        }
    }
}

/// A step that is found.
pub(super) struct Found {
    pub(super) symbol: Symbol,
    pub(super) name: Name,
    /// The names that its value gets, the first one first.
    pub(super) bound_to: Vec<Range<usize>>,
    /// The part of the File that is its own text.
    pub(super) region: usize,
    pub(super) calls: Vec<ChainCall>,
    pub(super) ways: Vec<FoundWay>,
    pub(super) inside: List,
    /// What it uses.
    pub(super) uses: FlowAt,
    /// The same step, for what is read for it.
    pub(super) later: LaterAt,
}

pub(super) struct FoundWay {
    pub(super) answer: Name,
    pub(super) leaves: Option<Leaves>,
    pub(super) steps: List,
}

/// Something left to do.
pub(super) enum Task<'t> {
    /// Read a node. The second one is what is around it and counts as part of it.
    Read(Node<'t>, Node<'t>, Context),
    /// List the calls in something that doesn't run with the Function.
    ListCalls(Node<'t>),
    /// Go on with a chain.
    GoOn(Box<Chain<'t>>),
    /// Put a step at the end of a list. It is the value of what was read, and goes into this flow.
    Put(StepAt, List, Option<FlowAt>),
    /// What was read is a value that this step gives, if any.
    GivenBy(Option<StepAt>),
    /// A value was read. The indexes around it come next.
    Indexes(Node<'t>, Context),
    /// The last value gets this name.
    Bind(Node<'t>),
    /// This entry was read.
    EndEntry(EntryAt),
    /// A list was read that a pattern takes apart, or what it is in. From here on the names in the
    /// pattern lead to this if a step gives the whole, and otherwise each to its own entry.
    TakeApart {
        pattern: Node<'t>,
        entries: Range<EntryAt>,
        from: FlowAt,
    },
    /// A scope starts, and these patterns bind names in it that lead to this.
    OpenScope(Vec<Node<'t>>, FlowAt),
    /// The names in these patterns are known ahead in the innermost scope.
    KnowAhead(Vec<Node<'t>>),
    /// The names in the pattern lead to this from here on.
    Name(Node<'t>, FlowAt),
    CloseScope,
    /// From here on there is more than one path through the code.
    OpenPart(Around, Vec<Node<'t>>),
    /// One of these paths ends. The next one starts where it did.
    EndPath,
    /// The way of a `switch` ends and runs on into the next one.
    RunOn,
    /// What was read of the innermost `try` ends. Its `catch` is next.
    Catch,
    /// The same for its `finally`.
    Finally,
    /// These names may get a value behind the body of this loop, which is read next.
    MayHave(Vec<Node<'t>>, StepAt),
    /// The code may go on behind that part from here.
    MayEnd,
    /// The body of a loop ends, and starts again.
    EndRound,
    /// All these paths were read.
    ClosePart,
    /// The code goes on somewhere else.
    Leave(Leap<Node<'t>>),
    /// The same, behind a `?`.
    MayLeave,
    /// These names get what is in this flow.
    Give(Vec<Node<'t>>, FlowAt),
    /// The last value is that of an assignment.
    Assign {
        left: Node<'t>,
        name: Range<usize>,
        /// What is the own text of a step of its own.
        text: Range<usize>,
        binds: bool,
        /// What the right side was read from.
        from: FlowAt,
        /// What else the left side was read from, if it was read already.
        beside: Option<FlowAt>,
        /// If the left side takes a list apart.
        entries: Option<Range<EntryAt>>,
        context: Context,
    },
    /// The body of a closure was read, which is given to this step. The names in it go into this
    /// flow.
    CloseClosure(Option<FlowAt>, LaterAt),
    /// That closure was given to nothing.
    ClosureAlone {
        whole: Node<'t>,
        inside: List,
        /// What was read in it.
        from: FlowAt,
        /// The step that it is, if it is one.
        step: LaterAt,
        context: Context,
    },
}

/// Takes a Function apart.
pub(super) struct Rule<'t, G> {
    pub(super) grammar: &'t G,
    pub(super) tokens: &'t Tokens<'t>,
    pub(super) steps: Vec<Found>,
    pub(super) lists: Vec<Vec<StepAt>>,
    pub(super) regions: Vec<Region>,
    pub(super) left_out: Vec<ChainCall>,
    pub(super) tasks: Vec<Task<'t>>,
    /// The step that gave the value which was read last.
    pub(super) value: Option<StepAt>,
    pub(super) flows: Flows,
    pub(super) names: Names<'t>,
    /// The names that were read in each closure around what is being read.
    in_closures: Vec<FlowAt>,
    /// What a loop gives a name behind its body. The body is read before it is known whether that
    /// is the loop or a step of its own, so nothing is in it until then.
    given_behind: HashMap<(StepAt, Bound), FlowAt>,
    /// Where names start that are only written to.
    written_to: HashSet<usize>,
    /// What a name leads to that has no value yet, or none that is known.
    nothing: FlowAt,
    /// The entries of all lists that are taken apart, one list after the other.
    entries: Vec<Entry<'t>>,
    /// Those of each such list that is still to be read, by its node.
    lists_apart: HashMap<usize, Range<EntryAt>>,
}

/// What was found in a Function. Its first list has the steps of its first level, and its first
/// region is the whole body.
///
/// The calls in what doesn't run with the body, such as the default of a parameter, are listed.
/// The names in each of the patterns that it takes lead to what goes in there.
pub(super) fn steps<'t, G: Grammar>(
    grammar: &'t G,
    body: Node<'t>,
    of: &Signature<'t>,
    tokens: &'t Tokens<'t>,
) -> Result<Rule<'t, G>, NotOpened> {
    let mut flows = Flows::default();
    let nothing = flows.flow();
    let mut rule = Rule {
        grammar,
        tokens,
        steps: vec![],
        lists: vec![vec![]],
        regions: vec![],
        left_out: vec![],
        tasks: vec![],
        value: None,
        flows,
        names: Names::new(),
        in_closures: vec![],
        given_behind: HashMap::new(),
        written_to: HashSet::new(),
        nothing,
        entries: vec![],
        lists_apart: HashMap::new(),
    };
    for (number, (pattern, _)) in (1..).zip(&of.takes) {
        let input = InputNumber::new(number).map(Origin::Input);
        let input = input.map(|input| rule.flows.flow_of(input));
        input.into_iter().for_each(|it| rule.bind(*pattern, it));
    }
    rule.know_ahead(&of.names);
    rule.region(body.byte_range());
    for node in &of.apart {
        rule.region(node.byte_range());
        rule.apart(*node);
    }
    let context = Context {
        purpose: Purpose::Value,
        holder: None,
        taker: None,
        out: 0,
        level: 1,
        flow: None,
        read_for: None,
    };
    rule.tasks.push(Task::Read(body, body, context));
    while let Some(task) = rule.tasks.pop() {
        rule.run(task)?;
    }
    Ok(rule)
}

impl<'t, G: Grammar> Rule<'t, G> {
    fn run(&mut self, task: Task<'t>) -> Result<(), NotOpened> {
        match task {
            Task::Read(node, whole, context) => return self.read(node, whole, context),
            Task::ListCalls(node) => self.list_calls(node),
            Task::GoOn(chain) => return self.go_on(chain),
            Task::Put(step, list, flow) => {
                self.lists[list].push(step);
                self.value = Some(step);
                self.flow_into(flow, Origin::Step(step));
            }
            Task::GivenBy(step) => self.value = step,
            Task::Indexes(around, context) => {
                self.tasks.push(Task::GivenBy(self.value));
                self.indexes(around, context);
            }
            Task::Bind(pattern) => {
                if let Some(step) = self.value.take() {
                    self.steps[step].bound_to.push(pattern.byte_range());
                }
            }
            Task::EndEntry(entry) => self.entries[entry].step = self.value.take(),
            Task::TakeApart {
                pattern,
                entries,
                from,
            } => {
                if self.value.is_some() {
                    self.in_order([Task::Bind(pattern), Task::Name(pattern, from)]);
                    return Ok(());
                }
                for (target, from) in self.name_apart(entries) {
                    self.assign(self.grammar.assigned(target), from);
                }
            }
            Task::OpenScope(patterns, to) => {
                self.names.open_scope();
                patterns.into_iter().for_each(|it| self.bind(it, to));
            }
            Task::KnowAhead(patterns) => self.know_ahead(&patterns),
            Task::Name(pattern, to) if self.grammar.is_known_ahead() => {
                self.assign(self.grammar.names_in(pattern), to);
            }
            Task::Name(pattern, to) => self.bind(pattern, to),
            Task::CloseScope => self.names.close_scope(),
            Task::OpenPart(around, labels) => self.open_part(around, &labels),
            Task::Catch => return self.names.catch(&mut self.flows),
            Task::Finally => return self.names.finally(&mut self.flows),
            Task::RunOn => return self.names.run_on(&mut self.flows),
            Task::MayHave(names, step) => {
                for name in names {
                    let name = self.tokens.bytes(&name.byte_range());
                    if let Some(bound) = self.names.bound(name) {
                        let given = self.flows.flow();
                        self.names
                            .may_have(&mut self.flows, bound, Origin::Flow(given));
                        self.given_behind.insert((step, bound), given);
                    }
                }
            }
            Task::EndPath => return self.names.end(&mut self.flows),
            Task::MayEnd => return self.names.may_end(&mut self.flows),
            Task::EndRound => return self.names.end_round(&mut self.flows),
            Task::ClosePart => return self.names.close(&mut self.flows),
            Task::Leave(leap) => {
                let leap = self.leap(leap);
                return self.names.leave(&mut self.flows, leap);
            }
            Task::MayLeave => return self.names.may_leave(&mut self.flows, Leap::Return),
            Task::Give(names, to) => self.assign(names, to),
            Task::Assign {
                left,
                name,
                text,
                binds,
                from,
                beside,
                entries,
                context,
            } => {
                let mut names = self.grammar.assigned(left);
                let mut from = vec![from];
                if let Some(entries) = entries.filter(|_| self.value.is_none()) {
                    // The cube is only for the rest.
                    let rest = self.name_apart(entries);
                    if rest.is_empty() {
                        return Ok(());
                    }
                    let targets = rest.iter().map(|(target, _)| *target);
                    names = targets.flat_map(|it| self.grammar.assigned(it)).collect();
                    from = rest.into_iter().map(|(_, from)| from).collect();
                }
                let is_value = self.grammar.is_assignment_a_value();
                if !is_value {
                    self.tasks.push(Task::GivenBy(None));
                }
                let mut left_context = context.alone(Purpose::Part);
                let gives = match self.value.filter(|_| binds) {
                    Some(step) => {
                        self.steps[step].bound_to.push(left.byte_range());
                        if is_value {
                            self.flow_into(context.flow, Origin::Step(step));
                        }
                        step
                    }
                    None => {
                        let name = Name::Written(name);
                        let region = self.region(text);
                        let step = self.step(Symbol::Cube, name, region, context)?;
                        let uses = self.steps[step].uses;
                        for from in from {
                            self.flows.add(uses, Origin::Flow(from));
                        }
                        if let Some(beside) = beside {
                            self.flows.add(uses, Origin::Flow(beside));
                        }
                        left_context = left_context.into(uses);
                        let flow = context.flow.filter(|_| is_value);
                        self.tasks.push(Task::Put(step, context.out, flow));
                        step
                    }
                };
                let gives = self.flows.flow_of(Origin::Step(gives));
                self.tasks.push(Task::Give(names, gives));
                if !is_value {
                    self.tasks.push(Task::Read(left, left, left_context));
                }
            }
            Task::CloseClosure(flow, taker) => {
                self.names.end(&mut self.flows)?;
                // It may not be called at all.
                self.names.end(&mut self.flows)?;
                self.names.close(&mut self.flows)?;
                self.names.close_scope();
                if let Some(names) = self.in_closures.pop() {
                    self.flow_into(flow, Origin::InClosure(taker, names));
                    self.flow_into(self.in_closures.last().copied(), Origin::Flow(names));
                }
            }
            Task::ClosureAlone {
                whole,
                inside,
                from,
                step: later,
                context,
            } => {
                self.value = None;
                if self.lists[inside].is_empty() {
                    self.flow_into(context.flow, Origin::Flow(from));
                } else {
                    let region = self.region(whole.byte_range());
                    let name = Name::Word("closure");
                    let step = self.step(Symbol::Cube, name, region, context)?;
                    self.steps[step].inside = inside;
                    self.flows.add(self.steps[step].uses, Origin::Flow(from));
                    self.flows.is_step(later, step);
                    self.tasks.push(Task::Put(step, context.out, context.flow));
                }
            }
        }
        Ok(())
    }

    fn read(&mut self, node: Node<'t>, whole: Node<'t>, context: Context) -> Result<(), NotOpened> {
        let form = self.grammar.form(node);
        let is_around = whole != node;
        // The index is a part of these, so it comes before them. All else runs before it.
        let has_index = is_around
            && match form {
                Form::Closure { .. } => true,
                Form::Operator { .. } => context.purpose.is_value(),
                Form::Macro { .. } => context.purpose != Purpose::Part,
                _ => false,
            };
        if is_around && !has_index {
            self.tasks.push(Task::Indexes(whole, context));
        }
        match form {
            Form::Nothing => self.value = None,
            Form::Name => {
                self.value = None;
                self.name(node, context.flow);
            }
            Form::Apart => {
                self.value = None;
                self.apart(node);
            }
            Form::Parts => match self.lists_apart.remove(&node.id()) {
                Some(entries) => self.read_entries(entries, context),
                None => self.read_parts(parts(node), context, false),
            },
            Form::Try {
                body,
                catch,
                finally,
            } => {
                let context = Context {
                    purpose: Purpose::Part,
                    ..context
                };
                let read = |it| Task::Read(it, it, context);
                self.tasks.push(Task::GivenBy(None));
                self.tasks.push(Task::ClosePart);
                match finally {
                    Some(finally) => self.in_order([Task::Finally, read(finally)]),
                    None => self.tasks.push(Task::EndPath),
                }
                if let Some(catch) = catch {
                    self.in_order([Task::Catch, read(catch)]);
                }
                let around = Around::Try {
                    has_catch: catch.is_some(),
                };
                self.in_order([Task::OpenPart(around, vec![]), read(body)]);
            }
            Form::These(parts) => self.read_parts(parts, context, false),
            Form::Conditions => self.read_parts(parts(node), context, true),
            Form::Only(part) => self.tasks.push(Task::Read(part, part, context)),
            Form::Block {
                around,
                names,
                statements,
                end,
            } => self.block(around, &names, statements, end, context),
            Form::Bind {
                pattern,
                written_type,
                value,
                otherwise,
            } => {
                let from = self.flows.flow();
                let holder = context
                    .holder
                    .filter(|_| self.grammar.is_assignment_a_value());
                let gives = match holder {
                    Some(holder) => self.flows.flow_of(Origin::Held(holder, from)),
                    None => from,
                };
                let entries = value
                    .filter(|_| holder.is_none())
                    .and_then(|value| self.entries(pattern, value));
                self.tasks.push(Task::GivenBy(None));
                // A `let x;` that was known ahead says nothing new.
                if entries.is_none() && (value.is_some() || !self.grammar.is_known_ahead()) {
                    self.tasks.push(Task::Name(pattern, gives));
                }
                if let Some(way) = otherwise {
                    for body in &way.body {
                        self.region(body.byte_range());
                    }
                    let step =
                        self.decide(None, pattern, vec![way], DecideKind::Perhaps, context)?;
                    self.flows.add(self.steps[step].uses, Origin::Flow(from));
                }
                if let Some(value) = value {
                    let context = match holder {
                        Some(_) => {
                            self.flow_into(context.flow, Origin::Flow(from));
                            context
                        }
                        None => {
                            self.tasks.push(match entries {
                                Some(entries) => Task::TakeApart {
                                    pattern,
                                    entries,
                                    from,
                                },
                                None => Task::Bind(pattern),
                            });
                            context.alone(Purpose::Value)
                        }
                    };
                    self.tasks
                        .push(Task::Read(value, value, context.into(from)));
                }
                self.apart(pattern);
                written_type.into_iter().for_each(|it| self.apart(it));
            }
            Form::Let { pattern, value } => {
                let from = self.flows.flow();
                self.flow_into(context.flow, Origin::Flow(from));
                let part = Context {
                    purpose: Purpose::Part,
                    ..context.into(from)
                };
                self.tasks.push(Task::Name(pattern, from));
                self.tasks.push(Task::Read(value, value, part));
                self.apart(pattern);
            }
            Form::Assign {
                left,
                right,
                binds,
                when,
                ..
            } if context.holder.is_some() && self.grammar.is_assignment_a_value() => {
                self.assign_held(left, right, binds, when.is_some(), context);
            }
            Form::Sequence if context.holder.is_some() && self.grammar.is_assignment_a_value() => {
                self.read_parts(parts(node), context, false);
            }
            Form::Sequence => {
                let mut statements: Vec<_> =
                    parts(node).into_iter().map(Statement::ended).collect();
                let end = statements.pop().map(|last| last.node);
                self.block(None, &[], statements, end, context);
            }
            Form::Assign {
                left,
                name,
                right,
                binds,
                when,
            } => {
                let (mut held, mut context) = (context.alone(Purpose::Part), context);
                let mut text = node.byte_range();
                if let Some(answer) = when {
                    self.region(node.byte_range());
                    let way = WayNode::new(answer, None, None);
                    let step = self.decide(None, left, vec![way], DecideKind::Perhaps, context)?;
                    held = self.held_by(step, context);
                    text.start = left.end_byte();
                    context = context.inside(Purpose::Unused, self.steps[step].ways[0].steps);
                }
                let entries = right
                    .filter(|_| context.purpose == Purpose::Statement)
                    .and_then(|right| self.entries(left, right));
                let from = self.flows.flow();
                let is_value = self.grammar.is_assignment_a_value();
                let beside = when.is_none().then(|| self.flows.flow());
                if let Some(beside) = beside {
                    held = held.into(beside);
                    if binds {
                        let names = self.grammar.assigned(left);
                        self.only_write_to(&names);
                    }
                }
                if when.is_some() {
                    self.tasks.push(Task::ClosePart);
                    self.tasks.push(Task::EndPath);
                }
                self.tasks.push(Task::Assign {
                    left,
                    name,
                    text,
                    binds,
                    from,
                    beside,
                    entries,
                    context,
                });
                if let Some(right) = right {
                    let purpose = if binds { Purpose::Value } else { Purpose::Part };
                    let context = context.alone(purpose).into(from);
                    self.tasks.push(Task::Read(right, right, context));
                }
                if when.is_some() {
                    self.tasks.push(Task::MayEnd);
                    self.tasks.push(Task::OpenPart(Around::Ways, vec![]));
                }
                if is_value {
                    self.tasks.push(Task::Read(left, left, held));
                }
            }
            Form::Operator { may_stop, .. } if context.purpose.is_value() => {
                let region = self.region(whole.byte_range());
                let name = Name::Written(whole.byte_range());
                let step = self.step(Symbol::Cube, name, region, context)?;
                self.tasks.push(Task::Put(step, context.out, context.flow));
                if has_index {
                    self.indexes(whole, context.into(self.steps[step].uses));
                }
                self.read_parts(parts(node), self.held_by(step, context), may_stop);
            }
            Form::Operator {
                when: Some((asks, answer, right)),
                ..
            } if context.purpose == Purpose::Statement => {
                self.region(node.byte_range());
                let ways = vec![WayNode::new(answer, None, Some(right))];
                let step = self.decide(None, asks, ways, DecideKind::Perhaps, context)?;
                self.tasks
                    .push(Task::Read(asks, asks, self.held_by(step, context)));
            }
            Form::Operator { may_stop, .. } => self.read_parts(parts(node), context, may_stop),
            Form::Macro { name } => {
                self.value = None;
                if context.purpose != Purpose::Part {
                    let region = self.region(whole.byte_range());
                    let name = Name::Written(node.start_byte()..name);
                    let step = self.step(Symbol::Cube, name, region, context)?;
                    self.tasks.push(Task::Put(step, context.out, context.flow));
                    if has_index {
                        self.indexes(whole, context.into(self.steps[step].uses));
                    }
                }
            }
            Form::Closure(closure) => self.closure(whole, has_index, &closure, context),
            Form::GiveBack(value) => {
                self.tasks.push(Task::GivenBy(None));
                if let Some(value) = value {
                    let context = match context.holder {
                        Some(_) => context,
                        None => context.alone(Purpose::Value),
                    };
                    self.tasks.push(Task::Read(value, value, context));
                }
            }
            Form::Leave { leap, value } => {
                self.tasks.push(Task::Leave(leap));
                self.tasks.push(Task::GivenBy(None));
                if let Some(value) = value {
                    let context = match context.holder {
                        Some(_) => context,
                        None => context.alone(Purpose::Value),
                    };
                    let to = self.names.target(self.leap(leap));
                    let flow = to.and_then(|to| self.names.given_to(to));
                    let flow = flow.or(context.flow);
                    self.tasks
                        .push(Task::Read(value, value, Context { flow, ..context }));
                }
            }
            Form::Throw(value) => {
                let context = context.alone(Purpose::Thrown);
                self.tasks.push(Task::Leave(Leap::Throw));
                self.tasks.push(Task::Read(value, value, context));
            }
            Form::Decide {
                name,
                asks,
                also,
                apart,
                names,
                ways,
                kind,
            } => {
                self.region(node.byte_range());
                self.names.open_scope();
                self.tasks.push(Task::CloseScope);
                let step = self.decide(name, asks, ways, kind, context)?;
                let held = self.held_by(step, context);
                let from = self.flows.flow();
                self.flow_into(held.flow, Origin::Flow(from));
                let guards = also.into_iter().flat_map(|Guard { pattern, condition }| {
                    // It may not run.
                    [
                        Task::OpenPart(Around::Ways, vec![]),
                        Task::MayEnd,
                        Task::OpenScope(pattern.into_iter().collect(), from),
                        Task::Read(condition, condition, held),
                        Task::CloseScope,
                        Task::EndPath,
                        Task::ClosePart,
                    ]
                });
                let asks = Task::Read(asks, asks, held.into(from));
                // A `let` in what it asks binds names for the rest of that, and those of a `switch`
                // mean nothing there yet.
                let start = [
                    Task::OpenScope(vec![], from),
                    asks,
                    Task::CloseScope,
                    Task::KnowAhead(names),
                ];
                self.in_order(start.into_iter().chain(guards));
                apart.into_iter().for_each(|it| self.apart(it));
            }
            Form::Loop {
                name,
                start,
                header,
                goes_through,
                names,
                first,
                held,
                apart,
                patterns,
                assigns,
                body,
                behind,
                assigns_behind,
                labels,
                ends,
            } => {
                self.region(node.byte_range());
                let region = self.region(header);
                let name = match start {
                    Some(start) => Name::Before(start, name),
                    None => Name::Written(name),
                };
                let symbol = Symbol::Hexagon(Each::Loop);
                let step = self.step(symbol, name, region, context)?;
                let inside = self.steps[step].inside;
                self.tasks.push(Task::Put(step, context.out, context.flow));
                let itself = self.flows.flow_of(Origin::Step(step));
                self.tasks.push(Task::CloseScope);
                self.tasks.push(Task::ClosePart);
                self.tasks.push(Task::EndRound);
                if ends == LoopEnd::BehindBody {
                    self.tasks.push(Task::MayEnd);
                }
                let in_header = self.held_by(step, context);
                let has_more = !behind.is_empty();
                self.in_order(behind.into_iter().map(|it| Task::Read(it, it, in_header)));
                if has_more {
                    self.tasks.push(Task::ClosePart);
                    self.tasks.push(Task::EndPath);
                }
                if let Some(body) = body {
                    let context = context.inside(Purpose::Unused, inside);
                    self.tasks.push(Task::CloseScope);
                    self.tasks.push(Task::Read(body, body, context));
                    self.tasks.push(Task::OpenScope(patterns, itself));
                }
                if has_more {
                    self.tasks.push(Task::OpenPart(Around::Body, vec![]));
                }
                if let Some(assigns) = assigns {
                    let names = self.grammar.assigned(assigns);
                    self.tasks.push(Task::Give(names, itself));
                }
                if ends == LoopEnd::BeforeBody {
                    self.tasks.push(Task::MayEnd);
                }
                self.tasks.push(Task::CloseScope);
                self.in_order(held.into_iter().map(|it| Task::Read(it, it, in_header)));
                self.tasks.push(Task::OpenScope(vec![], itself));
                let names_behind = assigns_behind.into_iter();
                let names_behind = names_behind.flat_map(|it| self.grammar.assigned(it));
                self.tasks.push(Task::MayHave(names_behind.collect(), step));
                self.tasks.push(Task::OpenPart(Around::Loop, labels));
                self.in_order(first.into_iter().map(|it| Task::Read(it, it, in_header)));
                self.tasks.push(Task::KnowAhead(names));
                self.tasks.push(Task::OpenScope(vec![], itself));
                if let Some(value) = goes_through {
                    let context = Context {
                        holder: None,
                        ..in_header
                    };
                    self.tasks.push(Task::Read(value, value, context));
                }
                apart.into_iter().for_each(|it| self.apart(it));
            }
            Form::Chain => self.chain(node, context),
        }
        Ok(())
    }

    /// For what belongs to this step, such as its condition.
    fn held_by(&self, step: StepAt, context: Context) -> Context {
        let Found { uses, later, .. } = self.steps[step];
        Context {
            holder: Some(step),
            read_for: Some(later),
            ..context.alone(Purpose::Part).into(uses)
        }
    }

    /// Notes what was read, if anything gets it.
    pub(super) fn flow_into(&mut self, flow: Option<FlowAt>, origin: Origin) {
        if let Some(flow) = flow {
            self.flows.add(flow, origin);
        }
    }

    /// A name is read. If it is bound, it is noted what it leads to, also for the closure around it.
    pub(super) fn name(&mut self, name: Node, flow: Option<FlowAt>) {
        if self.written_to.contains(&name.start_byte()) {
            return;
        }
        if let Some(from) = self.names.get(self.tokens.bytes(&name.byte_range())) {
            self.flow_into(flow, Origin::Flow(from));
            self.flow_into(self.in_closures.last().copied(), Origin::Flow(from));
        }
    }

    /// From here on the names in the pattern lead to this.
    fn bind(&mut self, pattern: Node, to: FlowAt) {
        for name in self.grammar.names_in(pattern) {
            let name = self.tokens.bytes(&name.byte_range());
            if self.grammar.is_bound_by_pattern(name) {
                self.names.bind(name, to);
            }
        }
    }

    /// The names in these patterns lead to nothing until they get a value.
    fn know_ahead(&mut self, patterns: &[Node]) {
        for pattern in patterns {
            for name in self.grammar.names_in(*pattern) {
                let name = self.tokens.bytes(&name.byte_range());
                self.names.bind_ahead(name, self.nothing);
            }
        }
    }

    /// These names lead to this from here on, if they are bound.
    fn assign(&mut self, names: Vec<Node>, to: FlowAt) {
        for name in names {
            let name = self.tokens.bytes(&name.byte_range());
            self.names.assign(&mut self.flows, name, to);
        }
    }

    fn only_write_to(&mut self, names: &[Node]) {
        let names = names.iter().map(|it| it.start_byte());
        self.written_to.extend(names);
    }

    /// An assignment that is a part of a step, such as its condition. Behind that part the names
    /// lead to the step (D-178, 4).
    fn assign_held(
        &mut self,
        left: Node<'t>,
        right: Option<Node<'t>>,
        binds: bool,
        may_stop: bool,
        context: Context,
    ) {
        let names = self.grammar.assigned(left);
        let from = self.flows.flow();
        self.flow_into(context.flow, Origin::Flow(from));
        let of_left = match binds {
            true => context,
            false => context.into(from),
        };
        if binds && !may_stop {
            self.only_write_to(&names);
        }
        let gives = match context.holder {
            Some(holder) => {
                self.given_by_loop(&names, holder);
                self.flows.flow_of(Origin::Held(holder, from))
            }
            None => from,
        };
        self.tasks.push(Task::GivenBy(None));
        if may_stop {
            self.tasks.push(Task::ClosePart);
            self.tasks.push(Task::EndPath);
        }
        self.tasks.push(Task::Give(names, gives));
        if let Some(right) = right {
            self.tasks
                .push(Task::Read(right, right, context.into(from)));
        }
        if may_stop {
            self.tasks.push(Task::MayEnd);
            self.tasks.push(Task::OpenPart(Around::Ways, vec![]));
        }
        self.tasks.push(Task::Read(left, left, of_left));
    }

    /// If this step is a loop that gives these names a value behind its body, they lead to it in the
    /// body too.
    fn given_by_loop(&mut self, names: &[Node<'t>], step: StepAt) {
        if !self.names.is_reached {
            return;
        }
        for name in names {
            let bound = self.names.bound(self.tokens.bytes(&name.byte_range()));
            let given = bound.and_then(|bound| self.given_behind.get(&(step, bound)));
            self.flow_into(given.copied(), Origin::Step(step));
        }
    }

    /// Reads the parts of something one after the other.
    /// Each but the first may not run if it `may_stop`.
    fn read_parts(&mut self, parts: Vec<Node<'t>>, context: Context, may_stop: bool) {
        self.tasks.push(Task::GivenBy(None));
        let context = Context {
            purpose: Purpose::Part,
            ..context
        };
        let opened = parts.len().saturating_sub(1) * usize::from(may_stop);
        for _ in 0..opened {
            self.tasks.push(Task::ClosePart);
            self.tasks.push(Task::EndPath);
        }
        let read = parts.into_iter().enumerate().flat_map(|(place, part)| {
            let may_stop = (may_stop && place > 0)
                .then_some([Task::OpenPart(Around::Ways, vec![]), Task::MayEnd]);
            let read = Task::Read(part, part, context);
            may_stop.into_iter().flatten().chain([read])
        });
        self.in_order(read);
    }

    /// The entries of the list that this pattern takes apart, if it takes one apart whose entries
    /// run side by side. They are read once it comes to that list.
    fn entries(&mut self, pattern: Node<'t>, value: Node<'t>) -> Option<Range<EntryAt>> {
        let SideBySide { by, list, pairs } = self.grammar.side_by_side(pattern, value)?;
        let by = self.tokens.bytes(&by.byte_range());
        if self.names.bound(by).is_some() {
            return None;
        }
        let start = self.entries.len();
        for pair in pairs {
            let from = self.flows.flow();
            let step = None;
            self.entries.push(Entry { pair, step, from });
        }
        let entries = start..self.entries.len();
        self.lists_apart.insert(list.id(), entries.clone());
        Some(entries)
    }

    /// Reads a list that is taken apart. Each entry is noted for itself, and all of them for what
    /// the list is given to.
    fn read_entries(&mut self, entries: Range<EntryAt>, context: Context) {
        self.tasks.push(Task::GivenBy(None));
        let mut tasks = vec![];
        for at in entries {
            let Entry { pair, from, .. } = self.entries[at];
            self.flow_into(context.flow, Origin::Flow(from));
            if let Some(entry) = pair.entry {
                let context = Context {
                    purpose: Purpose::Part,
                    ..context.into(from)
                };
                tasks.extend([Task::Read(entry, entry, context), Task::EndEntry(at)]);
            }
        }
        self.in_order(tasks);
    }

    /// Each step that gives the value of an entry is bound to what gets it, and the names there lead
    /// to it from here on. What gets the value of any other entry comes back, with what that was
    /// read from.
    fn name_apart(&mut self, entries: Range<EntryAt>) -> Vec<(Node<'t>, FlowAt)> {
        let mut rest = vec![];
        for at in entries {
            let Entry { pair, step, from } = self.entries[at];
            match (pair.target, step) {
                (Some(target), Some(step)) => {
                    self.steps[step].bound_to.push(target.byte_range());
                    self.assign(self.grammar.assigned(target), from);
                }
                (Some(target), None) => rest.push((target, from)),
                (None, _) => {}
            }
        }
        rest
    }

    /// These come next, the first one first.
    pub(super) fn in_order(&mut self, tasks: impl IntoIterator<Item = Task<'t>>) {
        let start = self.tasks.len();
        self.tasks.extend(tasks);
        self.tasks[start..].reverse();
    }

    /// What a `break` or a `return` leads to, by the text of its label.
    fn leap(&self, leap: Leap<Node>) -> Leap<&'t [u8]> {
        let text = |label: Node| self.tokens.bytes(&label.byte_range());
        match leap {
            Leap::Break(label) => Leap::Break(label.map(text)),
            Leap::Continue(label) => Leap::Continue(label.map(text)),
            Leap::Return => Leap::Return,
            Leap::Throw => Leap::Throw,
        }
    }

    fn open_part(&mut self, around: Around, labels: &[Node]) {
        let labels = labels.iter().map(|it| self.tokens.bytes(&it.byte_range()));
        self.names.open(around, labels.collect());
    }

    fn block(
        &mut self,
        around: Option<BlockKind<'t>>,
        names: &[Node<'t>],
        statements: Vec<Statement<'t>>,
        end: Option<Node<'t>>,
        context: Context,
    ) {
        if let Some(around) = around {
            match around {
                BlockKind::Labelled(labels) => {
                    self.open_part(Around::Block(context.flow), &labels);
                }
                BlockKind::LikeAClosure => self.open_part(Around::Closure, &[]),
            }
            self.tasks.push(Task::ClosePart);
            self.tasks.push(Task::EndPath);
        }
        self.names.open_scope();
        self.know_ahead(names);
        self.tasks.push(Task::CloseScope);
        self.tasks.push(match end {
            Some(end) => Task::Read(end, end, context),
            None => Task::GivenBy(None),
        });
        self.in_order(statements.into_iter().map(|statement| {
            let purpose = match statement.is_ended {
                true => Purpose::Statement,
                false => Purpose::Unused,
            };
            Task::Read(statement.node, statement.node, context.alone(purpose))
        }));
    }

    /// A diamond with its ways. What it asks comes before it and is not read here.
    fn decide(
        &mut self,
        name: Option<&'static str>,
        asks: Node<'t>,
        ways: Vec<WayNode<'t>>,
        kind: DecideKind,
        context: Context,
    ) -> Result<StepAt, NotOpened> {
        let region = self.region(asks.byte_range());
        let name = name.map_or(Name::Written(asks.byte_range()), Name::Word);
        let step = self.step(Symbol::Diamond, name, region, context)?;
        self.tasks.push(Task::Put(step, context.out, context.flow));
        let itself = self.flows.flow_of(Origin::Step(step));
        let purpose = match context.purpose {
            Purpose::Statement if !self.grammar.is_way_ended() => Purpose::Unused,
            purpose => purpose,
        };
        self.tasks.push(Task::ClosePart);
        if matches!(
            kind,
            DecideKind::Perhaps | DecideKind::Switch { has_default: false }
        ) {
            self.tasks.push(Task::EndPath);
        }
        let runs_on = matches!(kind, DecideKind::Switch { .. });
        let last = ways.len().saturating_sub(1);
        let mut tasks = vec![];
        for (place, way) in ways.into_iter().enumerate() {
            let steps = self.list();
            let leaves = way.leaves.map(|leap| self.leap(leap));
            let leaves = leaves.and_then(|leap| self.names.leaves(leap));
            self.steps[step].ways.push(FoundWay {
                answer: match &way.answers[..] {
                    [answer] => answer.name(),
                    answers => Name::List(answers.iter().map(Answer::name).collect()),
                },
                leaves,
                steps,
            });
            let context = context.inside(purpose, steps);
            tasks.push(Task::OpenScope(way.patterns, itself));
            tasks.push(Task::KnowAhead(way.names));
            let body = way.body.into_iter();
            tasks.extend(body.map(|it| Task::Read(it, it, context)));
            tasks.push(Task::CloseScope);
            tasks.push(match runs_on && place < last {
                true => Task::RunOn,
                false => Task::EndPath,
            });
        }
        self.in_order(tasks);
        let around = match runs_on {
            true => Around::Switch,
            false => Around::Ways,
        };
        self.tasks.push(Task::OpenPart(around, vec![]));
        Ok(step)
    }

    fn closure(
        &mut self,
        whole: Node<'t>,
        has_index: bool,
        closure: &ClosureNode<'t>,
        context: Context,
    ) {
        closure.apart.iter().for_each(|it| self.apart(*it));
        let (taker, flow) = match context.taker {
            Some(taker) => {
                self.tasks.push(Task::GivenBy(None));
                (taker, context.flow)
            }
            None => {
                let taker = Taker {
                    steps: self.list(),
                    step: self.flows.later(None, context.read_for),
                };
                let from = self.flows.flow();
                self.tasks.push(Task::ClosureAlone {
                    whole,
                    inside: taker.steps,
                    from,
                    step: taker.step,
                    context,
                });
                (taker, Some(from))
            }
        };
        if has_index {
            self.indexes(whole, Context { flow, ..context });
        }
        if let Some(body) = closure.body {
            let context = Context {
                read_for: self.flows.around(taker.step),
                ..context.inside(Purpose::Value, taker.steps)
            };
            self.tasks.push(Task::CloseClosure(flow, taker.step));
            self.tasks.push(Task::Read(body, body, context));
            let itself = self.flows.flow_of(Origin::Later(taker.step));
            self.names.open_scope();
            if let Some(word) = closure.own_word {
                self.names.bind(word, self.nothing);
            }
            closure.takes.iter().for_each(|it| self.bind(*it, itself));
            self.know_ahead(&closure.names);
            let read = self.flows.flow();
            self.in_closures.push(read);
            self.names.open(Around::Closure, vec![]);
        }
    }

    /// The calls in this are listed. It has none if nothing is in it.
    pub(super) fn apart(&mut self, node: Node<'t>) {
        if node.child_count() > 0 {
            self.tasks.push(Task::ListCalls(node));
        }
    }

    fn list_calls(&mut self, top: Node<'t>) {
        let mut cursor = top.walk();
        loop {
            let node = cursor.node();
            let mut is_entered = !matches!(self.grammar.form(node), Form::Nothing);
            match self.grammar.link(node).filter(|_| is_entered) {
                Some(Link::Call(call)) => {
                    self.left_out.push(ChainCall::of(&call, node.start_byte()));
                }
                // What is around a value may be a Type that looks like a value (D-151).
                Some(Link::Around { on, written_type }) => {
                    is_entered = false;
                    self.apart(on);
                    written_type.into_iter().for_each(|it| self.apart(it));
                }
                _ => {}
            }
            if is_entered && cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return;
                }
            }
        }
    }

    pub(super) fn list(&mut self) -> List {
        self.lists.push(vec![]);
        self.lists.len() - 1
    }

    pub(super) fn region(&mut self, bytes: Range<usize>) -> usize {
        self.regions.push(Region {
            bytes,
            is_cut: false,
        });
        self.regions.len() - 1
    }

    /// A new step, unless it is one too many or too deep.
    pub(super) fn step(
        &mut self,
        symbol: Symbol,
        name: Name,
        region: usize,
        context: Context,
    ) -> Result<StepAt, NotOpened> {
        if self.steps.len() == Inside::MOST_STEPS {
            return Err(NotOpened::TooManySteps);
        }
        if context.level > Inside::DEEPEST {
            return Err(NotOpened::TooDeep);
        }
        let inside = self.list();
        let uses = self.flows.flow();
        let later = self.flows.later(Some(self.steps.len()), context.read_for);
        self.steps.push(Found {
            symbol,
            name,
            bound_to: vec![],
            region,
            calls: vec![],
            ways: vec![],
            inside,
            uses,
            later,
        });
        Ok(self.steps.len() - 1)
    }
}
