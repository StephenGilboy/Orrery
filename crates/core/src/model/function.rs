use serde::{Deserialize, Serialize};

use super::ids::text_of;
use super::{LineCount, LineNumber, LineRange, ModelError, RepoPath};

/// The name of a Function in its File, with what it stands in, such as `Type::method`. It is
/// taken from source text, so any character may be in it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct QualifiedName(String);

impl QualifiedName {
    /// Refuses an empty name.
    pub fn new(text: &str) -> Result<Self, ModelError> {
        text.to_owned().try_into()
    }
}

impl TryFrom<String> for QualifiedName {
    type Error = ModelError;

    fn try_from(text: String) -> Result<Self, ModelError> {
        if text.is_empty() {
            return Err(ModelError::EmptyName);
        }
        Ok(Self(text))
    }
}

text_of!(QualifiedName);

/// What names a Function in a Commit: its File and its name in there.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FunctionId {
    /// The File it is in.
    pub path: RepoPath,
    /// Its name in that File.
    pub name: QualifiedName,
}

/// Which lines of its File a Function's doc comment, signature and body are. They stand in that
/// order, and no line is in two of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawFunctionLines", into = "RawFunctionLines")]
pub struct FunctionLines {
    doc: Option<LineRange>,
    code: Code,
}

/// A signature, a body or both, so that a Function always has a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Code {
    Signature(LineRange),
    Body(LineRange),
    Both(LineRange, LineRange),
}

impl FunctionLines {
    /// Takes the ranges as an Indexer sees them, and settles where the doc overlaps the code,
    /// which is the signature, or the body if there is none (D-66):
    ///
    /// - Code that starts above the doc and ends below it, as with an attribute over `///`
    ///   lines, starts after the doc. The lines above are no part of the Function.
    /// - In any other overlap the shared lines are code. The doc ends above them, or is none if
    ///   nothing of it is left.
    ///
    /// Refuses a Function with neither signature nor body, a doc below the code, and a body that
    /// is not below the signature.
    pub fn new(
        doc: Option<LineRange>,
        signature: Option<LineRange>,
        body: Option<LineRange>,
    ) -> Result<Self, ModelError> {
        let (doc, code) = match (signature, body) {
            (None, None) => return Err(ModelError::NoCode),
            (Some(signature), None) => {
                let (doc, signature) = settle(doc, signature)?;
                (doc, Code::Signature(signature))
            }
            (None, Some(body)) => {
                let (doc, body) = settle(doc, body)?;
                (doc, Code::Body(body))
            }
            (Some(signature), Some(body)) => {
                if body.first() <= signature.last() {
                    return Err(ModelError::PartsOutOfOrder);
                }
                let (doc, signature) = settle(doc, signature)?;
                (doc, Code::Both(signature, body))
            }
        };
        Ok(Self { doc, code })
    }

    /// The doc comment above it.
    pub fn doc(self) -> Option<LineRange> {
        self.doc
    }

    /// Its attributes, name and types. None for a Function written on one line with its body.
    pub fn signature(self) -> Option<LineRange> {
        match self.code {
            Code::Signature(signature) | Code::Both(signature, _) => Some(signature),
            Code::Body(_) => None,
        }
    }

    /// What it does. None for one that is only declared.
    pub fn body(self) -> Option<LineRange> {
        match self.code {
            Code::Body(body) | Code::Both(_, body) => Some(body),
            Code::Signature(_) => None,
        }
    }

    /// Its first line, which is the doc comment's if it has one.
    pub fn first(self) -> LineNumber {
        let (Code::Signature(code) | Code::Body(code) | Code::Both(code, _)) = self.code;
        self.doc.unwrap_or(code).first()
    }

    /// Its last line.
    pub fn last(self) -> LineNumber {
        let (Code::Signature(code) | Code::Body(code) | Code::Both(_, code)) = self.code;
        code.last()
    }
}

/// The doc and the code without a line in common.
fn settle(
    doc: Option<LineRange>,
    code: LineRange,
) -> Result<(Option<LineRange>, LineRange), ModelError> {
    let Some(doc) = doc else {
        return Ok((None, code));
    };
    if doc.first() > code.last() {
        Err(ModelError::PartsOutOfOrder)
    } else if !doc.overlaps(code) {
        Ok((Some(doc), code))
    } else if code.first() < doc.first() && doc.last() < code.last() {
        let below = LineRange::new(doc.last().get() + 1, code.last().get())?;
        Ok((Some(doc), below))
    } else {
        let above = LineRange::new(doc.first().get(), code.first().get() - 1);
        Ok((above.ok(), code))
    }
}

#[derive(Serialize, Deserialize)]
struct RawFunctionLines {
    // Named, so that serde refuses a part that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    doc: Option<LineRange>,
    #[serde(deserialize_with = "Option::deserialize")]
    signature: Option<LineRange>,
    #[serde(deserialize_with = "Option::deserialize")]
    body: Option<LineRange>,
}

impl TryFrom<RawFunctionLines> for FunctionLines {
    type Error = ModelError;

    fn try_from(raw: RawFunctionLines) -> Result<Self, ModelError> {
        Self::new(raw.doc, raw.signature, raw.body)
    }
}

impl From<FunctionLines> for RawFunctionLines {
    fn from(lines: FunctionLines) -> Self {
        Self {
            doc: lines.doc(),
            signature: lines.signature(),
            body: lines.body(),
        }
    }
}

/// A named function or method of one Commit, with its doc comment, signature and body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Function {
    /// Its File and its name.
    pub id: FunctionId,
    /// Where it stands in its File.
    pub lines: FunctionLines,
    /// Whether it is a test, which one in a code File can be too.
    pub is_test: bool,
}

/// What happened to a Function (D-17). When several parts of it changed, signature wins over
/// body, and body over doc only (D-47).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FunctionEdit {
    /// Only the head has it.
    Added,
    /// Only the base has it.
    Removed,
    /// Its signature changed.
    Signature,
    /// Its body changed, and its signature did not.
    Body,
    /// Nothing but its doc comment changed.
    DocOnly,
}

/// What happened to one Function between base and head.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawFunctionChange")]
pub struct FunctionChange {
    id: FunctionId,
    edit: FunctionEdit,
    is_test: bool,
    added: LineCount,
    removed: LineCount,
}

impl FunctionChange {
    /// The id is the one in the head, or in the base for a removed Function.
    ///
    /// Refuses removed lines on an added Function, added lines on a removed one, and any other
    /// edit without a line. An added or removed Function may have no line at all: when its
    /// `impl` block gets another type, it has another name and the same text.
    pub fn new(
        id: FunctionId,
        edit: FunctionEdit,
        is_test: bool,
        added: LineCount,
        removed: LineCount,
    ) -> Result<Self, ModelError> {
        let (adds, removes) = (added != LineCount::ZERO, removed != LineCount::ZERO);
        let fits = match edit {
            FunctionEdit::Added => !removes,
            FunctionEdit::Removed => !adds,
            FunctionEdit::Signature | FunctionEdit::Body | FunctionEdit::DocOnly => adds || removes,
        };
        if !fits {
            return Err(ModelError::LinesDoNotFitEdit(id.name));
        }
        Ok(Self {
            id,
            edit,
            is_test,
            added,
            removed,
        })
    }

    /// Which Function.
    pub fn id(&self) -> &FunctionId {
        &self.id
    }

    /// What happened to it.
    pub fn edit(&self) -> FunctionEdit {
        self.edit
    }

    /// Whether the Function is a test.
    pub fn is_test(&self) -> bool {
        self.is_test
    }

    /// How many lines of it are new.
    pub fn added(&self) -> LineCount {
        self.added
    }

    /// How many lines of it are gone.
    pub fn removed(&self) -> LineCount {
        self.removed
    }
}

#[derive(Deserialize)]
struct RawFunctionChange {
    id: FunctionId,
    edit: FunctionEdit,
    is_test: bool,
    added: LineCount,
    removed: LineCount,
}

impl TryFrom<RawFunctionChange> for FunctionChange {
    type Error = ModelError;

    fn try_from(raw: RawFunctionChange) -> Result<Self, ModelError> {
        Self::new(raw.id, raw.edit, raw.is_test, raw.added, raw.removed)
    }
}
