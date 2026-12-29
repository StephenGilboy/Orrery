//! A File of both Commits, written as one text, one line a row:
//!
//! ```text
//! = kept             @ f.doc
//! - only in the base @ f.sig
//! + only in the head @ f.sig outer.body
//! ```
//!
//! Behind the `@` stand the parts of Functions that the line is in, `doc`, `sig` or `body`. One
//! with a `-` or a `+` before it counts on that side only. The Hunks are worked out from the rows,
//! so they always fit the two texts.

use std::collections::BTreeMap;

use core_rules::change::lines::LinesError;
use core_rules::change::origins::{FileSide, Origin, OriginKind, comes_from};
use core_rules::model::{
    Content, FileChange, FileStatus, Function, FunctionId, FunctionLines, Hunk, LineRange,
    QualifiedName, RepoPath,
};

pub fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

/// First and last line.
type Ends = Option<(u32, u32)>;

fn grow(ends: &mut Ends, line: u32) {
    *ends = Some((ends.map_or(line, |(first, _)| first), line));
}

fn range(ends: Ends) -> Option<LineRange> {
    ends.map(|(first, last)| LineRange::new(first, last).unwrap())
}

/// A Function of these lines: its doc, signature and body.
pub fn function(name: &str, [doc, signature, body]: [Ends; 3]) -> Function {
    Function {
        id: FunctionId {
            path: path("src/a.ts"),
            name: QualifiedName::new(name).unwrap(),
        },
        lines: FunctionLines::new(range(doc), range(signature), range(body)).unwrap(),
        is_test: false,
    }
}

/// A File as one Commit has it.
#[derive(Debug, Clone, Default)]
pub struct OneSide {
    pub functions: Vec<Function>,
    pub text: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct File {
    pub status: FileStatus,
    pub base: OneSide,
    pub head: OneSide,
    pub hunks: Vec<Hunk>,
}

impl File {
    /// From the mark and the text of each line, without any Function.
    pub fn of_lines<'a>(lines: impl IntoIterator<Item = (char, &'a str)>) -> Self {
        let mut file = Self {
            status: FileStatus::Modified,
            base: OneSide::default(),
            head: OneSide::default(),
            hunks: vec![],
        };
        let (mut old, mut new): (Ends, Ends) = (None, None);
        let mut numbers = [0, 0];
        for (mark, text) in lines.into_iter().chain([('=', "")]) {
            if mark == '=' {
                let hunk = Hunk::new(range(old.take()), range(new.take()));
                file.hunks.extend(hunk.ok());
            }
            for (here, side, ends, number) in [
                ('-', &mut file.base, &mut old, 0),
                ('+', &mut file.head, &mut new, 1),
            ] {
                if mark == '=' || mark == here {
                    numbers[number] += 1;
                    side.text.extend(text.bytes().chain([b'\n']));
                }
                if mark == here {
                    grow(ends, numbers[number]);
                }
            }
        }
        // The empty line that closed the last Hunk.
        file.base.text.pop();
        file.head.text.pop();
        file
    }
}

/// Reads a File from its rows.
pub fn file(rows: &str) -> File {
    let rows = rows.split('\n').filter(|row| !row.trim().is_empty());
    let rows: Vec<_> = rows
        .map(|row| {
            let (line, tags) = row.trim_start().rsplit_once('@').unwrap();
            let (mark, text) = line.split_at(1);
            let text = text.strip_prefix(' ').unwrap();
            let mark = mark.chars().next().unwrap();
            assert!("=-+".contains(mark), "{mark} is no mark");
            (mark, text.strip_suffix(' ').unwrap_or(text), tags)
        })
        .collect();
    let mut file = File::of_lines(rows.iter().map(|(mark, text, _)| (*mark, *text)));
    for (here, side) in [('-', &mut file.base), ('+', &mut file.head)] {
        let mut parts = BTreeMap::<&str, [Ends; 3]>::new();
        let on_side = rows
            .iter()
            .filter(|(mark, ..)| *mark == '=' || *mark == here);
        for (line, (_, _, tags)) in (1..).zip(on_side) {
            for tag in tags.split_whitespace() {
                let bare = tag.trim_start_matches(here);
                if bare.starts_with(['-', '+']) {
                    continue;
                }
                let (name, part) = bare.rsplit_once('.').unwrap();
                let part = ["doc", "sig", "body"].iter().position(|it| *it == part);
                grow(&mut parts.entry(name).or_default()[part.unwrap()], line);
            }
        }
        side.functions = parts
            .into_iter()
            .map(|(name, parts)| function(name, parts))
            .collect();
    }
    file
}

pub fn read(file: &File) -> Result<Vec<Origin>, LinesError> {
    let change = FileChange::new(
        path("src/a.ts"),
        file.status.clone(),
        Content::Text,
        file.hunks.clone(),
    );
    let [base, head] = [&file.base, &file.head].map(|side| FileSide {
        functions: &side.functions,
        text: &side.text,
    });
    comes_from(&change.unwrap(), base, head)
}

/// Each origin as `new moved from old` or `new copied from old`.
pub fn told(file: &File) -> Vec<String> {
    let origins = read(file).unwrap();
    let origins = origins.iter().map(|origin| {
        let kind = match origin.kind {
            OriginKind::Moved => "moved",
            OriginKind::Copied => "copied",
        };
        format!("{} {kind} from {}", origin.function, origin.from)
    });
    origins.collect()
}
