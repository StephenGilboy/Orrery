use std::iter::Sum;

use crate::map::BlockId;
use crate::model::{FileStatus, FunctionChange, Kind, LineCount, PackageRoot, RepoPath};
use crate::steps::StepNumber;
use crate::world::Presence;

/// Every Package of the two Commits, with what a Pull request changed in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Touched {
    /// The folders that Packages stand in, by path.
    pub folders: Vec<Folder>,
    /// The root of the Repository, with the Files that are in no other Package. It is always
    /// there, and has no Step if nothing in it changed.
    pub root: TouchedPackage,
}

/// A folder with Packages directly in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    /// None for the Packages that stand directly in the Repository.
    pub path: Option<RepoPath>,
    /// Those that the Pull request touched, by path (D-187).
    pub touched: Vec<TouchedPackage>,
    /// The others, by path. Both Commits have each of them.
    pub others: Vec<PackageName>,
}

/// What a Package is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageName {
    /// The folder it holds.
    pub root: PackageRoot,
    /// The name of that folder, or `(root)`.
    pub folder: String,
    /// The name in its manifest, if it is another one. The head's, if the head has the Package.
    pub manifest: Option<String>,
}

/// A Package and what changed in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TouchedPackage {
    /// What it is called.
    pub name: PackageName,
    /// Which Commit has it.
    pub presence: Presence,
    /// The lines of all its Files here.
    pub lines: ChangedLines,
    /// Its changed Files by Step, in Reading order. So its code comes first, then its tests, then
    /// its documents.
    pub steps: Vec<StepFiles>,
    /// The Files that were in this Package in the base and are in another one now, by the path
    /// they have in the Diff. They stand under that other Package, and count there.
    pub moved_out: Vec<RepoPath>,
}

/// What one Step has of a Package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepFiles {
    /// The Step.
    pub step: StepNumber,
    /// What its Files are for.
    pub kind: Kind,
    /// The lines of these Files.
    pub lines: ChangedLines,
    /// The Files, by path. There is at least one.
    pub files: Vec<TouchedFile>,
}

/// A changed File.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TouchedFile {
    /// What names it in the diff and in the World.
    pub id: BlockId,
    /// Its path in the head, or in the base if it is deleted.
    pub path: RepoPath,
    /// The same path from the folder of its Package on.
    pub in_package: String,
    /// What happened to it.
    pub status: FileStatus,
    /// Its changed lines, inside Functions and outside.
    pub lines: ChangedLines,
    /// Its Function changes, in the order of the diff. None for a File of tests or documents.
    pub functions: Vec<TouchedFunction>,
}

/// A Function change in a File of code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TouchedFunction {
    /// What names it in the diff and in the World. It has the path that its File has here, also
    /// if the Function was removed and the File had another path then.
    pub id: BlockId,
    /// What happened to it, with its name and its lines.
    pub change: FunctionChange,
}

/// How many lines are new, and how many are gone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChangedLines {
    /// The new ones.
    pub added: LineCount,
    /// The ones that are gone.
    pub removed: LineCount,
}

impl Sum for ChangedLines {
    fn sum<I: Iterator<Item = Self>>(lines: I) -> Self {
        lines.fold(Self::default(), |sum, lines| Self {
            added: [sum.added, lines.added].into_iter().sum(),
            removed: [sum.removed, lines.removed].into_iter().sum(),
        })
    }
}
