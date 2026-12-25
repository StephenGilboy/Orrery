//! What could not be read or understood in manifests, counted.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use core_rules::model::{Problem, RepoPath};

/// The most characters of a pattern that a problem holds.
const LONGEST_TEXT: usize = 100;

/// Why a manifest, or a part of it, counts for nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Reason {
    /// There are no bytes, or no thread to read them on.
    NotRead,
    NotParsed,
    NoName,
    LongName,
    MembersNotAList,
    MemberNotText,
    NoManifest,
    AbsolutePattern,
    ClimbingPattern,
    OtherPattern,
    Excluded,
}

impl Reason {
    fn words(self) -> &'static str {
        match self {
            Self::NotRead => "it was not read",
            Self::NotParsed => "it does not parse",
            Self::NoName => "it gives its Package no name",
            Self::LongName => "the name of its Package is over 1000 bytes long",
            Self::MembersNotAList => "its members are not a list",
            Self::MemberNotText => "a listed member is not a text",
            Self::NoManifest => "a listed member has no manifest",
            Self::AbsolutePattern => "a member pattern is absolute",
            Self::ClimbingPattern => "a member pattern climbs out with ..",
            Self::OtherPattern => "a member pattern is neither a path nor dir/*",
            Self::Excluded => "its exclude list is not looked at",
        }
    }
}

/// The mistakes of each manifest.
#[derive(Debug, Default)]
pub(super) struct Problems<'a>(BTreeMap<&'a RepoPath, Mistakes>);

/// How often each reason came up in one manifest, and the first text it was about. So a manifest
/// full of mistakes gives a handful of problems.
#[derive(Debug, Default)]
pub(super) struct Mistakes(BTreeMap<Reason, Seen>);

#[derive(Debug, Default)]
struct Seen {
    count: usize,
    first: Option<String>,
}

impl Mistakes {
    /// Adds what happened so many times, which may be none.
    pub(super) fn add(&mut self, reason: Reason, times: usize) {
        self.0.entry(reason).or_default().count += times;
    }

    /// Adds what happened to this pattern.
    pub(super) fn add_text(&mut self, reason: Reason, text: &str) {
        let seen = self.0.entry(reason).or_default();
        seen.count += 1;
        seen.first.get_or_insert_with(|| shown(text));
    }
}

impl<'a> Problems<'a> {
    /// The mistakes of this manifest, to add to.
    pub(super) fn at(&mut self, manifest: &'a RepoPath) -> &mut Mistakes {
        self.0.entry(manifest).or_default()
    }

    /// One problem for each manifest and reason, sorted.
    pub(super) fn into_list(self) -> Vec<Problem> {
        let mut problems = Vec::new();
        for (manifest, mistakes) in self.0 {
            for (reason, seen) in mistakes.0 {
                let count = u32::try_from(seen.count).unwrap_or(u32::MAX);
                let Some(count) = NonZeroU32::new(count) else {
                    continue;
                };
                let words = reason.words();
                problems.push(Problem {
                    what: match seen.first {
                        Some(first) => format!("{words}, the first: {first}"),
                        None => words.to_owned(),
                    },
                    place: manifest.to_string(),
                    count,
                });
            }
        }
        problems.sort_by(|one, other| (&one.place, &one.what).cmp(&(&other.place, &other.what)));
        problems
    }
}

/// The start of a text in quotes, with quotes, line breaks and marks that turn text around escaped.
fn shown(text: &str) -> String {
    match text.char_indices().nth(LONGEST_TEXT) {
        Some((end, _)) => {
            let start = text.get(..end).unwrap_or_default();
            format!("\"{}…\"", start.escape_debug())
        }
        None => format!("\"{}\"", text.escape_debug()),
    }
}
