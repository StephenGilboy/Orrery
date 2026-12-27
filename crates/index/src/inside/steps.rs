//! The rule for what counts as a step (D-119, D-131), but for chains.
//!
//! What is left to do is kept in a list, the next thing last, so nothing here calls itself.

use std::ops::Range;

use core_rules::inside::{Inside, NotOpened, Symbol};
use tree_sitter::Node;

use super::chain::{Chain, ChainCall};
use super::grammar::{Form, Grammar, Link, Statement, parts};
use super::tokens::Tokens;

/// A list of steps, by its place in [`Rule::lists`].
pub(super) type List = usize;

/// A step, by its place in [`Rule::steps`].
pub(super) type StepAt = usize;

/// What a value is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Purpose {
    /// It is a statement that ends in `;`.
    Statement,
    /// Nothing uses it, but it has no `;` of its own.
    Unused,
    /// It is bound, assigned, given back or all that a closure does.
    Value,
    /// Anything else, such as what a call is given.
    Part,
}

/// Where in the Function something is read.
#[derive(Clone, Copy)]
pub(super) struct Context {
    pub(super) purpose: Purpose,
    /// Where the steps of a closure go that is given to a call.
    pub(super) taker: Option<List>,
    /// Where the steps go.
    pub(super) out: List,
    /// How deep these are, from 1.
    pub(super) level: usize,
}

impl Context {
    /// For a value that is read for itself: what is around it doesn't matter.
    pub(super) fn alone(self, purpose: Purpose) -> Self {
        Self {
            purpose,
            taker: None,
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
    /// The names of these of its calls.
    Calls(Vec<ChainCall>),
    Word(&'static str),
}

/// A step that is found.
pub(super) struct Found {
    pub(super) symbol: Symbol,
    pub(super) name: Name,
    pub(super) bound_to: Option<Range<usize>>,
    /// The part of the File that is its own text.
    pub(super) region: usize,
    pub(super) calls: Vec<ChainCall>,
    pub(super) inside: List,
}

/// Something left to do.
pub(super) enum Task<'t> {
    /// Read a node. The second one is what is around it and counts as part of it.
    Read(Node<'t>, Node<'t>, Context),
    /// List the calls in something that doesn't run with the Function.
    ListCalls(Node<'t>),
    /// Go on with a chain.
    GoOn(Box<Chain<'t>>),
    /// Put a step at the end of a list. It is the value of what was read.
    Put(StepAt, List),
    /// What was read is a value that this step gives, if any.
    GivenBy(Option<StepAt>),
    /// A value was read. The indexes around it come next.
    Indexes(Node<'t>, Context),
    /// The last value gets this name.
    Bind(Node<'t>),
    /// A closure that is given to nothing was read.
    CloseClosure {
        whole: Node<'t>,
        inside: List,
        context: Context,
    },
}

/// Takes a Function apart.
pub(super) struct Rule<'t> {
    pub(super) tokens: &'t Tokens<'t>,
    pub(super) steps: Vec<Found>,
    pub(super) lists: Vec<Vec<StepAt>>,
    pub(super) regions: Vec<Range<usize>>,
    pub(super) left_out: Vec<ChainCall>,
    pub(super) tasks: Vec<Task<'t>>,
    /// The step that gave the value which was read last.
    pub(super) value: Option<StepAt>,
}

/// What was found in a Function. Its first list has the steps of its first level, and its first
/// region is the whole body.
pub(super) fn steps<'t, G: Grammar>(
    body: Node<'t>,
    tokens: &'t Tokens<'t>,
) -> Result<Rule<'t>, NotOpened> {
    let mut rule = Rule {
        tokens,
        steps: vec![],
        lists: vec![vec![]],
        regions: vec![],
        left_out: vec![],
        tasks: vec![],
        value: None,
    };
    rule.region(body.byte_range());
    let context = Context {
        purpose: Purpose::Value,
        taker: None,
        out: 0,
        level: 1,
    };
    rule.tasks.push(Task::Read(body, body, context));
    while let Some(task) = rule.tasks.pop() {
        rule.run::<G>(task)?;
    }
    Ok(rule)
}

impl<'t> Rule<'t> {
    fn run<G: Grammar>(&mut self, task: Task<'t>) -> Result<(), NotOpened> {
        match task {
            Task::Read(node, whole, context) => return self.read::<G>(node, whole, context),
            Task::ListCalls(node) => self.list_calls::<G>(node),
            Task::GoOn(chain) => return self.go_on::<G>(chain),
            Task::Put(step, list) => {
                self.lists[list].push(step);
                self.value = Some(step);
            }
            Task::GivenBy(step) => self.value = step,
            Task::Indexes(around, context) => {
                self.tasks.push(Task::GivenBy(self.value));
                self.indexes::<G>(around, context);
            }
            Task::Bind(pattern) => {
                if let Some(step) = self.value.take() {
                    self.steps[step].bound_to = Some(pattern.byte_range());
                }
            }
            Task::CloseClosure {
                whole,
                inside,
                context,
            } => {
                self.value = None;
                if !self.lists[inside].is_empty() {
                    let region = self.region(whole.byte_range());
                    let name = Name::Word("closure");
                    let step = self.step(Symbol::Cube, name, region, context.level)?;
                    self.steps[step].inside = inside;
                    self.tasks.push(Task::Put(step, context.out));
                }
            }
        }
        Ok(())
    }

    fn read<G: Grammar>(
        &mut self,
        node: Node<'t>,
        whole: Node<'t>,
        context: Context,
    ) -> Result<(), NotOpened> {
        let form = G::form(node);
        let is_around = whole != node;
        // The index is a part of a closure, so it comes before that. All else runs before it.
        let has_index = is_around && matches!(form, Form::Closure { .. });
        if is_around && !has_index {
            self.tasks.push(Task::Indexes(whole, context));
        }
        match form {
            Form::Nothing => self.value = None,
            Form::Apart => {
                self.value = None;
                self.apart(node);
            }
            Form::Parts => self.read_parts(node, context),
            Form::Block { statements, end } => self.block(statements, end, context),
            Form::Bind {
                pattern,
                written_type,
                value,
            } => {
                self.tasks.push(Task::GivenBy(None));
                if let Some(value) = value {
                    self.tasks.push(Task::Bind(pattern));
                    let context = context.alone(Purpose::Value);
                    self.tasks.push(Task::Read(value, value, context));
                }
                self.apart(pattern);
                written_type.into_iter().for_each(|it| self.apart(it));
            }
            Form::Closure { apart, body } => {
                apart.into_iter().for_each(|it| self.apart(it));
                self.closure::<G>(whole, has_index, body, context);
            }
            Form::GiveBack(value) => {
                self.tasks.push(Task::GivenBy(None));
                if let Some(value) = value {
                    let context = context.alone(Purpose::Value);
                    self.tasks.push(Task::Read(value, value, context));
                }
            }
            Form::Chain => self.chain::<G>(node, context),
        }
        Ok(())
    }
    /// Reads the parts of something one after the other.
    fn read_parts(&mut self, node: Node<'t>, context: Context) {
        self.tasks.push(Task::GivenBy(None));
        let context = Context {
            purpose: Purpose::Part,
            ..context
        };
        let parts = parts(node).into_iter();
        self.in_order(parts.map(|part| Task::Read(part, part, context)));
    }

    /// These come next, the first one first.
    pub(super) fn in_order(&mut self, tasks: impl IntoIterator<Item = Task<'t>>) {
        let start = self.tasks.len();
        self.tasks.extend(tasks);
        self.tasks[start..].reverse();
    }

    fn block(&mut self, statements: Vec<Statement<'t>>, end: Option<Node<'t>>, context: Context) {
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

    fn closure<G: Grammar>(
        &mut self,
        whole: Node<'t>,
        has_index: bool,
        body: Option<Node<'t>>,
        context: Context,
    ) {
        let inside = match context.taker {
            Some(taker) => {
                self.tasks.push(Task::GivenBy(None));
                taker
            }
            None => {
                let inside = self.list();
                self.tasks.push(Task::CloseClosure {
                    whole,
                    inside,
                    context,
                });
                inside
            }
        };
        if has_index {
            self.indexes::<G>(whole, context);
        }
        if let Some(body) = body {
            let context = context.inside(Purpose::Value, inside);
            self.tasks.push(Task::Read(body, body, context));
        }
    }

    /// The calls in this are listed. It has none if nothing is in it.
    pub(super) fn apart(&mut self, node: Node<'t>) {
        if node.child_count() > 0 {
            self.tasks.push(Task::ListCalls(node));
        }
    }

    fn list_calls<G: Grammar>(&mut self, top: Node<'t>) {
        let mut cursor = top.walk();
        loop {
            let node = cursor.node();
            let is_entered = !matches!(G::form(node), Form::Nothing);
            if let Some(Link::Call(call)) = G::link(node) {
                self.left_out.push(ChainCall::of(&call, node.start_byte()));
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
        self.regions.push(bytes);
        self.regions.len() - 1
    }

    /// A new step, unless it is one too many or too deep.
    pub(super) fn step(
        &mut self,
        symbol: Symbol,
        name: Name,
        region: usize,
        level: usize,
    ) -> Result<StepAt, NotOpened> {
        if self.steps.len() == Inside::MOST_STEPS {
            return Err(NotOpened::TooManySteps);
        }
        if level > Inside::DEEPEST {
            return Err(NotOpened::TooDeep);
        }
        let inside = self.list();
        self.steps.push(Found {
            symbol,
            name,
            bound_to: None,
            region,
            calls: vec![],
            inside,
        });
        Ok(self.steps.len() - 1)
    }
}
