//! Bodies made at random, and what the calls in them must say, worked out while they are written
//! and not from the code (D-198).

use proptest::prelude::*;

use super::called::said;
use core_rules::inside::Inside;

pub const NAMES: [&str; 3] = ["aa", "bb", "cc"];

/// A statement. A number is one of [`NAMES`].
#[derive(Debug, Clone)]
pub enum Stmt {
    Call(usize),
    /// Binds it to something that is no closure.
    Value(usize),
    Closure(usize),
    Function(usize, Vec<Stmt>),
    Block(Vec<Stmt>),
    /// The body of a loop that binds it.
    Loop(usize, Vec<Stmt>),
    /// What is done where a pattern holds that binds it.
    Pattern(usize, Vec<Stmt>),
    /// A closure that takes it, given to a call of something else.
    Callback(usize, Vec<Stmt>),
}

/// What the module has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Function(usize),
    Import(usize),
    Other(usize),
}

pub fn any_body() -> impl Strategy<Value = Vec<Stmt>> {
    let name = || 0..NAMES.len();
    let leaf = prop_oneof![
        6 => name().prop_map(Stmt::Call),
        1 => name().prop_map(Stmt::Value),
        2 => name().prop_map(Stmt::Closure),
    ];
    let stmt = leaf.prop_recursive(4, 24, 4, move |inner| {
        let body = || proptest::collection::vec(inner.clone(), 0..4);
        prop_oneof![
            1 => (name(), body()).prop_map(|(name, body)| Stmt::Function(name, body)),
            3 => body().prop_map(Stmt::Block),
            1 => (name(), body()).prop_map(|(name, body)| Stmt::Loop(name, body)),
            1 => (name(), body()).prop_map(|(name, body)| Stmt::Pattern(name, body)),
            1 => (name(), body()).prop_map(|(name, body)| Stmt::Callback(name, body)),
        ]
    });
    proptest::collection::vec(stmt, 1..6)
}

pub fn any_items() -> impl Strategy<Value = Vec<Item>> {
    let one = (0..3, 0..NAMES.len()).prop_map(|(kind, name)| match kind {
        0 => Item::Function(name),
        1 => Item::Import(name),
        _ => Item::Other(name),
    });
    proptest::collection::vec(one, 0..5)
}

/// Something that binds a name: which, whether it is a closure or a Function, the block that it
/// is in and from which line on.
struct Bound {
    name: usize,
    is_function: bool,
    block: usize,
    from: usize,
}

/// A call: of what, on which line and in which blocks.
struct Made {
    name: usize,
    line: usize,
    blocks: Vec<usize>,
}

/// Writes a body, one statement on a line, and keeps what binds and what is called.
#[derive(Default)]
struct Writer {
    lines: Vec<String>,
    blocks: Vec<usize>,
    so_many: usize,
    bound: Vec<Bound>,
    made: Vec<Made>,
    /// In an inner Function nothing counts.
    is_inner: usize,
}

/// How a language writes a statement: the line before what is in it, and the line behind.
pub type Written = fn(&Stmt, &str) -> (String, &'static str);

impl Writer {
    fn bind(&mut self, name: usize, is_function: bool, from: usize) {
        let block = *self.blocks.last().unwrap();
        if self.is_inner == 0 {
            self.bound.push(Bound {
                name,
                is_function,
                block,
                from,
            });
        }
    }

    fn within(&mut self, takes: Option<usize>, body: &[Stmt], written: Written) {
        self.so_many += 1;
        self.blocks.push(self.so_many);
        takes.iter().for_each(|&name| self.bind(name, false, 0));
        body.iter().for_each(|stmt| self.write(stmt, written));
        self.blocks.pop();
    }

    fn write(&mut self, stmt: &Stmt, written: Written) {
        let line = self.lines.len() + 1;
        let name = match stmt {
            Stmt::Block(_) => "",
            Stmt::Call(name) | Stmt::Value(name) | Stmt::Closure(name) => NAMES[*name],
            Stmt::Function(name, _) | Stmt::Loop(name, _) => NAMES[*name],
            Stmt::Pattern(name, _) | Stmt::Callback(name, _) => NAMES[*name],
        };
        let (before, behind) = written(stmt, name);
        self.lines.push(before);
        match stmt {
            Stmt::Call(name) if self.is_inner == 0 => {
                let blocks = self.blocks.clone();
                self.made.push(Made {
                    name: *name,
                    line,
                    blocks,
                });
            }
            Stmt::Call(_) => {}
            Stmt::Value(name) => self.bind(*name, false, 0),
            Stmt::Closure(name) => self.bind(*name, true, line),
            Stmt::Function(name, body) => {
                self.bind(*name, true, 0);
                self.is_inner += 1;
                self.within(None, body, written);
                self.is_inner -= 1;
            }
            Stmt::Block(body) => self.within(None, body, written),
            Stmt::Loop(name, body) | Stmt::Pattern(name, body) | Stmt::Callback(name, body) => {
                self.within(Some(*name), body, written);
            }
        }
        if !behind.is_empty() {
            self.lines.push(behind.to_owned());
        }
    }
}

/// The Function `f` with this body, and what the call on each line must say. `is_seen_above` is
/// whether a closure's name means it above its line too.
pub fn write(
    (first, last): (&str, &str),
    body: &[Stmt],
    items: &[Item],
    is_seen_above: bool,
    written: Written,
) -> (String, Vec<(u32, String)>) {
    let mut writer = Writer::default();
    writer.lines.push(first.to_owned());
    writer.within(None, body, written);
    writer.lines.push(last.to_owned());
    let expected = writer.made.iter().map(|made| {
        let own: Vec<_> = writer
            .bound
            .iter()
            .filter(|it| it.name == made.name)
            .collect();
        let answer = match own[..] {
            [] => of_module(items, made.name),
            [one]
                if one.is_function
                    && made.blocks.contains(&one.block)
                    && (is_seen_above || one.from < made.line) =>
            {
                "in this Function".to_owned()
            }
            _ => "not known".to_owned(),
        };
        (made.line as u32, answer)
    });
    let expected = expected.collect();
    (writer.lines.join("\n"), expected)
}

fn of_module(items: &[Item], name: usize) -> String {
    let is_it = |item: &&Item| match item {
        Item::Function(it) | Item::Import(it) | Item::Other(it) => *it == name,
    };
    let of: Vec<_> = items.iter().filter(is_it).collect();
    match of[..] {
        [Item::Function(_)] => format!("in this File, {}", NAMES[name]),
        [] => "not known".to_owned(),
        _ if of.iter().all(|it| matches!(it, Item::Import(_))) => "imported".to_owned(),
        _ => "not known".to_owned(),
    }
}

/// What the calls of [`NAMES`] say, each with its line.
pub fn found(inside: &Inside) -> Vec<(u32, String)> {
    let calls = inside
        .in_order()
        .filter(|step| NAMES.contains(&step.name.as_str()));
    let mut calls: Vec<_> = calls
        .map(|step| {
            (
                step.lines.first().get(),
                said(step.called.as_ref().unwrap()),
            )
        })
        .collect();
    calls.sort();
    calls
}
