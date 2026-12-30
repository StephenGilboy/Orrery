//! Where the code of a call is, as far as the names in the File say it for certain (D-186, D-198,
//! D-213).
//!
//! It doesn't ask which of several things a name means at a place. A name that anything in the
//! Function binds, or anything around it, is never one that its module has, wherever it is bound.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use core_rules::inside::Called;
use core_rules::model::QualifiedName;
use tree_sitter::Node;

use super::brought::{Brought, Module, OfModule};
use super::grammar::{Form, Grammar, parts};

/// What the names around calls mean, for one language.
pub(super) trait Scopes {
    /// What this node binds in the scope that it stands in.
    fn binds<'t>(&self, node: Node<'t>) -> Vec<Binding<'t>>;

    /// What is bound in this node itself, such as what a Function takes.
    fn binds_inside<'t>(&self, node: Node<'t>) -> Vec<Binding<'t>>;

    /// Where in the source a name may get another value, in order. Nothing where a Function can't
    /// lose its name to one.
    fn may_assign_at(&self, _source: &[u8]) -> impl Iterator<Item = usize> {
        std::iter::empty()
    }

    /// The names that this node gives another value. One of those places is in such a node.
    fn assigns<'t>(&self, _node: Node<'t>) -> Vec<Node<'t>> {
        vec![]
    }

    /// How far a node goes for what is bound in it.
    fn is_scope(&self, node: Node) -> bool;

    /// Whether it is a Function or a closure: what is bound in it means nothing outside.
    fn is_function(&self, node: Node) -> bool;

    /// Whether what is declared directly in it can't be called by its bare name there, as in an
    /// `impl`.
    fn has_members(&self, node: Node) -> bool;

    /// Whether it is a File or a module.
    fn is_module(&self, node: Node) -> bool;

    /// The declaration in a statement of a module.
    fn declared<'t>(&self, statement: Node<'t>) -> Node<'t>;

    /// Whether what stands behind this node may not be there as it is, as behind a `#[cfg(…)]`.
    /// None if it says nothing about that.
    fn is_condition(&self, _node: Node, _source: &[u8]) -> Option<bool> {
        Some(false)
    }

    /// What this statement of a module brings in without naming it.
    fn globs<'t>(&self, _statement: Node<'t>) -> Vec<Glob<'t>> {
        vec![]
    }

    /// What a macro in this statement of a module declares there.
    fn made<'t>(&self, _statement: Node<'t>, _source: &[u8]) -> Made<'t> {
        Made::Names(vec![])
    }

    /// Whether the module around sees what this statement of an inner module declares.
    fn is_seen_outside(&self, _statement: Node, _source: &[u8]) -> Seen {
        Seen::No
    }

    /// Whether this name means something without any import.
    fn is_always_there(&self, _name: &[u8]) -> bool {
        false
    }

    /// Whether a condition is met everywhere in a build or nowhere, as a `cfg` is.
    fn is_same_everywhere(&self, _condition: Node, _source: &[u8]) -> bool {
        false
    }

    /// Whether two names in the code can be the same though their bytes differ.
    fn is_plain(&self, name: &[u8]) -> bool;

    /// The name without what is only a way to write it.
    fn bare<'n>(&self, name: &'n [u8]) -> &'n [u8] {
        name
    }
}

/// Where names come from that a module brings in without naming them.
pub(super) enum Glob<'t> {
    /// All of the module around it, as with `use super::*`.
    Around,
    /// All that can be seen of the module with this name in it, as with `use helpers::*`.
    Within(Node<'t>),
    /// The same of one beside it, as with `use super::helpers::*`.
    Beside(Node<'t>),
    /// Anywhere else.
    Elsewhere,
}

/// What isn't declared by the code itself.
pub(super) enum Made<'t> {
    /// Nothing but these names.
    Names(Vec<Node<'t>>),
    Anything,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Seen {
    Yes,
    No,
    /// It depends on more than what is written there.
    NotKnown,
}

/// Something that gets a name.
pub(super) struct Binding<'t> {
    /// None if it isn't said which names these are, as in `use a::*`.
    pub(super) name: Option<Node<'t>>,
    pub(super) means: Means<'t>,
}

/// What it means from then on.
#[derive(Clone, Copy)]
pub(super) enum Means<'t> {
    /// Always this Function or closure, from this byte on to the end of its scope.
    Function(Node<'t>, usize),
    Imported,
    /// A module, whose body this is.
    Module(Node<'t>),
    /// Anything else, or something that may change.
    Other,
}

impl<'t> Binding<'t> {
    /// The same if it may not be there. What is imported is that either way.
    pub(super) fn if_there(self, may_not_be: bool) -> Self {
        let means = match self.means {
            Means::Function(..) | Means::Module(_) if may_not_be => Means::Other,
            means => means,
        };
        Self { means, ..self }
    }

    pub(super) fn of(name: Node<'t>, means: Means<'t>) -> Self {
        Self {
            name: Some(name),
            means,
        }
    }
}

/// By what a call says what it calls.
#[derive(Clone)]
pub(super) enum By {
    /// A bare name, at these bytes.
    Name(Range<usize>),
    /// A path that starts with this name, or a `new` of it.
    Through(Range<usize>),
    /// A path that starts at the top of the package.
    Package,
    /// Anything else, such as a method.
    Other,
}

/// What the Function itself binds under one name.
enum Own {
    /// One closure or inner Function, there in these bytes.
    Function(Range<usize>),
    Other,
}

/// What a Function around binds under one name.
enum OfOuter<'n> {
    /// One Function, there in these bytes, with the name that it has in the File.
    Function(Range<usize>, Option<&'n str>),
    Other,
}

/// All names that a call in a Function can mean.
pub(super) struct Around<'a> {
    own: HashMap<&'a [u8], Own>,
    /// Where the modules stand that are written in the Function, but for those in one of these. They
    /// see no name around them.
    modules: Vec<Range<usize>>,
    /// Whether something in it or around it binds names that aren't known.
    has_unknown: bool,
    /// What is bound around the Function, but in its module.
    outer: HashMap<&'a [u8], OfOuter<'a>>,
    brought: Brought<'a>,
    /// What gets another value somewhere in the File.
    assigned: HashSet<&'a [u8]>,
    /// Whether the parser didn't understand a part of the File. Then something may stand there that
    /// nobody has read.
    has_error: bool,
}

impl<'a> Around<'a> {
    /// `file` is the root of the File that `function` is in, and `read` is the same Function in the
    /// tree that its steps are read from. `named` has the Functions of the File with their names.
    pub(super) fn of<'t, G: Grammar + Scopes>(
        grammar: &G,
        source: &'a [u8],
        file: Node<'t>,
        function: Node<'t>,
        read: Node,
        named: &'a [(Node<'t>, Option<String>)],
    ) -> Self {
        let mut around = Self {
            own: HashMap::new(),
            modules: vec![],
            has_unknown: false,
            outer: HashMap::new(),
            brought: Brought::default(),
            assigned: HashSet::new(),
            has_error: file.has_error(),
        };
        let (path, held) = path_to(grammar, source, file, function);
        let named = named
            .iter()
            .map(|(node, name)| (node.id(), name.as_deref()));
        let look = Look {
            grammar,
            source,
            held,
            named: named.collect(),
        };
        around.look_inside(&look, read);
        around.look_for_assignments(grammar, source, file);
        if around.has_error {
            // The other tree can have more of it.
            around.look_for_assignments(grammar, source, read);
            return around;
        }
        // Where the body of each module stands in the path, from the inside out.
        let modules = (0..path.len())
            .rev()
            .filter(|at| grammar.is_module(path[*at]));
        let bodies: Vec<usize> = modules
            .map(|at| at + usize::from(path[at] != file))
            .collect();
        let Some(body) = bodies.first() else {
            return around;
        };
        around.look_around(&look, &path[body + 1..]);
        let modules = bodies.iter().map(|at| Module::of(&look, path[*at]));
        around.brought = Brought::to(&look, &modules.collect::<Vec<_>>());
        around
    }

    fn look_inside<G: Grammar + Scopes>(&mut self, look: &Look<'_, 'a, G>, top: Node) {
        let mut found = vec![];
        let modules = &mut self.modules;
        let is_own = |node: Node| {
            let end = modules.last().map_or(0, |last| last.end);
            if look.grammar.is_module(node) && node.start_byte() >= end {
                modules.push(node.byte_range());
            }
            node == top
                || !look.grammar.is_function(node)
                || matches!(look.grammar.form(node), Form::Closure(_))
        };
        look.walk(top, is_own, |binding, scope| {
            let within = match binding.means {
                Means::Function(_, from) => Some(from.max(scope.start_byte())..scope.end_byte()),
                _ => None,
            };
            found.push((binding.name.map(|it| it.byte_range()), within));
        });
        for (name, within) in found {
            match name.and_then(|name| look.text(name)) {
                Some(name) => {
                    let own = match within {
                        Some(within) if !self.own.contains_key(name) => Own::Function(within),
                        _ => Own::Other,
                    };
                    self.own.insert(name, own);
                }
                None => self.has_unknown = true,
            }
        }
    }

    fn look_for_assignments<G: Scopes>(&mut self, grammar: &G, source: &'a [u8], top: Node) {
        // Most of a File is passed over by where these are, since going through all of it
        // would make opening a Function up to a tenth slower.
        let mut signs = grammar.may_assign_at(source).peekable();
        let mut cursor = top.walk();
        loop {
            let node = cursor.node();
            while signs.next_if(|sign| *sign < node.start_byte()).is_some() {}
            if signs.peek().is_some_and(|sign| *sign < node.end_byte()) {
                for name in grammar.assigns(node) {
                    match text(grammar, source, name.byte_range()) {
                        Some(name) => {
                            self.assigned.insert(name);
                        }
                        None => self.has_unknown = true,
                    }
                }
                if cursor.goto_first_child() {
                    continue;
                }
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return;
                }
            }
        }
    }

    /// `path` is from the statement of the module to the Function.
    fn look_around<G: Grammar + Scopes>(&mut self, look: &Look<'_, 'a, G>, path: &[Node]) {
        let (Some(top), Some(function)) = (path.first(), path.last()) else {
            return;
        };
        let ids: HashSet<usize> = path.iter().map(Node::id).collect();
        let is_around = |node: Node| {
            !look.grammar.is_function(node) || (ids.contains(&node.id()) && node != *function)
        };
        let mut found = vec![];
        look.walk(look.grammar.declared(*top), is_around, |binding, scope| {
            let bound = match binding.means {
                Means::Function(node, _) => OfOuter::Function(scope.byte_range(), look.name(node)),
                _ => OfOuter::Other,
            };
            found.push((binding.name.map(|it| it.byte_range()), bound));
        });
        for (name, bound) in found {
            match name.and_then(|name| look.text(name)) {
                Some(name) => {
                    let bound = match self.outer.contains_key(name) {
                        true => OfOuter::Other,
                        false => bound,
                    };
                    self.outer.insert(name, bound);
                }
                None => self.has_unknown = true,
            }
        }
    }

    /// Where the code of a call is.
    pub(super) fn called<G: Scopes>(&self, grammar: &G, source: &[u8], by: &By) -> Called {
        let (By::Name(bytes) | By::Through(bytes)) = by else {
            return match by {
                By::Package if !self.has_error => Called::Imported,
                _ => Called::NotKnown,
            };
        };
        let Some(name) = text(grammar, source, bytes.clone()).filter(|_| !self.has_unknown) else {
            return Called::NotKnown;
        };
        if self.assigned.contains(name) {
            return Called::NotKnown;
        }
        let module = self
            .modules
            .partition_point(|module| module.end <= bytes.start);
        let module = self.modules.get(module);
        if module.is_some_and(|module| module.contains(&bytes.start)) {
            return Called::NotKnown;
        }
        let is_bare = matches!(by, By::Name(_));
        match self.own.get(name) {
            Some(Own::Function(within)) if is_bare && within.contains(&bytes.start) => {
                return Called::InFunction;
            }
            Some(_) => return Called::NotKnown,
            None => {}
        }
        let in_file =
            |name: &str| QualifiedName::new(name).map_or(Called::NotKnown, Called::InFile);
        match self.outer.get(name) {
            Some(OfOuter::Function(within, Some(name)))
                if is_bare && within.contains(&bytes.start) =>
            {
                return in_file(name);
            }
            Some(_) => return Called::NotKnown,
            None => {}
        }
        // A `use` may bring in only a module or a Type. Then such a name still means what it always
        // does, and any other name has to come from another `use`.
        let is_there = is_bare && grammar.is_always_there(name);
        match self.brought.means(name, is_bare) {
            Some(OfModule::Imported) if !is_there => Called::Imported,
            Some(OfModule::Function(Some(name))) if is_bare => in_file(name),
            _ => Called::NotKnown,
        }
    }
}

fn text<'a, G: Scopes>(grammar: &G, source: &'a [u8], bytes: Range<usize>) -> Option<&'a [u8]> {
    let name = grammar.bare(source.get(bytes)?);
    grammar.is_plain(name).then_some(name)
}

/// The conditions, as they are written, that a Function stands behind itself, or something that it
/// stands in. Wherever it is there, they are met.
type Held<'a> = HashSet<&'a [u8]>;

/// The nodes from the top of the File to this one, both included.
fn path_to<'a, 't, G: Scopes>(
    grammar: &G,
    source: &'a [u8],
    file: Node<'t>,
    to: Node<'t>,
) -> (Vec<Node<'t>>, Held<'a>) {
    let mut path = vec![];
    let mut held = Held::new();
    let mut before = vec![];
    let mut cursor = file.walk();
    loop {
        let node = cursor.node();
        if node.end_byte() < to.end_byte() || node.start_byte() > to.start_byte() {
            match grammar.is_condition(node, source) {
                Some(true) if grammar.is_same_everywhere(node, source) => {
                    before.extend(source.get(node.byte_range()));
                }
                Some(false) => before.clear(),
                _ => {}
            }
            if !cursor.goto_next_sibling() {
                return (vec![], held);
            }
            continue;
        }
        held.extend(before.drain(..));
        path.push(node);
        if node == to || !cursor.goto_first_child() {
            return (path, held);
        }
    }
}

/// What everything that is asked of the File needs.
pub(super) struct Look<'g, 'a, G> {
    pub(super) grammar: &'g G,
    source: &'a [u8],
    held: Held<'a>,
    /// The names that the Functions of the File have, by their nodes.
    named: HashMap<usize, Option<&'a str>>,
}

impl<'a, G: Scopes> Look<'_, 'a, G> {
    /// None if it can be written in two ways.
    pub(super) fn text(&self, bytes: Range<usize>) -> Option<&'a [u8]> {
        text(self.grammar, self.source, bytes)
    }

    /// What the File calls this Function, if it has a name.
    pub(super) fn name(&self, function: Node) -> Option<&'a str> {
        self.named.get(&function.id()).copied().flatten()
    }

    /// Whether what comes behind this node may not be there.
    fn after(&self, node: Node, may_not_be: bool) -> bool {
        let is_held = || {
            let written = self.source.get(node.byte_range());
            written.is_some_and(|it| self.held.contains(it))
        };
        match self.grammar.is_condition(node, self.source) {
            Some(true) => may_not_be || !is_held(),
            Some(false) => false,
            None => may_not_be,
        }
    }

    pub(super) fn made<'t>(&self, statement: Node<'t>) -> Made<'t> {
        self.grammar.made(statement, self.source)
    }

    pub(super) fn is_seen_outside(&self, statement: Node) -> Seen {
        self.grammar.is_seen_outside(statement, self.source)
    }

    /// Tells of each statement in the body of a module, and whether what it declares may not be
    /// there.
    pub(super) fn each_statement<'t>(&self, body: Node<'t>, mut tell: impl FnMut(Node<'t>, bool)) {
        let mut may_not_be = false;
        for statement in parts(body) {
            tell(statement, may_not_be);
            may_not_be = self.after(statement, may_not_be);
        }
    }

    /// Tells of all that is bound in this node and of the scope that it is bound in. A Function is
    /// only entered if that is one to enter, but its own name is always told.
    fn walk<'t>(
        &self,
        top: Node<'t>,
        mut is_entered: impl FnMut(Node) -> bool,
        mut tell: impl FnMut(Binding<'t>, Node<'t>),
    ) {
        struct Level<'t> {
            scope: Node<'t>,
            has_members: bool,
            may_not_be: bool,
        }
        let mut cursor = top.walk();
        let mut levels: Vec<Level> = vec![];
        loop {
            let node = cursor.node();
            let level = levels.last_mut();
            let scope = level.as_ref().map_or(top, |level| level.scope);
            // What the top binds is for whoever is around it.
            if let Some(level) = level {
                if !level.has_members {
                    let bound = self.grammar.binds(node).into_iter();
                    bound.for_each(|it| tell(it.if_there(level.may_not_be), scope));
                }
                level.may_not_be = self.after(node, level.may_not_be);
            }
            if is_entered(node) {
                let scope = match self.grammar.is_scope(node) {
                    true => node,
                    false => scope,
                };
                self.grammar
                    .binds_inside(node)
                    .into_iter()
                    .for_each(|it| tell(it, scope));
                if cursor.goto_first_child() {
                    levels.push(Level {
                        scope,
                        has_members: self.grammar.has_members(node),
                        may_not_be: false,
                    });
                    continue;
                }
            }
            if levels.is_empty() {
                return;
            }
            while !cursor.goto_next_sibling() {
                levels.pop();
                if levels.is_empty() || !cursor.goto_parent() {
                    return;
                }
            }
        }
    }
}
