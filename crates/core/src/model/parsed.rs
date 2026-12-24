use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{
    Content, Function, FunctionId, FunctionLines, LineCount, LineRange, ModelError, QualifiedName,
    RepoPath,
};

/// How many places in a File an Indexer could not make sense of.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct ErrorCount(u32);

impl ErrorCount {
    /// Any number is a count.
    pub const fn new(errors: u32) -> Self {
        Self(errors)
    }

    /// The number itself.
    pub fn get(self) -> u32 {
        self.0
    }

    fn one_more(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

/// A Function as it stands in the cache: without its path, since the same bytes can be at two.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedFunction {
    /// Its name in the File.
    pub name: QualifiedName,
    /// Where it stands in the File.
    pub lines: FunctionLines,
    /// Whether it is a test.
    pub is_test: bool,
}

impl ParsedFunction {
    /// Refuses an empty name and what [`FunctionLines::new`] refuses.
    pub fn new(
        name: &str,
        doc: Option<LineRange>,
        signature: Option<LineRange>,
        body: Option<LineRange>,
        is_test: bool,
    ) -> Result<Self, ModelError> {
        Ok(Self {
            name: QualifiedName::new(name)?,
            lines: FunctionLines::new(doc, signature, body)?,
            is_test,
        })
    }
}

/// What an Indexer makes of one File's bytes, and what the cache keeps (D-45).
///
/// Its Functions are in the order of the source. Each lies inside the File, and no two have one
/// name. A File that is not text has no lines, no errors and no Functions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawParsedFile")]
pub struct ParsedFile {
    content: Content,
    lines: LineCount,
    parse_errors: ErrorCount,
    functions: Vec<ParsedFunction>,
}

impl ParsedFile {
    /// Decides from the bytes whether the File is text and counts its lines. If it isn't text,
    /// the Functions and errors are dropped.
    ///
    /// Hand in the Functions that were refused as well. A refused one, one that lies past the
    /// last line and one whose name an earlier one has are left out, and each adds an error.
    pub fn read(
        bytes: &[u8],
        functions: impl IntoIterator<Item = Result<ParsedFunction, ModelError>>,
        parse_errors: ErrorCount,
    ) -> Self {
        let mut file = Self {
            content: Content::of(bytes),
            lines: LineCount::of(bytes),
            parse_errors: ErrorCount::default(),
            functions: Vec::new(),
        };
        if file.content != Content::Text {
            return file;
        }
        file.parse_errors = parse_errors;
        let mut names = BTreeSet::new();
        for function in functions {
            match function.and_then(|function| check(function, file.lines, &mut names)) {
                Ok(function) => file.functions.push(function),
                Err(_) => file.parse_errors = file.parse_errors.one_more(),
            }
        }
        file.sorted()
    }

    /// A File no Indexer knows: its content and its lines.
    pub fn plain(bytes: &[u8]) -> Self {
        Self::read(bytes, [], ErrorCount::default())
    }

    /// A File that was too large to be read.
    pub fn too_large() -> Self {
        Self {
            content: Content::TooLarge,
            lines: LineCount::ZERO,
            parse_errors: ErrorCount::default(),
            functions: Vec::new(),
        }
    }

    /// Text, binary or too large.
    pub fn content(&self) -> Content {
        self.content
    }

    /// How many lines it has.
    pub fn lines(&self) -> LineCount {
        self.lines
    }

    /// How many places could not be parsed, refused Functions included.
    pub fn parse_errors(&self) -> ErrorCount {
        self.parse_errors
    }

    /// Its Functions, in the order of the source.
    pub fn functions(&self) -> &[ParsedFunction] {
        &self.functions
    }

    /// Its Functions as those of a File at this path.
    pub fn functions_at(&self, path: &RepoPath) -> Vec<Function> {
        let at_path = |function: &ParsedFunction| Function {
            id: FunctionId {
                path: path.clone(),
                name: function.name.clone(),
            },
            lines: function.lines,
            is_test: function.is_test,
        };
        self.functions.iter().map(at_path).collect()
    }

    fn sorted(mut self) -> Self {
        self.functions
            .sort_by(|a, b| (a.lines.first(), &a.name).cmp(&(b.lines.first(), &b.name)));
        self
    }
}

/// Refuses a Function past the last line, and a name that is there already.
fn check(
    function: ParsedFunction,
    lines: LineCount,
    names: &mut BTreeSet<QualifiedName>,
) -> Result<ParsedFunction, ModelError> {
    if u64::from(function.lines.last().get()) > lines.get() {
        Err(ModelError::FunctionOutsideFile(function.name))
    } else if !names.insert(function.name.clone()) {
        Err(ModelError::FunctionTwice(function.name))
    } else {
        Ok(function)
    }
}

#[derive(Deserialize)]
struct RawParsedFile {
    content: Content,
    lines: LineCount,
    parse_errors: ErrorCount,
    functions: Vec<ParsedFunction>,
}

impl TryFrom<RawParsedFile> for ParsedFile {
    type Error = ModelError;

    /// Refuses what [`ParsedFile::read`] would leave out: it was right when it was written.
    fn try_from(raw: RawParsedFile) -> Result<Self, ModelError> {
        let nothing_found = raw.lines == LineCount::ZERO
            && raw.parse_errors == ErrorCount::default()
            && raw.functions.is_empty();
        match raw.content {
            Content::Text => {}
            Content::Binary | Content::TooLarge if nothing_found => {}
            Content::Binary | Content::TooLarge => return Err(ModelError::ParsedWithoutText),
            Content::Link | Content::Submodule => return Err(ModelError::NeverParsed),
        }
        let mut names = BTreeSet::new();
        let functions = raw.functions.into_iter();
        let file = Self {
            content: raw.content,
            lines: raw.lines,
            parse_errors: raw.parse_errors,
            functions: functions
                .map(|function| check(function, raw.lines, &mut names))
                .collect::<Result<_, _>>()?,
        };
        Ok(file.sorted())
    }
}
