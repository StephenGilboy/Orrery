//! Chains: a value and all that is called on it (D-119, D-131).

use std::mem::{replace, take};
use std::ops::Range;

use core_rules::inside::{Each, NotOpened, Symbol};
use tree_sitter::Node;

use super::called::By;
use super::flow::{FlowAt, LaterAt, Origin};
use super::grammar::{CallNode, Callee, Grammar, Leap, Link, ListCall, OnAValue};
use super::steps::{Context, FoundWay, List, Name, Purpose, Rule, StepAt, Taker, Task};

/// A call that was found, before its texts are known.
#[derive(Clone)]
pub(super) struct ChainCall {
    pub(super) name: CallName,
    pub(super) by: By,
    /// The row and the bytes before it, where its name starts.
    pub(super) place: (usize, usize),
    /// Where its chain starts in the File.
    pub(super) chain: usize,
    /// Where it ends.
    pub(super) end: usize,
}

/// What a call is called.
#[derive(Clone)]
pub(super) enum CallName {
    /// The name or the path at this part of the File.
    Path(Range<usize>),
    /// What stands there, if there is no call and no closure in it.
    Unnamed(Range<usize>),
}

impl ChainCall {
    pub(super) fn of<G: Grammar>(grammar: &G, call: &CallNode, chain: usize) -> Self {
        let (name, at) = match call.callee {
            Callee::Free(path) => (CallName::Path(path.byte_range()), path),
            Callee::Made { word, what } => {
                (CallName::Path(word.start_byte()..what.end_byte()), word)
            }
            Callee::OnValue { name, .. } => (CallName::Path(name.byte_range()), name),
            Callee::Unnamed(called) => (CallName::Unnamed(called.byte_range()), call.opening),
        };
        let at = at.start_position();
        Self {
            name,
            by: grammar.by(&call.callee),
            place: (at.row, at.column),
            chain,
            end: call.node.end_byte(),
        }
    }
}

/// What a call is by its name and by how much it is given.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    List(ListCall),
    /// It only wraps, unless a closure with a step is given to it.
    Wrapper,
    /// The same, but in a chain that ends in `?` not even then.
    OkOr,
    /// Nothing is given to it.
    Reading,
    Working,
}

/// A part of a chain, from its start on.
struct Piece<'t> {
    node: PieceNode<'t>,
    /// Whether what it is given is read for the condition that the chain is in.
    is_held: bool,
    /// Whether it is an index with a list call as the next call.
    is_of_next: bool,
}

enum PieceNode<'t> {
    Call {
        call: CallNode<'t>,
        sort: Sort,
        /// Where it stands, with the `?` and `await` directly around it.
        bytes: Range<usize>,
    },
    Index(Node<'t>),
}

impl Piece<'_> {
    fn sort(&self) -> Option<Sort> {
        match self.node {
            PieceNode::Call { sort, .. } => Some(sort),
            PieceNode::Index(_) => None,
        }
    }

    fn is_list(&self) -> bool {
        matches!(self.sort(), Some(Sort::List(_)))
    }
}

/// A chain as the grammar has it, from its end to its start.
struct Links<'t> {
    calls: Vec<Linked<'t>>,
    /// What it starts with, if that isn't a free call.
    root: Option<Node<'t>>,
    /// The Types in it.
    apart: Vec<Node<'t>>,
    is_awaited: bool,
    /// The last `?`, and what it stands behind, if no call comes after it.
    tried: Option<(Node<'t>, Node<'t>)>,
    may_leave: bool,
}

enum Linked<'t> {
    Call(CallNode<'t>, Range<usize>),
    Index(Node<'t>),
}

impl<'t> Links<'t> {
    fn of<G: Grammar>(grammar: &G, node: Node<'t>) -> Self {
        let mut links = Self {
            calls: vec![],
            root: None,
            apart: vec![],
            is_awaited: false,
            tried: None,
            may_leave: false,
        };
        let mut has_call = false;
        // From where to where the `?` and `await` around the next call stand.
        let mut around: Option<Range<usize>> = None;
        let mut next = Some(node);
        while let Some(node) = next {
            let here = node.byte_range();
            next = match grammar.link(node) {
                None => {
                    links.root = Some(node);
                    None
                }
                Some(Link::Call(call)) => {
                    has_call = true;
                    links.apart.extend(call.type_arguments);
                    let on = match call.callee {
                        Callee::Free(path) => {
                            links.apart.push(path);
                            None
                        }
                        Callee::Made { what, .. } => {
                            links.apart.push(what);
                            None
                        }
                        Callee::OnValue { on, .. } => Some(on),
                        Callee::Unnamed(called) => Some(called),
                    };
                    links
                        .calls
                        .push(Linked::Call(call, around.take().unwrap_or(here)));
                    on
                }
                Some(Link::Try { on }) => {
                    links.may_leave = true;
                    if !has_call && links.tried.is_none() {
                        links.tried = Some((node, on));
                    }
                    around.get_or_insert(here);
                    Some(on)
                }
                Some(Link::Await { on }) => {
                    links.is_awaited = true;
                    around.get_or_insert(here);
                    Some(on)
                }
                Some(Link::Index { on, index }) => {
                    links.calls.push(Linked::Index(index));
                    around = None;
                    Some(on)
                }
                Some(Link::Around { on, written_type }) => {
                    links.apart.extend(written_type);
                    around = None;
                    Some(on)
                }
            };
        }
        links
    }

    fn calls(&self) -> impl DoubleEndedIterator<Item = &CallNode<'t>> {
        self.calls.iter().filter_map(|linked| match linked {
            Linked::Call(call, _) => Some(call),
            Linked::Index(_) => None,
        })
    }
}

/// The calls between two list calls, or before the first or behind the last one.
struct Run {
    calls: Vec<ChainCall>,
    /// Those of them that work.
    working: Vec<ChainCall>,
    /// The steps of the closures given to them.
    closures: Vec<StepAt>,
    /// Where the last of them stands, with the `?` and `.await` around it.
    bytes: Range<usize>,
    /// The step that it is or belongs to.
    step: LaterAt,
}

impl Run {
    fn new(step: LaterAt) -> Self {
        Self {
            calls: vec![],
            working: vec![],
            closures: vec![],
            bytes: 0..0,
            step,
        }
    }
}

/// The call that is being read.
struct Given {
    call: ChainCall,
    sort: Sort,
    bytes: Range<usize>,
    /// Where the steps of its closures are.
    closures: List,
}

/// A chain that is being read.
pub(super) struct Chain<'t> {
    context: Context,
    whole: Range<usize>,
    /// What is left of it, the next one last.
    pieces: Vec<Piece<'t>>,
    given: Option<Given>,
    run: Run,
    last_list: Option<StepAt>,
    /// What was read since the last step of the chain, or since its start.
    from: FlowAt,
    /// That step.
    before: Option<StepAt>,
    /// Whether the last list call is put in its list only after what is behind it was read, since
    /// that belongs to it.
    waits: bool,
    tried: Option<(Range<usize>, Range<usize>)>,
    has_ok_or: bool,
    /// Whether it is a step though none of its calls works.
    counts_anyway: bool,
    /// Where the last part of it ended that belongs to the condition around it.
    cut: Option<usize>,
}

impl<'t, G: Grammar> Rule<'t, G> {
    /// Starts to read a chain, or a value with something around it.
    pub(super) fn chain(&mut self, node: Node<'t>, context: Context) {
        let links = Links::of(self.grammar, node);
        links.apart.iter().for_each(|it| self.apart(*it));
        let root = links.root;
        if links.may_leave {
            self.tasks.push(Task::MayLeave);
        }
        if links.calls().next().is_none() {
            // What stands around a value changes nothing.
            match root {
                Some(root) if root != node => self.tasks.push(Task::Read(root, node, context)),
                _ => self.value = None,
            }
            return;
        }
        let first = links.calls().next_back();
        let is_on_self = first.is_some_and(
            |first| matches!(first.callee, Callee::OnValue { on, .. } if self.grammar.is_self(on)),
        );
        let called = first.and_then(|first| match first.callee {
            Callee::Free(called) | Callee::Made { what: called, .. } => Some(called),
            _ => None,
        });
        let called = called.map_or(vec![], |it| self.grammar.names_called(it));
        let is_awaited = links.is_awaited;
        let tried = links.tried;
        let pieces = self.pieces(links, context.purpose);
        let has_list = pieces.iter().any(Piece::is_list);
        let sorts = |sort| pieces.iter().any(|piece| piece.sort() == Some(sort));
        let has_ok_or = sorts(Sort::OkOr);
        let first = pieces.iter().rev().find(|piece| piece.sort().is_some());
        let starts_wrapped = first.is_some_and(|first| match &first.node {
            PieceNode::Call { call, sort, .. } => call.callee.is_free() && *sort == Sort::Wrapper,
            PieceNode::Index(_) => false,
        });
        let decides = has_ok_or && tried.is_some() && !has_list && !sorts(Sort::Working);
        let from = self.flows.flow();
        for name in called {
            self.name(name, Some(from));
        }
        let run = Run::new(self.flows.later(None, context.read_for));
        let mut chain = Chain {
            context,
            whole: node.byte_range(),
            pieces,
            given: None,
            run,
            last_list: None,
            from,
            before: None,
            waits: false,
            tried: tried.map(|(node, on)| (node.byte_range(), on.byte_range())),
            has_ok_or,
            counts_anyway: !starts_wrapped
                && (is_awaited || is_on_self || context.purpose == Purpose::Statement),
            cut: None,
        };
        chain.hold(has_list, decides);
        let is_held = chain.pieces.last().is_some_and(|first| first.is_held);
        let part = chain.part(is_held, None);
        self.tasks.push(Task::GoOn(Box::new(chain)));
        if let Some(root) = root {
            self.tasks.push(Task::Read(root, root, part));
        }
    }

    /// What stands in the brackets of the indexes around a value is read, the first one first.
    pub(super) fn indexes(&mut self, around: Node<'t>, context: Context) {
        let part = Context {
            purpose: Purpose::Part,
            taker: None,
            ..context
        };
        let links = Links::of(self.grammar, around);
        let indexes = links.calls.iter().rev().filter_map(|linked| match linked {
            Linked::Index(index) => Some(Task::Read(*index, *index, part)),
            Linked::Call(..) => None,
        });
        self.in_order(indexes);
    }

    fn pieces(&self, links: Links<'t>, purpose: Purpose) -> Vec<Piece<'t>> {
        let name = |call: &CallNode| match call.callee {
            Callee::Free(path) => Some(self.tokens.path(&path.byte_range())),
            Callee::Made { .. } => None,
            Callee::OnValue { name, .. } => Some(self.tokens.name(&name.byte_range())),
            Callee::Unnamed(_) => None,
        };
        let is_over_many = links.root.is_some_and(|root| self.grammar.is_range(root))
            || links.calls().any(|call| match (call.callee, name(call)) {
                (Callee::Free(_), Some(path)) => self.grammar.gives_many(path.as_str()),
                (Callee::OnValue { .. }, Some(name)) => self.grammar.is_over_many(name.as_str()),
                _ => false,
            });
        let sort = |call: &CallNode| match (call.callee, name(call)) {
            (Callee::Free(_), Some(path)) if self.grammar.is_wrapper(path.as_str()) => {
                Sort::Wrapper
            }
            (Callee::Made { .. }, _) if purpose == Purpose::Thrown => Sort::Wrapper,
            (Callee::OnValue { .. }, Some(name)) => match self.grammar.on_a_value(name.as_str()) {
                OnAValue::ListAlways(kind) => Sort::List(kind),
                OnAValue::List(kind) if is_over_many => Sort::List(kind),
                OnAValue::Wrapper => Sort::Wrapper,
                OnAValue::OkOr => Sort::OkOr,
                _ if call.given == 0 => Sort::Reading,
                _ => Sort::Working,
            },
            _ => Sort::Working,
        };
        let pieces = links.calls.into_iter().map(|linked| Piece {
            node: match linked {
                Linked::Call(call, bytes) => PieceNode::Call {
                    sort: sort(&call),
                    call,
                    bytes,
                },
                Linked::Index(index) => PieceNode::Index(index),
            },
            is_held: false,
            is_of_next: false,
        });
        pieces.collect()
    }

    /// Goes on with a chain until something has to be read first.
    pub(super) fn go_on(&mut self, mut chain: Box<Chain<'t>>) -> Result<(), NotOpened> {
        if let Some(given) = chain.given.take() {
            self.settle(&mut chain, given)?;
        }
        let Some(piece) = chain.pieces.pop() else {
            return self.finish(*chain);
        };
        match piece.node {
            PieceNode::Index(index) => {
                if piece.is_of_next {
                    self.cut(&mut chain)?;
                }
                let part = chain.part(piece.is_held, None);
                self.tasks.push(Task::GoOn(chain));
                self.tasks.push(Task::Read(index, index, part));
            }
            PieceNode::Call { call, sort, bytes } => {
                if matches!(sort, Sort::List(_)) {
                    self.cut(&mut chain)?;
                }
                let closures = self.list();
                chain.given = Some(Given {
                    call: ChainCall::of(self.grammar, &call, chain.whole.start),
                    sort,
                    bytes,
                    closures,
                });
                let taker = Taker {
                    steps: closures,
                    step: chain.run.step,
                };
                let part = chain.part(piece.is_held, Some(taker));
                self.tasks.push(Task::GoOn(chain));
                let arguments = call.arguments.into_iter();
                self.in_order(arguments.map(|it| Task::Read(it, it, part)));
            }
        }
        Ok(())
    }

    /// What a call is given has been read, so it is known what the call is.
    fn settle(&mut self, chain: &mut Chain<'t>, given: Given) -> Result<(), NotOpened> {
        let closures = take(&mut self.lists[given.closures]);
        let Sort::List(kind) = given.sort else {
            let works = match given.sort {
                Sort::Working => true,
                Sort::Wrapper => !closures.is_empty(),
                Sort::OkOr => !closures.is_empty() && chain.tried.is_none(),
                Sort::Reading | Sort::List(_) => false,
            };
            if works {
                chain.run.working.push(given.call.clone());
            }
            chain.run.calls.push(given.call);
            chain.run.closures.extend(closures);
            chain.run.bytes = given.bytes;
            return Ok(());
        };
        let symbol = match kind {
            ListCall::Filter => Symbol::Funnel,
            ListCall::Each => Symbol::Hexagon(Each::ListCall),
            ListCall::Reduce => Symbol::Wedge,
        };
        let cut = chain.cut;
        let region = self.region(cut.unwrap_or(given.bytes.start)..given.bytes.end);
        self.regions[region].is_cut = cut.is_some();
        let name = Name::Calls(vec![given.call.clone()]);
        let step = self.step(symbol, name, region, chain.context)?;
        let run = self.next_run(chain);
        self.give(step, run);
        self.use_all(step, chain);
        self.steps[step].calls.push(given.call);
        let inside = self.steps[step].inside;
        self.lists[inside].extend(closures);
        chain.last_list = Some(step);
        if !chain.waits || chain.pieces.iter().any(Piece::is_list) {
            self.lists[chain.context.out].push(step);
        }
        Ok(())
    }

    /// The run that ends here. What comes behind it may be read for the same step.
    fn next_run(&mut self, chain: &mut Chain<'t>) -> Run {
        let next = Run::new(self.flows.later(None, Some(chain.run.step)));
        replace(&mut chain.run, next)
    }

    /// What was read since the last step of the chain, and that one, is used by this new one.
    fn use_all(&mut self, step: StepAt, chain: &mut Chain<'t>) {
        self.pass_on(Some(self.steps[step].uses), chain);
        chain.from = self.flows.flow();
        chain.before = Some(step);
    }

    /// The same, for a flow.
    fn pass_on(&mut self, flow: Option<FlowAt>, chain: &Chain<'t>) {
        self.flow_into(flow, Origin::Flow(chain.from));
        if let Some(before) = chain.before {
            self.flow_into(flow, Origin::Step(before));
        }
    }

    /// The calls of a run and the steps of their closures belong to this step.
    fn give(&mut self, step: StepAt, run: Run) {
        self.flows.is_step(run.step, step);
        let inside = self.steps[step].inside;
        self.lists[inside].extend(run.closures);
        self.steps[step].calls.extend(run.calls);
    }

    /// Before a list call. The run before it is a step if a call in it works, or belongs to the
    /// condition. Otherwise it stays and goes to the list call.
    fn cut(&mut self, chain: &mut Chain<'t>) -> Result<(), NotOpened> {
        if chain.run.working.is_empty() {
            return Ok(());
        }
        let run = self.next_run(chain);
        match chain.context.holder {
            Some(holder) => {
                chain.cut = Some(run.bytes.end);
                self.give(holder, run);
                self.pass_on(chain.context.flow, chain);
                // What comes now is read for the list call and not for the condition.
                chain.from = self.flows.flow_of(Origin::Flow(chain.from));
            }
            None => {
                let region = run.bytes.clone();
                self.cube(chain, run, region)?;
            }
        }
        Ok(())
    }

    fn cube(
        &mut self,
        chain: &mut Chain<'t>,
        run: Run,
        bytes: Range<usize>,
    ) -> Result<(), NotOpened> {
        let region = self.region(bytes);
        let name = Name::Calls(run.working.clone());
        let step = self.step(Symbol::Cube, name, region, chain.context)?;
        self.give(step, run);
        self.use_all(step, chain);
        self.lists[chain.context.out].push(step);
        self.value = Some(step);
        Ok(())
    }

    fn finish(&mut self, mut chain: Chain<'t>) -> Result<(), NotOpened> {
        let (context, whole) = (chain.context, chain.whole.clone());
        let mut run = self.next_run(&mut chain);
        self.value = None;
        let works = !run.working.is_empty();
        if let Some(step) = chain.last_list {
            if chain.waits {
                self.lists[context.out].push(step);
            }
            if !works {
                let region = self.steps[step].region;
                let bytes = &mut self.regions[region].bytes;
                match context.holder {
                    Some(_) => bytes.end = bytes.end.max(run.bytes.end),
                    None => *bytes = whole,
                }
                self.give(step, run);
                self.flows
                    .add(self.steps[step].uses, Origin::Flow(chain.from));
                self.flow_into(context.flow, Origin::Step(step));
                self.value = Some(step);
                return Ok(());
            }
        }
        match (works, context.holder, chain.tried.take()) {
            (false, holder, Some((tried, on))) if chain.has_ok_or => {
                let region = self.region(holder.map_or(whole, |_| tried));
                let name = Name::Written(on);
                let step = self.step(Symbol::Diamond, name, region, context)?;
                let steps = self.list();
                self.lists[steps].append(&mut run.closures);
                self.steps[step].ways.push(FoundWay {
                    answer: Name::Word("none"),
                    leaves: self.names.leaves(Leap::Return),
                    steps,
                });
                self.give(step, run);
                self.use_all(step, &mut chain);
                self.lists[context.out].push(step);
                self.value = Some(step);
            }
            (_, Some(holder), _) => self.give(holder, run),
            (true, None, _) => self.cube(&mut chain, run, whole)?,
            (false, None, _) if chain.counts_anyway => {
                run.working.extend(run.calls.last().cloned());
                self.cube(&mut chain, run, whole)?;
            }
            (false, None, _) => self.left_out.append(&mut run.calls),
        }
        self.pass_on(context.flow, &chain);
        Ok(())
    }
}

impl Chain<'_> {
    /// Says for each piece whether what it is given is read for the condition around the chain:
    /// not in a run that a list call has, and not in a chain that is a diamond of its own.
    fn hold(&mut self, has_list: bool, decides: bool) {
        // From the end of the chain to its start.
        let mut end = 0;
        let mut is_last = true;
        while end < self.pieces.len() {
            let run = self.pieces[end..]
                .iter()
                .take_while(|piece| !piece.is_list());
            let length = run.count();
            let run = &mut self.pieces[end..end + length];
            let works = run.iter().any(|piece| piece.sort() == Some(Sort::Working));
            let has_calls = run.iter().any(|piece| piece.sort().is_some());
            let is_held = works || (!decides && !(has_list && has_calls));
            run.iter_mut().for_each(|piece| piece.is_held = is_held);
            if !is_last {
                // An index behind the last call of the run is a part of the list call behind it.
                let behind = run.iter_mut().take_while(|piece| piece.sort().is_none());
                behind.for_each(|piece| {
                    piece.is_held = false;
                    piece.is_of_next = true;
                });
            }
            if is_last {
                self.waits = has_list && length > 0 && !works;
            }
            is_last = false;
            end += length + 1;
        }
    }

    /// How something in the chain is read.
    fn part(&self, is_held: bool, taker: Option<Taker>) -> Context {
        Context {
            holder: self.context.holder.filter(|_| is_held),
            taker,
            read_for: Some(self.run.step),
            ..self.context.alone(Purpose::Part).into(self.from)
        }
    }
}
