use std::fmt;

use super::BlockId;
use crate::model::{FunctionEdit, Kind};

/// The map, ready to be drawn: nothing is left for the window to work out (D-11).
///
/// Every length in it is in one unit, the one in which a sheet is 800 wide (D-70). `x` runs
/// along a row of the grid and `y` from one row to the next.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    /// The Plates, from top to bottom. A Plate that holds no Block is here too.
    pub plates: Vec<Plate>,
    /// The Blocks, Plate by Plate and in the order of the grid. Each has an id of its own, and
    /// each parent is one of them.
    pub blocks: Vec<Block>,
}

/// One Level, drawn as a flat sheet that holds Blocks.
#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    /// What it holds.
    pub name: PlateName,
    /// Where it lies.
    pub sheet: Sheet,
}

/// What a Plate holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlateName {
    /// Every Package.
    Packages,
    /// The Files of the Diff.
    Files,
    /// The Functions that changed.
    Functions,
}

impl fmt::Display for PlateName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Packages => "Packages",
            Self::Files => "Files",
            Self::Functions => "Functions",
        })
    }
}

/// The rectangle a Plate's Blocks stand on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    /// Where it starts along a row.
    pub x: f64,
    /// Where it starts across the rows.
    pub y: f64,
    /// How far it reaches along a row.
    pub width: f64,
    /// How far it reaches across the rows.
    pub depth: f64,
    /// How high it lies.
    pub elevation: f64,
}

/// One Package, File or Function on its Plate.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// What names it in this Scene and in any other.
    pub id: BlockId,
    /// The Block it belongs to on the Plate above. A Package has none.
    pub parent: Option<BlockId>,
    /// The Plate it stands on.
    pub plate: PlateName,
    /// Where it starts along a row.
    pub x: f64,
    /// Where it starts across the rows.
    pub y: f64,
    /// How far it reaches along a row.
    pub width: f64,
    /// How far it reaches across the rows.
    pub depth: f64,
    /// How tall it stands on its sheet: its Weight, on the scale of its Plate.
    pub height: f64,
    /// What it is called.
    pub label: Label,
    /// What happened to it.
    pub state: BlockState,
}

/// What happened to the thing a Block stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockState {
    /// It is a Package.
    Package(PackageState),
    /// It is a File of the Diff.
    File {
        /// What the File is for.
        kind: Kind,
        /// Whether only the base has it.
        is_removed: bool,
    },
    /// It is a Function that changed.
    Function {
        /// What happened to it.
        edit: FunctionEdit,
        /// Whether it is test code: a test, or any Function in a File of tests (D-68).
        is_test: bool,
    },
}

/// What happened to a Package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackageState {
    /// No File of the Diff is in it.
    Untouched,
    /// Files of the Diff of these Kinds are in it. It is drawn as the first of them (D-70).
    Changed(Kinds),
    /// Only the base has it, and the Diff changes Files of these Kinds that were in it. It is
    /// drawn as removed, whatever they are.
    Removed(Kinds),
}

/// The Kinds of File that changed in a Package. There is always one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kinds {
    first: Kind,
    has_tests: bool,
    has_paper_trail: bool,
}

impl Kinds {
    /// One Kind alone.
    pub const fn of(kind: Kind) -> Self {
        Self {
            first: kind,
            has_tests: matches!(kind, Kind::Tests),
            has_paper_trail: matches!(kind, Kind::PaperTrail),
        }
    }

    /// These and one more, which may be one of them.
    #[must_use]
    pub fn with(self, kind: Kind) -> Self {
        Self {
            first: self.first.min(kind),
            has_tests: self.has_tests || kind == Kind::Tests,
            has_paper_trail: self.has_paper_trail || kind == Kind::PaperTrail,
        }
    }

    /// The first of code, tests and paper trail that is among them.
    pub fn first(self) -> Kind {
        self.first
    }

    /// Whether this Kind is among them.
    pub fn contains(self, kind: Kind) -> bool {
        match kind {
            Kind::Code => self.first == Kind::Code,
            Kind::Tests => self.has_tests,
            Kind::PaperTrail => self.has_paper_trail,
        }
    }

    /// Each of them, in the order code, tests and paper trail.
    pub fn iter(self) -> impl Iterator<Item = Kind> {
        let all = [Kind::Code, Kind::Tests, Kind::PaperTrail];
        all.into_iter().filter(move |kind| self.contains(*kind))
    }
}

/// The most characters of a label (D-51).
const LONGEST: usize = 24;

/// What a Block is called, short enough to be drawn on it, and the whole of it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Label {
    short: String,
    full: String,
}

impl Label {
    /// Cuts a short text of over 24 characters to its first 23 and an ellipsis.
    pub fn new(short: &str, full: &str) -> Self {
        let short = if short.chars().count() > LONGEST {
            let kept = short.chars().take(LONGEST - 1);
            kept.chain(['…']).collect()
        } else {
            short.to_owned()
        };
        Self {
            short,
            full: full.to_owned(),
        }
    }

    /// The text on the Block, of at most 24 characters.
    pub fn short(&self) -> &str {
        &self.short
    }

    /// Its full name or path.
    pub fn full(&self) -> &str {
        &self.full
    }
}
