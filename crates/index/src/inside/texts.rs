//! The own texts of steps: each has its tokens, with a `…` for each step in it.

use std::cmp::Reverse;
use std::ops::Range;

use core_rules::inside::{CodeText, Leaves};

use super::tokens::Tokens;

const GAP: &str = "…";

/// A part of the File that has a text of its own. Two of them lie one inside the other or apart.
#[derive(Clone)]
pub(super) struct Region {
    pub(super) bytes: Range<usize>,
    /// Whether what it is called on belongs to something else (D-131, 11).
    pub(super) is_cut: bool,
}

/// The texts of all regions.
pub(super) struct Texts {
    regions: Vec<Written>,
    /// For each token the region that it is in and where it is in its text. Empty if it isn't.
    places: Vec<(usize, Range<usize>)>,
}

/// One region with its text.
#[derive(Clone)]
pub(super) struct Written {
    pub(super) text: CodeText,
    /// The first and the last row of its own tokens, or of all if it has none.
    pub(super) rows: (usize, usize),
    pub(super) may_leave: Option<Leaves>,
    tokens: Range<usize>,
    /// The regions directly in it: their tokens, and where the `…` for them is.
    gaps: Vec<(Range<usize>, Range<usize>)>,
}

/// A region that is being written.
struct Open {
    region: usize,
    tokens: Range<usize>,
    text: String,
    rows: Option<(usize, usize)>,
    may_leave: Option<Leaves>,
    gaps: Vec<(Range<usize>, Range<usize>)>,
}

impl Open {
    fn add(&mut self, text: &str) -> Range<usize> {
        if !self.text.is_empty() {
            self.text.push(' ');
        }
        let start = self.text.len();
        self.text.push_str(text);
        start..self.text.len()
    }

    fn close(self, all: &Tokens) -> (usize, Written) {
        let row = |at: usize| all.all.get(at).map_or((0, 0), |token| token.rows);
        let ends = || (row(self.tokens.start).0, row(self.tokens.end - 1).1);
        let written = Written {
            text: CodeText::new(&self.text),
            rows: self.rows.unwrap_or_else(ends),
            may_leave: self.may_leave,
            tokens: self.tokens.clone(),
            gaps: self.gaps,
        };
        (self.region, written)
    }
}

impl Written {
    /// A region without a token, such as the header of a `loop`. It is on the line of the token
    /// before it.
    fn of_nothing(at: usize, tokens: &Tokens) -> Self {
        let before = at.checked_sub(1).and_then(|at| tokens.all.get(at));
        let row = before.map_or(0, |before| before.rows.1);
        Self {
            text: CodeText::new(""),
            rows: (row, row),
            may_leave: None,
            tokens: at..at,
            gaps: vec![],
        }
    }

    /// Where a token of this region is in its text, or the `…` that it is behind.
    fn place_of(&self, token: usize, places: &[(usize, Range<usize>)]) -> usize {
        let after = self.gaps.partition_point(|(tokens, _)| tokens.end <= token);
        match self.gaps.get(after) {
            Some((tokens, gap)) if tokens.start <= token => gap.start,
            _ => places.get(token).map_or(0, |(_, place)| place.start),
        }
    }
}

impl Texts {
    /// Of two regions that are the same part of the File, the first one has the other in it.
    pub(super) fn of(regions: &[Region], tokens: &Tokens) -> Self {
        let within: Vec<_> = regions.iter().map(|it| tokens.within(&it.bytes)).collect();
        let mut order: Vec<usize> = (0..regions.len()).collect();
        order.sort_by_key(|&at| (within[at].start, Reverse(within[at].end), at));
        let mut order = order.into_iter().peekable();
        let mut written: Vec<Option<Written>> = vec![None; regions.len()];
        let mut places = Vec::with_capacity(tokens.all.len());
        let mut open: Vec<Open> = vec![];
        for (at, token) in tokens.all.iter().enumerate() {
            while let Some(done) = open.pop_if(|open| open.tokens.end <= at) {
                let (region, done) = done.close(tokens);
                written[region] = Some(done);
            }
            while let Some(region) = order.next_if(|&next| within[next].start <= at) {
                let tokens = within[region].clone();
                if tokens.is_empty() {
                    continue;
                }
                if let Some(around) = open.last_mut() {
                    // The `…` that one starts with stands for this one too.
                    let is_there = regions[around.region].is_cut && around.text == GAP;
                    let gap = match is_there {
                        true => 0..GAP.len(),
                        false => around.add(GAP),
                    };
                    around.gaps.push((tokens.clone(), gap));
                }
                open.push(Open {
                    region,
                    tokens,
                    text: if regions[region].is_cut { GAP } else { "" }.into(),
                    rows: None,
                    may_leave: None,
                    gaps: vec![],
                });
            }
            places.push(match open.last_mut() {
                Some(around) if !token.is_needless => {
                    let place = around.add(&tokens.text(token));
                    let first = around.rows.map_or(token.rows.0, |rows| rows.0);
                    around.rows = Some((first, token.rows.1));
                    // With both it is the call, whatever comes first.
                    around.may_leave = match around.may_leave {
                        Some(Leaves::Call) => around.may_leave,
                        so_far => token.may_leave.or(so_far),
                    };
                    (around.region, place)
                }
                _ => (usize::MAX, 0..0),
            });
        }
        for done in open {
            let (region, done) = done.close(tokens);
            written[region] = Some(done);
        }
        let regions = written.into_iter().zip(within);
        let regions = regions.map(|(written, tokens_of)| {
            written.unwrap_or_else(|| Written::of_nothing(tokens_of.start, tokens))
        });
        Self {
            regions: regions.collect(),
            places,
        }
    }

    /// The text of one region, by its place in the list that this was made of.
    pub(super) fn region(&self, region: usize) -> &Written {
        &self.regions[region]
    }

    /// The part of a text from the start of a chain to the end of a call in it. It is of the
    /// region that the end of the call is in, from its start if the chain starts before it.
    pub(super) fn of_call(&self, chain: usize, end: usize, tokens: &Tokens) -> CodeText {
        let call = tokens.exactly(&(chain..end));
        let (first, last) = (call.start, call.end.saturating_sub(1));
        let nothing = || CodeText::new("");
        let Some((region, place)) = self.places.get(last) else {
            return nothing();
        };
        let Some(region) = self.regions.get(*region) else {
            return nothing();
        };
        let start = if first < region.tokens.start {
            0
        } else {
            region.place_of(first, &self.places)
        };
        region.text.part(start..place.end).unwrap_or_else(nothing)
    }
}
