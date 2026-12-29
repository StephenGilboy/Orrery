//! Which names count at a stop of a value, and where they stand in the code (D-193).

use std::collections::BTreeSet;
use std::ops::Range;

use super::{CodeText, ComparedInside, ComparedStep, Followed, Giver};
use crate::model::Side;
use crate::walk::InnerPath;

/// Words of a pattern that name nothing.
const NO_NAMES: [&str; 4] = ["mut", "ref", "box", "_"];

impl ComparedInside {
    /// The names of what this stop uses of the value, and those that its step gives itself, as the
    /// code of this Commit has them. A giver that the stop stands inside of has none, since what it
    /// is called there isn't known. For a stop of the other Commit it is what this one has of it,
    /// which can be nothing.
    pub fn names_at(&self, stop: &Followed, side: Side) -> BTreeSet<&str> {
        let mut patterns: Vec<&CodeText> = vec![];
        let givers = stop.uses.iter();
        let mut wanted = BTreeSet::from([stop.step]);
        for giver in givers.filter(|giver| !self.is_handed_in(stop, **giver)) {
            match giver {
                Giver::Input(input) => {
                    let input = self.takes.get(input.get() as usize - 1);
                    let input = input.and_then(|input| input.sides().on(side));
                    patterns.extend(input.map(|input| &input.name));
                }
                Giver::Step(step) => {
                    wanted.insert(*step);
                }
            }
        }
        each_step(&self.steps, &mut |step| {
            if wanted.contains(&step.number) {
                let of_side = step.step.sides().on(side);
                patterns.extend(of_side.and_then(|step| step.bound_to.as_ref()));
            }
        });
        patterns.into_iter().flat_map(bound).collect()
    }

    /// Whether this stop stands inside the step that gives it the value. That one then hands
    /// something in and has no result yet.
    pub fn is_handed_in(&self, stop: &Followed, giver: Giver) -> bool {
        let Giver::Step(giver) = giver else {
            return false;
        };
        let numbers = stop.id.numbers();
        let around =
            (1..numbers.len()).filter_map(|end| InnerPath::new(numbers[..end].into()).ok());
        around
            .filter_map(|id| self.step_at(&id))
            .any(|step| step.number == giver)
    }
}

/// These and all in them. It calls itself, and an [`Inside`](super::Inside) is never too deep for
/// that.
pub(crate) fn each_step<'a>(steps: &'a [ComparedStep], see: &mut impl FnMut(&'a ComparedStep)) {
    for step in steps {
        see(step);
        each_step(&step.inside, see);
        for way in &step.ways {
            each_step(&way.steps, see);
        }
    }
}

/// Where one of these names stands in this line of code, as places of its bytes. A name is a whole
/// word there. One behind a `.` or a `#` is a field and none, and one behind `..` is.
pub fn places_of(names: &BTreeSet<&str>, line: &str) -> Vec<Range<usize>> {
    let mut places = vec![];
    let mut at = 0;
    while let Some(first) = line[at..].chars().next() {
        let word = word_at(&line[at..]);
        let place = at..at + word;
        let before = &line[..at];
        let is_field = before.ends_with('.') && !before.ends_with("..");
        if !is_field && !before.ends_with('#') && names.contains(&line[place.clone()]) {
            places.push(place);
        }
        at += word.max(first.len_utf8());
    }
    places
}

/// How many bytes the word has that this begins with. `r#type` is one.
fn word_at(text: &str) -> usize {
    let is_other = |letter: char| !(letter.is_alphanumeric() || matches!(letter, '_' | '$'));
    let end = |text: &str| text.find(is_other).unwrap_or(text.len());
    let word = end(text);
    let raw = text[..word]
        .eq("r")
        .then(|| text[word..].strip_prefix('#').map_or(0, end));
    match raw {
        Some(raw) if raw > 0 => word + 1 + raw,
        _ => word,
    }
}

/// What a pattern is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token<'a> {
    Word(&'a str),
    /// `(`, `[` or `{`.
    Open(char),
    Close(char),
    /// `::`.
    Path,
    /// Any other sign. `..` and `...` are one each, so that neither is taken for a `.`.
    Sign(&'a str),
}

/// Signs that are more than the letters they are made of. The ones with a `=` need no place here:
/// each `=` in brackets passes over what follows, and none of them stands outside.
const LONG_SIGNS: [&str; 3] = ["...", "..", "::"];

fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut tokens = vec![];
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let long = LONG_SIGNS.into_iter().find(|sign| rest.starts_with(sign));
        let (length, token) = match first {
            _ if word_at(rest) > 0 => (word_at(rest), Some(Token::Word(&rest[..word_at(rest)]))),
            '"' | '\'' | '`' => (quoted(rest), Some(Token::Sign("\""))),
            '(' | '[' | '{' => (1, Some(Token::Open(first))),
            ')' | ']' | '}' => (1, Some(Token::Close(first))),
            _ if long == Some("::") => (2, Some(Token::Path)),
            // `xs![i]` in TypeScript is the same target as `xs[i]`.
            '!' => (1, None),
            _ if first.is_whitespace() => (first.len_utf8(), None),
            _ => {
                let length = long.map_or(first.len_utf8(), str::len);
                (length, Some(Token::Sign(&rest[..length])))
            }
        };
        tokens.extend(token);
        rest = &rest[length..];
    }
    tokens
}

/// How many bytes a text in quotes has, with both of them. Without an end it is all there is.
fn quoted(text: &str) -> usize {
    let mut letters = text.char_indices();
    let quote = letters.next().map(|(_, quote)| quote);
    while let Some((at, letter)) = letters.next() {
        if letter == '\\' {
            letters.next();
        } else if Some(letter) == quote {
            return at + letter.len_utf8();
        }
    }
    text.len()
}

/// What stands in one pair of brackets, or in none.
#[derive(Clone, Copy)]
struct Level {
    /// How many names there were before it.
    names: usize,
    /// Whether nothing in it names anything, whatever comes.
    is_dark: bool,
    /// Whether that is so up to the next comma: in a default, or behind a `*`.
    is_passed_over: bool,
}

/// The names that a pattern binds, or those of all targets of an assignment.
fn bound(pattern: &CodeText) -> Vec<&str> {
    let tokens = tokens(pattern.as_str());
    let mut names: Vec<&str> = vec![];
    let mut around: Vec<Level> = vec![];
    let mut level = Level {
        names: 0,
        is_dark: false,
        is_passed_over: false,
    };
    for (at, token) in tokens.iter().enumerate() {
        let before = at.checked_sub(1).map(|at| tokens[at]);
        let next = tokens.get(at + 1).copied();
        let is_dark = level.is_dark || level.is_passed_over;
        match *token {
            Token::Open(bracket) => {
                let is_index = bracket == '[' && is_end_of_value(before);
                around.push(level);
                level = Level {
                    names: names.len(),
                    is_dark: is_dark || is_index,
                    is_passed_over: false,
                };
            }
            Token::Close(bracket) => {
                let is_key = bracket == ']' && next == Some(Token::Sign(":"));
                if is_key || leads_on(next) {
                    names.truncate(level.names);
                }
                // One more than were opened changes nothing.
                level = around.pop().unwrap_or(level);
            }
            Token::Sign("*") => level.is_passed_over = true,
            Token::Sign(",") => level.is_passed_over = false,
            Token::Sign("=") => level.is_passed_over = !around.is_empty(),
            Token::Word(word) if !is_dark => {
                let is_other = matches!(
                    next,
                    Some(Token::Sign(":") | Token::Path | Token::Open('(' | '{'))
                );
                let is_member = matches!(before, Some(Token::Path | Token::Sign("." | "#")));
                let is_type = !around.is_empty() && word.starts_with(char::is_uppercase);
                let is_none = NO_NAMES.contains(&word) || word.starts_with(char::is_numeric);
                if !(is_other || is_member || is_type || is_none || leads_on(next)) {
                    names.push(word);
                }
            }
            Token::Word(_) | Token::Path | Token::Sign(_) => {}
        }
    }
    names
}

/// Whether a `[` behind this begins an index and not a pattern.
fn is_end_of_value(token: Option<Token<'_>>) -> bool {
    match token {
        Some(Token::Word(word)) => !NO_NAMES.contains(&word),
        Some(Token::Close(_)) => true,
        _ => false,
    }
}

/// Whether what stands before this is only the way to a field or to something in a list.
fn leads_on(next: Option<Token<'_>>) -> bool {
    matches!(next, Some(Token::Sign(".") | Token::Open('[')))
}
