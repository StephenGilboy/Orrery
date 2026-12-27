//! Chains: a value and all that is called on it (D-119, D-131).

use std::mem::take;
use std::ops::Range;

use core_rules::inside::{Each, NotOpened, Symbol};
use tree_sitter::Node;

use super::grammar::{CallNode, Callee, Grammar, Link, ListCall, OnAValue};
use super::steps::{Context, List, Name, Purpose, Rule, StepAt, Task};

/// A call that was found, before its texts are known.
#[derive(Clone)]
pub(super) struct ChainCall {
    pub(super) name: CallName,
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
    pub(super) fn of(call: &CallNode, chain: usize) -> Self {
        let (name, at) = match call.callee {
            Callee::Free(path) => (CallName::Path(path.byte_range()), path),
            Callee::OnValue { name, .. } => (CallName::Path(name.byte_range()), name),
            Callee::Unnamed(called) => (CallName::Unnamed(called.byte_range()), call.opening),
        };
        let at = at.start_position();
        Self {
            name,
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
    /// Nothing is given to it.
    Reading,
    Working,
}

/// A part of a chain, from its start on.
enum Piece<'t> {
    Call {
        call: CallNode<'t>,
        sort: Sort,
        /// Where the `?` and `.await` directly around it end.
        end: usize,
    },
    Index(Node<'t>),
}

impl Piece<'_> {
    fn sort(&self) -> Option<Sort> {
        match self {
            Self::Call { sort, .. } => Some(*sort),
            Self::Index(_) => None,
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
}

enum Linked<'t> {
    Call(CallNode<'t>, usize),
    Index(Node<'t>),
}

impl<'t> Links<'t> {
    fn of<G: Grammar>(node: Node<'t>) -> Self {
        let mut links = Self {
            calls: vec![],
            root: None,
            apart: vec![],
            is_awaited: false,
        };
        let mut end = None;
        let mut next = Some(node);
        while let Some(node) = next {
            let here = node.end_byte();
            next = match G::link(node) {
                None => {
                    links.root = Some(node);
                    None
                }
                Some(Link::Call(call)) => {
                    links.apart.extend(call.type_arguments);
                    let on = match call.callee {
                        Callee::Free(path) => {
                            links.apart.push(path);
                            None
                        }
                        Callee::OnValue { on, .. } => Some(on),
                        Callee::Unnamed(called) => Some(called),
                    };
                    links
                        .calls
                        .push(Linked::Call(call, end.take().unwrap_or(here)));
                    on
                }
                Some(Link::Try { on }) => {
                    end.get_or_insert(here);
                    Some(on)
                }
                Some(Link::Await { on }) => {
                    links.is_awaited = true;
                    end.get_or_insert(here);
                    Some(on)
                }
                Some(Link::Index { on, index }) => {
                    links.calls.push(Linked::Index(index));
                    end = None;
                    Some(on)
                }
                Some(Link::Around { on, written_type }) => {
                    links.apart.extend(written_type);
                    end = None;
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
#[derive(Default)]
struct Run {
    calls: Vec<ChainCall>,
    /// Those of them that work.
    working: Vec<ChainCall>,
    /// The steps of the closures given to them.
    closures: Vec<StepAt>,
    /// Where the last of them stands, with the `?` and `.await` around it.
    bytes: Range<usize>,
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
    /// Whether the last list call is put in its list only after what is behind it was read, since
    /// that belongs to it.
    waits: bool,
    /// Whether it is a step though none of its calls works.
    counts_anyway: bool,
}

impl<'t> Rule<'t> {
    /// Starts to read a chain, or a value with something around it.
    pub(super) fn chain<G: Grammar>(&mut self, node: Node<'t>, context: Context) {
        let links = Links::of::<G>(node);
        links.apart.iter().for_each(|it| self.apart(*it));
        let root = links.root;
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
            |first| matches!(first.callee, Callee::OnValue { on, .. } if G::is_self(on)),
        );
        let is_awaited = links.is_awaited;
        let pieces = self.pieces::<G>(links);
        let first = pieces.iter().rev().find(|piece| piece.sort().is_some());
        let starts_wrapped = first.is_some_and(|first| match first {
            Piece::Call { call, sort, .. } => {
                matches!(call.callee, Callee::Free(_)) && *sort == Sort::Wrapper
            }
            Piece::Index(_) => false,
        });
        // Whether something is behind the last list call and none of it works.
        let behind = || pieces.iter().take_while(|piece| !piece.is_list());
        let waits = pieces.iter().any(Piece::is_list)
            && behind().next().is_some()
            && behind().all(|piece| piece.sort() != Some(Sort::Working));
        let chain = Chain {
            context,
            whole: node.byte_range(),
            pieces,
            given: None,
            run: Run::default(),
            last_list: None,
            waits,
            counts_anyway: !starts_wrapped
                && (is_awaited || is_on_self || context.purpose == Purpose::Statement),
        };
        let part = context.alone(Purpose::Part);
        self.tasks.push(Task::GoOn(Box::new(chain)));
        if let Some(root) = root {
            self.tasks.push(Task::Read(root, root, part));
        }
    }

    /// What stands in the brackets of the indexes around a value is read, the first one first.
    pub(super) fn indexes<G: Grammar>(&mut self, around: Node<'t>, context: Context) {
        let part = Context {
            purpose: Purpose::Part,
            ..context
        };
        let links = Links::of::<G>(around);
        let indexes = links.calls.iter().rev().filter_map(|linked| match linked {
            Linked::Index(index) => Some(Task::Read(*index, *index, part)),
            Linked::Call(..) => None,
        });
        self.in_order(indexes);
    }

    fn pieces<G: Grammar>(&self, links: Links<'t>) -> Vec<Piece<'t>> {
        let name = |call: &CallNode| match call.callee {
            Callee::Free(path) => Some(self.tokens.path(&path.byte_range())),
            Callee::OnValue { name, .. } => Some(self.tokens.written(&name.byte_range())),
            Callee::Unnamed(_) => None,
        };
        let is_over_many = links.root.is_some_and(G::is_range)
            || links.calls().any(|call| match (call.callee, name(call)) {
                (Callee::Free(_), Some(path)) => G::gives_many(path.as_str()),
                (Callee::OnValue { .. }, Some(name)) => G::is_over_many(name.as_str()),
                _ => false,
            });
        let sort = |call: &CallNode| match (call.callee, name(call)) {
            (Callee::Free(_), Some(path)) if G::is_wrapper(path.as_str()) => Sort::Wrapper,
            (Callee::OnValue { .. }, Some(name)) => match G::on_a_value(name.as_str()) {
                OnAValue::ListAlways(kind) => Sort::List(kind),
                OnAValue::List(kind) if is_over_many => Sort::List(kind),
                OnAValue::Wrapper => Sort::Wrapper,
                _ if call.given == 0 => Sort::Reading,
                _ => Sort::Working,
            },
            _ => Sort::Working,
        };
        let pieces = links.calls.into_iter().map(|linked| match linked {
            Linked::Call(call, end) => Piece::Call {
                sort: sort(&call),
                call,
                end,
            },
            Linked::Index(index) => Piece::Index(index),
        });
        pieces.collect()
    }

    /// Goes on with a chain until something has to be read first.
    pub(super) fn go_on<G: Grammar>(&mut self, mut chain: Box<Chain<'t>>) -> Result<(), NotOpened> {
        if let Some(given) = chain.given.take() {
            self.settle(&mut chain, given)?;
        }
        let Some(piece) = chain.pieces.pop() else {
            return self.finish(*chain);
        };
        let part = chain.context.alone(Purpose::Part);
        match piece {
            Piece::Index(index) => {
                self.tasks.push(Task::GoOn(chain));
                self.tasks.push(Task::Read(index, index, part));
            }
            Piece::Call { call, sort, end } => {
                if matches!(sort, Sort::List(_)) {
                    self.cut(&mut chain)?;
                }
                let closures = self.list();
                chain.given = Some(Given {
                    call: ChainCall::of(&call, chain.whole.start),
                    sort,
                    bytes: call.node.start_byte()..end,
                    closures,
                });
                let part = Context {
                    taker: Some(closures),
                    ..part
                };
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
        let region = self.region(given.bytes);
        let name = Name::Calls(vec![given.call.clone()]);
        let step = self.step(symbol, name, region, chain.context.level)?;
        let run = take(&mut chain.run);
        self.give(step, run);
        self.steps[step].calls.push(given.call);
        let inside = self.steps[step].inside;
        self.lists[inside].extend(closures);
        chain.last_list = Some(step);
        if !chain.waits || chain.pieces.iter().any(Piece::is_list) {
            self.lists[chain.context.out].push(step);
        }
        Ok(())
    }

    /// The calls of a run and the steps of their closures belong to this step.
    fn give(&mut self, step: StepAt, run: Run) {
        let inside = self.steps[step].inside;
        self.lists[inside].extend(run.closures);
        self.steps[step].calls.extend(run.calls);
    }

    /// Before a list call. The run before it is a step if a call in it works. Otherwise it stays
    /// and goes to the list call.
    fn cut(&mut self, chain: &mut Chain<'t>) -> Result<(), NotOpened> {
        if chain.run.working.is_empty() {
            return Ok(());
        }
        let run = take(&mut chain.run);
        let region = run.bytes.clone();
        self.cube(chain.context, run, region)
    }

    fn cube(&mut self, context: Context, run: Run, bytes: Range<usize>) -> Result<(), NotOpened> {
        let region = self.region(bytes);
        let name = Name::Calls(run.working.clone());
        let step = self.step(Symbol::Cube, name, region, context.level)?;
        self.give(step, run);
        self.lists[context.out].push(step);
        self.value = Some(step);
        Ok(())
    }

    fn finish(&mut self, chain: Chain<'t>) -> Result<(), NotOpened> {
        let Chain {
            context,
            whole,
            mut run,
            ..
        } = chain;
        self.value = None;
        let works = !run.working.is_empty();
        if let Some(step) = chain.last_list {
            if chain.waits {
                self.lists[context.out].push(step);
            }
            if !works {
                let region = self.steps[step].region;
                self.regions[region] = whole;
                self.give(step, run);
                self.value = Some(step);
                return Ok(());
            }
        }
        if works {
            self.cube(context, run, whole)
        } else if chain.counts_anyway {
            run.working.extend(run.calls.last().cloned());
            self.cube(context, run, whole)
        } else {
            self.left_out.append(&mut run.calls);
            Ok(())
        }
    }
}
