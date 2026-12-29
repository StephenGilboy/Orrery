//! Where the calls in TypeScript Functions lead, as far as their File says it (D-198).
#![cfg(test)]

mod called;

use called::{answers, open};
use index::inside::typescript::TypeScriptOpener;

/// The answers for `f`, whose File this is.
fn check(file: &str, expected: &[&str]) {
    let inside = open(&TypeScriptOpener, "src/a.ts", file, "f");
    assert_eq!(answers(&inside), expected, "in\n{file}");
}

/// The answers for an `f` with this body, in a File that has `get` and imports `put`.
fn check_body(body: &str, expected: &[&str]) {
    let file = format!(
        "import {{ put }} from \"./b\";\nfunction get() {{}}\nfunction f() {{\n{body}\n}}\n"
    );
    check(&file, expected);
}

mod which_steps_have_an_answer {
    use super::*;

    #[test]
    fn a_method_is_not_known_and_neither_are_several_calls() {
        check_body("v.get();", &["get: not known"]);
        check_body("v.a(1).b(2).c(3);", &["a · b · c: not known"]);
        check_body("const x = get() + 1;", &["get() + 1: not known"]);
    }

    #[test]
    fn what_calls_nothing_and_what_is_no_cube_has_none() {
        check_body("const x = 1 + 2;", &["1 + 2"]);
        check_body("x = y;", &["x ="]);
        check_body("return () => get();", &["closure", "get: not known"]);
        check_body("if (get()) {}", &["Diamond get()"]);
        check_body("while (get()) {}", &["Hexagon(Loop) while (get())"]);
        check_body("v.map(get);", &["Hexagon(ListCall) map"]);
        check_body(
            "v.filter(get).reduce(put);",
            &["Funnel filter", "Wedge reduce"],
        );
    }
}
