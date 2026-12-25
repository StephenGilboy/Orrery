//! The text from the Repository in an answer, and the parts it is given in (D-99).

use std::fmt::Write;

use service::socket::PullRequestAnswer;

/// The most bytes of content in one part, counted as JSON writes them. Claude Code was seen to put
/// 50,000 characters into the chat and to save one more to a file.
pub const PART_LIMIT: usize = 40_000;

/// Text from the Repository, with one record a line.
///
/// A record starts with words or numbers of ours. No text from the Repository can start one: it
/// stands in a JSON string, or after a bar, and only a newline ends a record.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Content(String);

impl Content {
    /// The title, the number, the sections without empty lines at their end, and the problems.
    /// These are last, because they can differ if the same Pull request is opened again, and then
    /// no part before them moves.
    pub fn of_pull_request(answer: &PullRequestAnswer) -> Self {
        let mut content = Self::default();
        content.record(&format!("Title: {}", quoted(&answer.title)));
        if let Some(number) = answer.number {
            content.record(&format!("Number: {number}"));
        }
        for section in &answer.sections {
            match &section.heading {
                Some(heading) => content.record(&format!("Section {}:", quoted(heading))),
                None => content.record("Section without a heading:"),
            }
            for line in section.text.trim_end_matches('\n').split('\n') {
                content.record(&format!("| {line}"));
            }
        }
        for problem in &answer.problems {
            let (what, place) = (quoted(&problem.what), quoted(&problem.place));
            content.record(&format!(
                "Problem: {what} at {place}, {} times",
                problem.count
            ));
        }
        content
    }

    fn record(&mut self, record: &str) {
        self.0.push_str(record);
        self.0.push('\n');
    }

    /// All of it.
    pub fn text(&self) -> &str {
        &self.0
    }

    /// The part with this number, from 1. None if there are fewer.
    pub fn part(&self, number: usize) -> Option<Part<'_>> {
        cut(&self.0, PART_LIMIT, number)
    }
}

/// A piece of a content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part<'a> {
    /// What is in it. All parts together are the content.
    pub text: &'a str,
    /// How many there are.
    pub of: usize,
    /// Whether it goes on with a line of the part before.
    pub starts_inside_a_line: bool,
}

/// Cuts a text into parts of at most this many bytes, counted as JSON writes them, and gives the
/// one with this number, from 1. A part ends with a line, unless the line alone is over the limit.
/// An empty text is one part.
///
/// The limit has to be at least 6, the most that one character takes.
pub fn cut(text: &str, limit: usize, number: usize) -> Option<Part<'_>> {
    let mut found = None;
    let (mut start, mut of) = (0, 0);
    while start < text.len() || of == 0 {
        let rest = text.get(start..)?;
        let part = rest.get(..end_of_part(rest, limit))?;
        of += 1;
        if of == number {
            found = Some((start, part));
        }
        start += part.len();
    }
    let (start, part) = found?;
    Some(Part {
        text: part,
        of,
        starts_inside_a_line: !text.get(..start)?.ends_with('\n') && start > 0,
    })
}

fn end_of_part(rest: &str, limit: usize) -> usize {
    let mut size = 0;
    let mut end_of_line = None;
    for (at, c) in rest.char_indices() {
        size += size_in_json(c);
        // The first is always taken, or there would be no end of parts.
        if size > limit && at > 0 {
            return end_of_line.unwrap_or(at);
        }
        if c == '\n' {
            end_of_line = Some(at + 1);
        }
    }
    rest.len()
}

/// How many bytes `serde_json` writes for it in a string.
fn size_in_json(c: char) -> usize {
    match c {
        '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
        '\0'..='\u{1f}' => 6,
        _ => c.len_utf8(),
    }
}

/// As a JSON string, so that a newline in it ends no record and a quote not the text.
pub(crate) fn quoted(text: &str) -> String {
    let mut quoted = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => quoted.extend(['\\', c]),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            // Writing to a text doesn't fail.
            c if c.is_control() => drop(write!(quoted, "\\u{:04x}", u32::from(c))),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}
