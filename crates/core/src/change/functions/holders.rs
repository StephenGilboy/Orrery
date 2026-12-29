use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::model::{Function, LineRange};

/// A part of a Function. The one that says more about what changed is the greater (D-47).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::change) enum Part {
    Doc,
    Body,
    Signature,
}

/// Each line of some ranges with the innermost Function that has it, and in which part. None for
/// a line in no Function.
///
/// The Functions are those of one side of a File, and the ranges go down that side. It is one
/// pass, because a File can have a great many of both.
pub(in crate::change) fn holders(
    functions: &[Function],
    ranges: impl Iterator<Item = LineRange>,
) -> impl Iterator<Item = (u32, Option<(&Function, Part)>)> {
    // The inner of two Functions comes after the outer one: it starts later or ends earlier, and
    // if both are on one line, its name begins with the outer one's.
    let mut inwards: Vec<_> = functions.iter().collect();
    inwards.sort_by_key(|f| (f.lines.first(), Reverse(f.lines.last()), &f.id.name));

    let mut parts = Vec::new();
    for (depth, function) in inwards.iter().enumerate() {
        let lines = function.lines;
        for (part, range) in [
            (Part::Doc, lines.doc()),
            (Part::Signature, lines.signature()),
            (Part::Body, lines.body()),
        ] {
            parts.extend(range.map(|range| (range, depth, part)));
        }
    }
    parts.sort_unstable();

    let mut ahead = parts.into_iter().peekable();
    // The parts that have begun, the innermost on top. One that has ended is dropped once it is
    // on top.
    let mut begun = BinaryHeap::new();
    let lines = ranges.flat_map(|range| range.first().get()..=range.last().get());
    lines.map(move |line| {
        while let Some((range, depth, part)) = ahead.next_if(|next| next.0.first().get() <= line) {
            begun.push((depth, part, range.last().get()));
        }
        while begun.peek().is_some_and(|(_, _, last)| *last < line) {
            begun.pop();
        }
        let innermost = begun.peek();
        let holder = innermost
            .and_then(|(depth, part, _)| inwards.get(*depth).map(|function| (*function, *part)));
        (line, holder)
    })
}
