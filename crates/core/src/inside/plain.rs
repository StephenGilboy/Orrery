//! The value that a walk through a Function begins with (D-184).

use std::collections::BTreeSet;

use super::{ComparedInside, Giver, ListedInput};
use crate::model::Side;
use crate::world::Presence;

/// What a Type is called that holds one text, one number, or yes or no (D-180, 4).
const PLAIN: [&str; 22] = [
    "String", "str", "char", "bool", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16",
    "u32", "u64", "u128", "usize", "f32", "f64", "string", "number", "bigint", "boolean",
];

impl ComparedInside {
    /// The first of what goes in that a step of this Commit uses and whose Type as written is
    /// plain: text, a number, or yes and no, also as a reference or an option of one. If there is
    /// none, the first that a step uses. None if no step uses any.
    pub fn first_value(&self, side: Side) -> Option<ListedInput> {
        let of_other = match side {
            Side::Base => Presence::OnlyHead,
            Side::Head => Presence::OnlyBase,
        };
        let uses = self.uses.iter().filter(|line| line.presence != of_other);
        let used = uses.filter_map(|line| match line.giver {
            Giver::Input(input) => Some(input),
            Giver::Step(_) => None,
        });
        let used: BTreeSet<_> = used.collect();
        let is_plain_here = |input: &&ListedInput| {
            let input = self.takes.get(input.get() as usize - 1);
            let input = input.and_then(|it| it.sides().on(side));
            let written = input.and_then(|it| it.written_type.as_ref());
            written.is_some_and(|written| is_plain(written.as_str()))
        };
        used.iter().find(is_plain_here).or(used.first()).copied()
    }
}

/// Whether nothing is in this Type but plain ones, nothing, options of them and references. An
/// alias isn't, since the Core doesn't know what it stands for.
fn is_plain(written: &str) -> bool {
    let is_of_name = |letter: char| letter.is_alphanumeric() || letter == '_';
    let mut rest = written.trim_start();
    let mut has_plain = false;
    while let Some(first) = rest.chars().next() {
        let end = match rest.strip_prefix('\'') {
            // A lifetime, and not a text.
            Some(name) => 1 + name.find(|it| !is_of_name(it)).unwrap_or(name.len()),
            None => rest.find(|it| !is_of_name(it)).unwrap_or(rest.len()),
        };
        let (word, behind) = rest.split_at(end.max(first.len_utf8()));
        match word {
            "&" | "|" | "(" | ")" | ">" | "mut" | "undefined" | "null" => rest = behind,
            "Option" => match behind.trim_start().strip_prefix('<') {
                Some(inner) => rest = inner,
                None => return false,
            },
            word if word.len() > 1 && word.starts_with('\'') => rest = behind,
            word if PLAIN.contains(&word) => {
                has_plain = true;
                rest = behind;
            }
            _ => return false,
        }
        rest = rest.trim_start();
    }
    has_plain
}
