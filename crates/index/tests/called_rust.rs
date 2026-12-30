//! Where the calls in Rust Functions lead, as far as their File says it (D-198).
#![cfg(test)]

mod called;
#[path = "called/generated.rs"]
mod generated;

use std::collections::BTreeSet;

use called::{answers, open};
use core_rules::inside::{Called, Symbol};
use core_rules::model::{Indexer, RepoPath};
use index::functions::rust::RustIndexer;
use index::inside::rust::RustOpener;

/// The answers for `f`, whose File this is.
fn check(file: &str, expected: &[&str]) {
    let inside = open(&RustOpener, "src/lib.rs", file, "f");
    assert_eq!(answers(&inside), expected, "in\n{file}");
}

/// The answers for an `f` with this body, in a File that has `get` and imports `put`.
fn check_body(body: &str, expected: &[&str]) {
    let file = format!("use other::put;\nfn get() {{}}\nfn f() {{\n{body}\n}}\n");
    check(&file, expected);
}

mod which_steps_have_an_answer {
    use super::*;

    #[test]
    fn a_method_is_not_known_and_neither_are_several_calls() {
        check_body("v.get();", &["get: not known"]);
        check_body("v.get().put();", &["put: not known"]);
        check_body("v.a(1)?.b(2).c(3);", &["a · b · c: not known"]);
        check_body("let x = get() + 1;", &["get() + 1: not known"]);
        check_body(
            "get() + v.put(1);",
            &["get: in this File, get", "put: not known"],
        );
    }

    #[test]
    fn what_calls_nothing_and_what_is_no_cube_has_none() {
        check_body("let x = 1 + 2;", &["1 + 2"]);
        check_body("x = y;", &["x ="]);
        check_body("x += v.len();", &["x +="]);
        check_body("println!(\"{}\", get());", &["println!"]);
        check_body("move || get()", &["closure", "get: in this File, get"]);
        check_body("if get() {}", &["Diamond get()"]);
        check_body("while get() {}", &["Hexagon(Loop) while get()"]);
        check_body(
            "v.iter().map(get).sum();",
            &["Hexagon(ListCall) map", "Wedge sum"],
        );
        check_body("v.iter().filter(get);", &["Funnel filter"]);
    }
}

/// Each File has a sure answer for the only cube of `f` once the marked part is out, which is all
/// from `/*` to `*/`, and none with it.
fn check_doubt(file: &str, sure: &str) {
    let (before, rest) = file.split_once("/*").expect("a mark");
    let (doubt, after) = rest.split_once("*/").expect("its end");
    let answer = |file: String| {
        let inside = open(&RustOpener, "src/lib.rs", &file, "f");
        let said = inside.in_order().filter_map(|step| step.called.as_ref());
        said.map(called::said).last().expect("a cube with a call")
    };
    assert_eq!(
        answer(format!("{before}{after}")),
        sure,
        "without it in\n{file}"
    );
    let with = answer(format!("{before}{doubt}{after}"));
    assert_eq!(with, "not known", "in\n{file}");
}

mod in_this_file {
    use super::*;

    #[test]
    fn a_free_function_of_the_same_module_has_its_name() {
        check_body("get();", &["get: in this File, get"]);
        check_body("get::<T>(1);", &["get: in this File, get"]);
        check_body("r#get();", &["r#get: in this File, get"]);
        check_body(
            "v.iter().map(|x| get(x)).b();",
            &["Hexagon(ListCall) map", "get: in this File, get"],
        );
        check(
            "fn r#type() {}\nfn f() { r#type(); }",
            &["r#type: in this File, r#type"],
        );
        check(
            "async unsafe fn get<T>(t: T) {}\nfn f() { get(1).await; }",
            &["get: in this File, get"],
        );
    }

    #[test]
    fn a_function_in_a_module_has_the_name_with_its_module() {
        let file = "fn get() {}\nmod a { pub mod b { fn get() {} pub fn f() { get(); } } }";
        let inside = open(&RustOpener, "src/lib.rs", file, "a::b::f");
        assert_eq!(answers(&inside), ["get: in this File, a::b::get"]);
        let file = "fn get() {}\nmod a { impl T { fn f() { get(); } } fn get() {} }";
        let inside = open(&RustOpener, "src/lib.rs", file, "a::T::f");
        assert_eq!(answers(&inside), ["get: in this File, a::get"]);
    }

    #[test]
    fn a_function_calls_itself() {
        check("fn f() { f(); }", &["f: in this File, f"]);
    }

    #[test]
    fn a_function_of_an_outer_or_inner_module_is_not_known() {
        check(
            "mod a { pub fn get() {} }\nfn f() { get(); }",
            &["get: not known"],
        );
        let inside = open(
            &RustOpener,
            "src/lib.rs",
            "fn get() {}\nmod a { fn f() { get(); } }",
            "a::f",
        );
        assert_eq!(answers(&inside), ["get: not known"]);
    }

    /// The method `get` is no `get()`, nor is one of a trait or behind `extern`.
    #[test]
    fn what_is_no_free_function_with_a_body_is_not_known() {
        for file in [
            "impl Store { fn get() {} }",
            "trait Store { fn get() {} }",
            "extern \"C\" { fn get(); }",
            "struct get(u8);",
            "enum E { get(u8) }",
            "const get: fn() = other;",
            "static get: fn() = other;",
            "macro_rules! get { () => {} }",
            "fn a() { fn get() {} }",
            "fn a() { let get = || 1; }",
            "",
        ] {
            check(&format!("{file}\nfn f() {{ get(); }}"), &["get: not known"]);
        }
    }

    #[test]
    fn a_name_that_the_module_has_twice_is_not_known() {
        let sure = "in this File, get";
        for doubt in [
            "#[cfg(unix)] fn get() {}",
            "use other::get;",
            "use other::{a, b as get};",
            "use other::get::{self};",
            "use a::{b::{get}};",
            "extern crate get;",
            "extern crate other as get;",
            "mod get {}",
            "mod get;",
            "struct get { a: u8 }",
            "enum get {}",
            "union get { a: u8 }",
            "trait get {}",
            "type get = u8;",
            "const get: u8 = 1;",
            "static get: u8 = 1;",
            "extern \"C\" { fn get(); }",
        ] {
            for file in [
                format!("/*{doubt}*/\nfn get() {{}}\nfn f() {{ get(); }}"),
                format!("fn f() {{ get(); }}\nfn get() {{}}\n/*{doubt}*/"),
            ] {
                check_doubt(&file, sure);
            }
        }
    }

    /// Each may take the Function away, or put another one there. Then `get` is the one of the glob.
    #[test]
    fn a_function_that_may_not_be_there_is_not_known() {
        for file in [
            "/*#[cfg_attr(all(), cfg(windows))]*/ fn get() {}",
            "fn get() { /*#![cfg(windows)]*/ }",
            "fn get() { // Words.\n /*#![cfg(windows)]*/ a(); }",
            "/*#[/* c */ cfg(windows)]*/ fn get() {}",
            "/*#[// c\ncfg(windows)]*/ fn get() {}",
            "/*#[r#cfg(windows)]*/ fn get() {}",
            "/*#[test]*/ fn get() {}",
            "/*#[some::rename]*/ fn get() {}",
            "/*#[cfg(windows)]*/ /* c */ #[inline] fn get() {}",
        ] {
            let (before, after) = file.split_once("/*#").unwrap();
            let (doubt, behind) = after.split_once("]*/").unwrap();
            for (doubt, answer) in [
                ("".to_owned(), "get: in this File, get"),
                (format!("#{doubt}]"), "get: not known"),
            ] {
                check(
                    &format!("use inner::*;\n{before}{doubt}{behind}\nfn f() {{ get(); }}"),
                    &[answer],
                );
            }
        }
    }

    #[test]
    fn an_attribute_that_leaves_it_there_changes_nothing() {
        for attribute in [
            "allow(dead_code)",
            "cold",
            "deny(a)",
            "deprecated",
            "doc = \"a\"",
            "expect(a)",
            "forbid(a)",
            "inline(always)",
            "must_use",
            "no_mangle",
            "target_feature(enable = \"a\")",
            "track_caller",
            "warn(a)",
        ] {
            check(
                &format!("#[{attribute}] fn get() {{}}\nfn f() {{ get(); }}"),
                &["get: in this File, get"],
            );
        }
    }

    /// On another machine the name can come from the glob.
    #[test]
    fn a_function_behind_a_cfg_is_not_known() {
        check_doubt(
            "use other::*;\n/*#[cfg(unix)]*/ fn get() {}\nfn f() { get(); }",
            "in this File, get",
        );
        check_doubt(
            "/*#[cfg(unix)]*/\n/// Words.\n#[inline] fn get() {}\nfn f() { get(); }",
            "in this File, get",
        );
        check(
            "#[inline] #[must_use] fn get() {}\nfn f() { get(); }",
            &["get: in this File, get"],
        );
        check(
            "#[cfg(unix)] fn a() {}\nfn get() {}\nfn f() { get(); }",
            &["get: in this File, get"],
        );
        let file = "#[cfg(test)] mod a { fn get() {} fn f() { get(); } }";
        let inside = open(&RustOpener, "src/lib.rs", file, "a::f");
        assert_eq!(answers(&inside), ["get: in this File, a::get"]);
    }
}

/// What binds `get` in the Function, wherever that is.
#[test]
fn a_name_that_the_function_binds_is_never_the_files() {
    for doubt in [
        "let get = v;",
        "let get;",
        "let mut get = || 1;",
        "let get: fn() = || 1;",
        "let S { get } = v;",
        "let S { a: get, .. } = v;",
        "let S { ref get } = v;",
        "let (a, [get, ..]) = v;",
        "let get @ 1..=5 = v;",
        "let Some(get) = v else { return };",
        "let (A(get) | B(get)) = v;",
        "{ let get = v; }",
        "if let Some(get) = v {}",
        "if a && let Some(get) = v {}",
        "while let Some(get) = v.next() {}",
        "for get in v {}",
        "for (a, get) in v {}",
        "match v { get => {} }",
        "match v { S { get } if a => {} _ => {} }",
        "v.a(|get| 1);",
        "v.a(|(a, get): (A, B)| 1);",
        "v.a(|x| { let get = x; });",
        "fn get(a: u8) -> u8 { a } fn get2() {}",
        "use other::get;",
        "use other::{a as get};",
        "const get: fn() = other;",
        "static get: fn() = other;",
        "struct get(u8);",
        "enum get {}",
        "mod get {}",
        "#[cfg(unix)] let get = || 1;",
        "loop { let get = v; }",
        "async { let get = v; };",
        "unsafe { let get = v; }",
        "extern \"C\" { fn get(); }",
        "use other::*;",
        "{ use other::*; }",
        "v.a(|x| { use other::*; });",
        "let gét = 1;",
    ] {
        // The call stands before, so that none of these gives it a value.
        let body = format!("{{ /*{doubt}*/ }} get();");
        check_doubt(
            &format!("fn get() {{}}\nfn f() {{ {body} }}"),
            "in this File, get",
        );
        check_doubt(&format!("use other::get;\nfn f() {{ {body} }}"), "imported");
    }
    for doubt in ["get: G", "S { get }: S", "(a, get): (A, B)", "mut get: G"] {
        check_doubt(
            &format!("fn get() {{}}\nfn f(/*{doubt}*/) {{ get(); }}"),
            "in this File, get",
        );
    }
    for doubt in ["get", "const get: usize", "get: Clone"] {
        check_doubt(
            &format!("fn get() {{}}\nfn f<A, /*{doubt}*/>() {{ get(); }}"),
            "in this File, get",
        );
    }
}

#[test]
fn what_binds_no_name_changes_nothing() {
    for body in [
        "v.get;",
        "let S { get: a } = v;",
        "S { get: 1 };",
        "let a: get = v;",
        "let a = b as get;",
        "let a: Vec<get> = v;",
        "'get: loop {}",
        "let a: fn(get: u8) = v;",
        "let a = get;",
        "fn a(get: u8) { let get = 1; use other::*; }",
        "fn a<get>() {}",
        "impl S { fn get() {} }",
        "trait S { fn get() {} }",
        "enum E { get }",
        "const A: u8 = { fn b() { let get = 1; } 1 };",
        "mod a { fn get() {} use other::*; }",
        "a::<get>;",
        "println!(\"{get}\");",
    ] {
        let file = format!("fn get() {{}}\nfn f() {{ {body} get(); }}");
        let inside = open(&RustOpener, "src/lib.rs", &file, "f");
        assert_eq!(
            answers(&inside).last().unwrap(),
            "get: in this File, get",
            "in\n{file}"
        );
    }
}

mod in_this_function {
    use super::*;

    const SURE: &str = "in this Function";

    #[test]
    fn a_closure_or_a_function_that_is_bound_once_is_known() {
        for body in [
            "let own = || 1; own();",
            "let mut own = || v.push(1); own();",
            "let own = move |a: u8| -> u8 { a }; own(1);",
            "let own = async || 1; own().await;",
            "fn own() {} own();",
            "own(); fn own() {}",
            "let own = || 1; { own(); }",
            "let own = || 1; v.a(|x| own());",
            "{ let own = || 1; own(); }",
            "let r#own = || 1; own();",
        ] {
            check_doubt(&format!("fn f() {{ /*let own = 1;*/ {body} }}"), SURE);
            check_doubt(
                &format!("fn own() {{}} fn f() {{ /*let own = 1;*/ {body} }}"),
                SURE,
            );
        }
    }

    #[test]
    fn what_can_be_something_else_is_not_known() {
        for (one, other) in [
            ("let own = || 1;", "let own = v;"),
            ("let own = || 1;", "let own: fn() -> u8 = || 1;"),
            ("let own = || 1;", "let own = wrap(|| 1);"),
            ("let own = || 1;", "let own = a;"),
            ("let own = || 1;", "#[cfg(unix)] let own = || 1;"),
            ("let own = || 1;", "#[cfg(unix)] /* c */ let own = || 1;"),
            ("let own = || 1;", "#[cfg(unix)] #[warn(a)] let own = || 1;"),
            ("let own = || 1;", "#[cfg_attr(a, cfg(b))] let own = || 1;"),
            ("let own = || 1;", "#[/**/cfg(unix)] let own = || 1;"),
            ("let own = || 1;", "#[// c\ncfg(unix)] let own = || 1;"),
            ("let own = || 1;", "#[r#cfg(unix)] let own = || 1;"),
            ("let own = || 1;", "let ref own = || 1;"),
            ("let own = || 1;", "let (own) = || 1;"),
            ("#[inline] fn own() {}", "#[cfg(unix)] fn own() {}"),
            ("fn own() {}", "#[cfg_attr(a, cfg(b))] fn own() {}"),
            ("fn own() {}", "fn own() { #![cfg(unix)] }"),
            ("fn own() {}", "fn own() { #![warn(a)] }"),
            ("fn own() {}", "#[/**/cfg(unix)] fn own() {}"),
            ("fn own() {}", "#[r#cfg(unix)] fn own() {}"),
            ("fn own() {}", "#[test] fn own() {}"),
            ("fn own() {}", "use a::own;"),
            ("fn own() {}", "const own: fn() = a;"),
        ] {
            let last = |body: String| {
                let inside = open(
                    &RustOpener,
                    "src/lib.rs",
                    &format!("fn own() {{}} fn f() {{ {body} own(); }}"),
                    "f",
                );
                answers(&inside).pop().unwrap()
            };
            assert_eq!(last(one.to_owned()), "own: in this Function", "{one}");
            assert_eq!(last(other.to_owned()), "own: not known", "{other}");
        }
    }

    /// Before its `let`, or outside its block, the name means something else.
    #[test]
    fn a_call_that_the_binding_does_not_reach_is_not_known() {
        for body in [
            "own(); let own = || 1;",
            "{ let own = || 1; } own();",
            "{ fn own() {} } own();",
            "if a { let own = || 1; } else { own(); }",
            "match a { b => { let own = || 1; } c => own() }",
            "own(); { fn own() {} }",
            "v.a(|x| { let own = || 1; }); own();",
            "let own = || own();",
            "let a = |x| { fn own() {} }; own();",
            "fn a() { fn own() {} } own();",
        ] {
            let inside = open(
                &RustOpener,
                "src/lib.rs",
                &format!("fn f() {{ {body} }}"),
                "f",
            );
            let own: Vec<_> = answers(&inside)
                .into_iter()
                .filter(|it| it.starts_with("own"))
                .collect();
            assert_eq!(own, ["own: not known"], "{body}");
        }
        // It reaches to the end of its block and no further.
        let body = "{ let own = || 1; own(); } own();";
        let inside = open(
            &RustOpener,
            "src/lib.rs",
            &format!("fn f() {{ {body} }}"),
            "f",
        );
        assert_eq!(
            answers(&inside),
            ["own: in this Function", "own: not known"]
        );
    }

    /// Only the bare name calls it.
    #[test]
    fn a_path_that_starts_with_it_is_not_known() {
        check("fn f() { fn own() {} own::a(); }", &["own::a: not known"]);
    }
}

mod around_the_function {
    use super::*;

    /// The answer for the call in `f`, which stands in `a`.
    fn check_around(file: &str, sure: &str, name: &str) {
        let (before, rest) = file.split_once("/*").unwrap();
        let (doubt, after) = rest.split_once("*/").unwrap();
        for (file, expected) in [
            (format!("{before}{after}"), sure),
            (format!("{before}{doubt}{after}"), "not known"),
        ] {
            let inside = open(&RustOpener, "src/lib.rs", &file, name);
            let said = answers(&inside).pop().unwrap();
            assert_eq!(said.split_once(": ").unwrap().1, expected, "in\n{file}");
        }
    }

    #[test]
    fn a_name_that_is_bound_around_it_is_not_known() {
        for around in [
            "fn a(/*get: G*/) { fn f() { get(); } }",
            "fn a/*<get>*/() { fn f() { get(); } }",
            "fn a() { /*let get = 1;*/ fn f() { get(); } }",
            "fn a() { fn f() { get(); } /*#[cfg(unix)] fn get() {}*/ }",
            "fn a() { fn f() { get(); } /*#[test] fn get() {}*/ }",
            "fn a() { fn f() { get(); } /*{ fn get() {} }*/ }",
            "fn a() { /*let get = || 1;*/ fn f() { get(); } }",
            "fn a() { /*fn get() {} let get = 1;*/ fn f() { get(); } }",
            "fn a() { /*{ let get = 1; } fn get() {}*/ fn f() { get(); } }",
            "fn a() { /*{ fn get() {} }*/ fn f() { get(); } }",
            "fn a() { /*fn get() {} { fn get() {} }*/ fn f() { get(); } }",
            "fn a() { /*use other::get;*/ fn f() { get(); } }",
            "fn a() { /*use other::*;*/ fn f() { get(); } }",
            "fn a() { /*const get: G = b;*/ fn f() { get(); } }",
            "fn a() { for (b/*, get*/) in v { fn f() { get(); } } }",
            "fn a() { v.a(|b/*, get*/| { fn f() { get(); } }); }",
            "fn a() { match v { S { b/*, get*/ } => { fn f() { get(); } } } }",
            "fn a() { if let S { b/*, get*/ } = v { fn f() { get(); } } }",
            "fn a() { /*let get = 1;*/ v.a(|b| { fn f() { get(); } }); }",
        ] {
            check_around(
                &format!("fn get() {{}}\n{around}"),
                "in this File, get",
                "a::f",
            );
        }
        check_around(
            "fn get() {}\nimpl/*<get>*/ S { fn f() { get(); } }",
            "in this File, get",
            "S::f",
        );
        check_around(
            "use b::T;\nimpl/*<T>*/ S { fn f() { T::new(); } }",
            "imported",
            "S::f",
        );
        check_around(
            "use b::T;\ntrait S/*<T>*/ { fn f() { T::new(); } }",
            "imported",
            "S::f",
        );
        check_around(
            "fn get() {}\nmod get2 {}\nimpl S { fn f(/*get: G*/) { get(); } }",
            "in this File, get",
            "S::f",
        );
    }

    /// An inner `fn` that a Function around has, by its name in the File (D-213, B).
    #[test]
    fn a_function_that_is_bound_once_around_it_is_in_this_file() {
        for (around, name, expected) in [
            ("fn a() { fn get() {} fn f() { get(); } }", "a::f", "a::get"),
            ("fn a() { fn f() { get(); } fn get() {} }", "a::f", "a::get"),
            ("fn a() { fn f() { f(); } }", "a::f", "a::f"),
            ("fn a() { a(); fn f() { a(); } }", "a::f", "a"),
            (
                "fn a() { { fn get() {} fn f() { get(); } } }",
                "a::f",
                "a::get",
            ),
            (
                "fn a() { fn get() {} { fn f() { get(); } } }",
                "a::f",
                "a::get",
            ),
            (
                "fn a() { fn get() {} impl S { fn f() { get(); } } }",
                "a::S::f",
                "a::get",
            ),
            (
                "fn a() { fn get() {} fn b() { fn f() { get(); } } }",
                "a::b::f",
                "a::get",
            ),
            (
                "fn a() { #[inline] fn get() {} fn f() { r#get(); } }",
                "a::f",
                "a::get",
            ),
            (
                "mod m { fn a() { fn get() {} fn f() { get(); } } }",
                "m::a::f",
                "m::a::get",
            ),
            (
                "#[cfg(test)] fn a() { #[cfg(test)] fn get() {} fn f() { get(); } }",
                "a::f",
                "a::get",
            ),
            (
                "impl S { fn a() { fn get() {} fn f() { get(); } } }",
                "S::a::f",
                "S::a::get",
            ),
        ] {
            for file in [
                around.to_owned(),
                format!("fn get() {{}}\nuse other::*;\n{around}"),
            ] {
                let inside = open(&RustOpener, "src/lib.rs", &file, name);
                let said = answers(&inside).pop().unwrap();
                assert_eq!(
                    said.split_once(": ").unwrap().1,
                    format!("in this File, {expected}"),
                    "in\n{file}"
                );
            }
        }
        // Only the bare name calls it.
        let file = "fn a() { fn get() {} fn f() { get::b(); } }";
        let inside = open(&RustOpener, "src/lib.rs", file, "a::f");
        assert_eq!(answers(&inside), ["get::b: not known"]);
        // What the Function binds itself goes before it, and not what one beside it binds.
        let file = "fn a() { fn get() {} fn b() { fn get() {} } fn f() { fn get() {} get(); } }";
        let inside = open(&RustOpener, "src/lib.rs", file, "a::f");
        assert_eq!(answers(&inside), ["get: in this Function"]);
        let file = "fn a() { fn get() {} fn b() { fn get() {} } fn f() { get(); } }";
        let inside = open(&RustOpener, "src/lib.rs", file, "a::f");
        assert_eq!(answers(&inside), ["get: in this File, a::get"]);
    }

    #[test]
    fn a_method_beside_it_and_a_name_in_a_function_beside_it_change_nothing() {
        for around in [
            "impl S { fn get() {} fn f() { get(); } }",
            "impl S { const get: u8 = 1; fn f() { get(); } }",
            "impl S { fn a(get: u8) { let get = 1; } fn f() { get(); } }",
            "impl S { type get = u8; fn f() { get(); } }",
            "trait S { fn get() {} fn f() { get(); } }",
        ] {
            let file = format!("fn get() {{}}\n{around}");
            let inside = open(&RustOpener, "src/lib.rs", &file, "S::f");
            assert_eq!(answers(&inside), ["get: in this File, get"], "in\n{file}");
        }
    }
}

mod imported {
    use super::*;

    #[test]
    fn a_name_that_a_use_brings_in_is_imported() {
        for brings in [
            "use other::get;",
            "pub(crate) use other::get;",
            "use get;",
            "use other::{a, get};",
            "use other::{a::{b, get}, c};",
            "use other::b as get;",
            "use other::{b as get};",
            "use other::get::{self, a};",
            "use {a, other::get};",
            "use r#other::r#get;",
            "#[cfg(unix)] use other::get;\n#[cfg(windows)] use another::get;",
        ] {
            check(
                &format!("{brings}\nfn f() {{ get(); get::a(); get::a::b(); }}"),
                &["get: imported", "get::a: imported", "get::a::b: imported"],
            );
        }
        check(
            "use other::S;\nfn f() { S::<T>::new();  S::new::<T>(); }",
            &["S::new: imported", "S::new: imported"],
        );
        check(
            "fn f() { crate::a(); crate::a::b(); }",
            &["crate::a: imported", "crate::a::b: imported"],
        );
    }

    #[test]
    fn a_path_through_a_type_with_types_starts_where_it_starts() {
        let file = "use other::a;\nfn f() { a::B::<T>::new(); a::B::<T>::C::new(1); }";
        let inside = open(&RustOpener, "src/lib.rs", file, "f");
        let said = inside
            .in_order()
            .map(|it| called::said(it.called.as_ref().unwrap()));
        assert_eq!(said.collect::<Vec<_>>(), ["imported", "imported"]);
    }

    #[test]
    fn what_a_use_does_not_name_is_not_known() {
        for brings in [
            "use get::a;",
            "use other::get as b;",
            "use other::get as _;",
            "use other::{get::a};",
            "use get::{a};",
            "mod a { use other::get; }",
            "fn a() { use other::get; }",
            "",
        ] {
            check(
                &format!("{brings}\nfn f() {{ get(); get::b(); }}"),
                &["get: not known", "get::b: not known"],
            );
        }
    }

    #[test]
    fn a_path_that_starts_with_something_else_is_not_known() {
        for body in [
            "self::get();",
            "super::get();",
            "Self::get();",
            "::get::a();",
            "self.get();",
            "self::put::a();",
            "Vec::<put>::new();",
            "<put as T>::get();",
            "(put)();",
            "v.put();",
        ] {
            let file = format!("use other::put;\nfn get() {{}}\nfn f() {{ {body} }}");
            let inside = open(&RustOpener, "src/lib.rs", &file, "f");
            let said = answers(&inside).pop().unwrap();
            assert!(said.ends_with(": not known"), "{said} in\n{file}");
        }
    }

    /// Rust has one set of names for values and one for modules and Types (D-198).
    #[test]
    fn a_path_that_can_lead_to_a_module_or_a_type_beside_the_import_is_not_known() {
        for doubt in [
            "mod a { pub fn b() {} }",
            "enum a {}",
            "struct a { b: u8 }",
            "type a = u8;",
        ] {
            check_doubt(
                &format!("use other::a;\n/*{doubt}*/\nfn f() {{ a::b(); }}"),
                "imported",
            );
        }
        check_doubt(
            "use other::T;\nfn f/*<T: New>*/() { T::new(); }",
            "imported",
        );
        check(
            "mod a { pub fn b() {} }\nfn f() { a::b(); }",
            &["a::b: not known"],
        );
    }

    /// `crate` is always the same, whatever else is bound.
    #[test]
    fn a_path_through_the_package_is_imported_whatever_a_glob_brings() {
        check(
            "fn f() { use other::*; crate::a(); }",
            &["crate::a: imported"],
        );
    }
}

#[test]
fn a_name_that_can_be_written_in_two_ways_is_not_known() {
    check("fn gét() {}\nfn f() { gét(); }", &["gét: not known"]);
    check("use other::gét;\nfn f() { gét(); }", &["gét: not known"]);
    check(
        "fn gét() {}\nfn get() {}\nfn f() { get(); }",
        &["get: in this File, get"],
    );
}

/// It can be a `mod` of the same name (D-198, 5).
#[test]
fn a_path_that_starts_with_a_function_of_the_file_is_not_known() {
    check("fn a() {}\nfn f() { a::b(); }", &["a::b: not known"]);
}

#[test]
fn with_an_error_in_the_file_only_what_is_in_the_function_is_known() {
    let body = "let own = || 1; own(); get(); put(); crate::a();";
    let file = format!("use other::put;\nfn get() {{}}\nfn f() {{ {body} }}\n");
    check(
        &file,
        &[
            "own: in this Function",
            "get: in this File, get",
            "put: imported",
            "crate::a: imported",
        ],
    );
    let broken = format!("{file}fn a( {{ }}\n");
    check(
        &broken,
        &[
            "own: in this Function",
            "get: not known",
            "put: not known",
            "crate::a: not known",
        ],
    );
}

/// The known limit (D-198): both calls lead to what the macro binds.
#[test]
fn what_a_macro_binds_is_not_seen() {
    let made = "macro_rules! make { () => { fn get() {} } }";
    check(
        &format!("{made}\nfn get() {{}}\nfn f() {{ make!(); get(); }}"),
        &["make!", "get: in this File, get"],
    );
    let bound = "macro_rules! bind { ($n:ident) => { let $n = || 1; } }";
    check(
        &format!("{bound}\nfn get() {{}}\nfn f() {{ bind!(get); get(); }}"),
        &["bind!", "get: in this File, get"],
    );
}

mod at_random {
    use super::generated::{Item, NAMES, Stmt, any_body, any_items, found, write};
    use proptest::prelude::*;

    use super::*;

    fn written(stmt: &Stmt, name: &str) -> (String, &'static str) {
        match stmt {
            Stmt::Call(_) => (format!("{name}();"), ""),
            Stmt::Value(_) => (format!("let ({name}, _) = v;"), ""),
            Stmt::Closure(_) => (format!("let {name} = |x| 1;"), ""),
            Stmt::Function(..) => (format!("fn {name}() {{"), "}"),
            Stmt::Block(_) => ("{".to_owned(), "}"),
            Stmt::Loop(..) => (format!("for {name} in v {{"), "}"),
            Stmt::Pattern(..) => (format!("match v {{ Some({name}) => {{"), "} }"),
            Stmt::Callback(..) => (format!("v.go(|{name}| {{"), "});"),
        }
    }

    fn item(item: &Item) -> String {
        match *item {
            Item::Function(name) => format!("fn {}() {{}}\n", NAMES[name]),
            Item::Import(name) => format!("use other::{{b, x as {}}};\n", NAMES[name]),
            Item::Other(name) => format!("static {}: G = g;\n", NAMES[name]),
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, cases: 1_000, ..ProptestConfig::default() })]

        #[test]
        fn each_call_says_what_its_names_are_bound_to(body in any_body(), items in any_items()) {
            let (function, expected) = write(("fn f() {", "}"), &body, &items, false, written);
            let items: String = items.iter().map(item).collect();
            let file = format!("{function}\n{items}");
            prop_assert_eq!(found(&open(&RustOpener, "src/lib.rs", &file, "f")), expected, "in\n{}", file);
        }
    }
}

mod limits {
    use std::time::{Duration, Instant};

    use core_rules::inside::NotOpened;

    use super::*;

    const LIMIT: Duration = Duration::from_secs(60);

    fn opened(file: &str) -> Result<Vec<String>, NotOpened> {
        let start = Instant::now();
        let inside = called::try_open(&RustOpener, "src/lib.rs", file, "f");
        assert!(start.elapsed() < LIMIT, "{:?}", start.elapsed());
        inside.map(|inside| answers(&inside))
    }

    fn many(so_many: u32, one: impl Fn(u32) -> String) -> String {
        (0..so_many).map(one).collect()
    }

    #[test]
    fn given_50000_names_and_50000_calls_when_opened_then_an_answer_comes_back() {
        let names = many(50_000, |at| format!("let n{at} = 1;"));
        let calls = |so_many| many(so_many, |at| format!("n{at}();"));
        let refused = opened(&format!("fn f() {{ {names} {} }}", calls(50_000)));
        assert_eq!(refused, Err(NotOpened::TooManySteps));
        let known = opened(&format!("fn f() {{ {names} {} }}", calls(2_000))).unwrap();
        assert_eq!(known.len(), 2_000);
        assert_eq!(known[1_999], "n1999: not known");
    }

    #[test]
    fn given_calls_in_50000_modules_in_it_when_opened_then_an_answer_comes_back() {
        let modules = many(50_000, |at| format!("mod m{at} {{ const A: G = get(); }}"));
        let file = format!("fn get() {{}} fn f() {{ get(); {modules} get(); }}");
        let known = opened(&file).unwrap();
        assert_eq!(known, ["get: in this File, get", "get: in this File, get"]);
    }

    #[test]
    fn given_50000_functions_in_the_file_when_opened_then_an_answer_comes_back() {
        let calls = many(2_000, |at| format!("n{at}();"));
        let each = many(50_000, |at| format!("fn n{at}() {{}}\n"));
        let known = opened(&format!("fn f() {{ {calls} }}\n{each}")).unwrap();
        assert_eq!(known[1_999], "n1999: in this File, n1999");
        let same = many(50_000, |_| "fn n1() {}\n".to_owned());
        assert_eq!(
            opened(&format!("fn f() {{ n1(); }}\n{same}")).unwrap(),
            ["n1: not known"]
        );
        let used = many(50_000, |at| format!("n{at},"));
        let known = opened(&format!("fn f() {{ {calls} }}\nuse a::{{{used}}};")).unwrap();
        assert_eq!(known[1_999], "n1999: imported");
    }

    /// Nothing here calls itself, so no depth ends the program.
    #[test]
    fn given_what_binds_names_very_deep_when_opened_then_an_answer_comes_back() {
        let nest = |open: &str, middle: &str, close: &str| {
            format!("{}{middle}{}", open.repeat(10_000), close.repeat(10_000))
        };
        for (file, expected) in [
            (
                format!("use {}; fn f() {{ get(); }}", nest("a::{", "get", "}")),
                "imported",
            ),
            (
                format!(
                    "fn get() {{}} fn f() {{ {} get(); }}",
                    nest("{", "let get = 1;", "}")
                ),
                "not known",
            ),
            (
                format!(
                    "fn get() {{}} fn f() {{ let {} = v; get(); }}",
                    nest("(", "get,", ",)")
                ),
                "not known",
            ),
        ] {
            let said = opened(&file).map(|it| it.last().unwrap().clone());
            // The parser may give a File up that is so deep, but nothing else.
            if said != Err(NotOpened::NotUnderstood) {
                assert_eq!(said.unwrap(), format!("get: {expected}"));
            }
        }
    }

    /// The Indexer gives no name of more than 1,000 bytes.
    #[test]
    fn a_function_that_has_no_name_for_its_length_is_not_known() {
        let (short, long) = ("a".repeat(1_000), "a".repeat(1_001));
        let file = |name: &str| format!("fn {name}() {{}}\nfn f() {{ {name}(); }}");
        assert!(opened(&file(&short)).unwrap()[0].ends_with(&format!("in this File, {short}")));
        assert!(opened(&file(&long)).unwrap()[0].ends_with(": not known"));
    }
}

/// All of this program's own code: nobody wrote it for these tests.
#[test]
fn each_name_that_is_said_for_the_code_of_the_indexer_is_one_that_the_file_has() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/inside");
    let mut said = [0; 4];
    for entry in std::fs::read_dir(folder).unwrap() {
        let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let path = RepoPath::new("src/lib.rs").unwrap();
        let indexed = RustIndexer.parse(&path, source.as_bytes()).unwrap();
        let names: BTreeSet<_> = indexed
            .functions()
            .iter()
            .map(|it| it.name.clone())
            .collect();
        for name in &names {
            let Ok(inside) = called::try_open(&RustOpener, "src/lib.rs", &source, name.as_str())
            else {
                continue;
            };
            for step in inside.in_order() {
                let has_calls = step.symbol == Symbol::Cube && !step.calls.is_empty();
                assert_eq!(step.called.is_some(), has_calls);
                match &step.called {
                    Some(Called::InFile(name)) => {
                        assert!(names.contains(name), "{name}");
                        said[0] += 1;
                    }
                    Some(Called::Imported) => said[1] += 1,
                    Some(Called::InFunction) => said[2] += 1,
                    Some(Called::NotKnown) => said[3] += 1,
                    None => {}
                }
            }
        }
    }
    assert!(said.iter().all(|&so_many| so_many > 5), "{said:?}");
}
