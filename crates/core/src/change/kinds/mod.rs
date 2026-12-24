//! What a File is for: its Kind.
//!
//! The path alone decides, by a list of rules in which the first match wins (D-16). In slice 1a
//! the list is the built-in one, [`KindRules::default`] (D-48).

use crate::model::{Kind, RepoPath};

/// What a rule looks for in a File's path. Case counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pattern {
    /// A segment of the path that is exactly this. The File's own name is one too, so a File
    /// that is itself named `test` has the segment `test`.
    Segment(String),
    /// What the File's name ends in.
    NameEnd(String),
}

impl Pattern {
    fn matches(&self, path: &RepoPath) -> bool {
        match self {
            Self::Segment(text) => path.as_str().split('/').any(|segment| segment == text),
            // The name is the end of the path.
            Self::NameEnd(text) => path.as_str().ends_with(text),
        }
    }
}

/// Files whose path matches the pattern have this Kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindRule {
    /// What the rule looks for.
    pub pattern: Pattern,
    /// The Kind it gives.
    pub kind: Kind,
}

/// A list of rules, in the order they are tried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindRules(Vec<KindRule>);

impl KindRules {
    /// Keeps the order. With no rules every File is code.
    pub fn new(rules: Vec<KindRule>) -> Self {
        Self(rules)
    }

    /// The Kind of the File at this path: that of the first rule that matches, and code if none
    /// does.
    ///
    /// A File of a Diff is judged by its path in the head, or in the base if it is deleted.
    pub fn kind_of(&self, path: &RepoPath) -> Kind {
        let mut rules = self.0.iter();
        rules
            .find(|rule| rule.pattern.matches(path))
            .map_or(Kind::Code, |rule| rule.kind)
    }
}

/// The built-in list: test folders and the names of tests, then Markdown.
impl Default for KindRules {
    fn default() -> Self {
        let segment = |text: &str| Pattern::Segment(text.to_owned());
        let name_end = |text: &str| Pattern::NameEnd(text.to_owned());
        let rules = [
            (segment("test"), Kind::Tests),
            (segment("tests"), Kind::Tests),
            (name_end(".test.ts"), Kind::Tests),
            (name_end(".spec.ts"), Kind::Tests),
            (name_end("_test.rs"), Kind::Tests),
            (name_end(".md"), Kind::PaperTrail),
        ];
        let rules = rules.map(|(pattern, kind)| KindRule { pattern, kind });
        Self::new(rules.into())
    }
}
