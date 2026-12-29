//! Generated Files against a second reading of D-183 and D-192, which goes through all pairs.

use std::cmp::Reverse;

use core_rules::model::{Function, LineNumber};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use super::file::{File, OneSide, function, told};

const TEXTS: [&str; 7] = ["a", "b", " a", "c;", "", "}", "_ =>"];
const NAMES: [&str; 6] = ["f", "g", "g::h", "k", "m", "n"];

/// Where a Function starts in its File, in parts of a thousand, and how many lines its doc
/// comment, signature and body have.
type Place = (usize, [u32; 3]);

fn any_places() -> impl Strategy<Value = Vec<Option<Place>>> {
    let parts = [0..3_u32, 0..3, 0..9];
    vec(
        proptest::option::weighted(0.7, (0..1_000_usize, parts)),
        NAMES.len(),
    )
}

prop_compose! {
    fn any_file()(
        lines in vec((select(vec!['=', '=', '=', '=', '-', '+']), select(TEXTS.to_vec())), 1..40),
        base in any_places(),
        head in any_places(),
    ) -> (File, Vec<(char, &'static str)>) {
        let mut file = File::of_lines(lines.iter().copied());
        for (side, places) in [(&mut file.base, base), (&mut file.head, head)] {
            let count = side.text.iter().filter(|byte| **byte == b'\n').count() as u32;
            let functions = NAMES.iter().zip(places);
            let functions = functions.filter_map(|(name, place)| at(name, place?, count));
            side.functions = functions.collect();
        }
        (file, lines)
    }
}

/// The Function there, cut off at the end of the File. None if nothing but a doc is left.
fn at(name: &str, (start, lengths): Place, count: u32) -> Option<Function> {
    let mut next = start as u32 * count / 1_000 + 1;
    let parts = lengths.map(|length| {
        let first = next;
        next = (next + length).min(count + 1);
        (first < next).then(|| (first, next - 1))
    });
    (parts[1].is_some() || parts[2].is_some()).then(|| function(name, parts))
}

/// The Function that has this line in its code, unless one further in has it.
fn holder(side: &OneSide, line: u32) -> Option<&Function> {
    let line = LineNumber::new(line).unwrap();
    let is_in_code = |function: &Function| {
        let lines = function.lines;
        [lines.signature(), lines.body()]
            .iter()
            .flatten()
            .any(|range| range.contains(line))
    };
    let is_in = |function: &&Function| {
        is_in_code(function) || function.lines.doc().is_some_and(|doc| doc.contains(line))
    };
    let innermost = side.functions.iter().filter(is_in).max_by_key(|function| {
        let lines = function.lines;
        (lines.first(), Reverse(lines.last()), &function.id.name)
    });
    innermost.filter(|function| is_in_code(function))
}

/// The lines that count of a Function in the head: the text, and the Function of the base that
/// each came from.
fn lines_of<'a>(
    function: &Function,
    file: &'a File,
    rows: &[(char, &'a str)],
) -> Vec<(&'a str, Option<&'a Function>)> {
    let (mut old, mut new) = (0, 0);
    let mut lines = vec![];
    for (mark, text) in rows {
        old += u32::from(*mark != '+');
        new += u32::from(*mark != '-');
        let is_its = *mark != '-' && holder(&file.head, new) == Some(function);
        if is_its && text.contains(['a', 'b', 'c']) {
            let from = (*mark == '=').then(|| holder(&file.base, old)).flatten();
            lines.push((text.trim(), from));
        }
    }
    lines
}

fn by_all_pairs(file: &File, rows: &[(char, &str)]) -> Vec<String> {
    let mut told = vec![];
    let old_of = |name| file.base.functions.iter().find(|old| old.id.name == name);
    let new = file.head.functions.iter();
    for new in new.filter(|new| old_of(new.id.name.clone()).is_none()) {
        let lines = lines_of(new, file, rows);
        let from = |old: &Function| lines.iter().filter(|line| line.1 == Some(old)).count();
        let best = file.base.functions.iter().min_by_key(|old| {
            let place = old.lines;
            (
                Reverse(from(old)),
                place.first(),
                Reverse(place.last()),
                &old.id.name,
            )
        });
        let Some(old) = best.filter(|old| from(old) > 0 && 2 * from(old) >= lines.len()) else {
            continue;
        };
        let mut left = vec![];
        for function in &file.head.functions {
            if function.id.name == old.id.name {
                left.extend(
                    lines_of(function, file, rows)
                        .into_iter()
                        .map(|line| line.0),
                );
            }
        }
        let all = left.len();
        for (text, _) in lines.iter().filter(|line| line.1 == Some(old)) {
            if let Some(place) = left.iter().position(|other| other == text) {
                left.remove(place);
            }
        }
        let kind = match 2 * (all - left.len()) >= from(old) {
            true => "copied",
            false => "moved",
        };
        let row = format!("{} {kind} from {}", new.id.name, old.id.name);
        let place = new.lines;
        told.push((
            (place.first(), Reverse(place.last()), new.id.name.clone()),
            row,
        ));
    }
    told.sort();
    told.into_iter().map(|(_, row)| row).collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(4_000)
    })]

    #[test]
    fn any_file_has_the_origins_that_a_reading_of_all_pairs_finds((file, rows) in any_file()) {
        let expected = match file.hunks.is_empty() {
            true => vec![],
            false => by_all_pairs(&file, &rows),
        };
        prop_assert_eq!(told(&file), expected);
    }
}
