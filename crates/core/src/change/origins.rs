//! Which Function of the base a new one comes from (D-183, D-192).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use super::functions::holders::{Part, holders};
use super::lines::LinesError;
use super::lines::order::{Place, in_order};
use crate::model::{FileChange, Function, LineRange, QualifiedName};

/// A File as one Commit has it.
#[derive(Debug, Clone, Copy)]
pub struct FileSide<'a> {
    /// Its Functions, in any order.
    pub functions: &'a [Function],
    /// Its text.
    pub text: &'a [u8],
}

/// Where a Function comes from that only the head has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// The new Function.
    pub function: QualifiedName,
    /// The one in the base that at least half of its lines were in. It is in the same File, or in
    /// the one of the old path if that was renamed.
    pub from: QualifiedName,
    /// Whether the lines have left that one.
    pub kind: OriginKind,
}

/// What became of the lines in the Function that they came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OriginKind {
    /// The head has no Function of the old name in that File, or one with fewer than half of them.
    Moved,
    /// The one of the old name still has at least half of them.
    Copied,
}

/// Where the Functions of a File come from that only the head has, in the order of the head. One
/// comes from the Function of the base that most of its lines were in, if that is at least half of
/// them, and else from none.
///
/// A line of a Function is one with a letter or a digit in its signature or its body, by D-75. It
/// was in a Function of the base if it didn't change and that one had it so there. Of two with as
/// many of the lines it is the one that starts first. A File without Hunks gives none.
///
/// Refuses a Hunk that ends past the last line of its text, and texts that can't be the ones the
/// Hunks came from.
pub fn comes_from(
    file: &FileChange,
    base: FileSide<'_>,
    head: FileSide<'_>,
) -> Result<Vec<Origin>, LinesError> {
    if file.hunks().is_empty() {
        return Ok(vec![]);
    }
    let in_base: BTreeSet<_> = base.functions.iter().map(|old| &old.id.name).collect();
    let mut news = BTreeMap::new();
    let mut in_head = TextsOf::new();

    let (mut old_holders, mut new_holders) = (base.holders(), head.holders());
    for line in in_order(file, base.text, head.text)? {
        let (is_old, is_new) = match line.place {
            Place::Base(_) => (true, false),
            Place::Head(_) => (false, true),
            Place::Both { .. } => (true, true),
        };
        let old = is_old.then(|| old_holders.next()).flatten().flatten();
        let new = is_new.then(|| new_holders.next()).flatten().flatten();
        let Some(new) = new.filter(|_| counts(line.bytes)) else {
            continue;
        };
        let (name, text) = (&new.id.name, line.bytes.trim_ascii());
        *in_head.entry((name, text)).or_default() += 1;
        if !in_base.contains(name) {
            let new = news.entry(name).or_insert_with(|| New::of(new));
            new.lines += 1;
            if let Some(old) = old {
                let from = new.from.entry(&old.id.name).or_insert((old, vec![]));
                from.1.push(text);
            }
        }
    }

    let mut news: Vec<_> = news.into_values().collect();
    news.sort_by_key(|new| from_the_top(new.function));
    let origins = news.into_iter().filter_map(|new| new.origin(&in_head));
    Ok(origins.collect())
}

/// How often each Function has a line with this text.
type TextsOf<'a> = BTreeMap<(&'a QualifiedName, &'a [u8]), usize>;

/// A Function that only the head has.
struct New<'a> {
    function: &'a Function,
    /// How many lines it has.
    lines: usize,
    /// Those that were in a Function of the base, by the name of that one.
    from: BTreeMap<&'a QualifiedName, (&'a Function, Vec<&'a [u8]>)>,
}

impl<'a> New<'a> {
    fn of(function: &'a Function) -> Self {
        Self {
            function,
            lines: 0,
            from: BTreeMap::new(),
        }
    }

    fn origin(self, in_head: &TextsOf<'_>) -> Option<Origin> {
        let most =
            |(old, texts): &(&'a Function, Vec<_>)| (Reverse(texts.len()), from_the_top(old));
        let (old, texts) = self.from.into_values().min_by_key(most)?;
        if 2 * texts.len() < self.lines {
            return None;
        }

        let from = &old.id.name;
        let mut came = BTreeMap::<&[u8], usize>::new();
        for text in &texts {
            *came.entry(text).or_default() += 1;
        }
        let still_there = came.into_iter().map(|(text, times)| {
            let now = in_head.get(&(from, text)).copied();
            now.unwrap_or_default().min(times)
        });
        let kind = match 2 * still_there.sum::<usize>() < texts.len() {
            true => OriginKind::Moved,
            false => OriginKind::Copied,
        };
        Some(Origin {
            function: self.function.id.name.clone(),
            from: from.clone(),
            kind,
        })
    }
}

/// The order of the Functions of a File: down from its top, the outer one before the inner one. Two
/// with the same lines stay in the order of the map they are from, which is by name.
fn from_the_top(function: &Function) -> impl Ord + use<> {
    let lines = function.lines;
    (lines.first(), Reverse(lines.last()))
}

impl<'a> FileSide<'a> {
    /// For each line of the text the Function that has it in its signature or its body.
    fn holders(self) -> impl Iterator<Item = Option<&'a Function>> {
        let lines = self.text.split_inclusive(|byte| *byte == b'\n').count();
        // No File has more lines than can be counted.
        let all = u32::try_from(lines).ok();
        let all = all.and_then(|last| LineRange::new(1, last).ok());
        let holders = holders(self.functions, all.into_iter());
        holders.map(|(_, holder)| {
            let (function, part) = holder?;
            (part != Part::Doc).then_some(function)
        })
    }
}

/// Whether there is a letter or a digit in it, of any script.
fn counts(line: &[u8]) -> bool {
    let mut texts = line.utf8_chunks().map(|chunk| chunk.valid());
    texts.any(|text| text.contains(char::is_alphanumeric))
}
