//! The marks that a Narration and the message of a Commit can have, a small part of Markdown, and
//! what each part of the text is by them (D-126, D-132, D-141).

use super::letters::told;
use super::rows::TAB;

/// The blanks that count for nothing at the end of a line. Any other stands as its number.
const BLANKS: [char; 2] = [' ', '\t'];
/// Starts and ends a block of code.
const FENCE: &str = "```";
/// Around semibold words.
const STARS: &str = "**";
/// How many `#` can start a headline or a label.
const HASHES: usize = 6;
/// How many digits the number of an item can have, so that its text stays in the frame.
const DIGITS: usize = 9;

/// How a piece of a line looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    Plain,
    Bold,
    Code,
}

/// A piece of a line, without the marks that say how it looks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Piece {
    pub(super) look: Look,
    pub(super) text: String,
}

/// What a line is, or several of a block of code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Block {
    /// The point, on the first line.
    Headline(Vec<Piece>),
    /// The name of the part below it.
    Label(Vec<Piece>),
    Text(Vec<Piece>),
    /// An item of a list, with `•` or its number.
    Item(String, Vec<Piece>),
    /// Lines of code, with their breaks.
    Code(String),
    /// One or more blank lines between two others.
    Free,
}

/// What stands in a text, before the marks in its lines are read.
enum Row<'a> {
    /// A line without the blanks at its end.
    Line(&'a str),
    /// The first or the last line of a block that is none, shown as typed.
    Typed(&'a str),
    /// The lines of a block of code, with their breaks.
    Code(String),
    /// One or more blank lines between two others.
    Free,
}

/// What each part of the text is, in its order. A mark without its partner is text.
pub(super) fn blocks(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    for row in rows(text) {
        blocks.push(match row {
            Row::Line(line) => of_line(line, blocks.is_empty()),
            Row::Typed(line) => typed(line),
            Row::Code(lines) => Block::Code(lines),
            Row::Free => Block::Free,
        });
    }
    blocks
}

/// The same for the message of a Commit, which has a break after some 72 letters (D-127, D-141).
/// Lines that follow each other are one paragraph or one item, and the first line is no headline.
pub(super) fn message(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open = Open::default();
    for row in rows(text) {
        let block = match row {
            Row::Line(line) => {
                if let Some((mark, text)) = item(line) {
                    open.end(&mut blocks);
                    open.mark = Some(mark);
                    open.lines.push(text);
                    continue;
                }
                if is_set_in(line) {
                    Block::Text(pieces(line).0)
                } else if let Some(title) = title(line) {
                    Block::Label(title)
                } else {
                    open.lines.push(line);
                    continue;
                }
            }
            Row::Typed(line) => typed(line),
            Row::Code(lines) => Block::Code(lines),
            Row::Free => Block::Free,
        };
        open.end(&mut blocks);
        blocks.push(block);
    }
    open.end(&mut blocks);
    blocks
}

/// The paragraph or the item that the next line can go on from.
#[derive(Default)]
struct Open<'a> {
    /// What stands before an item.
    mark: Option<String>,
    lines: Vec<&'a str>,
}

impl Open<'_> {
    /// Nothing goes on from it any more. If each line of a paragraph starts with one word and a
    /// colon, its breaks stay.
    fn end(&mut self, blocks: &mut Vec<Block>) {
        let Self { mark, lines } = std::mem::take(self);
        if lines.is_empty() {
            return;
        }
        if mark.is_none() && lines.iter().all(|line| has_name(line)) {
            blocks.extend(lines.iter().map(|line| Block::Text(pieces(line).0)));
            return;
        }
        let mut all = String::new();
        for (i, line) in lines.iter().enumerate() {
            let line = if i > 0 {
                all.push(' ');
                line.trim_start_matches(BLANKS)
            } else {
                line
            };
            all.push_str(line);
        }
        let pieces = pieces(&all).0;
        blocks.push(match mark {
            Some(mark) => Block::Item(mark, pieces),
            None => Block::Text(pieces),
        });
    }
}

/// Whether the line starts as code does in a message without marks around it.
fn is_set_in(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}

/// Whether the line starts with one word, a colon and a blank, such as `Refs: `, or ends there.
fn has_name(line: &str) -> bool {
    let word = line.split(BLANKS).next().unwrap_or_default();
    word.strip_suffix(':').is_some_and(|word| !word.is_empty())
}

/// The lines of a text and its blocks of code. Blank lines at the start and the end are left out.
fn rows(text: &str) -> Vec<Row<'_>> {
    let unbroken = |line| str::strip_suffix(line, '\r').unwrap_or(line);
    let lines: Vec<_> = text.split('\n').map(unbroken).collect();
    let mut rows = Vec::new();
    let mut rest = &lines[..];
    let (mut is_free, mut has_end) = (false, true);
    while let [line, after @ ..] = rest {
        rest = after;
        let short = line.trim_end_matches(BLANKS);
        if short.is_empty() {
            is_free = true;
            continue;
        }
        if std::mem::take(&mut is_free) && !rows.is_empty() {
            rows.push(Row::Free);
        }
        if !short.starts_with(FENCE) {
            rows.push(Row::Line(short));
            continue;
        }
        // If there was no end below an earlier line, there is none below this one.
        let is_end = |line: &&str| line.trim_end_matches(BLANKS) == FENCE;
        let end = after.iter().take_while(|_| has_end).position(is_end);
        has_end = end.is_some();
        match end.and_then(|end| after.split_at_checked(end)) {
            Some((code, [_, below @ ..])) if !code.is_empty() => {
                rows.push(Row::Code(spaced(&code.join("\n"))));
                rest = below;
            }
            Some((_, [end, below @ ..])) => {
                rows.extend([short, end.trim_end_matches(BLANKS)].map(Row::Typed));
                rest = below;
            }
            _ => rows.push(Row::Typed(short)),
        }
    }
    rows
}

/// What a screen reader is told: the words, without the marks that were read as marks.
pub(super) fn told_of(blocks: &[Block]) -> String {
    let words = |pieces: &[Piece]| -> String {
        let texts = pieces.iter().map(|piece| told(&piece.text));
        texts.collect()
    };
    let lines = blocks.iter().map(|block| match block {
        Block::Headline(pieces) | Block::Label(pieces) | Block::Text(pieces) => words(pieces),
        Block::Item(mark, pieces) => format!("{mark} {}", words(pieces)),
        Block::Code(lines) => lines.split('\n').map(told).collect::<Vec<_>>().join("\n"),
        Block::Free => String::new(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// What a line outside a block of code is. It has no blanks at its end.
fn of_line(line: &str, is_first: bool) -> Block {
    match title(line) {
        Some(pieces) if is_first => Block::Headline(pieces),
        Some(pieces) => Block::Label(pieces),
        None => match item(line) {
            Some((mark, text)) => Block::Item(mark, pieces(text).0),
            None => Block::Text(pieces(line).0),
        },
    }
}

/// The words of a headline or a label, if the line is one.
fn title(line: &str) -> Option<Vec<Piece>> {
    let (whole, is_one_pair) = pieces(line);
    if is_one_pair {
        return Some(whole);
    }
    let text = line.trim_start_matches('#');
    let hashes = line.len() - text.len();
    let text = after_blank(text).filter(|_| (1..=HASHES).contains(&hashes))?;
    Some(pieces(text).0)
}

/// What stands before an item, and its text, if the line is one.
fn item(line: &str) -> Option<(String, &str)> {
    let line = line.trim_start_matches(BLANKS);
    if let Some(text) = line.strip_prefix(['-', '*', '•']) {
        return Some(("•".to_owned(), after_blank(text)?));
    }
    let text = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = line.strip_suffix(text)?;
    let text = after_blank(text.strip_prefix('.')?)?;
    let mark = (1..=DIGITS)
        .contains(&number.len())
        .then(|| format!("{number}."))?;
    Some((mark, text))
}

/// What stands after a mark and one or more blanks. None without a blank.
fn after_blank(text: &str) -> Option<&str> {
    let after = text.trim_start_matches(BLANKS);
    (after.len() < text.len()).then_some(after)
}

/// A line without any marks.
fn typed(line: &str) -> Block {
    let text = spaced(line);
    let look = Look::Plain;
    Block::Text(vec![Piece { look, text }])
}

fn spaced(text: &str) -> String {
    text.replace('\t', TAB)
}

/// A line by its backticks and stars, before the stars have partners.
enum Part<'a> {
    Text(&'a str),
    Code(&'a str),
    Stars,
}

/// The pieces of a line, and whether it is one pair of stars with all the rest between them.
fn pieces(line: &str) -> (Vec<Piece>, bool) {
    let parts = parts(line);
    let is_stars = |part: &Part<'_>| matches!(part, Part::Stars);
    let stars = parts.iter().filter(|part| is_stars(part)).count();
    let is_one_pair = matches!(&parts[..], [Part::Stars, _, .., Part::Stars]) && stars == 2;

    let mut pieces: Vec<Piece> = Vec::new();
    let mut push = |look, text: &str| match pieces.last_mut() {
        Some(last) if last.look == look && look != Look::Code => last.text.push_str(text),
        _ => pieces.push(Piece {
            look,
            text: text.to_owned(),
        }),
    };
    let (mut seen, mut look) = (0, Look::Plain);
    let mut parts = parts.iter().peekable();
    while let Some(part) = parts.next() {
        match part {
            Part::Text(text) => push(look, &spaced(text)),
            Part::Code(code) => push(Look::Code, &spaced(code)),
            Part::Stars => {
                seen += 1;
                if look == Look::Bold {
                    look = Look::Plain;
                } else if seen == stars {
                    push(look, STARS);
                } else if parts.next_if(|next| is_stars(next)).is_some() {
                    seen += 1;
                    push(look, STARS);
                    push(look, STARS);
                } else {
                    look = Look::Bold;
                }
            }
        }
    }
    (pieces, is_one_pair)
}

/// Backticks come first: between two of them nothing else is a mark.
fn parts(line: &str) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once('`') {
        let Some((code, below)) = after.split_once('`') else {
            break;
        };
        with_stars(before, &mut parts);
        if code.is_empty() {
            parts.push(Part::Text("``"));
        } else {
            parts.push(Part::Code(code));
        }
        rest = below;
    }
    with_stars(rest, &mut parts);
    parts
}

fn with_stars<'a>(text: &'a str, parts: &mut Vec<Part<'a>>) {
    for (i, text) in text.split(STARS).enumerate() {
        if i > 0 {
            parts.push(Part::Stars);
        }
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
    }
}

#[cfg(test)]
mod tests;
