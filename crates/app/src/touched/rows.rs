//! The rows of the list, made from what was touched, the current Step and what is open.

use std::ops::Range;

use service::open::{CameFrom, Origins};
use service::steps::StepNumber;
use service::touched::{
    BlockId, ChangedLines, Folder, StepFiles, Touched, TouchedFile, TouchedFunction, TouchedPackage,
};

use super::opened::Opened;
use super::words::{self, Happened};
use crate::look::pictures::Picture;
use crate::panels::letters::told_start;

/// How many Functions of a File have a row.
const FUNCTIONS: usize = 500;
/// How many rows there are at the most, open or not.
const ROWS: usize = 2_000;
/// How many Packages of a folder that weren't touched are named.
const OTHERS: usize = 50;

/// What a row that can be selected stands for.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    /// A Package.
    Package(BlockId),
    /// What a Step that isn't the current one has of a Package.
    Step(BlockId, StepNumber),
    /// A File.
    File(BlockId),
    /// A Function change in a File of code.
    Function(BlockId),
}

impl Key {
    pub(super) fn package(package: &TouchedPackage) -> Self {
        Self::Package(BlockId::package(&package.name.root))
    }

    pub(super) fn step(package: &TouchedPackage, step: StepNumber) -> Self {
        Self::Step(BlockId::package(&package.name.root), step)
    }
}

/// One row, or the few of a line that is longer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    /// The folder that the Packages below it stand in.
    Heading(String),
    /// What can be selected.
    Thing(Box<Thing>),
    /// The Packages of a folder that weren't touched.
    Others {
        /// How far in it stands.
        depth: usize,
        /// The place of the folder in what was touched, for [`others`]. The names aren't copied,
        /// because they can be long and there can be 50,000.
        folder: usize,
    },
    /// How many more there are of something, in words.
    More {
        /// How far in it stands.
        depth: usize,
        /// The words.
        words: String,
        /// Whether the current Step has them.
        is_of_the_step: bool,
    },
}

/// A row that can be selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thing {
    /// What it stands for.
    pub key: Key,
    /// How far in it stands.
    pub depth: usize,
    /// Whether it is open. None if there is nothing in it to open.
    pub is_open: Option<bool>,
    /// Whether the current Step has it.
    pub is_of_the_step: bool,
    /// The Step to go to for its lines. None for a Package, for what a Step has of one, and for what
    /// the current Step has.
    pub elsewhere: Option<StepNumber>,
    /// Whether something in it changed.
    pub is_touched: bool,
    /// The picture before its name.
    pub picture: Option<Picture>,
    /// Its name, which is the Repository's but for that of what a Step has of a Package.
    pub name: String,
    /// The name in the manifest, if it is another one.
    pub manifest: Option<String>,
    /// What happened to it.
    pub happened: Option<Happened>,
    /// How many Files it has, for a Package.
    pub files: Option<String>,
    /// How many lines changed in it.
    pub lines: Option<ChangedLines>,
    /// Which Steps have it, in words for a reader.
    pub place: Option<String>,
}

/// The rows of the list from the top down, without those in a closed one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rows {
    /// All of them.
    pub all: Vec<Row>,
}

impl Rows {
    /// The place of the row that stands for this.
    pub fn place(&self, key: &Key) -> Option<usize> {
        self.all.iter().position(|row| row.key() == Some(key))
    }

    /// The first of these that has a row.
    pub fn first_of<'a>(&self, keys: &'a [Key]) -> Option<&'a Key> {
        keys.iter().find(|key| self.place(key).is_some())
    }

    /// From the first row of the current Step to its last. None if it has none.
    pub fn of_the_step(&self) -> Option<Range<usize>> {
        let first = self.all.iter().position(Row::is_of_the_step)?;
        let last = self.all.iter().rposition(Row::is_of_the_step)?;
        Some(first..last + 1)
    }
}

impl Row {
    /// Whether the current Step has it.
    pub fn is_of_the_step(&self) -> bool {
        match self {
            Self::Thing(thing) => thing.is_of_the_step,
            Self::More { is_of_the_step, .. } => *is_of_the_step,
            Self::Heading(_) | Self::Others { .. } => false,
        }
    }

    /// What it stands for, if it can be selected.
    pub fn key(&self) -> Option<&Key> {
        match self {
            Self::Thing(thing) => Some(&thing.key),
            _ => None,
        }
    }

    /// All of it for a reader, but for whether it is open. It isn't made with the row, because only
    /// a reader wants it and it takes longer than all the rest.
    pub fn told(&self, touched: &Touched) -> String {
        match self {
            Self::Heading(path) => told_start(path),
            Self::Thing(thing) => words::told(thing),
            Self::Others { folder, .. } => {
                let (names, more) = others(touched, *folder);
                words::others(names, more.as_deref())
            }
            Self::More { words, .. } => words.clone(),
        }
    }

    /// The names in it, whole, for when they don't fit in it.
    pub(super) fn whole(&self, touched: &Touched) -> Vec<String> {
        match self {
            Self::Heading(path) => vec![path.clone()],
            Self::Thing(thing) => words::whole(thing),
            Self::Others { folder, .. } => {
                let (names, more) = others(touched, *folder);
                let names: Vec<_> = names.map(words::without_comma).collect();
                let all = [Some(names.join(", ")), more].into_iter().flatten();
                let all = all.collect::<Vec<_>>().join(" ");
                vec![format!("{}{all}", words::OTHERS)]
            }
            Self::More { words, .. } => vec![words.clone()],
        }
    }
}

/// The names of the Packages in this folder that weren't touched, and how many more there are, in
/// words. None if there are no more.
pub fn others(touched: &Touched, folder: usize) -> (impl Iterator<Item = &str>, Option<String>) {
    let folder = touched.folders.get(folder);
    let all = folder.map_or(&[][..], |folder| &folder.others);
    let more = all.len().saturating_sub(OTHERS);
    let names = all.iter().take(OTHERS).map(|name| name.folder.as_str());
    (names, (more > 0).then(|| words::more_others(more)))
}

/// Every Package that was touched, and the root.
pub(super) fn packages(touched: &Touched) -> impl Iterator<Item = &TouchedPackage> {
    let folders = touched.folders.iter();
    let packages = folders.flat_map(|folder| &folder.touched);
    packages.chain([&touched.root])
}

/// How far in the Packages of this folder stand. The root comes last and stands at the edge, so that
/// it doesn't look like one of the last folder's.
fn depth_in(folder: &Folder) -> usize {
    usize::from(folder.path.is_some())
}

/// What a row would say, before it is known whether there is room for it.
#[derive(Clone, Copy)]
enum What<'a> {
    Heading(&'a str),
    Package(&'a TouchedPackage),
    Step(&'a TouchedPackage, &'a StepFiles),
    File(&'a StepFiles, &'a TouchedFile),
    Function(&'a StepFiles, &'a TouchedFunction),
    /// How many more Functions.
    More(usize),
    /// The place of the folder.
    Others(usize),
}

struct Node<'a> {
    what: What<'a>,
    depth: usize,
    /// The place of the one that it stands in.
    around: Option<usize>,
    /// Whether it is counted before the others: the current Step has it, or it is the heading above
    /// what that has.
    is_first: bool,
}

/// Every row there could be, open or not. Each comes after the one that it stands in.
fn nodes(touched: &Touched, current: StepNumber) -> Vec<Node<'_>> {
    let mut nodes = Vec::new();
    for (at, folder) in touched.folders.iter().enumerate() {
        let depth = depth_in(folder);
        if let Some(path) = &folder.path {
            let mut packages = folder.touched.iter();
            nodes.push(Node {
                what: What::Heading(path.as_str()),
                depth: 0,
                around: None,
                is_first: packages.any(|package| has(package, current)),
            });
        }
        for package in &folder.touched {
            add_package(&mut nodes, package, depth, current);
        }
        if !folder.others.is_empty() {
            nodes.push(Node {
                what: What::Others(at),
                depth,
                around: None,
                is_first: false,
            });
        }
    }
    add_package(&mut nodes, &touched.root, 0, current);
    nodes
}

fn has(package: &TouchedPackage, step: StepNumber) -> bool {
    package.steps.iter().any(|files| files.step == step)
}

fn add_package<'a>(
    nodes: &mut Vec<Node<'a>>,
    package: &'a TouchedPackage,
    depth: usize,
    current: StepNumber,
) {
    let mut add = |what, depth, around, is_first| {
        nodes.push(Node {
            what,
            depth,
            around,
            is_first,
        });
        nodes.len() - 1
    };
    let of_package = add(What::Package(package), depth, None, has(package, current));
    for files in &package.steps {
        let is_first = files.step == current;
        let (around, depth) = if is_first {
            (of_package, depth + 1)
        } else {
            let what = What::Step(package, files);
            (add(what, depth + 1, Some(of_package), false), depth + 2)
        };
        for file in &files.files {
            let what = What::File(files, file);
            let of_file = add(what, depth, Some(around), is_first);
            for function in file.functions.iter().take(FUNCTIONS) {
                let what = What::Function(files, function);
                add(what, depth + 1, Some(of_file), is_first);
            }
            let more = file.functions.len().saturating_sub(FUNCTIONS);
            if more > 0 {
                add(What::More(more), depth + 1, Some(of_file), is_first);
            }
        }
    }
}

/// The rows of the list. There are at most 2,000, open or not: those of the current Step first, and
/// then the others from the top (D-181).
pub fn rows(touched: &Touched, origins: &Origins, current: StepNumber, opened: &Opened) -> Rows {
    let nodes = nodes(touched, current);
    let firsts = nodes.iter().filter(|node| node.is_first).count();
    let [mut room, mut for_others] = [ROWS, ROWS.saturating_sub(firsts)];
    // Each comes before what stands in it and is counted no later, so none is there without the one
    // that it stands in.
    let has_room = nodes.iter().map(|node| {
        let room = if node.is_first {
            &mut room
        } else {
            &mut for_others
        };
        let is_there = *room > 0;
        *room -= usize::from(is_there);
        is_there
    });
    let mut has_room: Vec<_> = has_room.collect();
    // The heading of a folder isn't there by itself. All that is below it stands further in.
    let mut is_below = false;
    for (node, is_there) in nodes.iter().zip(&mut has_room).rev() {
        if matches!(node.what, What::Heading(_)) {
            *is_there &= is_below;
        }
        is_below = node.depth > 0 && (is_below || *is_there);
    }
    let mut holds = vec![false; nodes.len()];
    let there = nodes
        .iter()
        .zip(&has_room)
        .filter(|(_, is_there)| **is_there);
    for around in there.filter_map(|(node, _)| node.around) {
        holds[around] = true;
    }

    let mut all = Vec::new();
    // Whether what stands in each is in view.
    let mut is_shown_in = Vec::with_capacity(nodes.len());
    for (at, node) in nodes.iter().enumerate() {
        let is_shown = has_room[at] && node.around.is_none_or(|around| is_shown_in[around]);
        if !is_shown {
            is_shown_in.push(false);
            continue;
        }
        let row = row(node, origins, current, opened, holds[at]);
        is_shown_in.push(matches!(&row, Row::Thing(thing) if thing.is_open == Some(true)));
        all.push(row);
    }
    let missing = has_room.iter().filter(|is_there| !**is_there).count();
    if missing > 0 {
        all.push(Row::More {
            depth: 0,
            words: words::not_shown(missing),
            is_of_the_step: false,
        });
    }
    Rows { all }
}

fn row(
    node: &Node<'_>,
    origins: &Origins,
    current: StepNumber,
    opened: &Opened,
    holds: bool,
) -> Row {
    let depth = node.depth;
    let mut thing = match node.what {
        What::Heading(path) => return Row::Heading(path.to_owned()),
        What::Others(folder) => return Row::Others { depth, folder },
        What::More(more) => {
            let words = words::more_functions(more);
            return Row::More {
                depth,
                words,
                is_of_the_step: node.is_first,
            };
        }
        What::Package(package) => of_package(package, current),
        What::Step(package, files) => of_step(package, files),
        What::File(files, file) => of_file(files, file, current),
        What::Function(files, function) => {
            let from = origins.of(&function.id);
            of_function(files, function, from, current)
        }
    };
    thing.depth = depth;
    thing.is_open = holds.then(|| opened.is_open(&thing.key, thing.is_of_the_step));
    Row::Thing(Box::new(thing))
}

fn of_package(package: &TouchedPackage, current: StepNumber) -> Thing {
    let name = &package.name;
    let happened = words::package(package);
    let count: usize = package.steps.iter().map(|step| step.files.len()).sum();
    let files = (count > 0).then(|| words::files(count));
    let lines = (count > 0).then_some(package.lines);
    let steps: Vec<_> = package.steps.iter().map(|step| step.step).collect();
    Thing {
        place: words::place(&steps, current),
        key: Key::package(package),
        depth: 0,
        is_open: None,
        is_of_the_step: steps.contains(&current),
        elsewhere: None,
        is_touched: happened.words != words::NOT_TOUCHED,
        picture: None,
        name: name.folder.clone(),
        manifest: name.manifest.clone(),
        happened: Some(happened),
        files,
        lines,
    }
}

fn of_step(package: &TouchedPackage, files: &StepFiles) -> Thing {
    Thing {
        place: None,
        key: Key::step(package, files.step),
        depth: 0,
        is_open: None,
        is_of_the_step: false,
        elsewhere: None,
        is_touched: true,
        picture: None,
        name: words::step(files),
        manifest: None,
        happened: None,
        files: None,
        lines: Some(files.lines),
    }
}

fn of_file(files: &StepFiles, file: &TouchedFile, current: StepNumber) -> Thing {
    let picture = Picture::of_file(files.kind, &file.status);
    let happened = words::file(&file.status);
    let key = Key::File(file.id.clone());
    in_a_step(
        key,
        picture,
        &file.in_package,
        happened,
        file.lines,
        (files.step, current),
    )
}

fn of_function(
    files: &StepFiles,
    function: &TouchedFunction,
    from: Option<&CameFrom>,
    current: StepNumber,
) -> Thing {
    let change = &function.change;
    let lines = ChangedLines {
        added: change.added(),
        removed: change.removed(),
    };
    in_a_step(
        Key::Function(function.id.clone()),
        Picture::of_function(change.edit()),
        change.id().name.as_str(),
        words::function(change.edit(), from),
        lines,
        (files.step, current),
    )
}

/// A File or a Function of this Step, while another or the same is the current one.
fn in_a_step(
    key: Key,
    picture: Picture,
    name: &str,
    happened: Happened,
    lines: ChangedLines,
    (step, current): (StepNumber, StepNumber),
) -> Thing {
    Thing {
        place: words::place(&[step], current),
        key,
        depth: 0,
        is_open: None,
        is_of_the_step: step == current,
        elsewhere: (step != current).then_some(step),
        is_touched: true,
        picture: Some(picture),
        name: name.to_owned(),
        manifest: None,
        happened: Some(happened),
        files: None,
        lines: Some(lines),
    }
}

/// What this stands for and all that is around it, from the inside out, whether or not there is a row
/// for each. Empty if the list has nothing of it.
pub fn way_to(touched: &Touched, current: StepNumber, key: &Key) -> Vec<Key> {
    for package in packages(touched) {
        let of_package = Key::package(package);
        if *key == of_package {
            return vec![of_package];
        }
        for files in &package.steps {
            let of_step = Key::step(package, files.step);
            // Its Files stand right in the Package.
            let around = [(files.step != current).then_some(of_step.clone())];
            let around = around.into_iter().flatten().chain([of_package.clone()]);
            if *key == of_step {
                return around.collect();
            }
            for file in &files.files {
                let of_file = Key::File(file.id.clone());
                if *key == of_file {
                    return [of_file].into_iter().chain(around).collect();
                }
                let is_it = |function: &TouchedFunction| match key {
                    Key::Function(id) => function.id == *id,
                    _ => false,
                };
                if file.functions.iter().any(is_it) {
                    return [key.clone(), of_file].into_iter().chain(around).collect();
                }
            }
        }
    }
    vec![]
}
