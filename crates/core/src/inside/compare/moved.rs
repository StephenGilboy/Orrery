//! Whether a moved Function changed in something that nothing drawn of it shows (D-183, D-192).

use super::ComparedInside;
use crate::model::Function;

/// A Function and the text of its File in one Commit.
#[derive(Debug, Clone, Copy)]
pub struct Written<'a> {
    /// The Function as the Indexer has it there.
    pub function: &'a Function,
    /// The whole text of the File that it is in.
    pub text: &'a [u8],
}

impl ComparedInside {
    /// Whether the two, one under its old name and one under its new one, differ in something that
    /// is not drawn. Ask it only if both could be taken apart: otherwise nobody knows (D-176).
    /// It goes through both texts down to the Function, so it is for the one that is open and not
    /// for all of a File.
    pub fn moved_hides_a_change(&self, base: Written<'_>, head: Written<'_>) -> bool {
        !self.draws_a_difference()
            && (self.something_else
                || self.leaves_out_a_difference()
                || differs_in_more_than_its_name(base, head))
    }
}

fn differs_in_more_than_its_name(base: Written<'_>, head: Written<'_>) -> bool {
    let codes = (base.code(), head.code());
    let (Ok(old), Ok(new)) = (str::from_utf8(codes.0), str::from_utf8(codes.1)) else {
        return codes.0 != codes.1;
    };
    let (old, new) = (tokens(old), tokens(new));
    let names = (base.own_name(), head.own_name());
    let mut pairs = old.iter().zip(&new);
    old.len() != new.len() || pairs.any(|(old, new)| old != new && (*old, *new) != names)
}

impl<'a> Written<'a> {
    /// All lines of it but its doc comment, from the signature to the end.
    fn code(self) -> &'a [u8] {
        let lines = self.function.lines;
        let first = lines.signature().or(lines.body());
        let above = first.map_or(0, |code| code.first().get() as usize - 1);
        let mut rest = self.text.split_inclusive(|byte| *byte == b'\n');
        let start: usize = rest.by_ref().take(above).map(<[u8]>::len).sum();
        let rest = rest.take(lines.last().get() as usize - above);
        let length: usize = rest.map(<[u8]>::len).sum();
        &self.text[start..start + length]
    }

    /// The last word of its name, without the `#2` of a second one.
    fn own_name(self) -> &'a str {
        let name = self.function.id.name.as_str();
        let name = match name.rsplit_once('#') {
            Some((first, nth)) if nth.bytes().all(|byte| byte.is_ascii_digit()) => first,
            _ => name,
        };
        let mut words = name.rsplit(|letter| !is_of_a_word(letter));
        words.find(|word| !word.is_empty()).unwrap_or_default()
    }
}

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '_' | '$')
}

/// The words and single signs of this code, without the spaces between them and without a comma
/// before a closing bracket, which a formatter adds when it breaks a line.
fn tokens(code: &str) -> Vec<&str> {
    let mut tokens = vec![];
    let mut rest = code.trim_start();
    while let Some(first) = rest.chars().next() {
        let end = match is_of_a_word(first) {
            true => rest.find(|letter| !is_of_a_word(letter)),
            false => Some(first.len_utf8()),
        };
        let (token, behind) = rest.split_at(end.unwrap_or(rest.len()));
        if matches!(token, ")" | "]" | "}" | ">") {
            tokens.pop_if(|before| *before == ",");
        }
        tokens.push(token);
        rest = behind.trim_start();
    }
    tokens
}
