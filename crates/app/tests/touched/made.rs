//! What a Pull request touched, read from a few lines of text:
//!
//! ```text
//! other crates/git git
//! package both crates/core core-rules
//! file 2 code modified 17 2 crates/core/src/map.rs
//! function Body 3 1 place
//! out crates/core/src/old.rs
//! package both (root) (root)
//! ```
//!
//! A Package has the Files below it, by Step, and a File the Functions below it. After a Package come
//! the folder it holds and the name in its manifest. The numbers are the Step and the lines that are
//! new and gone. `out` is a File that left the Package. The root is the last.

use std::sync::Arc;

use core_rules::model::{
    FileStatus, FunctionChange, FunctionEdit, FunctionId, Kind, LineCount, PackageRoot,
    QualifiedName, RepoPath,
};
use core_rules::steps::StepNumber;
use core_rules::touched::{
    ChangedLines, Folder, PackageName, StepFiles, Touched, TouchedFile, TouchedFunction,
    TouchedPackage,
};
use core_rules::world::Presence;
use service::map::BlockId;
use service::open::{CameFrom, OriginKind, Origins};

/// Polyphony's pull request #538, at 58111b8b, as the service has it.
pub const PULL_REQUEST_538: &str = include_str!("pull-request-538.txt");

/// Every kind of row.
pub const EVERY_KIND: &str = "\
package both tools tools
file 1 code modified 1 1 tools/lint.py
package both crates/core core-rules
file 2 code added 5 0 crates/core/src/a.rs
function Added 4 0 first
function Added 1 0 second
file 2 code from:crates/old/b.rs 2 1 crates/core/src/b.rs
function DocOnly 1 1 told
function Removed 0 2 gone
function Signature 1 1 called
file 4 tests deleted 0 9 crates/core/tests/c.rs
package head crates/fresh fresh
file 3 code added 3 0 crates/fresh/src/lib.rs
package base crates/old old
out crates/core/src/b.rs
other crates/git git-rules
other crates/index index
package both (root) (root)
file 5 paper modified 7 1 README.md
file 5 paper modified 1 0 docs/a.md
";

pub fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

pub fn step(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}

fn name(root: &str, manifest: &str) -> PackageName {
    let folder = root.rsplit('/').next().unwrap();
    let is_root = root == "(root)";
    PackageName {
        root: if is_root {
            PackageRoot::Repository
        } else {
            PackageRoot::Folder(path(root))
        },
        folder: folder.to_owned(),
        manifest: (manifest != folder).then(|| manifest.to_owned()),
    }
}

/// The path of the folder that this Package stands in.
fn above(root: &str) -> Option<RepoPath> {
    root.rsplit_once('/').map(|(above, _)| path(above))
}

fn folder<'a>(folders: &'a mut Vec<Folder>, root: &str) -> &'a mut Folder {
    let path = above(root);
    let at = folders.iter().position(|folder| folder.path == path);
    let at = at.unwrap_or_else(|| {
        folders.push(Folder {
            path,
            touched: vec![],
            others: vec![],
        });
        folders.len() - 1
    });
    &mut folders[at]
}

/// Where the Function with this name came from, in a File of the head.
pub fn from(at: &str, new: &str, old: &str, kind: OriginKind) -> Origins {
    let name = |text| QualifiedName::new(text).unwrap();
    let function = Arc::new(FunctionId {
        path: path("crates/old.rs"),
        name: name(old),
    });
    let it = BlockId::function(&path(at), &name(new));
    [(it, CameFrom { function, kind })].into_iter().collect()
}

/// The folders come in the order of the text.
pub fn touched(text: &str) -> Touched {
    let mut folders = Vec::new();
    // Each with the text of its folder, the root's last.
    let mut packages: Vec<(String, TouchedPackage)> = Vec::new();
    for line in text.lines() {
        let (what, rest) = line.split_once(' ').unwrap();
        let words: Vec<_> = rest.split(' ').collect();
        match what {
            "other" => {
                let its = folder(&mut folders, words[0]);
                its.others.push(name(words[0], words[1]));
            }
            "package" => {
                if words[1] != "(root)" {
                    folder(&mut folders, words[1]);
                }
                let presence = match words[0] {
                    "both" => Presence::InBoth,
                    "base" => Presence::OnlyBase,
                    _ => Presence::OnlyHead,
                };
                let package = TouchedPackage {
                    name: name(words[1], words[2]),
                    presence,
                    lines: ChangedLines::default(),
                    steps: vec![],
                    moved_out: vec![],
                };
                packages.push((words[1].to_owned(), package));
            }
            "out" => packages.last_mut().unwrap().1.moved_out.push(path(rest)),
            "file" => {
                let (root, package) = packages.last_mut().unwrap();
                add_file(package, root, rest);
            }
            _ => add_function(&mut packages.last_mut().unwrap().1, rest),
        }
    }
    for (_, package) in &mut packages {
        for step in &mut package.steps {
            step.lines = step.files.iter().map(|file| file.lines).sum();
        }
        package.lines = package.steps.iter().map(|step| step.lines).sum();
    }
    let (_, root) = packages.pop().unwrap();
    for (at, package) in packages {
        folder(&mut folders, &at).touched.push(package);
    }
    Touched { folders, root }
}

fn lines(added: &str, removed: &str) -> ChangedLines {
    let count = |text: &str| LineCount::new(text.parse().unwrap());
    ChangedLines {
        added: count(added),
        removed: count(removed),
    }
}

fn add_file(package: &mut TouchedPackage, root: &str, text: &str) {
    let words: Vec<_> = text.splitn(6, ' ').collect();
    let number = step(words[0].parse().unwrap());
    let kind = match words[1] {
        "code" => Kind::Code,
        "tests" => Kind::Tests,
        _ => Kind::PaperTrail,
    };
    let status = match words[2] {
        "added" => FileStatus::Added,
        "deleted" => FileStatus::Deleted,
        "modified" => FileStatus::Modified,
        moved => FileStatus::Renamed {
            from: path(moved.strip_prefix("from:").unwrap()),
        },
    };
    let at = path(words[5]);
    let within = words[5].strip_prefix(root).unwrap_or(words[5]);
    let file = TouchedFile {
        id: BlockId::file(&at),
        path: at,
        in_package: within.trim_start_matches('/').to_owned(),
        status,
        lines: lines(words[3], words[4]),
        functions: vec![],
    };
    match package
        .steps
        .last_mut()
        .filter(|files| files.step == number)
    {
        Some(files) => files.files.push(file),
        None => package.steps.push(StepFiles {
            step: number,
            kind,
            lines: ChangedLines::default(),
            files: vec![file],
        }),
    }
}

fn add_function(package: &mut TouchedPackage, text: &str) {
    let words: Vec<_> = text.splitn(4, ' ').collect();
    let file = package.steps.last_mut().unwrap().files.last_mut().unwrap();
    let edit = match words[0] {
        "Added" => FunctionEdit::Added,
        "Removed" => FunctionEdit::Removed,
        "Signature" => FunctionEdit::Signature,
        "DocOnly" => FunctionEdit::DocOnly,
        _ => FunctionEdit::Body,
    };
    let name = QualifiedName::new(words[3]).unwrap();
    let id = FunctionId {
        path: file.path.clone(),
        name: name.clone(),
    };
    let its = lines(words[1], words[2]);
    let change = FunctionChange::new(id, edit, false, its.added, its.removed).unwrap();
    file.functions.push(TouchedFunction {
        id: BlockId::function(&file.path, &name),
        change,
    });
}
