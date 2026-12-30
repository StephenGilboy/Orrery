//! The cards as they are read, written out.

use core_rules::inside::{Call, Column, Place};
use core_rules::model::{LineNumber, QualifiedName};
use service::api::inside::CodeText;

use super::*;

/// The cards of all stops from here to the end of the floor.
fn all(walk: &mut Walk) -> Vec<Vec<String>> {
    let mut cards = vec![written(&Card::of(walk, None))];
    while walk.main() == (Main::Next, true) {
        walk.goes_on();
        cards.push(written(&Card::of(walk, None)));
    }
    cards
}

/// The card of the first stop of this value on a floor of a Function with these steps.
fn first(takes: &str, rows: &str, value: &str, floor: &[u32]) -> Vec<String> {
    let opened = Opened::new(function(takes, rows));
    let mut walk = opened.walk(value, Side::Head);
    walk.goes_to(path(floor));
    written(&Card::of(&walk, None))
}

/// Names in the table stand between `\u{60}`.
fn is(card: &[String], expected: &[&str]) {
    assert_eq!(card, expected);
}

#[test]
fn slug_goes_through_13_cards_in_publishing() {
    let opened = Opened::new(function(PUBLISHING.0, PUBLISHING.1));
    let cards = all(&mut opened.walk("slug", Side::Head));
    let expected: [&[&str]; 13] = [
        &[
            "step `bytesFor`, new",
            "Uses `slug`, goes in",
            "Gives `text`",
        ],
        &[
            "decision `typeof text !== \"string\"`, new, can end here",
            "Uses `text`, made by `bytesFor`, from `slug`",
            "`yes`: ends the call",
            "`no`: no steps",
        ],
        &[
            "step `publishPageIndex`, new",
            "Uses `slug`, goes in",
            "`text`, made by `bytesFor`, from `slug`",
            "Gives `next`",
        ],
        &[
            "decision `!next.ok`, new, can end here",
            "Uses `next`, made by `publishPageIndex`, from `slug`",
            "`yes`: ends the call, with `generationOf`, `nextRefusedAnswer`",
            "`no`: no steps",
            "[Go into it: 1 step with `slug`]",
        ],
        &[
            "decision `next.value.status.unchanged`, new, can end here",
            "Uses `next`, made by `publishPageIndex`, from `slug`",
            "`yes`: ends the call, with `pagePublishedAnswer`",
            "`no`: no steps",
            "[Go into it: 1 step with `slug`]",
        ],
        &[
            "step `nextPageIndexQuestion`, new",
            "Uses `next`, made by `publishPageIndex`, from `slug`",
        ],
        &[
            "step `gate`, new",
            "Uses the result of `nextPageIndexQuestion`, from `slug`",
            "Gives `stop`",
        ],
        &[
            "decision `stop !== undefined`, new, can end here",
            "Uses `stop`, made by `gate`, from `slug`",
            "`yes`: ends the call",
            "`no`: no steps",
        ],
        &[
            "step `signAndSwap`, new",
            "Uses `text`, made by `bytesFor`, from `slug`",
            "`next`, made by `publishPageIndex`, from `slug`",
            "Gives `done`",
            "[Go into it: 1 step with `slug`]",
        ],
        &[
            "decision `typeof done !== \"number\"`, new, can end here",
            "Uses `done`, made by `signAndSwap`, from `slug`",
            "`yes`: ends the call",
            "`no`: no steps",
        ],
        &[
            "step `recordListed`, new",
            "Uses `slug`, goes in",
            "`done`, made by `signAndSwap`, from `slug`",
        ],
        &["step `dropDraftIf`, new", "Uses `slug`, goes in"],
        &[
            "step `pagePublishedAnswer`, new",
            "Uses `slug`, goes in",
            "`next`, made by `publishPageIndex`, from `slug`",
            "No step after this uses `slug` by name.",
        ],
    ];
    assert_eq!(cards, expected);
}

/// The version before is the same without `gate`, its step and the check of what that gives.
fn publishing_and_before() -> Opened {
    let before = "\
        1 cube(r) ready <- ctx\n\
        2 cube(next) publishPageIndex <- ctx, slug, version, 1\n\
        3 cube nextPageIndexQuestion <- 2\n";
    let before = function("ctx: ToolContext, slug: string, version: string", before);
    Opened::both(before, function(PUBLISHING.0, PUBLISHING.1))
}

#[test]
fn gate_has_two_cards_and_the_version_before_says_that_it_lacks_it() {
    let opened = publishing_and_before();
    let mut walk = opened.walk("gate", Side::Head);
    let of_gate = ["step `gate`, new", "Uses `gate`, goes in", "Gives `stop`"];
    is(&written(&Card::of(&walk, None)), &of_gate);
    walk.goes_on();
    let of_stop = [
        "decision `stop !== undefined`, new, can end here",
        "Uses `stop`, made by `gate`, from `gate`",
        "`yes`: ends the call",
        "`no`: no steps",
        "No step after this uses `gate` by name.",
    ];
    is(&written(&Card::of(&walk, None)), &of_stop);
    walk.shows(Side::Base);
    let lacking = "`gate` doesn't go in here in the version before.";
    is(&written(&Card::of(&walk, None)), &[lacking]);
    assert_eq!(walk.no_stop(), Some(NoStop::NoValue));
    assert!(walk.belongs(&at(&[1])), "nothing is faint");
    walk.shows(Side::Head);
    is(&written(&Card::of(&walk, None)), &of_stop);
}

#[test]
fn a_reader_hears_the_number_the_step_and_whether_the_call_can_end() {
    let opened = Opened::new(function(PUBLISHING.0, PUBLISHING.1));
    let mut walk = opened.walk("slug", Side::Head);
    let told = |walk: &Walk| Card::of(walk, None).told();
    let first = "1 of 13, step bytesFor, new. Uses: slug, goes in. Gives: text.";
    assert_eq!(told(&walk), first);
    walk.is_clicked(&at(&[8]));
    let decides = "4 of 13, decision !next.ok, new, can end here. \
        Uses: next, made by publishPageIndex, from slug. \
        yes: ends the call, with generationOf, nextRefusedAnswer. no: no steps.";
    assert_eq!(told(&walk), decides);
    // Beside the way the number stays that of the stop.
    walk.is_clicked(&at(&[6]));
    assert_eq!(told(&walk), "4 of 13, step indexOf, new. doesn't use slug.");
    for _ in 0..9 {
        walk.goes_on();
    }
    let last = "13 of 13, step pagePublishedAnswer, new. Uses: slug, goes in. \
        next, made by publishPageIndex, from slug. No step after this uses slug by name.";
    assert_eq!(told(&walk), last);

    let read_r2 = Opened::new(function(READ_R2.0, READ_R2.1));
    let walk = read_r2.walk("bucket", Side::Head);
    let around = "1 of 1, loop do … while (cursor !== undefined), new, can end inside. \
        No step after this uses bucket by name.";
    assert_eq!(told(&walk), around);
}

#[test]
fn a_question_mark_leaves_the_call_or_a_callback_and_only_sometimes() {
    let rows = "
1 cube? load <- a
2 cube~ map <- a
3 diamond? check(a)? <- a
  = yes, Call
  = no
4 diamond a.b <- a
  = Some(x)
    5 cube? load <- a
  = None
    6 cube other
";
    let opened = Opened::new(function("a", rows));
    let cards = all(&mut opened.walk("a", Side::Head));
    is(
        &cards[0],
        &["step `load`, new, can end here", "Uses `a`, goes in"],
    );
    let in_callback = [
        "step `map`, new",
        "Uses `a`, goes in",
        "can end this callback",
    ];
    is(&cards[1], &in_callback);
    let checked = [
        "decision `check(a)?`, new, can end here",
        "Uses `a`, goes in",
        "`yes`: ends the call",
        "`no`: no steps",
    ];
    is(&cards[2], &checked);
    let inside = [
        "decision `a.b`, new, can end inside",
        "Uses `a`, goes in",
        "`Some(x)`: can end inside, with `load`",
        "`None`: `other`",
        "No step after this uses `a` by name.",
        "[Go into it: 1 step with `a`]",
    ];
    is(&cards[3], &inside);
}

/// In `if gone { return a; }` no step uses `a`, and yet the code does.
#[test]
fn beside_the_way_a_decision_speaks_of_its_steps() {
    let rows = "
1 cube f <- a
2 diamond gone <- gone
  = yes, Call
  = no
3 map other <- gone
  4 cube g
5 loop each <- gone
  6 cube g
";
    let opened = Opened::new(function("a, gone", rows));
    let mut walk = opened.walk("a", Side::Head);
    walk.is_clicked(&at(&[2]));
    let decision = [
        "decision `gone`, new, can end here",
        "no step in it uses `a`",
        "`yes`: ends the call",
        "`no`: no steps",
    ];
    is(&written(&Card::of(&walk, None)), &decision);
    walk.is_clicked(&at(&[3]));
    let map = ["map step `other`, new", "doesn't use `a`"];
    is(&written(&Card::of(&walk, None)), &map);
    walk.is_clicked(&at(&[4]));
    let each = ["loop `each`, new", "no step in it uses `a`"];
    is(&written(&Card::of(&walk, None)), &each);
}

/// `panic!` never comes back, and Orrery doesn't know that, so it never says that a way goes on.
#[test]
fn a_way_says_what_it_leaves_and_never_that_it_goes_on() {
    let rows = "
1 diamond a <- a
  = 1, Call
  = 2, Callback
  = 3, Round
  = 4, Loop
  = 5, Switch
  = 6, Block
  = 7, Catch
    2 cube f
  = 8
    3 cube panic!
  = 9
";
    let expected = [
        "decision `a`, new, can end here",
        "Uses `a`, goes in",
        "`1`: ends the call",
        "`2`: ends this callback",
        "`3`: goes on with the next round",
        "`4`: leaves the loop",
        "`5`: leaves the switch",
        "`6`: leaves this block",
        "`7`: goes to the catch, with `f`",
        "`8`: `panic!`",
        "`9`: no steps",
        "No step after this uses `a` by name.",
    ];
    is(&first("a", rows, "a", &[]), &expected);
}

/// The stop is inside of what gives it the value, which has no result yet.
#[test]
fn what_a_step_around_the_stop_hands_in_is_not_called_its_result() {
    let of_each = [
        ("map(ids) rows", "map step"),
        ("loop(x) rows", "loop"),
        ("funnel rows", "filter step"),
        ("wedge rows", "reduce step"),
        ("cube(done) rows", "call"),
    ];
    for (step, kind) in of_each {
        let rows = format!("1 {step} <- a\n  2 cube idOf <- 1\n");
        let handed = format!("Uses handed in by the {kind} `rows`, from `a`");
        is(
            &first("a", &rows, "a", &[1]),
            &["step `idOf`, new", &handed],
        );
    }
    let rows = "
1 diamond(t) h(a) <- a
  = Some(q)
    2 cube k <- 1
  = None
3 cube use <- 1
";
    let handed = "Uses handed in by the decision `h(a)`, from `a`";
    is(&first("a", rows, "a", &[1]), &["step `k`, new", handed]);
    let opened = Opened::new(function("a", rows));
    let mut walk = opened.walk("a", Side::Head);
    walk.goes_on();
    let behind = [
        "step `use`, new",
        "Uses `t`, made by the decision `h(a)`, from `a`",
        "No step after this uses `a` by name.",
    ];
    is(&written(&Card::of(&walk, None)), &behind);
    let rows = "1 map rows <- a\n  2 cube idOf <- 1\n";
    let of_each_step = ["step `idOf`, new", "Uses handed in by the map step `rows`"];
    is(&first("a", rows, "*", &[1]), &of_each_step);
}

#[test]
fn every_step_says_nothing_of_a_value() {
    let rows = "
1 cube(x) f <- a
2 loop each <- 1
  3 cube g <- 1
  4 cube h
5 cube last <- 1
";
    let opened = Opened::new(function("a", rows));
    let cards = all(&mut opened.walk("*", Side::Head));
    is(
        &cards[0],
        &["step `f`, new", "Uses `a`, goes in", "Gives `x`"],
    );
    let around = [
        "loop `each`, new",
        "Uses `x`, made by `f`",
        "[Go into it: 2 steps]",
    ];
    is(&cards[1], &around);
    is(&cards[2], &["step `last`, new", "Uses `x`, made by `f`"]);
    // A Function that takes nothing in has every step all the same.
    is(&first("", "1 cube f\n", "*", &[]), &["step `f`, new"]);
    let none = Opened::new(function("a", ""));
    let walk = none.walk("*", Side::Head);
    is(
        &written(&Card::of(&walk, None)),
        &["No steps to show here."],
    );
    assert_eq!(walk.main(), (Main::Next, false));
}

#[test]
fn without_a_stop_the_card_says_why() {
    let versions = [
        (Side::Base, "in the version before."),
        (Side::Head, "in the version after."),
    ];
    // Whichever of the two is shown has the first tree, and the other the second.
    let opened = |side, shown: (&str, &str), hidden: (&str, &str)| {
        let [shown, hidden] = [shown, hidden].map(|(takes, rows)| function(takes, rows));
        match side {
            Side::Base => Opened::both(shown, hidden),
            Side::Head => Opened::both(hidden, shown),
        }
    };
    let says = |walk: &Walk, why: NoStop, words: &str| {
        assert_eq!(walk.no_stop(), Some(why));
        is(&written(&Card::of(walk, None)), &[words]);
        assert_eq!((walk.number(), walk.can_go_back()), (None, false));
        assert_eq!((walk.lines(), walk.names().len()), (None, 0));
    };
    for (side, version) in versions {
        let used = ("a", "1 cube f <- a\n");
        let walk = opened(side, ("b", "1 cube f\n"), used).walk("a", side);
        let words = format!("`a` doesn't go in here {version}");
        says(&walk, NoStop::NoValue, &words);

        let walk = opened(side, ("a", "1 cube f\n"), used).walk("a", side);
        says(&walk, NoStop::NotUsed, "No step in this version uses `a`.");

        let with_more = ("a", "1 map m <- a\n  2 cube f <- a\n");
        let unused = ("a", "1 map m <- a\n  2 cube f\n");
        let inside = |is_used_in_other| NoStop::NotUsedInHere { is_used_in_other };
        let mut walk = opened(side, unused, with_more).walk("a", side);
        walk.goes_into(&at(&[1]));
        let words = format!("No step in here uses `a` {version}");
        says(&walk, inside(true), &words);
        assert_eq!(walk.main(), (Main::BackOut, true));
        let mut walk = opened(side, unused, unused).walk("a", side);
        walk.goes_into(&at(&[1]));
        says(&walk, inside(false), "No step in here uses `a`.");

        let more_steps = ("a", "1 cube f <- a\n2 map m <- a\n  3 cube g <- a\n");
        let with_a_floor = opened(side, used, more_steps);
        let mut walk = with_a_floor.walk("a", other(side));
        let mut steps = all_steps(with_a_floor.list()).into_iter();
        let inside = steps.find(|step| step.len() == 2).unwrap();
        walk.goes_to(path(&inside[..1]));
        assert!(walk.stop().is_some());
        walk.shows(side);
        let words = format!("This step isn't {version}");
        says(&walk, NoStop::NoStep, &words);
        // If no step there uses the value at all, that says more.
        let mut walk = opened(side, ("a", "1 cube f\n"), more_steps).walk("a", other(side));
        walk.goes_to(path(&inside[..1]));
        walk.shows(side);
        says(&walk, NoStop::NotUsed, "No step in this version uses `a`.");
        let mut walk = with_a_floor.walk("a", other(side));
        walk.goes_to(path(&inside[..1]));
        walk.shows(side);
        walk.goes_out();
        assert_eq!(walk.number(), Some((1, 1)));

        let alone = function("a", "1 cube f <- a\n");
        let one = match side {
            Side::Base => Opened::new(alone),
            Side::Head => Opened::removed(alone),
        };
        for value in ["a", "*"] {
            let words = format!("This function isn't {version}");
            says(&one.walk(value, side), NoStop::NoFunction, &words);
        }
    }
    let in_part = Opened::in_part(function("a", "1 cube f <- a\n"));
    let mut walk = in_part.walk("a", Side::Head);
    let without_a_change = [
        "step `f`",
        "Uses `a`, goes in",
        "No step after this uses `a` by name.",
    ];
    is(&written(&Card::of(&walk, None)), &without_a_change);
    walk.shows(Side::Base);
    // The floor says why.
    assert_eq!(walk.no_stop(), Some(NoStop::NotOpened));
    is(&written(&Card::of(&walk, None)), &[]);
}

#[test]
fn a_decision_has_its_steps_in_the_order_of_the_version_that_is_shown() {
    let base = "1 diamond a <- a\n  = yes\n    2 cube f\n    3 cube g\n    4 cube h\n";
    let head = "1 diamond a <- a\n  = yes\n    2 cube h\n    3 cube f\n    4 cube g\n";
    let opened = Opened::both(function("a", base), function("a", head));
    for (side, names) in [(Side::Base, "`f`, `g`, `h`"), (Side::Head, "`h`, `f`, `g`")] {
        let card = written(&Card::of(&opened.walk("a", side), None));
        assert_eq!(card[2], format!("`yes`: {names}"));
    }
}

#[test]
fn of_more_than_fits_the_card_has_the_number() {
    let steps = |all: u32| (1..=all).map(|number| format!("{number} cube f\n"));
    for (givers, more) in [
        (20, None),
        (21, Some("and 1 more")),
        (1_040, Some("and 1,020 more")),
    ] {
        let used: Vec<_> = (1..=givers).map(|number| number.to_string()).collect();
        let mut rows: String = steps(givers).collect();
        rows += &format!("{} cube last <- {}\n", givers + 1, used.join(", "));
        let opened = Opened::new(function("", &rows));
        let mut walk = opened.walk("*", Side::Head);
        walk.is_clicked(&at(&[givers + 1]));
        let card = written(&Card::of(&walk, None));
        assert_eq!(card.len(), 1 + 20 + usize::from(more.is_some()));
        assert_eq!(
            card.last()
                .map(String::as_str)
                .filter(|it| it.starts_with("and")),
            more
        );
    }
    for (ways, more) in [(50, None), (52, Some("and 2 more"))] {
        let of_ways = (1..=ways).map(|way| format!("  = {way}\n"));
        let rows = format!("1 diamond a <- a\n{}", of_ways.collect::<String>());
        let card = first("a", &rows, "a", &[]);
        assert_eq!(card.len(), 2 + 50 + 1 + usize::from(more.is_some()));
        assert_eq!(card[51], "`50`: no steps");
        assert_eq!(
            card.get(52)
                .map(String::as_str)
                .filter(|it| it.starts_with("and")),
            more
        );
    }
    let named = ["`f`"; 10].join(", ");
    for (inside, more) in [(10, ""), (13, " and 3 more")] {
        let inside = (2..2 + inside).map(|number| format!("    {number} cube f\n"));
        let rows = format!("1 diamond a <- a\n  = yes\n{}", inside.collect::<String>());
        assert_eq!(
            first("a", &rows, "a", &[])[2],
            format!("`yes`: {named}{more}")
        );
    }
}

/// A name from the Repository stays in the font of code, is cut, and a reader hears each mark in it.
#[test]
fn a_name_can_not_pass_for_words_of_orrery() {
    let mut parts = function("a", "1 cube f <- a\n2 cube g <- 1\n");
    parts.steps[0].name = CodeText::new("ends the call\u{202E}");
    parts.steps[0].bound_to = Some(CodeText::new(&"x".repeat(1_000)));
    let opened = Opened::new(parts);
    let mut walk = opened.walk("a", Side::Head);
    let card = Card::of(&walk, None);
    let name = Piece::Code("ends the call\u{202E}".to_owned());
    assert_eq!(card.title[1], name);
    let told = card.told();
    assert!(
        !told.contains('\u{202E}') && told.contains("202E"),
        "{told}"
    );
    walk.goes_on();
    let long = format!("{}…", "x".repeat(199));
    assert_eq!(Card::of(&walk, None).rows[0].pieces[0], Piece::Code(long));
}

/// The table of D-203, in the version that is shown.
#[test]
fn a_cube_says_where_the_code_is_that_it_calls() {
    let answer = |called: Option<Called>, count: usize| {
        let mut parts = function("a", "1 cube(x) f <- a\n");
        parts.steps[0].calls = (0..count).map(call).collect();
        parts.steps[0].called = called;
        parts
    };
    let in_file = |name: &str| Some(Called::InFile(QualifiedName::new(name).unwrap()));
    let long = "a".repeat(300);
    let cut = format!("Calls `{}…`, in this file", "a".repeat(199));
    let not_known = "Calls Orrery doesn't know where its code is.";
    let imported = "Calls imported. Orrery doesn't know where it leads.";
    let table = [
        (
            in_file("Store::load"),
            1,
            Some("Calls `Store::load`, in this file"),
        ),
        (in_file(&long), 1, Some(cut.as_str())),
        (Some(Called::InFunction), 1, Some("Calls in this function")),
        (Some(Called::Imported), 1, Some(imported)),
        (Some(Called::NotKnown), 1, Some(not_known)),
        (
            Some(Called::NotKnown),
            3,
            Some("Calls 3 calls. Orrery doesn't know where their code is."),
        ),
        (
            Some(Called::NotKnown),
            1_200,
            Some("Calls 1,200 calls. Orrery doesn't know where their code is."),
        ),
        // Nothing is known of what it calls, or it calls nothing.
        (None, 2, None),
        (None, 0, None),
    ];
    for (called, count, words) in &table {
        for (other, other_count, other_words) in &table {
            let base = answer(called.clone(), *count);
            let opened = Opened::both(base, answer(other.clone(), *other_count));
            for (side, words) in [(Side::Base, words), (Side::Head, other_words)] {
                let walk = opened.walk("a", side);
                let card = Card::of(&walk, None);
                let says = written(&card).split_off(1);
                let uses = ["Uses `a`, goes in"].into_iter();
                let end = ["Gives `x`", "No step after this uses `a` by name."];
                let expected: Vec<_> = uses.chain(*words).chain(end).collect();
                assert_eq!(says, expected);
                if let Some(words) = words {
                    let (label, words) = words.split_once(' ').unwrap();
                    let heard = format!("{label}: {}", words.replace('`', ""));
                    assert!(card.told().contains(&heard), "{}", card.told());
                }
            }
        }
    }
    // Beside the way of the value it says so too.
    let mut parts = function("a, b", "1 cube f <- a\n2 cube g <- b\n");
    parts.steps[1].calls = vec![call(1)];
    parts.steps[1].called = Some(Called::Imported);
    let opened = Opened::new(parts);
    let mut walk = opened.walk("a", Side::Head);
    walk.is_clicked(&at(&[2]));
    let beside = ["step `g`, new", "doesn't use `a`", imported];
    is(&written(&Card::of(&walk, None)), &beside);
}

fn call(at: usize) -> Call {
    Call {
        place: Place {
            line: LineNumber::new(1).unwrap(),
            column: Column::new(at as u32),
        },
        name: text("get"),
        text: text("get()"),
        called: Called::NotKnown,
    }
}
