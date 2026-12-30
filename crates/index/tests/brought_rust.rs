//! What a `use …::*` of a module in Rust says of where calls lead (D-213, A).
#![cfg(test)]

mod called;

use called::{open, said};
use index::inside::rust::RustOpener;

/// The answers of the calls in the Function with this name, one for each step that has one.
fn answers(file: &str, name: &str) -> Vec<String> {
    let inside = open(&RustOpener, "src/lib.rs", file, name);
    let called = inside.in_order().filter_map(|step| step.called.as_ref());
    called.map(said).collect()
}

fn check(file: &str, name: &str, expected: &str) {
    assert_eq!(answers(file, name), [expected], "in\n{file}");
}

/// A module with a `get` around `tests`, whose `f` calls `get`, with this at the top of `tests`.
fn check_top(top: &str, expected: &str) {
    let file = format!("fn get() {{}}\nmod tests {{ {top} fn f() {{ get(); }} }}");
    check(&file, "tests::f", expected);
}

/// The last answer of a File, without what stands from `/*` to `*/` and with it.
fn check_change(file: &str, name: &str, without: &str, with: &str) {
    let (before, rest) = file.split_once("/*").expect("a mark");
    let (change, after) = rest.split_once("*/").expect("its end");
    for (file, expected) in [
        (format!("{before}{after}"), without),
        (format!("{before}{change}{after}"), with),
    ] {
        let last = answers(&file, name).pop();
        assert_eq!(last.expect("a call"), expected, "in\n{file}");
    }
}

const GET: &str = "in this File, get";
const HELPER: &str = "in this File, helpers::get";
const NOT_KNOWN: &str = "not known";
const IMPORTED: &str = "imported";

mod helpers_of_a_test {
    use super::*;

    #[test]
    fn those_beside_the_tests_are_in_this_file() {
        let file = r#"
use axum::Router;

fn app(settings: Settings) -> Router { Router::new() }

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;

    fn request(path: &str) -> Request<Body> { build(path) }

    #[tokio::test]
    async fn answers_a_visitor() {
        let router = app(settings());
        let sent = request("/");
        let answer = send(router, sent).await;
        check(answer);
        drop(answer);
    }

    fn settings() -> Settings { Settings::default() }
}
"#;
        let inside = open(&RustOpener, "src/lib.rs", file, "tests::answers_a_visitor");
        assert_eq!(
            called::answers(&inside),
            [
                "settings: in this File, tests::settings",
                "app: in this File, app",
                "request: in this File, tests::request",
                // It can come from the module around by its `use`, but isn't written there.
                "send: not known",
                "check: not known",
                "drop: not known",
            ]
        );
    }

    /// Both ways that Polyphony has them.
    #[test]
    fn those_in_a_module_of_their_own_are_in_this_file() {
        let support = "#[cfg(test)]\npub(crate) mod support {\n    use super::*;\n    pub(crate) fn seeded() -> Store { a() }\n    fn hidden() {}\n}\n";
        let tests = "#[cfg(test)]\nmod tests {\n    use super::support::*;\n    use super::*;\n    #[test]\n    fn f() { let store = seeded(); }\n}\n";
        check(
            &format!("{support}{tests}"),
            "tests::f",
            "in this File, support::seeded",
        );
        let around = "#[cfg(test)]\nuse support::*;\n#[cfg(test)]\nmod tests {\n    use super::*;\n    #[test]\n    fn f() { let store = seeded(); }\n}\n";
        check(
            &format!("{support}{around}"),
            "tests::f",
            "in this File, support::seeded",
        );
    }
}

mod where_it_leads {
    use super::*;

    #[test]
    fn super_leads_around() {
        for top in [
            "use super::*;",
            "use self::super::*;",
            "use {super::*};",
            "use {super::{*}};",
            "use super::{a, *};",
            "use super::{self, *};",
            "use super::{*, a::{b, c}};",
            "pub use super::*;",
            "use super::*; use other::*;",
            "use other::*; use super::*; use super::*;",
        ] {
            check_top(top, GET);
        }
    }

    #[test]
    fn a_path_of_one_module_leads_into_one_that_is_written_there() {
        let within = "mod helpers { pub fn get() {} }";
        for top in [
            "use helpers::*;",
            "use self::helpers::*;",
            "use self::{helpers::*};",
            "use {helpers::*, a};",
            "use helpers::{a, *};",
            "use r#helpers::*;",
            "pub(crate) use helpers::*;",
            "use helpers::*; use other::*;",
            "use helpers::*; use self::helpers::*;",
        ] {
            check(
                &format!("{within}\n{top}\nfn f() {{ get(); }}"),
                "f",
                HELPER,
            );
        }
        for top in [
            "use super::helpers::*;",
            "use self::super::helpers::*;",
            "use super::{helpers::*, a};",
            "use {super::{b, {helpers::*}}};",
            "use self::{super::helpers::*};",
            "use super::{a, helpers::*};",
            "use super::helpers::{*};",
            "use super::helpers::{a, *};",
        ] {
            let file = format!("{within}\nmod tests {{ {top} fn f() {{ get(); }} }}");
            check(&file, "tests::f", HELPER);
        }
    }

    /// Each looks like one that leads to the `helpers` or the `get` of the File.
    #[test]
    fn all_else_leads_elsewhere() {
        let within = "fn get() {}\nmod helpers { pub fn get() {} }";
        for top in [
            "use ::helpers::*;",
            "use ::{helpers::*};",
            "use a::helpers::*;",
            "use a::{helpers::*};",
            "use a::{b, c::{helpers::*}};",
            "use helpers::a::*;",
            "use crate::*;",
            "use crate::helpers::*;",
            "use super::super::*;",
            "use super::super::helpers::*;",
            "use super::{super::*};",
            "use self::super::super::helpers::*;",
            "use self::*;",
            "use {self::a::*};",
            "use *;",
            "use ::*;",
            // Only `super::helpers` is the one around.
            "use helpers::*;",
            "use self::helpers::*;",
        ] {
            check(
                &format!("{within}\nmod tests {{ {top} fn f() {{ get(); }} }}"),
                "tests::f",
                IMPORTED,
            );
        }
        // Here it is written in the module itself.
        check(
            "mod tests { use super::helpers::*; mod helpers { pub fn get() {} } fn f() { get(); } }",
            "tests::f",
            IMPORTED,
        );
        check(
            "fn get() {}\nmod helpers { pub fn a() {} }\nuse helpers::*;\nmod tests { fn f() { get(); } }",
            "tests::f",
            NOT_KNOWN,
        );
    }

    #[test]
    fn a_module_that_is_not_there_for_certain_is_elsewhere() {
        for file in [
            "/*mod helpers {}*/ mod helpers { pub fn get() {} }",
            "/*fn helpers() {}*/ mod helpers { pub fn get() {} }",
            "/*use a::helpers;*/ mod helpers { pub fn get() {} }",
            "/*#[cfg(windows)]*/ mod helpers { pub fn get() {} }",
            "/*#[some::macro_of_mine]*/ mod helpers { pub fn get() {} }",
            "mod helpers { /*#![cfg(windows)]*/ pub fn get() {} }",
        ] {
            check_change(
                &format!("{file}\nuse helpers::*;\nfn f() {{ get(); }}"),
                "f",
                HELPER,
                IMPORTED,
            );
        }
        check(
            "mod helpers;\nuse helpers::*;\nfn f() { get(); }",
            "f",
            IMPORTED,
        );
    }

    #[test]
    fn at_the_top_of_a_file_the_module_around_is_elsewhere() {
        check("use super::*;\nfn f() { get(); }", "f", IMPORTED);
        check(
            "use super::helpers::*;\nmod helpers { pub fn get() {} }\nfn f() { get(); }",
            "f",
            IMPORTED,
        );
        check(
            "use super::*;\nmod tests { use super::*; fn f() { get(); } }",
            "tests::f",
            IMPORTED,
        );
    }

    /// `super` in a module in a Function is the module that the Function is in.
    #[test]
    fn a_function_around_a_module_is_passed_over() {
        let file = |top: &str| {
            format!(
                "fn get() {{}}\nmod helpers {{ pub fn get() {{}} }}\nfn a() {{ fn get() {{}} mod helpers {{ pub fn get() {{}} }} mod b {{ {top} fn f() {{ get(); }} }} }}"
            )
        };
        check(&file("use super::*;"), "a::b::f", GET);
        check(&file("use super::helpers::*;"), "a::b::f", HELPER);
    }

    #[test]
    fn it_only_counts_at_the_top_of_the_module() {
        check_change(
            "fn get() {}\nmod tests { use super::*; fn f() { /*use other::*;*/ get(); } }",
            "tests::f",
            GET,
            NOT_KNOWN,
        );
        check_change(
            "fn get() {}\nmod tests { use super::*; fn a() { /*use super::*;*/ fn f() { get(); } } }",
            "tests::a::f",
            GET,
            NOT_KNOWN,
        );
        check_top(
            "fn a() { use super::*; } mod b { use super::super::*; }",
            NOT_KNOWN,
        );
        check_top("", NOT_KNOWN);
    }
}

mod who_sees_what {
    use super::*;

    #[test]
    fn all_of_the_module_around_is_seen() {
        for word in [
            "",
            "pub ",
            "pub(crate) ",
            "pub(super) ",
            "pub(in crate::a) ",
        ] {
            check(
                &format!("{word}fn get() {{}}\nmod tests {{ use super::*; fn f() {{ get(); }} }}"),
                "tests::f",
                GET,
            );
        }
    }

    #[test]
    fn a_module_shows_only_what_it_makes_public() {
        for (word, expected) in [
            ("", NOT_KNOWN),
            ("pub", HELPER),
            ("pub(crate)", HELPER),
            ("pub(super)", HELPER),
            ("pub(self)", NOT_KNOWN),
            ("pub(in super)", NOT_KNOWN),
            ("pub(in crate::a)", NOT_KNOWN),
            ("pub /* c */ (crate)", NOT_KNOWN),
        ] {
            let file = format!(
                "mod helpers {{ {word} fn get() {{}} }}\nuse helpers::*;\nfn f() {{ get(); }}"
            );
            check(&file, "f", expected);
        }
    }

    /// A private one doesn't stand in the way, and with another word nobody can say.
    #[test]
    fn what_is_not_seen_leaves_the_name_to_the_others() {
        let file = |word: &str| {
            format!(
                "mod helpers {{ {word} fn get() {{}} }}\nuse helpers::*;\nuse other::*;\nfn f() {{ get(); }}"
            )
        };
        check(&file(""), "f", IMPORTED);
        check(&file("pub(in crate::a)"), "f", NOT_KNOWN);
        check(&file("pub"), "f", HELPER);
        let two = |word: &str| {
            format!(
                "fn get() {{}}\nmod helpers {{ {word} fn get() {{}} }}\nmod tests {{ use super::*; use super::helpers::*; fn f() {{ get(); }} }}"
            )
        };
        check(&two(""), "tests::f", GET);
        check(&two("pub"), "tests::f", NOT_KNOWN);
    }

    #[test]
    fn what_a_module_brings_in_itself_is_elsewhere() {
        for (word, expected) in [
            ("", NOT_KNOWN),
            ("pub", IMPORTED),
            ("pub(crate)", IMPORTED),
            ("pub(super)", IMPORTED),
            ("pub(in crate::a)", IMPORTED),
        ] {
            check(
                &format!(
                    "mod helpers {{ {word} use a::*; }}\nuse helpers::*;\nfn f() {{ get(); }}"
                ),
                "f",
                expected,
            );
            check(
                &format!(
                    "mod helpers {{ {word} use a::*; pub fn get() {{}} }}\nuse helpers::*;\nfn f() {{ get(); }}"
                ),
                "f",
                HELPER,
            );
        }
        check(
            "mod helpers { pub use a::get; }\nuse helpers::*;\nfn f() { get(); }",
            "f",
            IMPORTED,
        );
    }

    /// Each of the Functions behind `extern` has a word of its own.
    #[test]
    fn what_stands_behind_extern_is_not_known() {
        let file = "use std::get;\nmod helpers { /*extern \"C\" { pub fn get(); }*/ }\nuse helpers::*;\nfn f() { get(); }";
        check_change(file, "f", IMPORTED, NOT_KNOWN);
    }

    #[test]
    fn a_module_hides_what_is_further_up() {
        let file = |middle: &str| {
            format!(
                "fn get() {{}}\nmod a {{ use super::*; {middle} mod tests {{ use super::*; fn f() {{ get(); }} }} }}"
            )
        };
        check(&file(""), "a::tests::f", GET);
        check(&file("fn get() {}"), "a::tests::f", "in this File, a::get");
        check(&file("static get: G = g;"), "a::tests::f", NOT_KNOWN);
        check(&file("use b::get;"), "a::tests::f", NOT_KNOWN);
        // Without the way up it ends in the middle.
        check(
            "fn get() {}\nmod a { mod tests { use super::*; fn f() { get(); } } }",
            "a::tests::f",
            NOT_KNOWN,
        );
    }
}

/// Every two places that can have the name, each with everything that can be there.
///
/// The Files compile with rustc but for those that it refuses because two of the places have it.
mod two_places {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum At {
        Own,
        Around,
        FurtherUp,
        Within,
        Beside,
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Has {
        Function,
        Use,
        UseOfAModule,
        UseBehindACfg,
        Struct,
        FunctionBehindACfg,
    }

    const PLACES: [At; 5] = [At::Own, At::Around, At::FurtherUp, At::Within, At::Beside];
    const ALL: [Has; 6] = [
        Has::Function,
        Has::Use,
        Has::UseOfAModule,
        Has::UseBehindACfg,
        Has::Struct,
        Has::FunctionBehindACfg,
    ];

    impl Has {
        fn is_use(self) -> bool {
            matches!(self, Self::Use | Self::UseOfAModule | Self::UseBehindACfg)
        }

        fn written(self) -> &'static str {
            match self {
                Self::Function => "pub fn get() {}",
                Self::Use => "pub use crate::lib::functions::get;",
                Self::UseOfAModule => "pub use crate::lib::modules::get;",
                Self::UseBehindACfg => "#[cfg(windows)] pub use crate::lib::functions::get;",
                Self::Struct => "pub struct get;",
                Self::FunctionBehindACfg => "#[cfg(windows)] pub fn get() {}",
            }
        }
    }

    fn file(has: &[(At, Has)], elsewhere: bool) -> String {
        let at = |place: At| {
            let there = has.iter().filter(|(at, _)| *at == place);
            there.map(|(_, has)| has.written()).collect::<String>()
        };
        format!(
            "{}
mod around {{
    use super::*;
    {}
    mod beside {{ {} }}
    mod tests {{
        use super::*;
        use super::beside::*;
        use within::*;
        {}
        mod within {{ {} }}
        {}
        fn f() {{ get(); }}
    }}
}}
",
            at(At::FurtherUp),
            at(At::Around),
            at(At::Beside),
            if elsewhere {
                "use crate::lib::more::*;"
            } else {
                ""
            },
            at(At::Within),
            at(At::Own),
        )
    }

    fn alone(at: At, has: Has) -> &'static str {
        match (has, at) {
            (Has::Function, At::Own) => "in this File, around::tests::get",
            (Has::Function, At::Around) => "in this File, around::get",
            (Has::Function, At::FurtherUp) => "in this File, get",
            (Has::Function, At::Within) => "in this File, around::tests::within::get",
            (Has::Function, At::Beside) => "in this File, around::beside::get",
            (has, _) if has.is_use() => IMPORTED,
            _ => NOT_KNOWN,
        }
    }

    /// Whether what `one` declares goes before what comes from `other`.
    fn goes_before(one: At, other: At) -> bool {
        one == At::Own || (one, other) == (At::Around, At::FurtherUp)
    }

    #[test]
    fn a_place_alone_has_its_answer() {
        for elsewhere in [false, true] {
            for at in PLACES {
                for has in ALL {
                    let file = file(&[(at, has)], elsewhere);
                    check(&file, "around::tests::f", alone(at, has));
                }
            }
        }
        check(&file(&[], false), "around::tests::f", NOT_KNOWN);
        check(&file(&[], true), "around::tests::f", IMPORTED);
    }

    #[test]
    fn with_two_the_nearer_one_goes_before_the_other_unless_it_is_a_use() {
        for (at, one) in PLACES.iter().enumerate() {
            for other in &PLACES[at + 1..] {
                for has in ALL {
                    for other_has in ALL {
                        let expected = if has.is_use() && other_has.is_use() {
                            IMPORTED
                        } else if goes_before(*one, *other) && !has.is_use() {
                            alone(*one, has)
                        } else {
                            NOT_KNOWN
                        };
                        let has = [(*one, has), (*other, other_has)];
                        for elsewhere in [false, true] {
                            check(&file(&has, elsewhere), "around::tests::f", expected);
                        }
                    }
                }
            }
        }
    }
}

mod names_from_elsewhere {
    use super::*;

    #[test]
    fn a_bare_name_is_imported_and_a_path_is_not_known() {
        for (calls, expected) in [
            ("get();", IMPORTED),
            ("get::<T>();", IMPORTED),
            ("r#get();", IMPORTED),
            ("get::a();", NOT_KNOWN),
            ("Get::new();", NOT_KNOWN),
            ("self::get();", NOT_KNOWN),
            ("v.get();", NOT_KNOWN),
            ("gét();", NOT_KNOWN),
        ] {
            check(
                &format!("use other::*;\nfn f() {{ {calls} }}"),
                "f",
                expected,
            );
        }
    }

    #[test]
    fn a_name_that_is_bound_anywhere_nearer_is_not_known() {
        for file in [
            "use other::*;\nfn f(/*get: G*/) { get(); }",
            "use other::*;\nfn f/*<get>*/() { get(); }",
            "use other::*;\nfn f() { { /*let get = v;*/ } get(); }",
            "use other::*;\n/*struct get(u8);*/\nfn f() { get(); }",
            "use other::*;\n/*#[cfg(unix)] fn get() {}*/\nfn f() { get(); }",
            "use other::*;\n/*extern \"C\" { fn get(); }*/\nfn f() { get(); }",
        ] {
            check_change(file, "f", IMPORTED, NOT_KNOWN);
        }
        check_change(
            "use other::*;\nimpl/*<get>*/ S { fn f() { get(); } }",
            "S::f",
            IMPORTED,
            NOT_KNOWN,
        );
    }

    #[test]
    fn with_an_error_in_the_file_nothing_is_said() {
        check_change(
            "use other::*;\nfn f() { get(); }\n/*fn a( { }*/",
            "f",
            IMPORTED,
            NOT_KNOWN,
        );
    }

    const ALWAYS: [&str; 10] = [
        "Err",
        "None",
        "Ok",
        "Self",
        "Some",
        "align_of",
        "align_of_val",
        "drop",
        "size_of",
        "size_of_val",
    ];

    /// With a closure that has a step in it, each of them is a step.
    #[test]
    fn what_is_there_without_any_use_is_not_known() {
        for name in ALWAYS {
            for top in ["use other::*;", "make!(); mod b {} use b::*;"] {
                let file =
                    format!("{top}\nmod a {{ use super::*; fn f() {{ {name}(|| go()); }} }}");
                assert_eq!(answers(&file, "a::f")[0], NOT_KNOWN, "in\n{file}");
                let other = file.replace(&format!("{name}("), "other(");
                assert_eq!(answers(&other, "a::f")[0], IMPORTED, "in\n{other}");
            }
        }
    }

    /// `drop` can be a module there, and then the one of Rust is called.
    #[test]
    fn a_use_of_such_a_name_does_not_make_it_imported() {
        for name in ["drop", "size_of", "size_of_val", "align_of", "align_of_val"] {
            for file in [
                "mod a { use lib::NAME; fn f() { NAME(x); } }",
                "mod a { #[cfg(windows)] use lib::NAME; fn f() { NAME(x); } }",
                "mod a { use lib::{b as NAME}; fn f() { NAME(x); } }",
                "use lib::NAME;\nmod a { use super::*; fn f() { NAME(x); } }",
                "mod a { use h::*; mod h { pub use lib::NAME; } fn f() { NAME(x); } }",
                "mod a { use super::h::*; fn f() { NAME(x); } }\nmod h { pub use lib::NAME; }",
            ] {
                check(&file.replace("NAME", name), "a::f", NOT_KNOWN);
                check(&file.replace("NAME", "other"), "a::f", IMPORTED);
            }
            // A path starts at what the `use` brings in, whatever that is.
            let file = format!("use lib::{name};\nfn f() {{ {name}::new(); }}");
            check(&file, "f", IMPORTED);
            // One of the File goes before that of Rust.
            let own = format!("in this File, {name}");
            check(
                &format!("fn {name}() {{}}\nfn f() {{ {name}(x); }}"),
                "f",
                &own,
            );
            let file =
                format!("fn {name}() {{}}\nmod a {{ use super::*; fn f() {{ {name}(x); }} }}");
            check(&file, "a::f", &own);
        }
    }
}

/// A `use` of a name may bring in only a module or a Type, or not be there.
mod a_use_of_a_name {
    use super::*;

    #[test]
    fn does_not_hide_a_function_that_is_brought_in() {
        for (file, name) in [
            (
                "/*fn env() {}*/ mod a { use std::env; use super::*; fn f() { env(); } }",
                "a::f",
            ),
            (
                "/*fn env() {}*/ mod a { use super::*; use std::env; fn f() { env::b(); } }",
                "a::f",
            ),
            (
                "mod b { use std::env; use super::*; mod a { use super::*; fn f() { env(); } } } /*fn env() {}*/",
                "b::a::f",
            ),
            (
                "use std::env; use h::*; mod h { /*pub fn env() {}*/ } mod a { use super::*; fn f() { env(); } }",
                "a::f",
            ),
            (
                "use std::env; use h::*; mod h { /*pub fn env() {}*/ } fn f() { env(); }",
                "f",
            ),
            (
                "use std::env; use h::*; mod h { /*pub fn env() {}*/ } fn f() { env::b(); }",
                "f",
            ),
            (
                "#[cfg(windows)] use b::env; use h::*; mod h { /*pub fn env() {}*/ } fn f() { env(); }",
                "f",
            ),
            (
                "#[cfg(windows)] use b::env; use h::*; mod h { /*pub fn env() {}*/ } mod a { use super::*; fn f() { env(); } }",
                "a::f",
            ),
            (
                "use std::env; use super::h::*; /*mod env {}*/ fn f() { env(); }",
                "f",
            ),
        ] {
            check_change(file, name, IMPORTED, NOT_KNOWN);
        }
        // `self` in the list is the module itself.
        let file = "mod h { /*pub fn h() {}*/ } mod a { use super::h::{self, *}; fn f() { h(); } }";
        check_change(file, "a::f", IMPORTED, NOT_KNOWN);
    }

    #[test]
    fn stays_imported_if_the_others_only_import_the_name_too() {
        for file in [
            "use b::env; mod a { use std::env; use super::*; fn f() { env(); } }",
            "mod a { use std::env; use super::*; use other::*; fn f() { env(); } }",
            "#[cfg(windows)] use b::env; mod a { use super::*; fn f() { env(); } }",
        ] {
            check(file, "a::f", IMPORTED);
        }
    }

    /// The macro can go before all that is brought in, but it needn't.
    #[test]
    fn does_not_hide_it_beside_a_macro_either() {
        for made in ["make!();", "thread_local! { static A: u8 = 1; }"] {
            for (file, name) in [
                (
                    "/*fn env() {}*/ mod a { MADE use std::env; use super::*; fn f() { env(); } }",
                    "a::f",
                ),
                (
                    "/*fn env() {}*/ mod a { MADE #[cfg(windows)] use b::env; use super::*; fn f() { env(); } }",
                    "a::f",
                ),
                (
                    "MADE use std::env; use h::*; mod h { /*pub fn env() {}*/ } fn f() { env(); }",
                    "f",
                ),
                (
                    "MADE use std::env; use h::*; mod h { /*pub fn env() {}*/ } fn f() { env::b(); }",
                    "f",
                ),
            ] {
                check_change(&file.replace("MADE", made), name, IMPORTED, NOT_KNOWN);
            }
            // Further up, between the `use` and what it doesn't hide.
            for (file, name) in [
                (
                    "/*fn env() {}*/ mod b { MADE use super::*; mod a { use std::env; use super::*; fn f() { env(); } } }",
                    "b::a::f",
                ),
                (
                    "/*fn env() {}*/ mod b { MADE use super::*; use std::env; mod a { use super::*; fn f() { env(); } } }",
                    "b::a::f",
                ),
                (
                    "mod h { /*pub fn env() {}*/ } MADE use h::*; mod a { use std::env; use super::*; fn f() { env(); } }",
                    "a::f",
                ),
            ] {
                check_change(&file.replace("MADE", made), name, IMPORTED, NOT_KNOWN);
            }
        }
    }

    /// What isn't read of a `use` behind a condition is brought in by one either way.
    #[test]
    fn behind_a_condition_of_the_other_use_it_is_imported() {
        check(
            "fn env() {}\nmod a { use std::env; #[cfg(unix)] use super::*; fn f() { env(); } }",
            "a::f",
            IMPORTED,
        );
    }
}

mod macros {
    use super::*;

    #[test]
    fn one_beside_the_function_can_have_made_any_name() {
        for made in [
            "make!();",
            "make! { a }",
            "a::make![b];",
            "::proptest! {}",
            "a::proptest! {}",
        ] {
            let file = format!(
                "fn get() {{}}\nmod tests {{ use super::*; use other::*; /*{made}*/ fn f() {{ get(); }} }}"
            );
            check_change(&file, "tests::f", GET, NOT_KNOWN);
            let file = format!("mod tests {{ use other::*; /*{made}*/ fn f() {{ get(); }} }}");
            check_change(&file, "tests::f", IMPORTED, NOT_KNOWN);
        }
        // What is written there is known all the same.
        check("make!();\nfn get() {}\nfn f() { get(); }", "f", GET);
        check(
            "make!();\nuse other::get;\nfn f() { get(); }",
            "f",
            IMPORTED,
        );
        check(
            "macro_rules! make { () => {} }\nuse other::*;\nfn f() { get(); }",
            "f",
            IMPORTED,
        );
    }

    /// What stands in such a block belongs to the module around it.
    #[test]
    fn one_in_an_extern_block_counts_as_one_beside_it() {
        for block in [
            "extern \"C\" { make!(); }",
            "unsafe extern \"C\" { fn b(); make! { a } }",
        ] {
            let file =
                format!("fn get() {{}} mod a {{ use super::*; /*{block}*/ fn f() {{ get(); }} }}");
            check_change(&file, "a::f", GET, NOT_KNOWN);
            let file = format!("mod a {{ use other::*; /*{block}*/ fn f() {{ get(); }} }}");
            check_change(&file, "a::f", IMPORTED, NOT_KNOWN);
            let file = format!(
                "fn get() {{}} mod b {{ use super::*; /*{block}*/ mod a {{ use super::*; fn f() {{ get(); }} }} }}"
            );
            check_change(&file, "b::a::f", GET, IMPORTED);
        }
        let file =
            "fn get() {} mod a { use super::*; /*extern \"C\" { fn b(); }*/ fn f() { get(); } }";
        check_change(file, "a::f", GET, GET);
    }

    #[test]
    fn with_one_further_up_a_use_brings_the_name_in_whatever_it_is() {
        for (file, without) in [
            (
                "/*make!();*/ mod a { use super::*; fn f() { get(); } }",
                NOT_KNOWN,
            ),
            (
                "/*make!();*/ use helpers::*; mod helpers { pub fn get() {} } mod a { use super::*; fn f() { get(); } }",
                HELPER,
            ),
        ] {
            check_change(file, "a::f", without, IMPORTED);
        }
        // Two modules further up it still counts, and what isn't a Function isn't known.
        for (has, without, with) in [
            ("fn get() {}", GET, IMPORTED),
            ("struct get(u8);", NOT_KNOWN, NOT_KNOWN),
        ] {
            let file = format!(
                "{has} mod c {{ use super::*; mod b {{ /*make!();*/ use super::*; mod a {{ use super::*; fn f() {{ get(); }} }} }} }}"
            );
            check_change(&file, "c::b::a::f", without, with);
        }
        // This one doesn't go through the module with the macro.
        check_change(
            "/*make!();*/ mod helpers { pub fn get() {} } mod a { use super::helpers::*; fn f() { get(); } }",
            "a::f",
            HELPER,
            HELPER,
        );
        check_change(
            "fn get() {} mod b { /*make!();*/ use super::*; mod a { use super::*; fn f() { get(); } } }",
            "b::a::f",
            GET,
            IMPORTED,
        );
        // Two of one name wouldn't compile, so what is written beside the macro stays.
        check_change(
            "/*make!();*/ fn get() {} mod a { use super::*; fn f() { get(); } }",
            "a::f",
            GET,
            GET,
        );
        check_change(
            "/*make!();*/ struct get(u8); mod a { use super::*; fn f() { get(); } }",
            "a::f",
            NOT_KNOWN,
            NOT_KNOWN,
        );
    }

    #[test]
    fn proptest_only_makes_the_functions_that_are_written_in_it() {
        for (given, expected) in [
            ("proptest! { #[test] fn a(b in 0..3) { get(); } }", GET),
            (
                "proptest::proptest! { #[test] fn a(b in 0..3) { get(); } }",
                GET,
            ),
            (
                "proptest! { #![proptest_config(c())] /* c */ fn a(get in 0..3) {} }",
                GET,
            ),
            ("proptest! { fn a() { fn get() {} } }", GET),
            ("proptest! { fn a() -> get { b() } }", GET),
            ("proptest! {}", GET),
            ("proptest! { fn get(b in 0..3) {} }", NOT_KNOWN),
            (
                "proptest! { fn a() {} #[test] fn /* c */ get() {} }",
                NOT_KNOWN,
            ),
            ("proptest::proptest! { fn r#get() {} }", NOT_KNOWN),
            ("proptest!( fn get() {} );", NOT_KNOWN),
        ] {
            check_top(&format!("use super::*; {given}"), expected);
        }
        // In the module around it goes before what comes from further up.
        check_change(
            "fn get() {} mod b { use super::*; proptest! { /*fn get() {}*/ } mod a { use super::*; fn f() { get(); } } }",
            "b::a::f",
            GET,
            NOT_KNOWN,
        );
    }
}

mod conditions {
    use super::*;

    #[test]
    fn a_use_behind_one_that_the_function_is_not_behind_leads_elsewhere() {
        for condition in [
            "#[cfg(unix)]",
            "#[cfg_attr(a, cfg(b))]",
            "#[some::macro_of_mine]",
            "#[cfg(unix)] #[deprecated]",
        ] {
            let file = format!(
                "fn get() {{}}\nmod tests {{ /*{condition}*/ use super::*; fn f() {{ get(); }} }}"
            );
            check_change(&file, "tests::f", GET, IMPORTED);
        }
        check_change(
            "fn get() {}\nmod tests { /*#[deprecated]*/ use super::*; fn f() { get(); } }",
            "tests::f",
            GET,
            GET,
        );
    }

    /// `COND` stands before the helper, the module that it is in and the `use`, in turn.
    #[test]
    fn one_that_the_function_stands_behind_itself_is_met() {
        let has = [
            "#[cfg(test)] fn get() {}\nmod helpers {}",
            "#[cfg(test)] mod helpers { pub fn get() {} }\n#[cfg(test)] use helpers::*;",
            "mod helpers { #[cfg(test)] pub fn get() {} }\nuse helpers::*;",
        ];
        for has in has {
            for (tests, is_met) in [
                (
                    "#[cfg(test)] mod tests { use super::*; fn f() { get(); } }",
                    true,
                ),
                (
                    "mod tests { use super::*; #[cfg(test)] fn f() { get(); } }",
                    true,
                ),
                (
                    "mod tests { use super::*; #[inline] #[cfg(test)] #[test] fn f() { get(); } }",
                    true,
                ),
                (
                    "#[cfg(unix)] #[cfg(test)] /* c */ mod tests { use super::*; fn f() { get(); } }",
                    true,
                ),
                ("mod tests { use super::*; fn f() { get(); } }", false),
                (
                    "#[cfg(unix)] mod tests { use super::*; fn f() { get(); } }",
                    false,
                ),
                (
                    "#[cfg( test)] mod tests { use super::*; fn f() { get(); } }",
                    false,
                ),
                (
                    "#[cfg_attr(a, cfg(test))] mod tests { use super::*; fn f() { get(); } }",
                    false,
                ),
                (
                    "#[cfg(test)] mod b {} mod tests { use super::*; fn f() { get(); } }",
                    false,
                ),
                (
                    "mod tests { use super::*; #[cfg(test)] fn b() {} fn f() { get(); } }",
                    false,
                ),
            ] {
                let file = format!("{has}\n{tests}");
                let said = answers(&file, "tests::f").pop().unwrap();
                assert_eq!(
                    said.starts_with("in this File"),
                    is_met,
                    "{said} in\n{file}"
                );
            }
        }
        let file = "#[cfg(test)] fn get() {}\nimpl S { /*#[cfg(test)]*/ fn f() { get(); } }";
        check_change(file, "S::f", NOT_KNOWN, GET);
        let file = "#[cfg(test)] fn get() {}\n/*#[cfg(test)]*/ impl S { fn f() { get(); } }";
        check_change(file, "S::f", NOT_KNOWN, GET);
    }

    #[test]
    fn all_conditions_before_something_have_to_be_met() {
        for conditions in ["#[cfg(unix)] #[cfg(test)]", "#[cfg(test)] #[cfg(unix)]"] {
            let file = format!(
                "{conditions} fn get() {{}}\n#[cfg(test)] /*#[cfg(unix)]*/ fn f() {{ get(); }}"
            );
            check_change(&file, "f", NOT_KNOWN, GET);
        }
    }

    /// Such as a macro, which may do something else each time.
    #[test]
    fn only_a_cfg_is_met_everywhere_alike() {
        for condition in [
            "#[some::macro_of_mine]",
            "#[test]",
            "#[cfg_attr(a, cfg(b))]",
        ] {
            check(
                &format!("{condition} fn get() {{}}\n{condition} fn f() {{ get(); }}"),
                "f",
                NOT_KNOWN,
            );
        }
    }
}

#[test]
fn a_path_through_what_is_brought_in_is_imported_only_if_a_use_brings_it() {
    let tests = "mod tests { use super::*; use other::*; fn f() { a::b(); } }";
    for (has, expected) in [
        ("use c::a;", IMPORTED),
        ("mod a { pub fn b() {} }", NOT_KNOWN),
        ("fn a() {}", NOT_KNOWN),
        ("struct a {}", NOT_KNOWN),
        ("use c::a;\nmod a {}", NOT_KNOWN),
        ("", NOT_KNOWN),
    ] {
        check(&format!("{has}\n{tests}"), "tests::f", expected);
    }
}

mod limits {
    use std::time::{Duration, Instant};

    use core_rules::inside::NotOpened;

    use super::*;

    const LIMIT: Duration = Duration::from_secs(60);
    const MANY: usize = 50_000;

    fn last(file: &str, name: &str) -> Result<String, NotOpened> {
        let start = Instant::now();
        let inside = called::try_open(&RustOpener, "src/lib.rs", file, name);
        assert!(start.elapsed() < LIMIT, "{:?}", start.elapsed());
        inside.map(|inside| {
            let steps: Vec<_> = inside.in_order().collect();
            said(steps.last().unwrap().called.as_ref().unwrap())
        })
    }

    fn many(so_many: usize, one: impl Fn(usize) -> String) -> String {
        (0..so_many).map(one).collect()
    }

    #[test]
    fn given_modules_in_modules_when_opened_then_an_answer_comes_back() {
        for deep in [100, 400] {
            let file = format!(
                "fn get() {{}} {} fn f() {{ get(); }} {}",
                "mod a { use super::*; ".repeat(deep),
                "}".repeat(deep)
            );
            let name = format!("{}f", "a::".repeat(deep));
            // The Indexer gives no name of more than 1,000 bytes.
            if name.len() <= 1_000 {
                assert_eq!(last(&file, &name).unwrap(), GET);
            }
        }
    }

    #[test]
    fn given_50000_modules_and_uses_when_opened_then_an_answer_comes_back() {
        let modules = many(MANY, |at| format!("mod n{at} {{ pub fn g{at}() {{}} }}\n"));
        let uses = many(MANY, |at| format!("use n{at}::*;"));
        let file = format!("{modules}{uses}fn f() {{ g49999(); }}");
        // A File that is this long isn't read.
        if file.len() <= 2_000_000 {
            assert_eq!(last(&file, "f").unwrap(), "in this File, n49999::g49999");
        }
        let modules = many(20_000, |at| {
            format!("mod n{at} {{ pub fn g{at}() {{}} }}\n")
        });
        let uses = many(20_000, |at| format!("use n{at}::*;"));
        let file = format!("{modules}{uses}fn f() {{ g19999(); }}");
        assert_eq!(last(&file, "f").unwrap(), "in this File, n19999::g19999");
    }

    #[test]
    fn given_50000_uses_of_50000_functions_when_opened_then_an_answer_comes_back() {
        let each = many(MANY, |at| format!("pub fn g{at}() {{}}\n"));
        let uses = "use helpers::*;".repeat(MANY);
        let file = format!("mod helpers {{ {each} }}\n{uses}\nfn f() {{ g49999(); }}");
        assert_eq!(last(&file, "f").unwrap(), "in this File, helpers::g49999");
    }

    #[test]
    fn given_a_use_in_10000_brackets_when_opened_then_an_answer_comes_back() {
        let list = format!("{}*{}", "a::{".repeat(10_000), "}".repeat(10_000));
        let said = last(&format!("use {list};\nfn f() {{ get(); }}"), "f");
        // The parser may give a File up that is so deep, but nothing else.
        if said != Err(NotOpened::NotUnderstood) {
            assert!(
                matches!(said.as_deref(), Ok(IMPORTED | NOT_KNOWN)),
                "{said:?}"
            );
        }
    }

    #[test]
    fn given_50000_conditions_when_opened_then_an_answer_comes_back() {
        let held = many(MANY, |at| format!("#[cfg(n{at})] "));
        let has = "#[cfg(n49999)] fn get() {}";
        let file = format!("{has}\n{held} fn f() {{ get(); }}");
        assert_eq!(last(&file, "f").unwrap(), GET);
        let file = format!("{held} fn get() {{}}\n#[cfg(n0)] fn f() {{ get(); }}");
        assert_eq!(last(&file, "f").unwrap(), NOT_KNOWN);
    }

    #[test]
    fn given_a_proptest_of_50000_functions_when_opened_then_an_answer_comes_back() {
        let each = many(MANY, |at| format!("fn g{at}() {{}}\n"));
        let file =
            |name: &str| format!("use other::*;\nproptest! {{ {each} }}\nfn f() {{ {name}(); }}");
        assert_eq!(last(&file("g49999"), "f").unwrap(), NOT_KNOWN);
        assert_eq!(last(&file("g50000"), "f").unwrap(), IMPORTED);
    }
}
