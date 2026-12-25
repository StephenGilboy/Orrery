use std::fmt;
use std::num::NonZeroU64;

/// The number a pull request has on GitHub.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PullRequestNumber(NonZeroU64);

impl PullRequestNumber {
    /// Any number but zero.
    pub const fn new(number: NonZeroU64) -> Self {
        Self(number)
    }

    /// The number itself.
    pub fn get(self) -> u64 {
        self.0.get()
    }
}

impl fmt::Display for PullRequestNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A heading of the merge template, in the template's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Heading {
    /// What the change is for.
    Intent,
    /// What is different after it.
    WhatChanged,
    /// The reasoning behind it.
    Why,
    /// What was considered about security.
    Security,
    /// How it is tested.
    Tests,
    /// Who reviewed it, and what comes after that.
    Reviews,
}

impl Heading {
    const ALL: [Self; 6] = [
        Self::Intent,
        Self::WhatChanged,
        Self::Why,
        Self::Security,
        Self::Tests,
        Self::Reviews,
    ];

    /// The line that opens its section.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Intent => "Intent",
            Self::WhatChanged => "What changed",
            Self::Why => "Why",
            Self::Security => "Security",
            Self::Tests => "Tests",
            Self::Reviews => "Reviews",
        }
    }
}

/// How many bytes of a message are looked at for a list. The message of a Commit that can be
/// opened has no more (D-94).
const LOOKED_AT: usize = 2_000_000;

/// The longest title, in characters.
const LONGEST: usize = 1_000;

/// The subject of a Commit without its number: one line, with no white space at its ends.
///
/// It is text from the Repository and may hold any other character. One with over 1,000 is cut
/// and ends in `…`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title(String);

impl Title {
    fn new(line: &str) -> Self {
        if line.chars().nth(LONGEST).is_none() {
            return Self(line.to_owned());
        }
        Self(line.chars().take(LONGEST - 1).chain(['…']).collect())
    }

    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A part of a message's body. It is text from the Repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    heading: Option<Heading>,
    text: String,
}

impl Section {
    /// None for what stands before the first heading. That is all of a body in no known shape.
    pub fn heading(&self) -> Option<Heading> {
        self.heading
    }

    /// Everything below the heading, blank lines too.
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// What the message of a Commit says (D-78).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Its subject. Empty if there is no message.
    pub title: Title,
    /// The number at the end of the subject.
    pub number: Option<PullRequestNumber>,
    /// The body. Empty if there is none.
    pub sections: Vec<Section>,
}

impl Message {
    /// What a message says, from its bytes. Those that are not UTF-8 become replacement
    /// characters.
    pub fn read(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let (subject, rest) = split(&text);
        let (title, number) = numbered(&subject);
        Self {
            title,
            number,
            sections: sections(after_blank_lines(rest)),
        }
    }

    /// The title and the number alone, from the start of the message. No number if the subject
    /// goes on after that.
    pub(super) fn read_subject(bytes: &[u8]) -> (Title, Option<PullRequestNumber>) {
        let start = bytes.get(..LOOKED_AT).unwrap_or(bytes);
        let text = String::from_utf8_lossy(start);
        let (subject, rest) = split(&text);
        // A line that is blank so far may not be.
        if start.len() < bytes.len() && !rest.contains('\n') {
            return (Title::new(subject.trim()), None);
        }
        numbered(&subject)
    }
}

/// The subject, which is the first paragraph on one line with a space behind, as in git's own
/// list, and what follows it. That is nothing, or starts with a blank line.
fn split(text: &str) -> (String, &str) {
    let mut rest = after_blank_lines(text);
    let mut subject = String::new();
    while let Some(line) = rest.split_inclusive('\n').next()
        && !line.trim().is_empty()
    {
        subject.push_str(line.trim_end());
        subject.push(' ');
        rest = rest.get(line.len()..).unwrap_or_default();
    }
    (subject, rest)
}

fn after_blank_lines(text: &str) -> &str {
    let blank = text.split_inclusive('\n');
    let blank = blank.take_while(|line| line.trim().is_empty());
    let length = blank.map(str::len).sum::<usize>();
    text.get(length..).unwrap_or_default()
}

/// Takes ` (#12)` off the end of a subject. GitHub writes it after a title and in no other way.
fn numbered(subject: &str) -> (Title, Option<PullRequestNumber>) {
    let subject = subject.trim();
    let found = subject.strip_suffix(')').and_then(|rest| {
        let (title, digits) = rest.rsplit_once(" (#")?;
        // To parse alone would take a plus sign and zeros in front.
        let plain = digits.starts_with(|first| matches!(first, '1'..='9'));
        let number = digits.parse().ok().filter(|_| plain)?;
        Some((title, PullRequestNumber(number)))
    });
    match found {
        Some((title, number)) => (Title::new(title.trim_end()), Some(number)),
        None => (Title::new(subject), None),
    }
}

/// Cuts a body at its headings. A heading that is out of the template's order or comes again is
/// a line like any other.
fn sections(body: &str) -> Vec<Section> {
    let mut sections = Vec::new();
    let mut open = Section {
        heading: None,
        text: String::new(),
    };
    for line in body.split_inclusive('\n') {
        let heading = Heading::ALL
            .into_iter()
            .find(|heading| line.trim_end() == heading.as_str() && Some(*heading) > open.heading);
        if heading.is_some() {
            let text = String::new();
            sections.push(std::mem::replace(&mut open, Section { heading, text }));
        } else {
            open.text.push_str(line);
        }
    }
    sections.push(open);
    // Nothing may stand before the first heading.
    sections.retain(|section| section.heading.is_some() || !section.text.is_empty());
    sections
}
