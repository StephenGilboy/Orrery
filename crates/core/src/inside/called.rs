use crate::model::QualifiedName;

/// Where the code is that a call or a step calls, as far as its own File says it for certain (D-186,
/// D-198, D-213).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Called {
    /// In the Function that the step is in: a closure or an inner Function.
    InFunction,
    /// In the same File: the Function with this name.
    InFile(QualifiedName),
    /// An `import` or `use` of the File brings it in. Where that leads isn't known, and it can be
    /// back into this File.
    Imported,
    /// Nobody knows. It can well be in this File.
    NotKnown,
}
