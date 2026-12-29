//! Each way to move, one by one (D-190).

use std::collections::BTreeSet;

use super::insides::claims_for_routed;
use super::*;

/// Of the steps on its own floor only `other` doesn't use `a`.
const ROWS: &str = "
1 cube(x) first <- a
2 map(ids) rows <- 1
  3 cube one <- 2
  4 cube beside
  5 loop deep <- 2
    6 cube deepest <- 5
7 loop other
  8 cube within
9 cube last <- 2
";

/// The floor, the step that the card is about, and the number of the stop.
fn place(walk: &Walk) -> String {
    let [floor, step] = [walk.floor(), walk.step()].map(|it| {
        let numbers = numbers(it);
        numbers
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".")
    });
    let number = walk.number().map(|(at, all)| format!("{at}/{all}"));
    format!("{floor}|{step}|{}", number.unwrap_or_default())
}

/// A walk, a floor, and what doesn't belong there.
type Beside<'a> = (&'a Walk, &'a [u32], &'a [&'a [u32]]);

/// On the floor you are on and on those around it, and in a decision on the bands of all ways.
#[test]
fn what_does_not_belong_is_known_on_every_floor_that_is_seen() {
    let opened = Opened::new(function("a", ROWS));
    let walk = opened.walk("a", Side::Head);
    let two = "
1 cube beside
2 diamond a <- a
  = yes
    3 cube one <- a
    4 cube two
  = no
    5 cube three
    6 cube four <- a
";
    let ways = Opened::new(function("a", two));
    let in_ways = ways.walk("a", Side::Head);
    let every = Walk::new(&opened.function, opened.presence, None, Side::Head);
    let every = every.unwrap();
    let rows: [Beside; 5] = [
        (&walk, &[], &[&[3]]),
        (&walk, &[2], &[&[2, 2], &[3]]),
        (&walk, &[2, 3], &[&[2, 2], &[3]]),
        (&in_ways, &[2], &[&[1], &[2, 2], &[2, 3]]),
        (&every, &[2], &[]),
    ];
    for (walk, floor, expected) in rows {
        let floor = (!floor.is_empty()).then(|| at(floor));
        let beside: BTreeSet<_> = walk
            .clone()
            .beside_from(floor.as_ref())
            .into_iter()
            .collect();
        let expected = expected.iter().map(|it| at(it)).collect();
        assert_eq!(beside, expected, "{floor:?}");
    }
}

type Row<'a> = (&'a str, fn(&mut Walk), &'a str);

fn check(opened: &Opened, value: &str, rows: &[Row]) {
    let mut walk = opened.walk(value, Side::Head);
    for (what, does, expected) in rows {
        does(&mut walk);
        assert_eq!(place(&walk), *expected, "{what}");
    }
}

#[test]
fn each_press_leads_where_the_rule_says() {
    let opened = Opened::new(function("a", ROWS));
    let rows: [Row; 23] = [
        ("begins at the first", |_| {}, "|1|1/3"),
        ("nothing before it", Walk::goes_back, "|1|1/3"),
        ("Next", Walk::goes_on, "|2|2/3"),
        (
            "Return goes in",
            |walk| walk.goes_into(&at(&[2])),
            "2|2.1|1/2",
        ),
        ("Next goes past a faint step", Walk::goes_on, "2|2.3|2/2"),
        (
            "a second click goes in",
            |walk| walk.is_clicked(&at(&[2, 3])),
            "2.3|2.3.1|1/1",
        ),
        ("the last one leads out", Walk::goes_on, "2|2.3|2/2"),
        (
            "a click on a faint step selects it",
            |walk| walk.is_clicked(&at(&[2, 2])),
            "2|2.2|2/2",
        ),
        (
            "Back is the one before the stop",
            Walk::goes_back,
            "2|2.1|1/2",
        ),
        (
            "faint again",
            |walk| walk.is_clicked(&at(&[2, 2])),
            "2|2.2|1/2",
        ),
        (
            "a second click without a floor",
            |walk| walk.is_clicked(&at(&[2, 2])),
            "2|2.2|1/2",
        ),
        ("Next goes on from the stop", Walk::goes_on, "2|2.3|2/2"),
        ("Escape", Walk::goes_out, "|2|2/3"),
        (
            "in again at the first",
            |walk| walk.goes_into(&at(&[2])),
            "2|2.1|1/2",
        ),
        (
            "a step of another floor",
            |walk| walk.is_clicked(&at(&[4])),
            "|4|3/3",
        ),
        (
            "a floor two levels in",
            |walk| walk.goes_to(path(&[2, 3])),
            "2.3|2.3.1|1/1",
        ),
        ("out at the step you come from", Walk::goes_out, "2|2.3|2/2"),
        ("out at the stop you were at", Walk::goes_out, "|4|3/3"),
        ("into a faint step", |walk| walk.goes_into(&at(&[3])), "3||"),
        ("which leads back out alone", Walk::goes_on, "|4|3/3"),
        ("From the start", Walk::goes_on, "|1|1/3"),
        (
            "Return at a stop without a floor",
            |walk| walk.goes_into(&at(&[4])),
            "|4|3/3",
        ),
        (
            "Return at a faint one",
            |walk| walk.goes_into(&at(&[2, 2])),
            "|4|3/3",
        ),
    ];
    check(&opened, "a", &rows);
}

#[test]
fn a_look_at_the_other_version_forgets_no_stop_further_out() {
    let opened = Opened::both(function("a", ROWS), function("a", ROWS));
    let version: fn(&mut Walk) = |walk| walk.shows(other(walk.side()));
    let rows: [Row; 11] = [
        ("Next", Walk::goes_on, "|2|2/3"),
        ("in", |walk| walk.goes_into(&at(&[2])), "2|2.1|1/2"),
        ("on", Walk::goes_on, "2|2.3|2/2"),
        (
            "in where you are begins again",
            |walk| walk.goes_into(&at(&[2])),
            "2|2.1|1/2",
        ),
        ("the other version", version, "2|2.1|1/2"),
        ("and back", version, "2|2.1|1/2"),
        ("the other a second time", version, "2|2.1|1/2"),
        ("out", Walk::goes_out, "|2|2/3"),
        ("on", Walk::goes_on, "|4|3/3"),
        ("the first one", version, "|4|3/3"),
        ("from the start", Walk::goes_on, "|1|1/3"),
    ];
    check(&opened, "a", &rows);
}

/// `two` uses `x` in the version after and something else before.
#[test]
fn the_other_version_keeps_the_step_or_takes_the_last_stop_that_both_have() {
    let base = "1 cube one <- slug\n2 cube two <- x\n3 cube three <- slug\n";
    let head = "1 cube one <- slug\n2 cube two <- slug\n3 cube new <- slug\n4 cube three <- slug\n";
    let takes = "slug: string, x: string";
    let opened = Opened::both(function(takes, base), function(takes, head));
    let version: fn(&mut Walk) = |walk| walk.shows(other(walk.side()));
    let rows: [Row; 9] = [
        ("begins", |_| {}, "|1|1/4"),
        ("Next", Walk::goes_on, "|2|2/4"),
        ("there, and no stop", version, "|1|1/2"),
        ("back where you were", version, "|2|2/4"),
        ("Next", Walk::goes_on, "|3|3/4"),
        ("not there at all", version, "|1|1/2"),
        ("then you move", Walk::goes_on, "|4|2/2"),
        ("and stay at the step", version, "|4|4/4"),
        ("the same version", |walk| walk.shows(walk.side()), "|4|4/4"),
    ];
    check(&opened, "slug", &rows);
}

#[test]
fn a_walk_needs_a_function_that_was_opened_and_a_value_that_it_has() {
    let opened = Opened::new(function("a", ROWS));
    let begins = |function: &OpenedFunction, value| {
        Walk::new(
            function,
            Presence::InBoth,
            ListedInput::new(value),
            Side::Head,
        )
        .is_some()
    };
    assert_eq!(
        [0, 1, 2].map(|it| begins(&opened.function, it)),
        [true, true, false]
    );
    let refused = OpenedFunction::Refused(Sides::Both {
        base: NotOpened::NoBody,
        head: NotOpened::TooDeep,
    });
    assert!(!begins(&refused, 0));
}

/// Those that count at the stop. A step beside the way has lines, and none of the value's names.
#[test]
fn the_step_has_its_lines_and_the_names_that_count_there() {
    let opened = Opened::both(claims_for_routed(), claims_for_routed());
    let mut walk = opened.walk("spec", Side::Head);
    let mut found = vec![];
    for _ in 0..3 {
        let lines = walk.lines().unwrap();
        let names = walk.names().into_iter().map(str::to_owned).collect();
        found.push((lines.first().get(), lines.last().get(), names));
        walk.goes_on();
    }
    let names = |names: &[&'static str]| {
        names
            .iter()
            .map(|&it| it.to_owned())
            .collect::<BTreeSet<_>>()
    };
    let expected = [
        (467, 467, names(&["spec"])),
        (471, 476, names(&["spec", "scopes"])),
        (482, 491, names(&["spec", "scopes"])),
    ];
    assert_eq!(found, expected);
    walk.is_clicked(&at(&[3]));
    let lines = walk.lines().unwrap();
    assert_eq!((lines.first().get(), lines.last().get()), (477, 481));
    assert!(walk.names().is_empty());
}
