//! What the rule for steps has to know of a language.

use std::ops::Range;

use tree_sitter::Node;

use super::called::By;

/// A language: what its nodes are, and its names for what a call does.
pub(super) trait Grammar {
    /// By what a call says what it calls. A language that doesn't tell knows of no call where that
    /// leads.
    fn by(&self, _callee: &Callee) -> By {
        By::Other
    }

    /// What a node is.
    fn form<'t>(&self, node: Node<'t>) -> Form<'t>;

    /// What a node of a chain adds to it. None if a chain can't go on through it.
    fn link<'t>(&self, node: Node<'t>) -> Option<Link<'t>>;

    /// Whether a chain that starts with this value is one over many things.
    fn is_range(&self, _root: Node) -> bool {
        false
    }

    /// Whether the value is the object that a method is called on.
    fn is_self(&self, node: Node) -> bool;

    /// The nodes of the names in a pattern, in any order.
    fn names_in<'t>(&self, _pattern: Node<'t>) -> Vec<Node<'t>> {
        vec![]
    }

    /// Whether a name means something in all of its scope, also above the line that gives it a value
    /// (D-178). Then that line is like an assignment, and each scope has its names in `names`.
    fn is_known_ahead(&self) -> bool {
        false
    }

    /// The names that are read of what a free call calls or what a `new` makes.
    fn names_called<'t>(&self, path: Node<'t>) -> Vec<Node<'t>> {
        let is_name = matches!(self.form(path), Form::Name);
        is_name.then_some(path).into_iter().collect()
    }

    /// Whether a pattern binds a name like this one. If not, it stands for something else.
    fn is_bound_by_pattern(&self, _name: &[u8]) -> bool {
        true
    }

    /// The names that get a new value if this stands on the left of an assignment, in any order.
    /// What only changes inside a value, such as a field, is none.
    fn assigned<'t>(&self, _left: Node<'t>) -> Vec<Node<'t>> {
        vec![]
    }

    /// The pairs of a pattern and a list, if the pattern takes apart what several calls give that
    /// run side by side, one for each place (D-197).
    fn side_by_side<'t>(&self, _pattern: Node<'t>, _value: Node<'t>) -> Option<SideBySide<'t>> {
        None
    }

    /// Whether an assignment is a value like any other: what is on its left runs first, others can
    /// use what it gives, and in a condition it is a part of that.
    fn is_assignment_a_value(&self) -> bool {
        false
    }

    /// Whether what a way ends in is a statement with a `;` if the whole decision is one.
    fn is_way_ended(&self) -> bool {
        false
    }

    /// What a call on a value is by its name.
    fn on_a_value(&self, name: &str) -> OnAValue;

    /// Whether a call on a value of this name makes its chain one over many things.
    fn is_over_many(&self, _name: &str) -> bool {
        false
    }

    /// Whether a free call only wraps what it is given.
    fn is_wrapper(&self, path: &str) -> bool;

    /// Whether a free call gives many things.
    fn gives_many(&self, _path: &str) -> bool {
        false
    }

    /// Whether a node is a call or a closure.
    fn is_call_or_closure(kind: &str) -> bool;

    /// Whether a node is one token, whatever is in it, such as a string.
    fn is_one_token(kind: &str) -> bool;

    /// Which body it is, if `?` and `return` in this child of a node leave only the node. It takes
    /// long to ask for the field where the grammar nests what it doesn't show, as in
    /// `let a = b && c && d`, so that is asked only where it matters.
    fn is_left_alone<'f>(
        _parent: &str,
        _child: Node,
        _field: impl Fn() -> Option<&'f str>,
    ) -> Option<Alone> {
        None
    }

    /// Whether a token is a piece of loose text, as in JSX. Pieces beside each other are one, and
    /// the layout around them goes.
    fn is_loose_text(kind: &str) -> bool;

    /// What a token is for the name of what it stands in.
    fn token(text: &[u8], parent: &str) -> TokenKind;
}

/// What a node of the syntax tree is.
pub(super) enum Form<'t> {
    /// Nothing that runs: a comment, a literal, a Function of its own.
    Nothing,
    /// Only what its parts are.
    Parts,
    /// The same, but only these of them.
    These(Vec<Node<'t>>),
    /// The same, but each part runs only if the ones before it say so.
    Conditions,
    /// `try { … } catch { … } finally { … }`, with one of the last two at least.
    Try {
        body: Node<'t>,
        catch: Option<Node<'t>>,
        finally: Option<Node<'t>>,
    },
    /// A name that stands for its value.
    Name,
    /// It doesn't run with the Function: a Type, a pattern, an item. Its calls are listed.
    Apart,
    /// Its statements, and what it ends in.
    Block {
        around: Option<BlockKind<'t>>,
        /// The patterns with the names that are known ahead in it.
        names: Vec<Node<'t>>,
        statements: Vec<Statement<'t>>,
        end: Option<Node<'t>>,
    },
    /// A value that gets a name.
    Bind {
        pattern: Node<'t>,
        written_type: Option<Node<'t>>,
        value: Option<Node<'t>>,
        /// What runs if the pattern doesn't fit.
        otherwise: Option<WayNode<'t>>,
    },
    /// A `let` in a condition.
    Let { pattern: Node<'t>, value: Node<'t> },
    /// Something that is there already gets a value.
    Assign {
        left: Node<'t>,
        /// What a step of its own is called by, in bytes.
        name: Range<usize>,
        /// None if there is only the one side, as in `i++`.
        right: Option<Node<'t>>,
        /// Whether what is on the right is all of the new value, as with `=`.
        binds: bool,
        /// If it asks the left side first, as `??=` does, the way on which it gets the value.
        when: Option<&'static str>,
    },
    /// `a, b`. All but the last are statements, and that is the value.
    Sequence,
    /// An operator with two sides.
    Operator {
        /// Whether its right side may not run, as with `&&`.
        may_stop: bool,
        /// If its right side may not run, as with `&&`, a statement is a diamond that asks the
        /// first of these, and on this way does the last.
        when: Option<(Node<'t>, &'static str, Node<'t>)>,
    },
    /// The call of a macro, and where its name ends.
    Macro { name: usize },
    /// A closure.
    Closure(ClosureNode<'t>),
    /// Gives a value back, such as `yield`.
    GiveBack(Option<Node<'t>>),
    /// The code goes on somewhere else, and takes a value along if there is one.
    Leave {
        leap: Leap<Node<'t>>,
        value: Option<Node<'t>>,
    },
    /// Throws a value, and the code goes on nowhere. The `new` that it starts with only wraps.
    Throw(Node<'t>),
    /// A diamond with its ways.
    Decide {
        /// What it is called, if not by what it asks.
        name: Option<&'static str>,
        /// The condition or the value.
        asks: Node<'t>,
        /// What belongs to it besides, such as the guards.
        also: Vec<Guard<'t>>,
        /// What is there and doesn't run, such as the patterns.
        apart: Vec<Node<'t>>,
        /// The patterns with the names that are known ahead in all of its ways.
        names: Vec<Node<'t>>,
        /// In the order in which they stand.
        ways: Vec<WayNode<'t>>,
        kind: DecideKind,
    },
    /// Only this part of it, read as if the rest weren't there.
    Only(Node<'t>),
    /// A loop.
    Loop {
        /// What it is called by, in bytes.
        name: Range<usize>,
        /// What it is called before that, if it isn't in one piece.
        start: Option<&'static str>,
        /// What stands between the word and the body, in bytes.
        header: Range<usize>,
        /// What it goes through, which is read before it.
        goes_through: Option<Node<'t>>,
        /// The patterns with the names that are known ahead in its header and its body.
        names: Vec<Node<'t>>,
        /// What belongs to it and runs once, before the rounds.
        first: Vec<Node<'t>>,
        /// What belongs to it and runs in each round, such as the condition.
        held: Vec<Node<'t>>,
        /// What is there and doesn't run, such as the pattern.
        apart: Vec<Node<'t>>,
        /// The patterns whose names its body can use.
        patterns: Vec<Node<'t>>,
        /// What is there already and gets a value from it in each round.
        assigns: Option<Node<'t>>,
        body: Option<Node<'t>>,
        /// What belongs to it and runs in each round behind the body, also after a `continue`.
        behind: Vec<Node<'t>>,
        /// What gets a value in that, in the loop itself or in a step of its own.
        assigns_behind: Vec<Node<'t>>,
        labels: Vec<Node<'t>>,
        ends: LoopEnd,
    },
    /// A chain, or a value with something around it that doesn't end one.
    Chain,
}

/// A closure as the grammar has it.
pub(super) struct ClosureNode<'t> {
    /// A word that means something of its own in it, such as `this`.
    pub(super) own_word: Option<&'static [u8]>,
    /// The patterns of what it takes.
    pub(super) takes: Vec<Node<'t>>,
    /// The patterns with the names that are known ahead in it.
    pub(super) names: Vec<Node<'t>>,
    /// What is there and doesn't run, such as the Types.
    pub(super) apart: Vec<Node<'t>>,
    pub(super) body: Option<Node<'t>>,
}

/// Where the code goes on, by the label if there is one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Leap<L> {
    /// Behind a loop or a block.
    Break(Option<L>),
    /// At the start of a loop.
    Continue(Option<L>),
    /// Behind the closure, or what is like one, or the Function.
    Return,
    /// Nowhere, but for the `try` around, which may stop anywhere.
    Throw,
}

/// A body that a `return` in it leaves alone.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Alone {
    /// That of a closure or an `async` block.
    Closure,
    /// That of a Function of its own, which doesn't run here.
    Function,
}

/// A list whose entries run side by side, and a pattern that takes apart what they give.
pub(super) struct SideBySide<'t> {
    /// The name that says so, unless the Function binds it to something else.
    pub(super) by: Node<'t>,
    pub(super) list: Node<'t>,
    pub(super) pairs: Vec<Pair<'t>>,
}

/// One place in both.
#[derive(Clone, Copy)]
pub(super) struct Pair<'t> {
    /// None at a gap in the list.
    pub(super) entry: Option<Node<'t>>,
    /// What gets the value, without its default. None at a gap in the pattern.
    pub(super) target: Option<Node<'t>>,
}

/// How the ways of a decision follow each other.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DecideKind {
    /// One of them runs.
    One,
    /// There is a single one, which may not run.
    Perhaps,
    /// A `switch`: each runs on into the next, and a `break` leaves it. Without a `default` it may
    /// be that none runs.
    Switch { has_default: bool },
}

/// Where a loop is left if no jump leaves it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LoopEnd {
    /// Behind its header.
    BeforeBody,
    /// Behind what stands behind its body.
    BehindBody,
    Never,
}

/// A block that can be left.
pub(super) enum BlockKind<'t> {
    /// By a `break` with one of these labels.
    Labelled(Vec<Node<'t>>),
    /// By a `return`, as an `async` block.
    LikeAClosure,
}

/// What a decision looks at once it has the value that it asks about.
pub(super) struct Guard<'t> {
    /// Its names lead to what that value was read from, but in the guard alone.
    pub(super) pattern: Option<Node<'t>>,
    pub(super) condition: Node<'t>,
}

/// A statement of a block.
pub(super) struct Statement<'t> {
    pub(super) node: Node<'t>,
    /// Whether it ends in `;`.
    pub(super) is_ended: bool,
}

impl<'t> WayNode<'t> {
    pub(super) fn new(
        answer: &'static str,
        leaves: Option<Leap<Node<'t>>>,
        body: Option<Node<'t>>,
    ) -> Self {
        Self {
            answers: vec![Answer::Word(answer)],
            patterns: vec![],
            names: vec![],
            leaves,
            body: body.into_iter().collect(),
        }
    }
}

impl<'t> Statement<'t> {
    pub(super) fn ended(node: Node<'t>) -> Self {
        Self {
            node,
            is_ended: true,
        }
    }
}

/// One way of a diamond.
pub(super) struct WayNode<'t> {
    /// More than one if they share what is done.
    pub(super) answers: Vec<Answer<'t>>,
    /// The patterns whose names it can use.
    pub(super) patterns: Vec<Node<'t>>,
    /// The patterns whose names lead to nothing in it.
    pub(super) names: Vec<Node<'t>>,
    /// The jump that it ends with.
    pub(super) leaves: Option<Leap<Node<'t>>>,
    /// One after the other.
    pub(super) body: Vec<Node<'t>>,
}

/// What a way is called.
#[derive(Clone, Copy)]
pub(super) enum Answer<'t> {
    Word(&'static str),
    Written(Node<'t>),
}

/// One part of a chain, from its end to its start.
pub(super) enum Link<'t> {
    Call(CallNode<'t>),
    /// `a[b]`.
    Index {
        on: Node<'t>,
        index: Node<'t>,
    },
    /// `a?`.
    Try {
        on: Node<'t>,
    },
    /// `a.await`.
    Await {
        on: Node<'t>,
    },
    /// Anything else around a value, such as brackets, with a Type if it has one.
    Around {
        on: Node<'t>,
        written_type: Option<Node<'t>>,
    },
}

/// A call as the grammar has it.
pub(super) struct CallNode<'t> {
    pub(super) node: Node<'t>,
    pub(super) callee: Callee<'t>,
    pub(super) type_arguments: Option<Node<'t>>,
    /// In their order, without comments.
    pub(super) arguments: Vec<Node<'t>>,
    /// How many it is given, so without attributes.
    pub(super) given: usize,
    /// Where they start.
    pub(super) opening: Node<'t>,
}

/// What is called.
#[derive(Clone, Copy)]
pub(super) enum Callee<'t> {
    /// A name or a path.
    Free(Node<'t>),
    /// The `new` of something.
    Made { word: Node<'t>, what: Node<'t> },
    /// A method on a value.
    OnValue { on: Node<'t>, name: Node<'t> },
    /// Something that isn't a name.
    Unnamed(Node<'t>),
}

impl Callee<'_> {
    /// Whether a chain starts with a call of this.
    pub(super) fn is_free(self) -> bool {
        matches!(self, Self::Free(_) | Self::Made { .. })
    }
}

/// What a call on a value is by its name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OnAValue {
    /// It counts only over many things.
    List(ListCall),
    /// It counts over anything.
    ListAlways(ListCall),
    /// It only wraps, or says what if there is nothing.
    Wrapper,
    /// `ok_or`: a wrapper that decides before a `?`.
    OkOr,
    Other,
}

/// The three rows of D-119 for calls over many things.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ListCall {
    Filter,
    Each,
    Reduce,
}

/// What a token is for the text as written (D-131).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TokenKind {
    /// No space after it.
    Opening,
    /// No space before it, and no comma.
    Closing,
    /// The closing brace: no comma before it.
    ClosingBrace,
    /// No space on either side.
    Dot,
    /// No space before it.
    Comma,
    /// The first comma in a tuple. Only it makes one thing in brackets a tuple.
    CommaOfTuple,
    /// A comma in an array. It counts behind another one or at the start.
    CommaOfArray,
    /// The start of a tag or of a value in markup.
    TagStart,
    /// The end of one. A gap between the two says nothing: one that does is a text.
    TagEnd,
    /// Not in a name, such as the `mut` before one.
    Dropped,
    Other,
}

/// The children of a node that say something, without comments.
pub(super) fn parts<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    let mut cursor = node.walk();
    let named = node.named_children(&mut cursor);
    named.filter(|part| !is_comment(*part)).collect()
}

/// Whether it can stand anywhere and says nothing. What the grammar passed over to get past an
/// error stands anywhere too, but it is no comment.
pub(super) fn is_comment(node: Node) -> bool {
    node.is_extra() && !node.is_error()
}
