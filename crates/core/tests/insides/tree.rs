//! Functions written down as a tree, and two real ones: `publishing` and `readR2`.

use std::iter::Peekable;

use core_rules::inside::{Each, InnerStep, Input, InsideParts, Leaves, Symbol, Way};

use super::insides::{from_step, input, text};

/// A Function from its written tree. What goes in is `name: Type` or only a name, with a comma
/// between two. Each step is a row, further right than the one it is inside of:
///
/// ```text
/// 3 cube gate <- slug, 1, (2)
/// ```
///
/// That is its number, its symbol, its name and what it uses, with what only its closures name in
/// brackets. `cube(stop)` is one that gives `stop`, `cube?` has a `?` that can end the call, and
/// `cube~` one that can end a callback. A row `= yes` begins a way, and `= yes, Call` one that leaves
/// something.
pub fn function(takes: &str, rows: &str) -> InsideParts {
    let takes: Vec<_> = takes
        .split(", ")
        .filter(|it| !it.is_empty())
        .map(|input| {
            let (name, written) = match input.split_once(": ") {
                Some((name, written)) => (name, Some(text(written))),
                None => (input, None),
            };
            Input {
                name: text(name),
                written_type: written,
            }
        })
        .collect();
    let rows = rows.lines().filter(|row| !row.trim().is_empty());
    let mut rows = rows
        .map(|row| (row.len() - row.trim_start().len(), row.trim()))
        .peekable();
    let steps = steps_of(&mut rows, 0, &takes);
    assert_eq!(rows.next(), None);
    InsideParts {
        takes,
        gives: None,
        steps,
        left_out: vec![],
        text: text("{ }"),
    }
}

/// The steps that stand at least this far to the right, up to the next way.
fn steps_of<'a>(
    rows: &mut Peekable<impl Iterator<Item = (usize, &'a str)>>,
    least: usize,
    takes: &[Input],
) -> Vec<InnerStep> {
    let mut steps = vec![];
    while let Some((indent, row)) = rows.next_if(|(at, row)| *at >= least && !row.starts_with('='))
    {
        let (head, used) = row.split_once(" <-").unwrap_or((row, ""));
        let mut head = head.splitn(3, ' ');
        let number = head.next().unwrap().parse().unwrap();
        let symbol = head.next().unwrap();
        let (symbol, gives) = match symbol.split_once('(') {
            Some((symbol, gives)) => (symbol, gives.strip_suffix(')').map(text)),
            None => (symbol, None),
        };
        let may_leave = match symbol.chars().last() {
            Some('?') => Some(Leaves::Call),
            Some('~') => Some(Leaves::Callback),
            _ => None,
        };
        let symbol = match symbol.trim_end_matches(['?', '~']) {
            "cube" => Symbol::Cube,
            "diamond" => Symbol::Diamond,
            "loop" => Symbol::Hexagon(Each::Loop),
            "map" => Symbol::Hexagon(Each::ListCall),
            "funnel" => Symbol::Funnel,
            "wedge" => Symbol::Wedge,
            other => panic!("{other}"),
        };
        let source = |name: &str| {
            let of_input = takes.iter().position(|input| input.name.as_str() == name);
            match of_input {
                Some(at) => input(at as u32 + 1),
                None => from_step(name.parse().unwrap()),
            }
        };
        let used: Vec<_> = used
            .split(',')
            .map(str::trim)
            .filter(|it| !it.is_empty())
            .collect();
        let only = used
            .iter()
            .filter_map(|it| it.strip_prefix('(')?.strip_suffix(')'));
        let mut step = InnerStep {
            uses: used
                .iter()
                .map(|it| source(it.trim_matches(['(', ')'])))
                .collect(),
            only_in_closures: only.map(source).collect(),
            bound_to: gives,
            may_leave,
            ..super::insides::step(number, symbol, head.next().unwrap(), number)
        };
        step.inside = steps_of(rows, indent + 1, takes);
        while let Some((at, row)) = rows.next_if(|(at, row)| *at > indent && row.starts_with('=')) {
            let row = row.strip_prefix("= ").unwrap();
            let (answer, leaves) = match row.split_once(", ") {
                Some((answer, leaves)) => (answer, Some(leaves_of(leaves))),
                None => (row, None),
            };
            step.ways.push(Way {
                answer: text(answer),
                leaves,
                steps: steps_of(rows, at + 1, takes),
            });
        }
        steps.push(step);
    }
    steps
}

fn leaves_of(name: &str) -> Leaves {
    match name {
        "Call" => Leaves::Call,
        "Callback" => Leaves::Callback,
        "Round" => Leaves::Round,
        "Loop" => Leaves::Loop,
        "Switch" => Leaves::Switch,
        "Block" => Leaves::Block,
        "Catch" => Leaves::Catch,
        other => panic!("{other}"),
    }
}

/// `publishing` of #710, which Stephen walked through, from `domain/page-tools.ts`.
pub const PUBLISHING: (&str, &str) = (
    "ctx: ToolContext, gate: Gate, slug: string, version: string, replaces: number, \
     slot: SlotWord | undefined",
    r#"
1 cube(r) ready <- ctx
2 diamond "result" in r <- 1
  = yes, Call
  = no
3 cube indexOf <- 1
4 cube(text) bytesFor <- ctx, slug, version, 3
5 diamond typeof text !== "string" <- 4
  = yes, Call
  = no
6 cube indexOf <- 1
7 cube(next) publishPageIndex <- ctx, slug, version, replaces, slot, 4, 6
8 diamond !next.ok <- 7
  = yes, Call
    9 cube generationOf <- 1
    10 cube nextRefusedAnswer <- 7, 9
  = no
11 diamond next.value.status.unchanged <- 7
  = yes, Call
    12 cube pagePublishedAnswer <- slug, version, 7
  = no
13 cube nextPageIndexQuestion <- 7
14 cube generationOf <- 1
15 cube(stop) gate <- gate, 13, 14
16 diamond stop !== undefined <- 15
  = yes, Call
  = no
17 cube(done) signAndSwap <- ctx, (version), 1, (4), 7
  18 cube putPage <- ctx, version, 4
19 diamond typeof done !== "number" <- 17
  = yes, Call
  = no
20 cube recordListed <- ctx, slug, version, 17
21 cube dropDraftIf <- ctx, slug, version
22 cube pagePublishedAnswer <- slug, version, 7
"#,
);

/// `readR2` of #538, whose `continue` ends no call.
pub const READ_R2: (&str, &str) = (
    "store: KeyedStore, bucket: R2Source",
    r#"
1 cube meter <- store
2 cube readPointers <- store
  3 cube (await text(key))?.value ?? null <- 2
4 loop do … while (cursor !== undefined)
  5 diamond cursor === undefined
    = yes
    = no
  6 cube list <- bucket, 5
  7 funnel filter <- (store), 6
    8 cube isCopied <- store, 7
  9 loop for (const o of copied) <- 7
    10 cube add <- 1, 9
  11 loop for (let i = 0; i < copied.length; i += R2_AT_ONCE) <- 7
    12 cube slice <- 7, 11
    13 map map <- 12
      14 cube text <- 13
    15 loop for (const r of read) <- 13
      16 diamond r === null <- 15
        = yes, Round
        = no
      17 cube Object.entries <- 15
      18 funnel filter <- 17
        19 cube v !== undefined <- 18
      20 wedge some <- 18
        21 cube typeof v !== "string" <- 20
      22 diamond http.some(([, v]) => typeof v !== "string") <- 20
        = yes, Call
        = no
      23 cube r.o.customMetadata ?? {} <- 15
      24 cube get <- 2, 15
      25 diamond http.length === 0 <- 18
        = yes
        = no
          26 cube Object.fromEntries <- 18
      27 diamond Object.keys(custom).length === 0 <- 23
        = yes
        = no
      28 cube push <- 15, 24, 25, 27
  29 diamond page.truncated <- 6
    = yes
    = no
30 map map
31 cube new Set <- 30
32 cube checkPointers <- store, 2, 31
"#,
);
