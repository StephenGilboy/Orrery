//! What is printed of the inside of a Function.

use super::*;

const BASE: &str = "\
pub fn charge(
    loans: &[Loan],
    day: u32,
) -> Result<u32, Refused> {
    let rate = rate_on(day)?;
    let late: Vec<&Loan> = loans.iter().filter(|loan| loan.due() < day).collect();
    if late.is_empty() {
        return Err(Refused::NothingLate);
    }
    let sum = total(&late);
    Ok(sum * rate)
}
";

const HEAD: &str = "\
pub fn charge(
    loans: &[Loan],
    day: Day,
) -> Result<u32, Refused> {
    let rate = rate_on(day)?;
    if loans.is_empty() {
        return Err(Refused::NothingLate);
    }
    let late = std::iter::once(first(loans)).collect();
    let sum = total(late.clone());
    Ok(sum * rate)
}
";

/// The rows of a Function `name` that stands alone in its File on both sides.
fn printed(path: &str, name: &str, base: &str, head: &str) -> Vec<String> {
    let world = World::of(&[(path, base)], &[(path, head)]);
    let opened = world.printed(path, name).unwrap();
    // What stands above the rows has tests of its own.
    opened.into_iter().skip(HEADING).collect()
}

fn rust(base: &str, head: &str) -> Vec<String> {
    printed("a.rs", "f", base, head)
}

#[test]
fn a_function_before_and_after_has_a_row_for_each_thing_in_it_with_its_lines() {
    let rows = printed("a.rs", "charge", BASE, HEAD);
    let expected = [
        "                     same: takes loans: &[Loan]",
        "                     changed: takes day: Day",
        "                       before: takes day: u32",
        "                       after:  takes day: Day",
        "        5         5  same: cube rate_on, bound to rate, or ends the call [rate_on]",
        "        6            gone: funnel filter, bound to late [iter, filter, collect]",
        "        6            gone:   cube loan.due() < day [due]",
        "        7         6  changed: diamond loans.is_empty() [is_empty]",
        "                       before: diamond late.is_empty() [is_empty] = late . is_empty ( )",
        "                       after:  diamond loans.is_empty() [is_empty] = loans . is_empty ( )",
        "                     same:   way yes, ends the call",
        "                     same:   way no",
        "                  9  new: cube first [first]",
        "                  9  new: cube std::iter::once, bound to late [std::iter::once, collect]",
        "       10        10  changed: cube total, bound to sum [total]",
        "                       before: cube total, bound to sum [total] = total ( & late )",
        "                       after:  cube total, bound to sum [total] = total ( late . clone ( ) )",
        "                     same: gives Result<u32, Refused>",
        "        8         7  same: left out Err",
        "                 10  new: left out clone",
        "       11        11  same: left out Ok",
    ];
    assert_eq!(rows, expected);
}

#[test]
fn a_loop_says_what_changed_inside_it_and_a_way_what_it_leaves_now() {
    let base = "\
export function f(posts: Post[]) {
  for (const post of posts) {
    if (post.draft) break;
    print(post);
  }
}
";
    let head = base.replace("break", "continue");
    let expected = [
        "                     same: takes posts: Post[]",
        "        2         2  same, changed inside: loop for (const post of posts)",
        "        3         3  same, changed inside:   diamond post.draft",
        "                     changed:     way yes, goes on with the next round",
        "                       before: way yes, leaves the loop",
        "                       after:  way yes, goes on with the next round",
        "                     same:     way no",
        "        4         4  same:   cube print [print]",
        "No calls were left out",
    ];
    assert_eq!(printed("a.ts", "f", base, &head), expected);
}

#[test]
fn a_step_that_changed_itself_is_changed_whatever_is_inside_it() {
    let rows = rust(
        "fn f() {\n    if a {}\n}\n",
        "fn f() {\n    if b {\n        c();\n    }\n}\n",
    );
    let expected = [
        "        2         2  changed: diamond b",
        "                       before: diamond a = a",
        "                       after:  diamond b = b",
        "                     same:   way yes",
        "                  3  new:     cube c [c]",
        "                     same:   way no",
        "No calls were left out",
    ];
    assert_eq!(rows, expected);
}

/// D-160: the name of a condition can be another where its own text is the same.
#[test]
fn a_step_that_is_the_same_under_another_name_shows_both() {
    let of = |xs: &str| {
        format!("fn f({xs}: Xs) {{\n    if !{xs}.iter().any(g) {{\n        h();\n    }}\n}}\n")
    };
    let rows = rust(&of("xs"), &of("ys"));
    let expected = [
        "        2         2  same: diamond !ys.iter().any(g)",
        "                       before: diamond !xs.iter().any(g) = ! …",
        "                       after:  diamond !ys.iter().any(g) = ! …",
    ];
    let at = rows.iter().position(|row| row == expected[0]).unwrap();
    assert_eq!(rows[at..at + 3], expected);
}

mod a_change_that_no_row_shows {
    use super::*;

    const NOT_DRAWN: &str = "                     changed: something that isn't drawn here";

    fn last_before_left_out(base: &str, head: &str) -> String {
        let mut rows = rust(base, head);
        rows.retain(|row| !row.contains("left out") && !row.starts_with("It has"));
        rows.pop().unwrap()
    }

    #[test]
    fn another_constant_or_a_wider_signature_is_said_also_of_a_test() {
        let base = "fn f() -> u32 {\n    g();\n    1\n}\n";
        for head in [
            base.replace("    1", "    2"),
            base.replace("fn f", "pub(crate) fn f"),
        ] {
            assert_eq!(last_before_left_out(base, &head), NOT_DRAWN, "{head}");
            let [base, head] = [base, &head].map(|text| format!("#[test]\n{text}"));
            assert_eq!(last_before_left_out(&base, &head), NOT_DRAWN, "{head}");
        }
    }

    #[test]
    fn another_value_that_a_step_uses_is_said() {
        let inside =
            "fn f() {\n    let x = a(1);\n    {\n        let x = b(2);\n        c(x);\n    }\n}\n";
        let behind =
            "fn f() {\n    let x = a(1);\n    {\n        let x = b(2);\n    }\n    c(x);\n}\n";
        assert_eq!(
            last_before_left_out(inside, behind),
            "                     changed: what a step uses"
        );
    }

    #[test]
    fn nothing_is_said_where_a_row_differs_or_only_a_comment_does_or_nothing() {
        let code = "fn f(a: A) {\n    g(a);\n}\n";
        let documented = format!("/// Twice.\n{code}");
        for (base, head) in [
            (format!("/// Once.\n{code}"), documented.clone()),
            (documented, format!("/// Once.\n{code}")),
            (code.to_owned(), code.replace("g(a)", "h(a)")),
            (
                code.replace("g(a);", "a.b()"),
                code.replace("g(a);", "a.c()"),
            ),
            (code.to_owned(), code.replace("g(a);", "g(b); // other")),
            (code.to_owned(), format!("{code}\nfn other() {{}}\n")),
        ] {
            let rows = rust(&base, &head);
            let said = |row: &String| row.ends_with("drawn here") || row.ends_with("step uses");
            assert!(!rows.iter().any(said), "{rows:#?}");
        }
    }
}

mod where_there_is_nothing {
    use super::*;

    #[test]
    fn a_function_without_anything_has_one_line() {
        let empty = "fn f() {}\n";
        assert_eq!(rust("", empty), ["No steps to show here"]);
    }

    #[test]
    fn one_with_other_rows_says_that_it_has_no_steps_and_no_calls_left_out() {
        assert_eq!(
            rust("", "fn f(a: A) -> A {\n    a\n}\n"),
            [
                "                     new: takes a: A",
                "                     new: gives A",
                "It has no steps",
                "No calls were left out",
            ]
        );
        assert_eq!(
            rust("", "fn f(a: A) {\n    a.b()\n}\n"),
            [
                "                     new: takes a: A",
                "                  2  new: left out b",
                "It has no steps",
            ]
        );
    }
}

/// A row is read against the code, so nothing in it may look like something else.
#[test]
fn marks_that_move_or_hide_text_are_escaped_and_quotes_are_not() {
    let head =
        "fn f() {\n    if a == \"\u{202E}b\u{200B}'\n\u{1B}[2J\\\" {\n        g();\n    }\n}\n";
    let head = head.replace("\\\"", "\\\\\"");
    let rows = rust("", &head);
    assert_eq!(
        rows[0],
        "                2-3  new: diamond a == \"\\u{202e}b\\u{200b}'\\n\\u{1b}[2J\\\\\\\\\""
    );
}
