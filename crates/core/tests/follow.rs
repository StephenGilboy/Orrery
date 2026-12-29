//! Following a value through a Function: CORE-0021, D-180.
#![cfg(test)]

mod insides;

use std::collections::{BTreeMap, BTreeSet};
use std::iter::Peekable;
use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use core_rules::inside::{
    CanEnd, ComparedInside, ComparedStep, Each, Followed, Giver, InnerNumber, InnerStep, Input,
    Inside, InsideParts, Leaves, ListedInput, Sides, Source, StepInCommit, Symbol, Way, compare,
    places_of,
};
use core_rules::model::Side;
use core_rules::walk::InnerPath;
use insides::{
    CLAIMS_FOR_ROUTED, FIRST, any_inside, claims_for_routed, from_step, generated_lines, input,
    text,
};
use proptest::prelude::*;

/// A Function from its written tree. What goes in is `name: Type` or only a name, with a comma
/// between two. Each step is a row, further right than the one it is inside of:
///
/// ```text
/// 3 cube gate <- slug, 1, (2)
/// ```
///
/// That is its number, its symbol, its name and what it uses, with what only its closures name in
/// brackets. `cube(stop)` is one that gives `stop`. A row `= yes` begins a way, and `= yes, Call` one that leaves something.
fn function(takes: &str, rows: &str) -> InsideParts {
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
        let symbol = match symbol {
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
            ..insides::step(number, symbol, head.next().unwrap(), number)
        };
        step.inside = steps_of(rows, indent + 1, takes);
        while let Some((at, row)) = rows.next_if(|(at, row)| *at > indent && row.starts_with('=')) {
            let row = row.strip_prefix("= ").unwrap();
            let (answer, leaves) = match row.split_once(", ") {
                Some((answer, "Call")) => (answer, Some(Leaves::Call)),
                Some((answer, "Round")) => (answer, Some(Leaves::Round)),
                Some(other) => panic!("{other:?}"),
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

fn made(parts: InsideParts) -> Inside {
    Inside::new(generated_lines(), parts).unwrap()
}

/// In the head alone.
fn new(takes: &str, rows: &str) -> ComparedInside {
    compare(Sides::Head(made(function(takes, rows))))
}

fn path(numbers: &[u32]) -> Option<InnerPath> {
    let numbers = numbers.iter().map(|it| NonZeroU32::new(*it).unwrap());
    InnerPath::new(numbers.collect()).ok()
}

fn on(side: Side, step: &ComparedStep) -> Option<&StepInCommit> {
    match side {
        Side::Base => step.step.sides().base(),
        Side::Head => step.step.sides().head(),
    }
}

/// All steps of the list by their number in it, from 1.
fn listed(steps: &[ComparedStep]) -> Vec<&ComparedStep> {
    let mut found = vec![];
    for step in steps {
        found.push(step);
        found.extend(listed(&step.inside));
        found.extend(step.ways.iter().flat_map(|way| listed(&way.steps)));
    }
    found
}

fn input_named(list: &ComparedInside, side: Side, name: &str) -> Option<ListedInput> {
    let has_name = |sides: &Sides<Input>| {
        let of_side = match side {
            Side::Base => sides.base(),
            Side::Head => sides.head(),
        };
        of_side.is_some_and(|input| input.name.as_str() == name)
    };
    let at = list
        .takes
        .iter()
        .position(|input| has_name(input.sides()))?;
    ListedInput::new(at as u32 + 1)
}

/// One row for each stop: its id, its name, what it uses of the value, by the names of inputs and
/// the numbers that steps have in this Commit, and how many further in use it.
fn rows(list: &ComparedInside, side: Side, stops: &[Followed]) -> Vec<String> {
    let steps = listed(&list.steps);
    let row = |stop: &Followed| {
        let step = list.step_at(&stop.id).unwrap();
        assert_eq!(step.number, stop.step);
        let givers = stop.uses.iter().map(|giver| match giver {
            Giver::Input(input) => {
                let sides = list.takes[input.get() as usize - 1].sides();
                let input = match side {
                    Side::Base => sides.base(),
                    Side::Head => sides.head(),
                };
                input.unwrap().name.to_string()
            }
            Giver::Step(step) => {
                let step = steps[step.get() as usize - 1];
                on(side, step).unwrap().number.to_string()
            }
        });
        let givers: Vec<_> = givers.collect();
        let name = &on(side, step).unwrap().name;
        let row = format!("{} {name} <- {}", stop.id, givers.join(", "));
        match stop.further_in {
            0 => row.trim_end().to_owned(),
            count => format!("{} +{count}", row.trim_end()),
        }
    };
    stops.iter().map(row).collect()
}

/// The stops of the input with this name on a floor of a new Function, or of every step for `*`.
fn stops(list: &ComparedInside, value: &str, floor: &[u32]) -> Vec<String> {
    let value = match value {
        "*" => None,
        name => Some(input_named(list, Side::Head, name).unwrap()),
    };
    let stops = list.follow(value, Side::Head, path(floor).as_ref());
    rows(list, Side::Head, &stops)
}

/// `publishing` of #710, which Stephen walked through, from `domain/page-tools.ts`.
const PUBLISHING: (&str, &str) = (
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
const READ_R2: (&str, &str) = (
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

#[test]
fn slug_has_13_stops_on_the_floor_of_publishing() {
    let list = new(PUBLISHING.0, PUBLISHING.1);
    assert_eq!(
        stops(&list, "slug", &[]),
        [
            "4 bytesFor <- slug",
            "5 typeof text !== \"string\" <- 4",
            "7 publishPageIndex <- slug, 4",
            "8 !next.ok <- 7 +1",
            "9 next.value.status.unchanged <- 7 +1",
            "10 nextPageIndexQuestion <- 7",
            "12 gate <- 13",
            "13 stop !== undefined <- 15",
            "14 signAndSwap <- 4, 7 +1",
            "15 typeof done !== \"number\" <- 17",
            "16 recordListed <- slug, 17",
            "17 dropDraftIf <- slug",
            "18 pagePublishedAnswer <- slug, 7",
        ]
    );
    assert_eq!(
        stops(&list, "gate", &[]),
        ["12 gate <- gate", "13 stop !== undefined <- 15"]
    );
    assert_eq!(stops(&list, "*", &[]).len(), 18);
    assert_eq!(stops(&list, "slug", &[8]), ["8.2 nextRefusedAnswer <- 7"]);
    assert_eq!(
        stops(&list, "slug", &[9]),
        ["9.1 pagePublishedAnswer <- slug, 7"]
    );
    assert_eq!(stops(&list, "slug", &[14]), ["14.1 putPage <- 4"]);
    let slug = input_named(&list, Side::Head, "slug");
    assert_eq!(list.first_value(Side::Head), slug);
}

/// The names of the stops are in the code that they stand for.
#[test]
fn spec_leads_through_the_code_of_claims_for_routed() {
    let last = FIRST + CLAIMS_FOR_ROUTED.lines().count() as u32 - 1;
    let list = compare(Sides::Head(
        Inside::new(insides::lines(FIRST, last), claims_for_routed()).unwrap(),
    ));
    assert_eq!(
        stops(&list, "spec", &[]),
        [
            "1 !ctx.token_scopes.allows(required) <- spec +1",
            "2 filter <- spec +1",
            "4 ScopeClaims::new <- spec, 3",
        ]
    );
    assert_eq!(stops(&list, "spec", &[1]), ["1.1 missing_scope <- spec"]);
    assert_eq!(
        stops(&list, "spec", &[2]),
        ["2.1 scope.motif() == audience <- spec"]
    );
    let spec = input_named(&list, Side::Head, "spec");
    let code = list.follow(spec, Side::Head, None).into_iter().map(|stop| {
        let step = on(Side::Head, list.step_at(&stop.id).unwrap()).unwrap();
        let line = step.lines.first().get() - FIRST;
        CLAIMS_FOR_ROUTED.lines().nth(line as usize).unwrap().trim()
    });
    assert_eq!(
        code.collect::<Vec<_>>(),
        [
            "if !ctx.token_scopes.allows(required) {",
            "let scopes: ScopeSet = ctx",
            "ScopeClaims::new(ClaimsFields {",
        ]
    );
}

/// By its number in the list, what each step says of the end of the call.
fn can_end(list: &ComparedInside, says: CanEnd) -> Vec<u32> {
    let steps = listed(&list.steps).into_iter();
    let steps = steps.filter(|step| step.can_end(Side::Head) == Some(says));
    steps.map(|step| step.number.get()).collect()
}

#[test]
fn six_checks_of_publishing_can_end_the_call_and_only_one_of_read_r2() {
    let list = new(PUBLISHING.0, PUBLISHING.1);
    assert_eq!(can_end(&list, CanEnd::Here), [2, 5, 8, 11, 16, 19]);
    assert_eq!(can_end(&list, CanEnd::Inside), [0; 0]);
    // `r === null` skips one file. The loops around the `throw` have it in them.
    let list = new(READ_R2.0, READ_R2.1);
    assert_eq!(can_end(&list, CanEnd::Here), [22]);
    assert_eq!(can_end(&list, CanEnd::Inside), [4, 11, 15]);
}

/// A Function that takes `slug` and others, and its stops of `slug` on some floors.
#[track_caller]
fn check(takes: &str, tree: &str, floors: &[(&[u32], &[&str])]) {
    let list = new(takes, tree);
    for (floor, expected) in floors {
        assert_eq!(stops(&list, "slug", floor), *expected, "{floor:?}: {tree}");
    }
}

#[test]
fn what_a_decision_or_a_loop_gives_belongs_to_the_value_if_a_step_in_it_does() {
    // const t = draft ? f(slug) : g(slug); use(t)
    check(
        "slug, draft",
        "
         1 diamond draft <- draft
           = yes
             2 cube f <- slug
           = no
             3 cube g <- slug
         4 cube use <- 1",
        &[
            (&[], &["1 draft <- +2", "2 use <- 1"]),
            (&[1], &["1.1 f <- slug", "1.2 g <- slug"]),
        ],
    );
    // for (const x of xs) { f(x); y = g(slug) } use(y)
    check(
        "slug, xs",
        "
         1 loop for <- xs
           2 cube f <- 1
           3 cube g <- slug
         4 cube use <- 1",
        &[
            (&[], &["1 for <- +1", "2 use <- 1"]),
            // What the loop hands to `f` is an `x`.
            (&[1], &["1.2 g <- slug"]),
        ],
    );
}

#[test]
fn what_only_stands_behind_a_check_of_the_value_does_not_belong_to_it() {
    // if (slug) { f(a) } g(a)
    check(
        "slug, a",
        "
         1 diamond slug <- slug
           = yes, Call
             2 cube f <- a
           = no
         3 cube g <- a",
        &[(&[], &["1 slug <- slug"]), (&[1], &[])],
    );
}

#[test]
fn a_closure_is_handed_what_its_step_uses_itself_and_not_what_only_closures_name() {
    // xs.map((x) => { f(x); g(slug); return h(x) })
    check(
        "slug, xs",
        "
         1 map map <- xs, (slug)
           2 cube f <- 1
           3 cube g <- slug
           4 cube h <- 1
         5 cube use <- 1",
        &[
            (&[], &["1 map <- slug +1", "2 use <- 1"]),
            (&[1], &["1.2 g <- slug"]),
        ],
    );
    // db.transaction(async (tx) => { lock(tx); insert(tx, slug) })
    check(
        "slug, db",
        "
         1 cube transaction <- db, (slug)
           2 cube lock <- 1
           3 cube insert <- slug, 1",
        &[
            (&[], &["1 transaction <- slug +1"]),
            (&[1], &["1.2 insert <- slug"]),
        ],
    );
    // pick(slug, (x) => { f(x); g(slug) })
    check(
        "slug",
        "
         1 cube pick <- slug
           2 cube f <- 1
           3 cube g <- slug",
        &[
            (&[], &["1 pick <- slug +2"]),
            (&[1], &["1.1 f <- 1", "1.2 g <- slug"]),
        ],
    );
    // f(() => { p(1); return slug }) and then use of it, where no step in it names the value.
    check(
        "slug",
        "
         1 cube f <- (slug)
           2 cube p
         3 cube use <- 1",
        &[(&[], &["1 f <- slug", "2 use <- 1"]), (&[1], &[])],
    );
    // One in another: a((x) => b(x, (y) => c(y, slug)))
    check(
        "slug",
        "
         1 cube a <- (slug)
           2 cube b <- 1, (slug)
             3 cube c <- slug, 2",
        &[
            (&[], &["1 a <- slug +2"]),
            (&[1], &["1.1 b <- slug +1"]),
            (&[1, 1], &["1.1.1 c <- slug"]),
        ],
    );
    // What the outer one is given goes through both: a(slug, (x) => b((y) => c(x)))
    check(
        "slug",
        "
         1 cube a <- slug
           2 cube b <- (1)
             3 cube c <- 1
             4 cube d <- 2",
        &[
            (&[], &["1 a <- slug +2"]),
            (&[1], &["1.1 b <- 1 +1"]),
            (&[1, 1], &["1.1.1 c <- 1"]),
        ],
    );
}

/// The first closure hands its result to the second one, but both belong to one step.
#[test]
fn of_two_closures_in_one_chain_the_second_is_not_followed() {
    // opt.and_then(|a| lookup(a, slug)).map(|b| g(b))
    check(
        "slug, opt",
        "
         1 cube and_then · map <- opt, (slug)
           2 cube lookup <- slug, 1
           3 cube g <- 1",
        &[
            (&[], &["1 and_then · map <- slug +1"]),
            (&[1], &["1.1 lookup <- slug"]),
        ],
    );
}

#[test]
fn a_decision_hands_to_its_ways_also_what_a_closure_in_its_value_names() {
    // match opt.and_then(|a| { p(a); lookup(a, slug) }) { Some(y) => g(y), None => h(1) }
    // and the same as an `if let`.
    check(
        "slug, opt",
        "
         1 diamond opt.and_then(…) <- opt, (slug)
           2 cube p <- 1
           3 cube lookup <- slug, 1
           = Some(y)
             4 cube g <- 1
             5 map map <- (1)
               6 cube k <- 1
           = None
             7 cube h",
        &[
            (&[], &["1 opt.and_then(…) <- slug +4"]),
            (
                &[1],
                &["1.2 lookup <- slug", "1.3 g <- 1", "1.4 map <- 1 +1"],
            ),
            (&[1, 4], &["1.4.1 k <- 1"]),
        ],
    );
}

/// The steps of a loop's body and of a closure in its header stand in one list, so `f` is a stop
/// too many.
#[test]
fn a_loop_hands_on_all_that_it_uses() {
    // while let Some(row) = db.next(|q| { f(q); q.eq(slug) }) { g(row); }
    check(
        "slug, db",
        "
         1 loop while let … <- db, (slug)
           2 cube f <- 1
           3 cube g <- 1",
        &[
            (&[], &["1 while let … <- slug +2"]),
            (&[1], &["1.1 f <- 1", "1.2 g <- 1"]),
        ],
    );
}

#[test]
fn every_step_has_all_that_it_uses_and_counts_all_steps_in_it() {
    let list = new(
        "a, b",
        "
         1 cube f <- a
         2 diamond x <- a, (b), 1
           3 cube g <- b, 2
           = yes
             4 loop for
               5 cube h <- 1
               6 cube k
           = no
             7 cube l <- 2",
    );
    let every = |floor: &[u32]| stops(&list, "*", floor);
    assert_eq!(every(&[]), ["1 f <- a", "2 x <- a, b, 1 +5"]);
    assert_eq!(
        every(&[2]),
        ["2.1 g <- b, 2", "2.2 for <- +2", "2.3 l <- 2"]
    );
    assert_eq!(every(&[2, 2]), ["2.2.1 h <- 1", "2.2.2 k <-"]);
    assert_eq!(every(&[1]), [""; 0]);
}

#[test]
fn a_floor_that_is_not_there_and_a_value_that_no_step_uses_have_no_stops() {
    let list = new("slug, other", "1 cube f <- slug");
    let slug = ListedInput::new(1);
    let follow = |value, side, floor: &[u32]| list.follow(value, side, path(floor).as_ref()).len();
    assert_eq!(follow(slug, Side::Head, &[]), 1);
    assert_eq!(follow(ListedInput::new(2), Side::Head, &[]), 0);
    assert_eq!(follow(ListedInput::new(3), Side::Head, &[]), 0);
    // The base has nothing of a new Function.
    for value in [slug, None] {
        assert_eq!(follow(value, Side::Base, &[]), 0);
        assert_eq!(follow(value, Side::Head, &[1]), 0);
        assert_eq!(follow(value, Side::Head, &[2]), 0);
        assert_eq!(follow(value, Side::Head, &[1, 1]), 0);
    }
}

#[test]
fn each_commit_has_its_own_stops_in_the_order_of_its_own_code() {
    let base = function(
        "slug, gone",
        "
         1 diamond x
           = A
             2 cube one <- slug
           = B
             3 cube two <- 2, gone
         4 cube old <- 1
         5 cube same <- slug",
    );
    let head = function(
        "came, slug",
        "
         1 diamond x
           = B
             2 cube two <- came
           = A
             3 cube one <- slug
             4 cube more <- 3
         5 cube same <- came",
    );
    let list = compare(Sides::Both {
        base: made(base),
        head: made(head),
    });
    let follow = |name: &str, side, floor: &[u32]| {
        let value = input_named(&list, side, name).unwrap();
        rows(
            &list,
            side,
            &list.follow(Some(value), side, path(floor).as_ref()),
        )
    };
    assert_eq!(
        follow("slug", Side::Base, &[]),
        ["1 x <- +2", "2 old <- 1", "3 same <- slug"]
    );
    // The list has the ways as the head has them.
    assert_eq!(
        follow("slug", Side::Base, &[1]),
        ["1.2 one <- slug", "1.1 two <- 2"]
    );
    assert_eq!(follow("gone", Side::Base, &[1]), ["1.1 two <- gone"]);
    assert_eq!(follow("slug", Side::Head, &[]), ["1 x <- +2"]);
    assert_eq!(
        follow("slug", Side::Head, &[1]),
        ["1.2 one <- slug", "1.3 more <- 3"]
    );
    assert_eq!(
        follow("came", Side::Head, &[]),
        ["1 x <- +1", "3 same <- came"]
    );
    // What only one has isn't there in the other.
    for (name, own, other) in [
        ("gone", Side::Base, Side::Head),
        ("came", Side::Head, Side::Base),
    ] {
        let value = input_named(&list, own, name);
        assert!(value.is_some());
        assert_eq!(list.follow(value, other, None), []);
    }
    let every = |side, floor: &[u32]| {
        rows(&list, side, &list.follow(None, side, path(floor).as_ref())).len()
    };
    assert_eq!([every(Side::Base, &[]), every(Side::Head, &[])], [3, 2]);
    assert_eq!([every(Side::Base, &[1]), every(Side::Head, &[1])], [2, 3]);
}

/// A second reading of the rules, by the tree as it was handed in and backwards from each step.
mod backwards {
    use super::*;

    /// In which of the lists of a step the next one stands.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum List {
        Inside,
        Way(usize),
    }

    struct Placed<'a> {
        step: &'a InnerStep,
        /// The steps around it from the outside in, and the list of each that leads on.
        around: Vec<(InnerNumber, List)>,
    }

    pub struct Reading<'a> {
        steps: BTreeMap<InnerNumber, Placed<'a>>,
        value: Source,
        /// What was asked before, and whether only by what the step names itself.
        known: BTreeMap<(InnerNumber, bool), bool>,
    }

    impl<'a> Reading<'a> {
        pub fn new(parts: &'a InsideParts, value: Source) -> Self {
            let mut steps = BTreeMap::new();
            let mut waiting: Vec<_> = parts.steps.iter().map(|step| (step, vec![])).collect();
            while let Some((step, around)) = waiting.pop() {
                let within = |list| [&around[..], &[(step.number, list)]].concat();
                waiting.extend(step.inside.iter().map(|it| (it, within(List::Inside))));
                for (at, way) in step.ways.iter().enumerate() {
                    waiting.extend(way.steps.iter().map(|it| (it, within(List::Way(at)))));
                }
                steps.insert(step.number, Placed { step, around });
            }
            Self {
                steps,
                value,
                known: BTreeMap::new(),
            }
        }

        /// Whether this step uses the value, or does by what not only its closures name.
        fn is_using(&mut self, number: InnerNumber, itself: bool) -> bool {
            if let Some(known) = self.known.get(&(number, itself)) {
                return *known;
            }
            let step = self.steps[&number].step;
            let sources = match itself {
                false => step.uses.clone(),
                true => &step.uses - &step.only_in_closures,
            };
            let is_using = sources.iter().any(|source| self.gives(*source, number));
            self.known.insert((number, itself), is_using);
            is_using
        }

        fn gives(&mut self, source: Source, user: InnerNumber) -> bool {
            let giver = match source {
                Source::Input(_) => return source == self.value,
                Source::Step(giver) => giver,
            };
            let around = &self.steps[&user].around;
            let list = around.iter().find(|(outer, _)| *outer == giver);
            match list.map(|(_, list)| *list) {
                None => self.is_using(giver, false) || !self.further_in(giver).is_empty(),
                Some(list) => {
                    let is_loop = self.steps[&giver].step.symbol == Symbol::Hexagon(Each::Loop);
                    self.is_using(giver, list == List::Inside && !is_loop)
                }
            }
        }

        /// What this step uses of the value.
        pub fn uses(&mut self, number: InnerNumber) -> BTreeSet<Source> {
            let uses = self.steps[&number].step.uses.clone();
            let of_value = uses.into_iter().filter(|it| self.gives(*it, number));
            of_value.collect()
        }

        /// The steps in this one that use the value.
        pub fn further_in(&mut self, outer: InnerNumber) -> Vec<InnerNumber> {
            let is_in = |placed: &Placed| placed.around.iter().any(|(it, _)| *it == outer);
            let inside = self.steps.iter().filter(|(_, placed)| is_in(placed));
            let inside: Vec<_> = inside.map(|(number, _)| *number).collect();
            let using = inside.into_iter().filter(|it| self.is_using(*it, false));
            using.collect()
        }

        /// The steps right in this one, or of the first level, by their number.
        pub fn floor(&self, outer: Option<InnerNumber>) -> Vec<InnerNumber> {
            let innermost = |placed: &Placed| placed.around.last().map(|(outer, _)| *outer);
            let on_floor = self.steps.iter().filter(|(_, it)| innermost(it) == outer);
            on_floor.map(|(number, _)| *number).collect()
        }
    }
}

/// The way to each step of the list, and to the floor of the Function.
fn floors(list: &ComparedInside) -> Vec<Vec<u32>> {
    let mut found = vec![vec![]];
    let mut at = 0;
    while let Some(outer) = found.get(at).cloned() {
        let inner = (1..).map(|number| [&outer[..], &[number]].concat());
        found.extend(inner.take_while(|it| list.step_at(&path(it).unwrap()).is_some()));
        at += 1;
    }
    found
}

/// Names that tell the inputs apart, so that a value of one Commit can be found in the list.
fn with_names(mut parts: InsideParts, names: [&str; 4]) -> InsideParts {
    for (input, name) in parts.takes.iter_mut().zip(names) {
        input.name = text(name);
    }
    parts
}

proptest! {
    #[test]
    fn the_stops_are_what_a_reading_from_each_step_backwards_finds(
        base in any_inside(),
        head in any_inside(),
    ) {
        let base = with_names(base, ["p", "q", "r", "s"]);
        let head = with_names(head, ["r", "t", "p", "q"]);
        let list = compare(Sides::Both { base: made(base.clone()), head: made(head.clone()) });
        let steps = listed(&list.steps);
        for (parts, side) in [(&base, Side::Base), (&head, Side::Head)] {
            for (at, value) in parts.takes.iter().enumerate() {
                let mut reading = backwards::Reading::new(parts, input(at as u32 + 1));
                let value = input_named(&list, side, value.name.as_str());
                prop_assert!(value.is_some());
                let source = |giver: &Giver| match giver {
                    Giver::Input(input) => {
                        let of_side = parts.takes.iter().position(|own| {
                            let name = own.name.as_str();
                            input_named(&list, side, name) == Some(*input)
                        });
                        insides::input(of_side.unwrap() as u32 + 1)
                    }
                    Giver::Step(step) => {
                        let step = steps[step.get() as usize - 1];
                        Source::Step(on(side, step).unwrap().number)
                    }
                };
                for floor in floors(&list) {
                    let floor = path(&floor);
                    let outer = floor.as_ref().map(|it| on(side, list.step_at(it).unwrap()));
                    let expected: Vec<_> = match outer {
                        Some(None) => vec![],
                        outer => {
                            let outer = outer.flatten().map(|it| it.number);
                            let stops = reading.floor(outer).into_iter().map(|own| {
                                (own, reading.uses(own), reading.further_in(own).len())
                            });
                            stops.filter(|(_, uses, within)| !uses.is_empty() || *within > 0).collect()
                        }
                    };
                    let stops = list.follow(value, side, floor.as_ref());
                    let stops = stops.iter().map(|stop| {
                        let step = list.step_at(&stop.id).unwrap();
                        assert_eq!(step.number, stop.step);
                        let uses: BTreeSet<_> = stop.uses.iter().map(source).collect();
                        assert_eq!(uses.len(), stop.uses.len());
                        (on(side, step).unwrap().number, uses, stop.further_in)
                    });
                    prop_assert_eq!(stops.collect::<Vec<_>>(), expected);
                }
            }
        }
    }
}

/// So many steps in a row of loops, eight in each, and each step uses the fifty before it.
fn large(steps: u32) -> ComparedInside {
    let step = |number: u32| InnerStep {
        uses: (number.saturating_sub(50)..number)
            .map(|above| {
                if above == 0 {
                    input(1)
                } else {
                    from_step(above)
                }
            })
            .collect(),
        ..insides::step(number, Symbol::Hexagon(Each::Loop), "a", 1)
    };
    let with_seven = |first: u32| InnerStep {
        inside: (first + 1..first + 8).map(step).collect(),
        ..step(first)
    };
    let mut parts = function("slug", "");
    parts.steps = (1..=steps).step_by(8).map(with_seven).collect();
    compare(Sides::Both {
        base: made(parts.clone()),
        head: made(parts),
    })
}

/// With `--release` and `--nocapture` it says how long the larger one takes.
#[test]
fn four_times_the_steps_and_lines_take_less_than_seven_times_as_long() {
    let time = |list: &ComparedInside| -> Duration {
        let start = Instant::now();
        let stops = list.follow(ListedInput::new(1), Side::Head, None);
        let time = start.elapsed();
        assert_eq!(stops.len(), list.steps.len());
        time
    };
    let (few, many) = (large(504), large(2_000));
    assert_eq!(many.uses.len(), 98_775);
    // Eight runs of the few together take about as long as two of the many, right after them. So a
    // busy machine slows both alike, and the middle one of the ratios leaves out the odd ones.
    let mut longest = Duration::ZERO;
    let ratio = |_| {
        let eight_times_few: Duration = (0..8).map(|_| time(&few)).sum();
        let twice_many = time(&many) + time(&many);
        longest = longest.max(twice_many / 2);
        4.0 * twice_many.as_secs_f64() / eight_times_few.as_secs_f64()
    };
    let mut ratios: Vec<f64> = (0..21).map(ratio).collect();
    ratios.sort_by(f64::total_cmp);
    println!("2,000 steps and 98,775 lines: {longest:?} at most");
    let times = ratios[10];
    assert!(times < 7.0, "{times:.1} times as long");
}

/// Which names are lit at a stop (D-193).
mod names {
    use super::*;

    /// The names at each stop of the value on this floor.
    fn names(list: &ComparedInside, side: Side, value: &str, floor: &[u32]) -> Vec<String> {
        let value = input_named(list, side, value);
        assert!(value.is_some());
        let stops = list.follow(value, side, path(floor).as_ref());
        let names = stops.iter().map(|stop| {
            let names: Vec<_> = list.names_at(stop, side).into_iter().collect();
            let step = on(side, list.step_at(&stop.id).unwrap()).unwrap();
            format!("{}: {}", step.name, names.join(" "))
        });
        names.map(|row| row.trim_end().to_owned()).collect()
    }

    #[test]
    fn at_each_stop_of_slug_in_publishing_they_are_what_it_uses_and_what_it_gives() {
        let list = new(PUBLISHING.0, PUBLISHING.1);
        assert_eq!(
            names(&list, Side::Head, "slug", &[]),
            [
                "bytesFor: slug text",
                "typeof text !== \"string\": text",
                "publishPageIndex: next slug text",
                "!next.ok: next",
                "next.value.status.unchanged: next",
                "nextPageIndexQuestion: next",
                "gate: stop",
                "stop !== undefined: stop",
                "signAndSwap: done next text",
                "typeof done !== \"number\": done",
                "recordListed: done slug",
                "dropDraftIf: slug",
                "pagePublishedAnswer: next slug",
            ]
        );
        // So do those in the condition of a decision.
        let in_condition = new("a", "1 diamond c <- a\n  2 cube(x) f <- a\n  = yes\n  = no");
        assert_eq!(names(&in_condition, Side::Head, "a", &[1]), ["f: a x"]);
        // Nothing but steps inside it uses `version` at a check, so only what it gives counts.
        let only_inside = new("a", "1 diamond(x) c\n  = yes\n    2 cube(y) f <- a\n  = no");
        assert_eq!(names(&only_inside, Side::Head, "a", &[]), ["c: x"]);
        assert_eq!(names(&only_inside, Side::Head, "a", &[1]), ["f: a y"]);
    }

    /// What a step gives has no value yet at those inside it.
    #[test]
    fn a_step_around_the_stop_gives_no_name_and_the_same_step_gives_one_behind_it() {
        for (symbol, is_way) in [
            ("map", false),
            ("loop", false),
            ("cube", false),
            ("diamond", true),
        ] {
            let inside = match is_way {
                true => "  = yes\n    2 cube g <- 1, a\n  = no",
                false => "  2 cube g <- 1, a",
            };
            let rows = format!("1 {symbol}(ids) f <- a\n{inside}\n3 cube h <- 1");
            let list = new("a", &rows);
            assert_eq!(names(&list, Side::Head, "a", &[1]), ["g: a"], "{symbol}");
            assert_eq!(
                names(&list, Side::Head, "a", &[]),
                ["f: a ids", "h: ids"],
                "{symbol}"
            );
            let value = input_named(&list, Side::Head, "a");
            let inner = &list.follow(value, Side::Head, path(&[1]).as_ref())[0];
            let handed: Vec<_> = inner
                .uses
                .iter()
                .map(|giver| list.is_handed_in(inner, *giver))
                .collect();
            assert_eq!(handed, [false, true], "{symbol}");
            let behind = &list.follow(value, Side::Head, None)[1];
            assert!(!list.is_handed_in(behind, behind.uses[0]), "{symbol}");
        }
        // From two floors out it is handed in too, and from a step beside one around it, it isn't.
        let deep = new(
            "a",
            "1 cube(x) e <- a\n2 loop(o) f <- a\n  3 map(p) g <- 2\n    4 cube(q) h <- 1, 2, 3",
        );
        assert_eq!(names(&deep, Side::Head, "a", &[2, 1]), ["h: q x"]);
        let value = input_named(&deep, Side::Head, "a");
        let inner = &deep.follow(value, Side::Head, path(&[2, 1]).as_ref())[0];
        let handed = inner.uses.iter().map(|it| deep.is_handed_in(inner, *it));
        assert_eq!(handed.collect::<Vec<_>>(), [false, true, true]);
    }

    #[test]
    fn each_commit_has_its_own_names_and_a_stop_that_it_lacks_has_what_is_there() {
        let base = made(function("a", "1 cube(old) f <- a\n2 cube g <- 1"));
        let head = made(function(
            "a",
            "1 cube(new) f <- a\n2 cube g <- 1\n3 cube(z) k <- 1",
        ));
        let list = compare(Sides::Both { base, head });
        assert_eq!(names(&list, Side::Base, "a", &[]), ["f: a old", "g: old"]);
        assert_eq!(
            names(&list, Side::Head, "a", &[]),
            ["f: a new", "g: new", "k: new z"]
        );
        let stops = list.follow(input_named(&list, Side::Head, "a"), Side::Head, None);
        assert_eq!(
            list.names_at(&stops[2], Side::Base),
            BTreeSet::from(["old"])
        );
    }

    /// Two inputs with other names are two in the list, and each has its names where it is.
    #[test]
    fn an_input_has_names_in_the_commit_that_has_it() {
        let with = |pattern| {
            let mut parts = function("a", "1 cube f <- a");
            parts.takes[0].name = text(pattern);
            made(parts)
        };
        let base = with("{ slug }");
        let head = with("{ slug: s, n }");
        let list = compare(Sides::Both { base, head });
        let (old, new) = ("{ slug }", "{ slug: s, n }");
        assert_eq!(names(&list, Side::Base, old, &[]), ["f: slug"]);
        assert_eq!(names(&list, Side::Head, new, &[]), ["f: n s"]);
        for (pattern, own, other) in [(old, Side::Base, Side::Head), (new, Side::Head, Side::Base)]
        {
            let stops = list.follow(input_named(&list, own, pattern), own, None);
            assert_eq!(list.names_at(&stops[0], other), BTreeSet::new());
        }
    }

    /// Two calls that are taken apart at once, as in `const [a, b] = [one(slug), two(n)]`, and a call
    /// inside an object. The list has no name for what they give (D-193).
    #[test]
    fn a_name_for_what_is_made_of_several_results_is_not_known() {
        let rows = "1 cube one <- slug\n2 cube two <- n\n3 cube use <- 1";
        let list = new("slug, n", rows);
        assert_eq!(names(&list, Side::Head, "slug", &[]), ["one: slug", "use:"]);
    }

    fn bound(pattern: &str) -> Vec<String> {
        let mut parts = function("a", "1 cube f <- a");
        parts.takes[0].name = text(pattern);
        let list = compare(Sides::Head(made(parts)));
        let stop = &list.follow(ListedInput::new(1), Side::Head, None)[0];
        let names = list.names_at(stop, Side::Head).into_iter();
        names.map(str::to_owned).collect()
    }

    #[test]
    fn a_pattern_has_the_names_that_it_binds() {
        for (pattern, names) in [
            ("slug", "slug"),
            ("x = y", "x y"),
            ("o.p = x", "x"),
            ("o.p", ""),
            ("this.slug", ""),
            ("this.#slug", ""),
            ("self", "self"),
            ("&mut self", "self"),
            ("xs[i]", ""),
            ("xs[i] = y", "y"),
            ("xs [i][j]", ""),
            ("f(x).y", ""),
            ("xs![i]", ""),
            ("obj!.p", ""),
            ("f(x)![i]", ""),
            ("list!.items![k] = y", "y"),
            ("x! = y", "x y"),
            ("{ a = !b, c }", "a c"),
            ("f(x)[i]", ""),
            ("*x", ""),
            ("*x = y", "y"),
            ("[*x, y]", "y"),
            ("[a, c.b]", "a"),
            ("[a, c.b, d]", "a d"),
            ("[a, , b]", "a b"),
            ("ref [a, b]", "a b"),
            ("{ slug, version: v }", "slug v"),
            ("{ a: { b, c: [d] }, e }", "b d e"),
            ("{ a = f(x, y), b }", "a b"),
            ("{ a = { x: 1, y }, b }", "a b"),
            ("[a = 1] = [b]", "a b"),
            ("{ a: b, c = 1, ...rest }", "b c rest"),
            ("{ a = b == c, d }", "a d"),
            ("{ a = (b) => c, d }", "a d"),
            ("{ a = b === c, d }", "a d"),
            ("{ [key]: v }", "v"),
            ("{ [`${key}`]: v }", "v"),
            ("{ 'content-type': ct }", "ct"),
            ("{ a = 'x, y', b }", "a b"),
            (r"{ a = 'it\'s, y', b }", "a b"),
            ("{ a = `x, y`, b }", "a b"),
            ("{ \"a, b\": c }", "c"),
            ("{ a = 'x, b", "a"),
            ("(a, _, mut b, ref c, box d)", "a b c d"),
            ("_", ""),
            ("_rest", "_rest"),
            ("$el", "$el"),
            ("Some(x)", "x"),
            ("Some(Kind::Image)", ""),
            ("Some(Kind::image)", ""),
            ("Kind::Unit", ""),
            ("(a, None)", "a"),
            ("Page", "Page"),
            ("{ Page }", ""),
            ("Point { x, y: py, .. }", "py x"),
            ("Point { x: 1..=5, y }", "y"),
            ("[first, .., last]", "first last"),
            ("[first, rest @ ..]", "first rest"),
            ("whole @ (a, b)", "a b whole"),
            ("A(x) | B(x)", "x"),
            ("r#type", "r#type"),
            ("r#a", "r#a"),
            ("r", "r"),
            ("größe", "größe"),
            ("1", ""),
            ("(a, 1, b)", "a b"),
            (".", ""),
            ("a) b", "a b"),
            ("a).b", ""),
            ("(a, (b", "a b"),
        ] {
            assert_eq!(bound(pattern).join(" "), names, "{pattern}");
        }
    }

    fn lit(names: &[&str], line: &str) -> Vec<(usize, String)> {
        let places = places_of(&names.iter().copied().collect(), line).into_iter();
        places
            .map(|place| (place.start, line[place].to_owned()))
            .collect()
    }

    #[test]
    fn a_name_is_lit_where_it_stands_as_a_whole_word() {
        for (line, at) in [
            ("slug", vec![0]),
            ("f(slug, slug)", vec![2, 8]),
            ("x.slug", vec![]),
            ("x?.slug", vec![]),
            (".slug", vec![]),
            ("..slug", vec![2]),
            ("0..slug", vec![3]),
            ("...slug", vec![3]),
            ("this.#slug", vec![]),
            ("slugs", vec![]),
            ("my_slug", vec![]),
            ("$slug", vec![]),
            ("slug2", vec![]),
            ("éslug", vec![]),
            ("`${slug}`", vec![3]),
            ("slug.id", vec![0]),
            ("{ slug: x }", vec![2]),
            ("é slug", vec![3]),
            ("r#slug", vec![]),
            ("", vec![]),
        ] {
            let found: Vec<_> = lit(&["slug"], line).into_iter().map(|(at, _)| at).collect();
            assert_eq!(found, at, "{line}");
        }
        let two = lit(&["slug", "r#type", "type"], "f(r#type, slug, type, r)");
        let expected = [(2, "r#type"), (10, "slug"), (16, "type")];
        assert_eq!(two, expected.map(|(at, name)| (at, name.to_owned())));
        assert_eq!(lit(&[], "slug"), []);
    }

    mod security {
        use super::*;

        #[test]
        fn a_pattern_a_thousand_brackets_deep_and_one_without_an_end_are_read() {
            let deep = format!("{}slug{}", "[".repeat(1_000), "]".repeat(1_000));
            assert_eq!(bound(&deep), ["slug"]);
            assert_eq!(bound(&deep[..1_004]), ["slug"]);
            assert_eq!(bound("a\u{202E}b"), ["a", "b"]);
            assert_eq!(lit(&["b"], "a\u{202E}b"), [(4, "b".to_owned())]);
        }

        proptest! {
            /// Each name is a word of the pattern, and each place is one of the names.
            #[test]
            fn any_text_is_read(
                pattern in "([a-cA é$_#.,:;=*@&|<>'\"`(){}\\[\\]\\\\0-1\u{202E}😀]|::|\\.\\.|mut ){1,24}",
                line in "([a-c é$_#.'\"(){}0-1\u{202E}😀]|\\.\\.){0,40}",
            ) {
                prop_assume!(!pattern.trim().is_empty());
                let names = bound(&pattern);
                let is_of_name = |it: char| it.is_alphanumeric() || matches!(it, '_' | '$' | '#');
                for name in &names {
                    prop_assert!(pattern.contains(name.as_str()));
                    prop_assert!(!name.is_empty() && name.chars().all(is_of_name));
                }
                let known: Vec<_> = names.iter().map(String::as_str).chain(["a", "b"]).collect();
                for (at, name) in lit(&known, &line) {
                    prop_assert!(known.contains(&name.as_str()));
                    prop_assert_eq!(&line[at..at + name.len()], name);
                }
            }
        }
    }
}
