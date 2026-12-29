//! The steps inside Rust Functions.
//!
//! An inside is written as one line for each step: its symbol, its name, what it is bound to
//! behind a `=`, a `?` if it may leave, and its calls in brackets. What lies in it is one deeper,
//! and so are its ways, each with its answer in square brackets. The last line has the calls that
//! were left out.
#![cfg(test)]

use core_rules::inside::{
    CodeText, Each, InnerStep, Inside, Leaves, NotOpened, Opener, Source, Symbol,
};
use core_rules::model::{Indexer, QualifiedName, RepoPath};
use index::functions::rust::RustIndexer;
use index::inside::rust::RustOpener;
use proptest::prelude::*;
use proptest::test_runner::TestRunner;

fn open(source: impl AsRef<[u8]>, name: &str) -> Result<Inside, NotOpened> {
    let path = RepoPath::new("src/lib.rs").unwrap();
    let name = QualifiedName::new(name).unwrap();
    RustOpener.open(&path, source.as_ref(), &name).unwrap()
}

/// The inside of a Function with this body.
fn inside(body: &str) -> Inside {
    open(format!("fn f() {{\n{body}\n}}"), "f").unwrap()
}

fn symbol(step: &InnerStep) -> &'static str {
    match step.symbol {
        Symbol::Diamond => "diamond",
        Symbol::Funnel => "funnel",
        Symbol::Hexagon(Each::ListCall) => "hexagon",
        Symbol::Hexagon(Each::Loop) => "loop",
        Symbol::Wedge => "wedge",
        Symbol::Cube => "cube",
    }
}

/// What a way or a `?` leaves, as it is written here. The call of the Function has no word.
fn left(leaves: Leaves) -> &'static str {
    match leaves {
        Leaves::Call => "",
        Leaves::Callback => " callback",
        Leaves::Round => " round",
        Leaves::Loop => " loop",
        Leaves::Switch => " switch",
        Leaves::Block => " block",
        Leaves::Catch => " catch",
    }
}

fn joined<'a>(names: impl IntoIterator<Item = &'a CodeText>) -> String {
    let names: Vec<_> = names.into_iter().map(CodeText::as_str).collect();
    names.join(", ")
}

fn write(steps: &[InnerStep], indent: usize, lines: &mut Vec<String>) {
    for step in steps {
        let mut line = format!("{}{} {}", "  ".repeat(indent), symbol(step), step.name);
        if let Some(name) = &step.bound_to {
            line += &format!(" = {name}");
        }
        if let Some(leaves) = step.may_leave {
            line += &format!(" ?{}", left(leaves));
        }
        if !step.calls.is_empty() {
            line += &format!(" ({})", joined(step.calls.iter().map(|call| &call.name)));
        }
        lines.push(line);
        write(&step.inside, indent + 1, lines);
        for way in &step.ways {
            let indent = "  ".repeat(indent + 1);
            let leaves = way.leaves.map(|it| format!(" leaves{}", left(it)));
            let leaves = leaves.unwrap_or_default();
            lines.push(format!("{indent}[{}]{leaves}", way.answer));
            write(&way.steps, indent.len() / 2 + 1, lines);
        }
    }
}

fn written(inside: &Inside) -> Vec<String> {
    let mut lines = vec![];
    write(inside.steps(), 0, &mut lines);
    if !inside.left_out().is_empty() {
        let left_out = joined(inside.left_out().iter().map(|call| &call.name));
        lines.push(format!("left out: {left_out}"));
    }
    lines
}

#[track_caller]
fn check(body: &str, expected: &[&str]) {
    assert_eq!(written(&inside(body)), expected, "{body}");
}

/// What the first way of the decision `w` leaves in this body.
#[track_caller]
fn check_w(body: &str, leaves: Option<Leaves>) {
    let opened = inside(body);
    let decision = opened.in_order().find(|step| step.name.as_str() == "w");
    assert_eq!(decision.unwrap().ways[0].leaves, leaves, "{body}");
}

/// Each step with its lines and its own text.
fn texts(inside: &Inside) -> Vec<String> {
    let text = |step: &InnerStep| {
        let (first, last) = (step.lines.first().get(), step.lines.last().get());
        format!("{first}-{last} {}", step.text)
    };
    inside.in_order().map(text).collect()
}

/// The own texts of a body on line 2.
#[track_caller]
fn check_texts(body: &str, expected: &[&str]) {
    let expected: Vec<_> = expected.iter().map(|text| format!("2-2 {text}")).collect();
    assert_eq!(texts(&inside(body)), expected, "{body}");
}

mod chains {
    use super::*;

    #[test]
    fn a_free_call_is_a_cube_by_its_path_without_type_arguments() {
        check("load(a);", &["cube load (load)"]);
        check("let x = now();", &["cube now = x (now)"]);
        check("a::b::c(1)", &["cube a::b::c (a::b::c)"]);
        check(
            "let m = HashMap::new();",
            &["cube HashMap::new = m (HashMap::new)"],
        );
        check("Vec::<u8>::with(1);", &["cube Vec::with (Vec::with)"]);
        check(
            "Vec::<\n  u8,\n>::with(1);",
            &["cube Vec::with (Vec::with)"],
        );
        check("parse::<Map<u8, B>>(x);", &["cube parse (parse)"]);
        check(
            "<Vec<u8> as From<X>>::from(x);",
            &["cube <Vec as From>::from (<Vec as From>::from)"],
        );
        check(
            "<&'a dyn T>::go(x);",
            &["cube <&'a dyn T>::go (<&'a dyn T>::go)"],
        );
    }

    #[test]
    fn a_run_of_calls_is_one_cube_that_is_called_by_those_that_work() {
        check(
            "let e = now.get().checked_add(L).ok_or(E::T).and_then(U::try_from)?;",
            &["cube checked_add · and_then = e ? (get, checked_add, ok_or, and_then)"],
        );
        check(
            "load(a).b.go(1)[2].len();",
            &["cube load · go (load, go, len)"],
        );
        check("(&*load(a)).go(1) as u64;", &["cube load · go (load, go)"]);
        check("(!f(a)).then(g);", &["cube f · then (f, then)"]);
    }

    #[test]
    fn a_chain_that_only_reads_or_wraps_is_left_out_and_listed() {
        check(
            "let r = spec.required_scope();",
            &["left out: required_scope"],
        );
        check("let a = spec.name().motif();", &["left out: name, motif"]);
        check(
            "let a = x.y.clone()[0].len() as u8;",
            &["left out: clone, len"],
        );
        check("Some(x.id())", &["left out: Some, id"]);
        check(
            "let v = E::Variant(Err(a), Self(b));",
            &["left out: E::Variant, Err, Self"],
        );
        check("let v = x.len()?;", &["left out: len"]);
        check("Ok(x);", &["left out: Ok"]);
    }

    #[test]
    fn what_a_wrapper_is_given_is_not_left_out_with_it() {
        check(
            "Err(missing(spec))",
            &["cube missing (missing)", "left out: Err"],
        );
        check("let s = Some(f(1));", &["cube f (f)", "left out: Some"]);
    }

    #[test]
    fn each_wrapper_is_left_out_and_a_name_beside_it_is_not() {
        for wrapper in [
            "Box::new",
            "Rc::new",
            "Arc::new",
            "Vec::from",
            "String::from",
            "Some::<T>",
        ] {
            let name = wrapper.trim_end_matches("::<T>");
            check(
                &format!("let b = {wrapper}(x);"),
                &[&format!("left out: {name}")],
            );
        }
        for call in ["Cell::new", "Vec::of", "Arc::clone", "some"] {
            check(
                &format!("let b = {call}(x);"),
                &[&format!("cube {call} = b ({call})")],
            );
        }
        for wrapper in [
            "expect(E)",
            "unwrap_or(E)",
            "unwrap_or_else(E)",
            "unwrap_or_default()",
            "ok_or(E)",
            "ok_or_else(E)",
            "map_err(E)",
            "zip(E)",
            "enumerate()",
            "chain(E)",
        ] {
            let name = wrapper.split('(').next().unwrap();
            check(
                &format!("let b = a.{wrapper};"),
                &[&format!("left out: {name}")],
            );
        }
    }

    #[test]
    fn a_wrapper_with_a_step_in_its_closure_works() {
        check(
            "let a = x.map_err(|e| wrap(e))?;",
            &["cube map_err = a ? (map_err)", "  cube wrap (wrap)"],
        );
        check(
            "let a = x.map_err(|e| e.clone())?;",
            &["left out: map_err, clone"],
        );
        check(
            "let a = Some(|| f());",
            &["cube Some = a (Some)", "  cube f (f)"],
        );
        check(
            "let a = x.ok_or_else(|| make(1));",
            &["cube ok_or_else = a (ok_or_else)", "  cube make (make)"],
        );
    }

    #[test]
    fn ok_or_before_a_question_mark_is_a_diamond_with_the_way_none() {
        let none = "  [none] leaves";
        check(
            "let a = x.ok_or(E)?;",
            &["diamond x.ok_or(E) = a ? (ok_or)", none],
        );
        check(
            "let a = &x.get().ok_or(E)?.id;",
            &["diamond x.get().ok_or(E) = a ? (get, ok_or)", none],
        );
        check(
            "let a = x.ok_or_else(|| make(1))?;",
            &[
                "diamond x.ok_or_else(|| make(1)) = a ? (ok_or_else)",
                none,
                "    cube make (make)",
            ],
        );
        check(
            "let a = Some(x).ok_or(E)?;",
            &["diamond Some(x).ok_or(E) = a ? (Some, ok_or)", none],
        );
        check(
            "let a = x.ok_or(f(1))?;",
            &["cube f (f)", "diamond x.ok_or(f(1)) = a ? (ok_or)", none],
        );
        // It says what a call further on does, or what `load` gave.
        check("let a = x.ok_or(E)?.id();", &["left out: ok_or, id"]);
        check(
            "let a = load(1).ok_or(E)?;",
            &["cube load = a ? (load, ok_or)"],
        );
        check(
            "let a = load(1).ok_or_else(|| make(1))?;",
            &["cube load = a ? (load, ok_or_else)", "  cube make (make)"],
        );
        check("let a = x.unwrap_or(E)?;", &["left out: unwrap_or"]);
    }

    #[test]
    fn what_reads_only_is_a_cube_if_it_is_a_statement_or_awaited_or_on_self() {
        check("v.clear();", &["cube clear (clear)"]);
        check("v.a().b();", &["cube b (a, b)"]);
        check("(v.clear());", &["cube clear (clear)"]);
        check("x.expect(E);", &["cube expect (expect)"]);
        check("v.clear()", &["left out: clear"]);
        check("Some(v);", &["left out: Some"]);
        check("let a = v.lock().await;", &["cube lock = a (lock)"]);
        check(
            "let a = v.lock().await.len();",
            &["cube len = a (lock, len)"],
        );
        check("let a = Some(v).await;", &["left out: Some"]);
        check("let a = self.route();", &["cube route = a (route)"]);
        check("g(self.route())", &["cube route (route)", "cube g (g)"]);
        check("let a = self.x.route();", &["left out: route"]);
        check("let a = (*self).clone();", &["left out: clone"]);
        // The first call counts, not the last.
        check(
            "let a = self.route().len();",
            &["cube len = a (route, len)"],
        );
        check("let a = Some(v).get().await;", &["left out: Some, get"]);
        // Without a `;` of its own, nothing says whether its value is used.
        check("{ v.clear() }\ng();", &["cube g (g)", "left out: clear"]);
    }

    #[test]
    fn what_has_no_call_is_no_step() {
        for body in [
            "let a = b;",
            "let a = &b.c[1];",
            "fut.await?;",
            "return x;",
            "S { a, b: 1 }",
            "x?",
            "",
        ] {
            check(body, &[]);
        }
    }

    #[test]
    fn a_name_is_not_bound_to_a_step_that_did_not_give_its_value() {
        for value in [
            "\"s\"",
            "a",
            "a.b",
            "S { a }",
            "<[u8; 1]>::B",
            "a.len()",
            "{ f(1); }",
            "{ f(1); let b = 2; }",
            "{ let b = f(1); }",
            "return f(1)",
            "{ b = f(1) }",
            "{ b = c }",
            "|y| y",
            "{}",
            "(f(1), 2)",
        ] {
            let opened = inside(&format!("f(1); let x = {value};"));
            let mut names = opened.in_order().filter_map(|step| step.bound_to.as_ref());
            assert!(names.all(|name| name.as_str() == "b"), "{value}");
        }
    }

    #[test]
    fn braces_change_nothing() {
        for start in ["", "unsafe ", "async ", "async move ", "const ", "'a: "] {
            check(
                &format!("let a = {start}{{ f(1); g(2) }};"),
                &["cube f (f)", "cube g = a (g)"],
            );
        }
        check("{ v.clear() };", &["left out: clear"]);
        check("async { v.clear(); }.await;", &["cube clear (clear)"]);
        check("{ let a = f(1); a };", &["cube f = a (f)"]);
        check("let b = { f(1); };", &["cube f (f)"]);
    }

    #[test]
    fn what_the_grammar_takes_for_a_call_and_is_none_keeps_the_calls_in_it() {
        check("return a..(b(1));", &["cube b (b)"]);
        check("a = b..(c(1));", &["cube a =", "cube c (c)"]);
        check(
            "loop { break (f(1), g(1)); }",
            &["loop loop", "  cube f (f)", "  cube g (g)"],
        );
        check(
            "loop { break (f(1)).h(); }",
            &["loop loop", "  cube f (f)", "  cube h (h)"],
        );
    }

    #[test]
    fn what_a_call_is_given_comes_before_it() {
        check(
            "a(b(c(1)), d(2));",
            &["cube c (c)", "cube b (b)", "cube d (d)", "cube a (a)"],
        );
        check(
            "a(1).b(c(1)).d(e(1));",
            &["cube c (c)", "cube e (e)", "cube a · b · d (a, b, d)"],
        );
        check("x[g(1)].h(2);", &["cube g (g)", "cube h (h)"]);
        check(
            "f(&g(1), S { a: [h(1)], ..i(1) }, (j(1),));",
            &[
                "cube g (g)",
                "cube h (h)",
                "cube i (i)",
                "cube j (j)",
                "cube f (f)",
            ],
        );
        check("x[f(1)][g(2)];", &["cube f (f)", "cube g (g)"]);
        check(
            "let a = [f(1), h(1)][g(1)];",
            &["cube f (f)", "cube h (h)", "cube g (g)"],
        );
        check(
            "let a = { f(1) }[g(1)][h(1)];",
            &["cube f = a (f)", "cube g (g)", "cube h (h)"],
        );
        check(
            "f((|x| g(x)).boxed());",
            &[
                "cube closure",
                "  cube g (g)",
                "cube f (f)",
                "left out: boxed",
            ],
        );
    }

    #[test]
    fn a_call_of_something_that_is_no_name_works_and_goes_by_what_is_called() {
        check("(self.f)(x);", &["cube (self.f) ((self.f))"]);
        check("kinds[k]();", &["cube kinds[k] (kinds[k])"]);
        check("f()(1);", &["cube f · () (f, ())"]);
        check("(g(1).h)(2);", &["cube g · () (g, ())"]);
        check("(|x| x)(2);", &["cube () (())"]);
        check(
            "(|x| h(x))(2);",
            &["cube closure", "  cube h (h)", "cube () (())"],
        );
    }
}

mod many_things {
    use super::*;

    const FILTER: [&str; 8] = [
        "filter",
        "filter_map",
        "skip",
        "skip_while",
        "take",
        "take_while",
        "step_by",
        "partition",
    ];
    const EACH: [&str; 4] = ["map", "flat_map", "for_each", "try_for_each"];
    const REDUCE: [&str; 18] = [
        "fold",
        "try_fold",
        "reduce",
        "sum",
        "product",
        "count",
        "min",
        "max",
        "min_by",
        "max_by",
        "min_by_key",
        "max_by_key",
        "all",
        "any",
        "find",
        "find_map",
        "position",
        "last",
    ];
    /// Of those above, the ones that say by themselves that there are many things.
    const SAYS_SO: [&str; 15] = [
        "partition",
        "for_each",
        "try_for_each",
        "fold",
        "try_fold",
        "sum",
        "product",
        "count",
        "min_by",
        "max_by",
        "min_by_key",
        "max_by_key",
        "all",
        "any",
        "position",
    ];

    #[test]
    fn each_name_has_its_symbol_in_a_chain_over_many_things() {
        let rows = [
            ("funnel", &FILTER[..]),
            ("hexagon", &EACH),
            ("wedge", &REDUCE),
        ];
        for (symbol, names) in rows {
            for name in names {
                let expected = format!("{symbol} {name} = a (iter, {name})");
                check(&format!("let a = xs.iter().{name}(f);"), &[&expected]);
            }
        }
        for name in ["retain", "dedup", "dedup_by", "dedup_by_key"] {
            check(
                &format!("xs.{name}(f);"),
                &[&format!("funnel {name} ({name})")],
            );
        }
    }

    #[test]
    fn the_same_names_on_one_thing_are_a_cube_unless_they_say_so_themselves() {
        let rows = [
            ("funnel", &FILTER[..]),
            ("hexagon", &EACH),
            ("wedge", &REDUCE),
        ];
        for (symbol, names) in rows {
            for name in names {
                let symbol = if SAYS_SO.contains(name) {
                    symbol
                } else {
                    "cube"
                };
                check(
                    &format!("let a = x.{name}(f);"),
                    &[&format!("{symbol} {name} = a ({name})")],
                );
            }
        }
        check(
            "let a = x.map(f).filter(g).and_then(h);",
            &["cube map · filter · and_then = a (map, filter, and_then)"],
        );
        check("let a = x.take();", &["left out: take"]);
    }

    #[test]
    fn each_of_these_calls_makes_a_chain_one_over_many_things() {
        for source in [
            "iter",
            "iter_mut",
            "into_iter",
            "keys",
            "values",
            "values_mut",
            "into_keys",
            "into_values",
            "chars",
            "char_indices",
            "bytes",
            "lines",
            "drain",
            "windows",
            "chunks",
            "chunks_exact",
            "split",
            "split_whitespace",
            "splitn",
            "rsplit",
            "split_terminator",
            "zip",
            "enumerate",
            "rev",
            "chain",
            "cloned",
            "copied",
            "peekable",
            "flatten",
            "collect",
            "unzip",
        ] {
            check(
                &format!("let a = xs.{source}().map(f);"),
                &[&format!("hexagon map = a ({source}, map)")],
            );
            check(
                &format!("let a = xs.map(f).{source}();"),
                &[&format!("hexagon map = a (map, {source})")],
            );
        }
        check(
            "let a = xs.as_ref().map(f);",
            &["cube map = a (as_ref, map)"],
        );
    }

    #[test]
    fn a_range_and_a_path_through_iter_start_a_chain_over_many_things() {
        check("let a = (0..n).map(f);", &["hexagon map = a (map)"]);
        check("let a = (0..).map(f);", &["hexagon map = a (map)"]);
        check(
            "let a = std::iter::zip(a, b).map(f);",
            &[
                "cube std::iter::zip (std::iter::zip)",
                "hexagon map = a (map)",
            ],
        );
        check(
            "let a = std::iter::once(x).collect();",
            &["cube std::iter::once = a (std::iter::once, collect)"],
        );
        check(
            "let a = iter(x).map(f);",
            &["cube iter · map = a (iter, map)"],
        );
        check(
            "let a = (a.b)(x).map(f);",
            &["cube (a.b) · map = a ((a.b), map)"],
        );
    }

    #[test]
    fn a_free_call_with_a_name_from_the_lists_is_a_cube() {
        check(
            "let a = count(x).map(f);",
            &["cube count · map = a (count, map)"],
        );
        check(
            "std::mem::take(x);",
            &["cube std::mem::take (std::mem::take)"],
        );
    }

    #[test]
    fn a_chain_is_cut_at_each_list_call() {
        check(
            "load(a).iter().filter(f).map(g).collect();",
            &[
                "cube load (load, iter)",
                "funnel filter (filter)",
                "hexagon map (map, collect)",
            ],
        );
        check(
            "xs.iter().map(f).rev().skip(1).go(2).len();",
            &[
                "hexagon map (iter, map)",
                "funnel skip (rev, skip)",
                "cube go (go, len)",
            ],
        );
        check(
            "xs.iter().max().ok_or(E)?;",
            &["wedge max ? (iter, max, ok_or)"],
        );
        check(
            "xs.iter().map(f).chain(ys).any(g);",
            &["hexagon map (iter, map)", "wedge any (chain, any)"],
        );
    }

    #[test]
    fn a_name_is_bound_to_the_last_step_of_the_chain() {
        check(
            "let a = xs.iter().map(f).go(1);",
            &["hexagon map (iter, map)", "cube go = a (go)"],
        );
        check(
            "let a = f(1).iter().max().copied();",
            &["cube f (f, iter)", "wedge max = a (max, copied)"],
        );
    }

    #[test]
    fn what_a_call_in_a_cut_chain_is_given_comes_before_its_step() {
        check(
            "a(b(1)).iter().skip(c(1)).unwrap_or(d(1));",
            &[
                "cube b (b)",
                "cube a (a, iter)",
                "cube c (c)",
                "cube d (d)",
                "funnel skip (skip, unwrap_or)",
            ],
        );
        check(
            "xs.iter().skip(c(1)).go(d(1));",
            &[
                "cube c (c)",
                "funnel skip (iter, skip)",
                "cube d (d)",
                "cube go (go)",
            ],
        );
    }
}

mod closures {
    use super::*;

    #[test]
    fn the_steps_of_a_closure_lie_in_the_step_of_the_call_it_is_given_to() {
        check(
            "xs.iter().filter(|x| f(x)).map(|x| { g(x); h(x) });",
            &[
                "funnel filter (iter, filter)",
                "  cube f (f)",
                "hexagon map (map)",
                "  cube g (g)",
                "  cube h (h)",
            ],
        );
        check(
            "x.map(|x| f(x)).and_then(|x| g(x));",
            &[
                "cube map · and_then (map, and_then)",
                "  cube f (f)",
                "  cube g (g)",
            ],
        );
        check(
            "f(S { a: (|x| g(x), 1) });",
            &["cube f (f)", "  cube g (g)"],
        );
        check("f({ |x| g(x) });", &["cube f (f)", "  cube g (g)"]);
        check(
            "xs.iter().max().unwrap_or_else(|| f());",
            &[
                "wedge max (iter, max)",
                "cube unwrap_or_else (unwrap_or_else)",
                "  cube f (f)",
            ],
        );
        check(
            "load(1).iter().max().ok_or_else(|| f())?;",
            &[
                "cube load (load, iter)",
                "wedge max ? (max, ok_or_else)",
                "  cube f (f)",
            ],
        );
        check(
            "xs.iter().map_err(|e| f(e)).map(g);",
            &[
                "cube map_err (iter, map_err)",
                "  cube f (f)",
                "hexagon map (map)",
            ],
        );
    }

    #[test]
    fn a_closure_that_is_given_to_nothing_is_a_cube_if_it_has_steps() {
        check("let g = |x| f(x);", &["cube closure = g", "  cube f (f)"]);
        check("let g = |x| x.len();", &["left out: len"]);
        check(
            "f(|x| move |y| g(y));",
            &["cube f (f)", "  cube closure", "    cube g (g)"],
        );
        check(
            "f({ let h = |x| g(x); h });",
            &["cube closure = h", "  cube g (g)", "cube f (f)"],
        );
        check(
            "let s = S { a: |x| g(x) };",
            &["cube closure", "  cube g (g)"],
        );
        check(
            "let a = (|x| g(x))[h(1)];",
            &["cube h (h)", "cube closure = a", "  cube g (g)"],
        );
        for on in ["xs", "h(1)"] {
            let steps = written(&inside(&format!("q({on}[|i| g(i)]);")));
            let closure = steps
                .iter()
                .position(|step| step == "cube closure")
                .unwrap();
            assert_eq!(steps[closure + 1], "  cube g (g)");
            assert_eq!(steps.last().unwrap(), "cube q (q)");
        }
    }

    #[test]
    fn a_chain_in_a_closure_is_read_like_any_other() {
        check("f(|x| x.len());", &["cube f (f)", "left out: len"]);
        check(
            "f(|x| { x.clear(); });",
            &["cube f (f)", "  cube clear (clear)"],
        );
    }
}

mod operators_assignments_and_macros {
    use super::*;

    #[test]
    fn an_operator_whose_value_is_bound_assigned_given_back_or_all_of_a_closure_is_a_cube() {
        check("let a = now + 30;", &["cube now + 30 = a"]);
        check("a = b == c;", &["cube b == c = a"]);
        check("a && b", &["cube a && b"]);
        check("return a << b;", &["cube a << b"]);
        check("f(|x| x + 1);", &["cube f (f)", "  cube x + 1"]);
        check(
            "f(|x| { g(); x + 1 });",
            &["cube f (f)", "  cube g (g)", "  cube x + 1"],
        );
        check("let r = a..b;", &["cube a..b = r"]);
        check("let r = a..;", &[]);
        // The grammar takes the `a = b..` here for something that is called.
        check("a = b..(f(1));", &["cube a =", "cube f (f)"]);
        check("break a + 1;", &["cube a + 1"]);
    }

    #[test]
    fn an_operator_anywhere_else_is_as_if_it_were_not_there() {
        check("f(a + g(b));", &["cube g (g)", "cube f (f)"]);
        check("(a + g(b)).h(1);", &["cube g (g)", "cube h (h)"]);
        check("let s = S { a: b + c.len() };", &["left out: len"]);
        check("a + b;", &[]);
        check("&s[i + m.len()..]", &["left out: len"]);
    }

    #[test]
    fn the_runs_of_calls_in_its_sides_belong_to_an_operator() {
        check(
            "let a = f(g(1)) + x.len() * h(2);",
            &["cube f(g(1)) + x.len() * h(2) = a (g, f, len, h)"],
        );
        check(
            "let a = x.map(|x| f(x)) == b;",
            &["cube x.map(|x| f(x)) == b = a (map)", "  cube f (f)"],
        );
    }

    #[test]
    fn a_list_call_in_a_side_of_an_operator_stands_before_it() {
        check(
            "let a = !xs.iter().any(f) && b;",
            &["wedge any (iter, any)", "cube !xs.iter().any(f) && b = a"],
        );
        check(
            "let a = load(a).iter().any(f) && b;",
            &[
                "wedge any (any)",
                "cube load(a).iter().any(f) && b = a (load, iter)",
            ],
        );
        check(
            "let a = xs.iter().skip(first(n)).any(f) && b;",
            &[
                "cube first (first)",
                "funnel skip (iter, skip)",
                "wedge any (any)",
                "cube xs.iter().skip(first(n)).any(f) && b = a",
            ],
        );
        check(
            "let a = xs.iter().max().unwrap_or(f(1)) > 1;",
            &[
                "cube f (f)",
                "wedge max (iter, max, unwrap_or)",
                "cube xs.iter().max().unwrap_or(f(1)) > 1 = a",
            ],
        );
        check(
            "let a = xs.iter().map(f).go(g(1)) > 1;",
            &[
                "hexagon map (iter, map)",
                "cube xs.iter().map(f).go(g(1)) > 1 = a (g, go)",
            ],
        );
        check(
            "let a = xs[f(1)].iter().any(g) && b;",
            &[
                "cube f (f)",
                "wedge any (iter, any)",
                "cube xs[f(1)].iter().any(g) && b = a",
            ],
        );
        check(
            "let a = xs.iter().map(f)[g(1)] > 1;",
            &[
                "hexagon map (iter, map)",
                "cube xs.iter().map(f)[g(1)] > 1 = a (g)",
            ],
        );
        let opened = inside("let a = c && xs.iter().max().go(1);");
        assert_eq!(opened.steps()[1].calls[0].text.as_str(), "… . go ( 1 )");
    }

    #[test]
    fn an_ok_or_before_a_question_mark_in_a_side_of_an_operator_stands_before_it() {
        check(
            "let a = x.ok_or(f(1))? > 3;",
            &[
                "cube f (f)",
                "diamond x.ok_or(f(1)) ? (ok_or)",
                "  [none] leaves",
                "cube x.ok_or(f(1))? > 3 = a",
            ],
        );
        check(
            "let a = load(y).ok_or(E)? > 3;",
            &["cube load(y).ok_or(E)? > 3 = a ? (load, ok_or)"],
        );
    }

    #[test]
    fn a_block_in_a_side_of_an_operator_is_read_as_if_its_braces_were_not_there() {
        check(
            "let a = { let g = lock(1); g.ok() } && b;",
            &[
                "cube lock = g (lock)",
                "cube { let g = lock(1); g.ok() } && b = a (ok)",
            ],
        );
        check(
            "let a = b || return f(1);",
            &["cube b || return f(1) = a (f)"],
        );
    }

    #[test]
    fn what_stands_around_an_operator_a_macro_or_a_closure_is_looked_through() {
        check(
            "out[i] = (sum & 0xff) as u8;",
            &["cube (sum & 0xff) as u8 = out[i]"],
        );
        check("let a = !(b && c);", &["cube !(b && c) = a"]);
        check("let a = (b - c)?;", &["cube (b - c)? = a ?"]);
        check(
            "let a = (b + c)[f(1)];",
            &["cube f (f)", "cube (b + c)[f(1)] = a"],
        );
        check("let a = &format!(\"b\");", &["cube format! = a"]);
        check("let a = (|x| f(x));", &["cube closure = a", "  cube f (f)"]);
        check("f(!(b && c));", &["cube f (f)"]);
        check("let a = { m!(x) }[f(1)];", &["cube m! = a", "cube f (f)"]);
        check("let a = m!(x)[f(1)];", &["cube f (f)", "cube m! = a"]);
        check(
            "let a = (b + xs.iter().max())[f(1)];",
            &[
                "wedge max (iter, max)",
                "cube f (f)",
                "cube (b + xs.iter().max())[f(1)] = a",
            ],
        );
        check(
            "let a = if b { c(1) } else { d }[f(1)];",
            &[
                "diamond b = a",
                "  [yes]",
                "    cube c (c)",
                "  [no]",
                "cube f (f)",
            ],
        );
    }

    #[test]
    fn an_assignment_is_a_cube_unless_a_step_gives_its_value() {
        check("a = b;", &["cube a ="]);
        check(
            "self.a[1] = b.clone();",
            &["cube self.a[1] =", "left out: clone"],
        );
        check("a = f(1);", &["cube f = a (f)"]);
        check("a = b + 1;", &["cube b + 1 = a"]);
        check("a = vec![1];", &["cube vec! = a"]);
        check(
            "a = Some(f(1));",
            &["cube f (f)", "cube a =", "left out: Some"],
        );
        check(
            "*m.entry(k) = f(1);",
            &["cube f = *m.entry(k) (f)", "cube entry (entry)"],
        );
        check(
            "*m.entry(k) = 1;",
            &["cube entry (entry)", "cube *m.entry(k) ="],
        );
        check("f(|x| a = x);", &["cube f (f)", "  cube a ="]);
        check("*(a + b) = c;", &["cube *(a + b) ="]);
    }

    #[test]
    fn a_compound_assignment_is_always_a_cube_of_its_own() {
        for sign in ["+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>="] {
            check(&format!("a {sign} 1;"), &[&format!("cube a {sign}")]);
        }
        check("total += f(x);", &["cube f (f)", "cube total +="]);
        check("at += part.len() + 1;", &["cube at +=", "left out: len"]);
        check("at += m!(x);", &["cube at +="]);
        check(
            "*side.entry(k).or_insert(0) += 1;",
            &[
                "cube entry · or_insert (entry, or_insert)",
                "cube *side.entry(k).or_insert(0) +=",
            ],
        );
    }

    #[test]
    fn a_macro_is_a_cube_unless_it_is_a_part_of_something() {
        check("println!(\"{}\", f(1));", &["cube println!"]);
        check("m! { a }\nlet b = 1;", &["cube m!"]);
        check("let a = vec![f(1)];", &["cube vec! = a"]);
        check("tracing::info!(a)", &["cube tracing::info!"]);
        check("return m!(a);", &["cube m!"]);
        check("f(|x| m!(x));", &["cube f (f)", "  cube m!"]);
        check("f(vec![1]);", &["cube f (f)"]);
        check("let a = vec![1].len();", &["left out: len"]);
        check("let a = m!(x) && b;", &["cube m!(x) && b = a"]);
    }
}

mod names_and_texts {
    use super::*;

    #[test]
    fn a_name_has_one_space_for_a_gap_and_none_at_brackets_dots_and_commas() {
        check(
            "let a = b\n    .c\n    . d ( 1 ,\n 2 ) +\n\n    e [ 0 ] ;",
            &["cube b.c.d (1, 2) + e [0] = a (d)"],
        );
        check(
            "let a = x.d(\n    1, // one\n    2, /* two */\n) == T::<\n    A,\n    B,\n>::C;",
            &["cube x.d(1, 2) == T::<A, B>::C = a (d)"],
        );
        check("let a = S { b, } == (c,);", &["cube S { b } == (c,) = a"]);
        check("let a = (b, c,) == d < e;", &["cube (b, c) == d < e = a"]);
    }

    #[test]
    fn a_pattern_a_type_and_what_is_called_are_written_the_same_way() {
        let body = "let S { a , b: ( c , ) , } = kinds [ x . y ]\n( ) ;";
        check(body, &["cube kinds [x.y] = S { a, b: (c,) } (kinds [x.y])"]);
        let body = "let [\n  a, // one\n  b,\n] = <A<\n  B,\n>>::c();";
        check(body, &["cube <A>::c = [a, b] (<A>::c)"]);
    }

    #[test]
    fn a_literal_in_what_is_called_stays_as_it_is() {
        for literal in [
            "\"a  b , ) // c\"",
            "' '",
            "r#\"x  /* \"y\" */\"#",
            "b\"[ 1 ]\"",
        ] {
            let called = format!("a[{literal}]");
            check(
                &format!("{called}();"),
                &[&format!("cube {called} ({called})")],
            );
            check_texts(&format!("f({literal});"), &[&format!("f ( {literal} )")]);
        }
    }

    #[test]
    fn a_literal_stays_as_it_is_in_names_and_texts() {
        let literal = "\"a  b , ) // c\\n\" ";
        let body = format!("let a = b == {literal} && c == ' ' && d == r#\"x  /* \"y\" */\"#;");
        let expected = "b == \"a  b , ) // c\\n\" && c == ' ' && d == r#\"x  /* \"y\" */\"#";
        check(&body, &[&format!("cube {expected} = a")]);
        check_texts(&body, &[expected]);
    }

    #[test]
    fn mut_before_a_name_is_not_in_the_name_and_stays_in_the_text() {
        check("let mut a = f(&mut b);", &["cube f = a (f)"]);
        check(
            "let (mut a, S { mut b, ref mut c }) = f(1);",
            &["cube f = (a, S { b, ref c }) (f)"],
        );
        check_texts(
            "let a = f(&mut b, |mut c| d + 1);",
            &["f ( & mut b , | mut c | … )", "d + 1"],
        );
        check("let a = &mut b == c;", &["cube &mut b == c = a"]);
        check(
            "let a = { let mut b = c; b } && d;",
            &["cube { let b = c; b } && d = a"],
        );
    }

    #[test]
    fn a_step_in_another_is_a_gap_in_its_text() {
        check_texts(
            "let a = &f(1, !g(&h(2)?))?;",
            &["& h ( 2 ) ?", "! g ( … )", "& f ( 1 , … ) ?"],
        );
        check_texts(
            "load(a)?.b.iter().filter(|x| { let y = f(x); g(y) }).map(h).collect::<T>()? as u8;",
            &[
                "load ( a ) ? . b . iter ( )",
                "… . filter ( | x | { let y = … ; … } )",
                "f ( x )",
                "g ( y )",
                "… . map ( h ) . collect :: < T > ( ) ? as u8",
            ],
        );
        check_texts(
            "*a.b(1) = S { c: d(1), e };",
            &["d ( 1 )", "* a . b ( 1 )", "… = S { c : … , e }"],
        );
        check_texts(
            "let a = x.ok_or(f(1))?.id;",
            &["f ( 1 )", "x . ok_or ( … ) ? . id"],
        );
        check_texts(
            "load(a)?.map(f).rev();",
            &["load ( a ) ?", "… . map ( f ) . rev ( )"],
        );
        check_texts(
            "load(a).await.map(f).rev();",
            &["load ( a ) . await", "… . map ( f ) . rev ( )"],
        );
        check_texts(
            "load(a).await?.map(f).rev();",
            &["load ( a ) . await ?", "… . map ( f ) . rev ( )"],
        );
        check_texts(
            "load(a)?[0]?.map(f).rev();",
            &["load ( a ) ?", "… [ 0 ] ? . map ( f ) . rev ( )"],
        );
        check_texts(
            "(load(a)?)?.map(f).rev();",
            &["load ( a ) ?", "( … ) ? . map ( f ) . rev ( )"],
        );
        check_texts(
            "f((x,), (x, y,), g::<'a>(z));",
            &["g :: < 'a > ( z )", "f ( ( x , ) , ( x , y ) , … )"],
        );
    }

    #[test]
    fn what_a_condition_and_a_list_call_cut_off_from_each_other_is_a_gap() {
        check_texts(
            "let a = !load(a).iter().any(f) && b;",
            &["… . any ( f )", "! load ( a ) . iter ( ) … && b"],
        );
        check_texts(
            "let a = xs.iter().max().copied()?.id > 1;",
            &["xs . iter ( ) . max ( ) . copied ( ) ?", "… . id > 1"],
        );
        check_texts(
            "let a = (xs.iter().map(f).go(1).skip(2)) == b;",
            &[
                "xs . iter ( ) . map ( f )",
                "… . skip ( 2 )",
                "( … . go ( 1 ) … ) == b",
            ],
        );
    }

    #[test]
    fn the_lines_of_a_step_are_those_of_its_own_tokens() {
        let opened = inside(
            "let a = load(\n  b,\n)\n.iter()\n.filter(|x| {\n  x > 1\n})\n.map(\n  g(1),\n);",
        );
        assert_eq!(
            texts(&opened),
            [
                "2-5 load ( b ) . iter ( )",
                "6-8 … . filter ( | x | { … } )",
                "7-7 x > 1",
                "10-10 g ( 1 )",
                "9-11 … . map ( … )",
            ]
        );
        // What stands for the condition's part doesn't count.
        let opened = inside("let a = load(b)\n.iter()\n.any(f)\n&& c;");
        assert_eq!(
            texts(&opened),
            ["4-4 … . any ( f )", "2-5 load ( b ) . iter ( ) … && c"]
        );
    }

    #[test]
    fn a_question_mark_in_a_closure_or_an_async_block_leaves_only_that() {
        check("f(|x| g(x)?);", &["cube f (f)", "  cube g ? callback (g)"]);
        check("f(|x| x?);", &["cube f ? callback (f)"]);
        check("f(x?);", &["cube f ? (f)"]);
        check("f(async { x? });", &["cube f ? callback (f)"]);
        check(
            "let a = |x| { f(x); x? };",
            &["cube closure = a ? callback", "  cube f (f)"],
        );
        check("a = x?;", &["cube a = ?"]);
        check(
            "f(1)?.iter().map(g);",
            &["cube f ? (f, iter)", "hexagon map (map)"],
        );
        check(
            "f(1).iter().map(g)?;",
            &["cube f (f, iter)", "hexagon map ? (map)"],
        );
        check("m!(x?);", &["cube m!"]);
        check("f({ fn g() { x? } 1 });", &["cube f (f)"]);
        // What stands around a block or a decision is in no step.
        check("let a = unsafe { f(1) }?;", &["cube f = a (f)"]);
        check(
            "let a = if b { f(1) } else { c }?;",
            &["diamond b = a", "  [yes]", "    cube f (f)", "  [no]"],
        );
    }

    #[test]
    fn a_left_out_call_has_its_place_and_its_chain_up_to_it() {
        let opened =
            inside("let é = \"é\"; f(&a.b().c(), g(1).map(|x| Some(h(x))));\n  (x.d)?.e();");
        let calls: Vec<_> = opened
            .left_out()
            .iter()
            .map(|call| {
                format!(
                    "{}:{} {} {}",
                    call.place.line.get(),
                    call.place.column.get(),
                    call.name,
                    call.text
                )
            })
            .collect();
        assert_eq!(
            calls,
            [
                "2:20 b & a . b ( )",
                "2:24 c & a . b ( ) . c ( )",
                "2:42 Some Some ( … )",
            ]
        );
        let calls = |step: usize| {
            let step = opened.in_order().nth(step).unwrap();
            let of = |call: &core_rules::inside::Call| {
                format!(
                    "{}:{} {}",
                    call.place.line.get(),
                    call.place.column.get(),
                    call.text
                )
            };
            step.calls.iter().map(of).collect::<Vec<_>>()
        };
        assert_eq!(
            calls(0),
            ["2:29 g ( 1 )", "2:34 g ( 1 ) . map ( | x | Some ( … ) )"]
        );
        assert_eq!(calls(1), ["2:47 h ( x )"]);
        assert_eq!(calls(2), ["2:15 f ( & a . b ( ) . c ( ) , … )"]);
        assert_eq!(calls(3), ["3:9 ( x . d ) ? . e ( )"]);
        let opened = inside("let a = b.c().d();");
        let texts = opened.left_out().iter().map(|call| call.text.as_str());
        assert!(texts.eq(["b . c ( )", "b . c ( ) . d ( )"]));
    }

    #[test]
    fn a_call_of_no_name_stands_where_what_it_is_given_starts() {
        let opened = inside("(self.f)(x);");
        let call = &opened.steps()[0].calls[0];
        assert_eq!((call.place.line.get(), call.place.column.get()), (2, 8));
    }

    #[test]
    fn a_path_over_1000_bytes_keeps_its_type_arguments() {
        let path = |bytes: usize| format!("a::<{}>::b", "T".repeat(bytes - "a::<>::b".len()));
        check(&format!("{}(1);", path(1_000)), &["cube a::b (a::b)"]);
        let long = path(1_001);
        check(&format!("{long}(1);"), &[&format!("cube {long} ({long})")]);
    }

    #[test]
    fn the_text_of_the_body_has_every_token_and_no_gap() {
        let opened = inside("let a = f(\n  g(1), // c\n);\n#[cfg(b)] m!(d,  e);");
        let text = "{ let a = f ( g ( 1 ) ) ; # [ cfg ( b ) ] m ! ( d , e ) ; }";
        assert_eq!(opened.text().as_str(), text);
        let opened = inside("m!(a + b => c?; d);");
        assert_eq!(opened.text().as_str(), "{ m ! ( a + b => c ? ; d ) ; }");
        // The grammar doesn't show what stands between the last two signs of these.
        for rule in [
            "$ ( $a : expr ) , *",
            "$ ( $a : expr ) ; *",
            "$ ( $a : expr ) *",
            "$ ( $a : expr ) and ?",
        ] {
            let opened = inside(&format!("macro_rules! m {{ ({rule}) => {{ 1 }} }}"));
            let expected = format!("{{ macro_rules! m {{ ( {rule} ) => {{ 1 }} }} }}");
            assert_eq!(opened.text().as_str(), expected);
        }
    }
}

mod what_goes_in_and_out {
    use super::*;

    fn signature(source: &str) -> (Vec<String>, Option<String>) {
        let opened = open(source, "f").unwrap();
        let takes = opened
            .takes()
            .iter()
            .map(|input| match &input.written_type {
                Some(written) => format!("{} of {written}", input.name),
                None => input.name.to_string(),
            });
        (takes.collect(), opened.gives().map(ToString::to_string))
    }

    #[test]
    fn each_parameter_has_its_name_and_its_type_as_written() {
        let source = "fn f(\n  a: &'a mut A, // a\n  mut b: Vec<\n    B,\n  >,\n  (c, mut d): (C, D),\n  #[x] _: E,\n) -> Result<\n  A, B\n> { }";
        let takes = [
            "a of &'a mut A",
            "b of Vec<B>",
            "(c, d) of (C, D)",
            "_ of E",
        ];
        assert_eq!(
            signature(source),
            (takes.map(String::from).into(), Some("Result<A, B>".into()))
        );
        assert_eq!(signature("fn f() {}"), (vec![], None));
    }

    #[test]
    fn self_goes_in_with_what_is_written_around_it() {
        for (written, expected) in [
            ("self", "self"),
            ("mut self", "self"),
            ("&self", "self of &self"),
            ("&mut self", "self of &mut self"),
            ("&'a mut self", "self of &'a mut self"),
            ("self: Box<Self>", "self of Box<Self>"),
        ] {
            let source = format!("fn f({written}) {{}}");
            assert_eq!(signature(&source).0, [expected], "{written}");
        }
    }
}

mod finding {
    use super::*;

    const NESTED: &str = "
        mod m { impl T { fn f(&self) { one(1); fn inner() { two(2) } three(3); } } }
        impl T { fn g() { a(1) } fn g() { b(2) } fn h(); }
        impl X for Vec<T> { fn f() { c(3) } }
        trait Y { fn declared(&self); fn given(&self) { d(4) } }
    ";

    #[test]
    fn each_function_opens_by_the_name_that_the_indexer_gives() {
        for (name, expected) in [
            ("m::T::f", &["cube one (one)", "cube three (three)"][..]),
            ("m::T::f::inner", &["cube two (two)"]),
            ("T::g", &["cube a (a)"]),
            ("T::g#2", &["cube b (b)"]),
            ("<Vec as X>::f", &["cube c (c)"]),
            ("Y::given", &["cube d (d)"]),
        ] {
            assert_eq!(written(&open(NESTED, name).unwrap()), expected, "{name}");
        }
    }

    #[test]
    fn what_can_not_be_opened_says_why() {
        for (name, why) in [
            ("Y::declared", NotOpened::NoBody),
            ("T::h", NotOpened::NoBody),
            ("T", NotOpened::NoSuchFunction),
            ("T::g#3", NotOpened::NoSuchFunction),
            ("inner", NotOpened::NoSuchFunction),
        ] {
            assert_eq!(open(NESTED, name), Err(why), "{name}");
        }
        assert_eq!(open("", "f"), Err(NotOpened::NoSuchFunction));
        assert_eq!(open("fn f() {}\0", "f"), Err(NotOpened::NoSuchFunction));
        assert_eq!(
            open("fn f() {}\n".to_owned() + &";-".repeat(10_000), "f"),
            Err(NotOpened::NotUnderstood)
        );
    }

    #[test]
    fn only_the_function_with_the_syntax_error_does_not_open() {
        let source = "fn a() { f(1) }\nfn b() { let = ; }\nfn c() { f(2) }\nfn d() { let x = 1 }";
        assert_eq!(open(source, "b"), Err(NotOpened::NotUnderstood));
        assert_eq!(open(source, "d"), Err(NotOpened::NotUnderstood));
        assert_eq!(written(&open(source, "a").unwrap()), ["cube f (f)"]);
        assert_eq!(written(&open(source, "c").unwrap()), ["cube f (f)"]);
    }

    #[test]
    fn a_path_that_does_not_end_in_rs_is_not_understood() {
        let name = QualifiedName::new("f").unwrap();
        for (path, opens) in [
            ("a.rs", true),
            ("a.ts", false),
            ("rs", false),
            ("a.rs.txt", false),
        ] {
            let opened = RustOpener.open(&RepoPath::new(path).unwrap(), b"fn f() {}", &name);
            assert_eq!(
                opened.unwrap().err(),
                (!opens).then_some(NotOpened::NotUnderstood),
                "{path}"
            );
        }
    }

    #[test]
    fn calls_that_do_not_run_with_the_function_are_listed() {
        check(
            "let a: [u8; size(1)] = f::<{ n(1) }>(b as [u8; m(1)]);",
            &["cube f = a (f)", "left out: size, n, m"],
        );
        check(
            "const C: u8 = c(1);\nstatic S: T = Some(d(1));",
            &["left out: c, Some, d"],
        );
        check(
            "struct S([u8; a(1)]);\nenum E { A = b(1).c() }",
            &["left out: a, b, c"],
        );
        check(
            "impl T { const A: u8 = a(1); fn g() { b(1) } }",
            &["left out: a"],
        );
        check(
            "f(|x: [u8; a(1)]| -> [u8; b(1)] { c(1) });",
            &["cube f (f)", "  cube c (c)", "left out: a, b"],
        );
        check(
            "<[u8; a(1)]>::len(x);",
            &["cube <[u8; a(1)]>::len (<[u8; a(1)]>::len)", "left out: a"],
        );
        check("let A::<{ a(1) }>(b) = c;", &["left out: a"]);
        check("let s = S::<{ n(1) }> { a: 1 };", &["left out: n"]);
        check(
            "if let A::<{ a(1) }>(b) = c {}",
            &[
                "diamond let A::<{ a(1) }>(b) = c",
                "  [yes]",
                "  [no]",
                "left out: a",
            ],
        );
        check(
            "match b { A::<{ n(1) }>(c) => {} }",
            &["diamond b", "  [A::<{ n(1) }>(c)]", "left out: n"],
        );
    }
}

/// Which of the calls that were left out stand where: their line, name and text.
fn left_out(inside: &Inside) -> Vec<String> {
    let line = |call: &core_rules::inside::Call| {
        format!("{} {}: {}", call.place.line.get(), call.name, call.text)
    };
    inside.left_out().iter().map(line).collect()
}

mod claims_for_routed {
    use super::*;

    /// As it was before pull request 565 of Polyphony, at ca7b004.
    pub(super) const BASE: &str = r#"fn claims_for_routed(
    ctx: &CallContext,
    spec: &ToolSpec,
    now: UnixSeconds,
) -> Result<ScopeClaims, CounterpointError> {
    let required = spec.required_scope();
    if !ctx.token_scopes.allows(required) {
        return Err(missing_scope(spec));
    }
    let audience = spec.name().motif();
    let scopes: ScopeSet = ctx
        .token_scopes
        .iter()
        .filter(|scope| scope.motif() == audience)
        .cloned()
        .collect();
    let expires_at = now
        .get()
        .checked_add(CLAIM_LIFETIME_SECS)
        .ok_or(CounterpointError::TimeOutOfRange)
        .and_then(UnixSeconds::try_from)?;
    ScopeClaims::new(ClaimsFields {
        issuer: ctx.issuer.clone(),
        audience: audience.clone(),
        subject: ctx.subject.clone(),
        grant: ctx.grant.clone(),
        scopes,
        issued_at: now,
        expires_at,
        request: ctx.request.clone(),
    })
}
"#;
    /// As it was after it, at bafd109.
    pub(super) const HEAD: &str = r#"fn claims_for_routed(
    ctx: &CallContext,
    spec: &ToolSpec,
    now: UnixSeconds,
) -> Result<ScopeClaims, CounterpointError> {
    let required = spec.required_scope();
    if !ctx.token_scopes.allows(required) {
        return Err(missing_scope(spec));
    }
    let audience = spec.name().motif();
    let expires_at = now
        .get()
        .checked_add(CLAIM_LIFETIME_SECS)
        .ok_or(CounterpointError::TimeOutOfRange)
        .and_then(UnixSeconds::try_from)?;
    ScopeClaims::new(ClaimsFields {
        issuer: ctx.issuer.clone(),
        audience: audience.clone(),
        subject: ctx.subject.clone(),
        grant: ctx.grant.clone(),
        scopes: std::iter::once(required.clone()).collect(),
        issued_at: now,
        expires_at,
        request: ctx.request.clone(),
    })
}
"#;

    #[test]
    fn before_the_change() {
        let opened = open(BASE, "claims_for_routed").unwrap();
        assert_eq!(
            written(&opened),
            [
                "diamond !ctx.token_scopes.allows(required) (allows)",
                "  [yes] leaves",
                "    cube missing_scope (missing_scope)",
                "  [no]",
                "funnel filter = scopes (iter, filter, cloned, collect)",
                "  cube scope.motif() == audience (motif)",
                "cube checked_add · and_then = expires_at ? (get, checked_add, ok_or, and_then)",
                "cube ScopeClaims::new (ScopeClaims::new)",
                "left out: required_scope, Err, name, motif, clone, clone, clone, clone, clone",
            ]
        );
        assert_eq!(
            texts(&opened),
            [
                "7-7 ! ctx . token_scopes . allows ( required )",
                "8-8 missing_scope ( spec )",
                "11-16 ctx . token_scopes . iter ( ) . filter ( | scope | … ) . cloned ( ) . collect ( )",
                "14-14 scope . motif ( ) == audience",
                "17-21 now . get ( ) . checked_add ( CLAIM_LIFETIME_SECS ) . ok_or ( CounterpointError :: TimeOutOfRange ) . and_then ( UnixSeconds :: try_from ) ?",
                "22-31 ScopeClaims :: new ( ClaimsFields { issuer : ctx . issuer . clone ( ) , audience : audience . clone ( ) , subject : ctx . subject . clone ( ) , grant : ctx . grant . clone ( ) , scopes , issued_at : now , expires_at , request : ctx . request . clone ( ) } )",
            ]
        );
        assert_eq!(
            left_out(&opened),
            [
                "6 required_scope: spec . required_scope ( )",
                "8 Err: Err ( … )",
                "10 name: spec . name ( )",
                "10 motif: spec . name ( ) . motif ( )",
                "23 clone: ctx . issuer . clone ( )",
                "24 clone: audience . clone ( )",
                "25 clone: ctx . subject . clone ( )",
                "26 clone: ctx . grant . clone ( )",
                "30 clone: ctx . request . clone ( )",
            ]
        );
    }

    #[test]
    fn after_the_change() {
        let opened = open(HEAD, "claims_for_routed").unwrap();
        assert_eq!(
            written(&opened),
            [
                "diamond !ctx.token_scopes.allows(required) (allows)",
                "  [yes] leaves",
                "    cube missing_scope (missing_scope)",
                "  [no]",
                "cube checked_add · and_then = expires_at ? (get, checked_add, ok_or, and_then)",
                "cube std::iter::once (std::iter::once, collect)",
                "cube ScopeClaims::new (ScopeClaims::new)",
                "left out: required_scope, Err, name, motif, clone, clone, clone, clone, clone, clone",
            ]
        );
        let last = &opened.steps()[3];
        assert_eq!(
            last.text.as_str(),
            "ScopeClaims :: new ( ClaimsFields { issuer : ctx . issuer . clone ( ) , audience : audience . clone ( ) , subject : ctx . subject . clone ( ) , grant : ctx . grant . clone ( ) , scopes : … , issued_at : now , expires_at , request : ctx . request . clone ( ) } )"
        );
        assert_eq!(
            (last.lines.first().get(), last.lines.last().get()),
            (16, 25)
        );
        assert_eq!(left_out(&opened)[8], "21 clone: required . clone ( )");
    }

    #[test]
    fn what_goes_in_and_out() {
        for source in [BASE, HEAD] {
            let opened = open(source, "claims_for_routed").unwrap();
            let takes = opened.takes().iter().map(|input| {
                (
                    input.name.as_str(),
                    input.written_type.as_ref().unwrap().as_str(),
                )
            });
            assert!(takes.eq([
                ("ctx", "&CallContext"),
                ("spec", "&ToolSpec"),
                ("now", "UnixSeconds")
            ]));
            assert_eq!(
                opened.gives().unwrap().as_str(),
                "Result<ScopeClaims, CounterpointError>"
            );
        }
    }

    #[test]
    fn another_layout_changes_no_name_and_no_text() {
        for (source, long, short) in [
            (
                HEAD,
                "    ScopeClaims::new(ClaimsFields {\n",
                "ScopeClaims::new( // new\nClaimsFields /* { */ {",
            ),
            (
                HEAD,
                "        request: ctx.request.clone(),\n    })",
                "request: ctx\n.request\n.clone( )\n}, )",
            ),
            (
                HEAD,
                "once(required.clone()).collect()",
                "once(\nrequired.clone(),\n)\n.collect()",
            ),
            (
                BASE,
                ".filter(|scope| scope.motif() == audience)",
                ".filter(\n|scope|\nscope.motif()\n==\naudience,)",
            ),
            (BASE, "missing_scope(spec)", "missing_scope(\nspec,\n),"),
        ] {
            assert!(source.contains(long));
            let before = open(source, "claims_for_routed").unwrap();
            let after = open(source.replace(long, short), "claims_for_routed").unwrap();
            assert_eq!(written(&before), written(&after));
            let own = |inside: &Inside| {
                inside
                    .in_order()
                    .map(|step| step.text.clone())
                    .collect::<Vec<_>>()
            };
            assert_eq!(own(&before), own(&after));
        }
    }
}

mod decisions {
    use super::*;

    #[test]
    fn an_if_has_both_ways_always_and_else_if_lies_on_its_way_no() {
        check(
            "if a { f() }",
            &["diamond a", "  [yes]", "    cube f (f)", "  [no]"],
        );
        check(
            "if a {} else { f() }",
            &["diamond a", "  [yes]", "  [no]", "    cube f (f)"],
        );
        check(
            "if a(1) { b() } else if c { d() } else { e() }",
            &[
                "diamond a(1) (a)",
                "  [yes]",
                "    cube b (b)",
                "  [no]",
                "    diamond c",
                "      [yes]",
                "        cube d (d)",
                "      [no]",
                "        cube e (e)",
            ],
        );
        check(
            "if let Some(x) = a.get() && b {}",
            &[
                "diamond let Some(x) = a.get() && b (get)",
                "  [yes]",
                "  [no]",
            ],
        );
        check(
            "if a + b == c {}",
            &["diamond a + b == c", "  [yes]", "  [no]"],
        );
    }

    #[test]
    fn a_match_has_a_way_for_each_arm_by_its_pattern_with_its_guard() {
        check(
            "match f(1) { A | B => a(), Some(ref mut c) if c > g(2) => { b(); } _ => return, }",
            &[
                "diamond f(1) (f, g)",
                "  [A | B]",
                "    cube a (a)",
                "  [Some(ref c) if c > g(2)]",
                "    cube b (b)",
                "  [_] leaves",
            ],
        );
        check("match f(1) {}", &["cube f (f)"]);
        check("match x.len() {}", &["left out: len"]);
        check("match a { B => c }", &["diamond a", "  [B]"]);
        check(
            "match x.ok_or(E)? { A => (), B => () }",
            &[
                "diamond x.ok_or(E) ? (ok_or)",
                "  [none] leaves",
                "diamond x.ok_or(E)?",
                "  [A]",
                "  [B]",
            ],
        );
    }

    #[test]
    fn a_let_else_is_a_diamond_by_its_pattern_after_what_gives_the_value() {
        check(
            "let Some(mut a) = f(1) else { return g(2); };",
            &[
                "cube f = Some(a) (f)",
                "diamond Some(a)",
                "  [else] leaves",
                "    cube g (g)",
            ],
        );
        check(
            "let Some(a) = b.get() else { panic!() };",
            &[
                "diamond Some(a)",
                "  [else]",
                "    cube panic!",
                "left out: get",
            ],
        );
        check_texts(
            "let Some(a) = f(1) else { return };",
            &["f ( 1 )", "Some ( a )"],
        );
        check_texts(
            "f({ let Some(a) = b else { return c.d() }; a });",
            &["Some ( a )", "f ( { let … = b else … ; a } )"],
        );
    }

    #[test]
    fn a_way_leaves_if_it_ends_in_one_of_these() {
        use Leaves::*;
        for (way, leaves) in [
            ("return", Some(Call)),
            ("return f(1);", Some(Call)),
            ("g(); return", Some(Call)),
            ("break", Some(Loop)),
            ("break 'l;", Some(Loop)),
            ("break 'l 1;", Some(Loop)),
            ("break (1, 2)", Some(Loop)),
            ("break 'l (1, 2)", Some(Loop)),
            ("break 'm;", None),
            ("break 'm (1, 2)", None),
            ("continue;", Some(Round)),
            ("continue 'l;", Some(Round)),
            ("continue 'm;", None),
            ("f(break)", None),
            ("{ return }", Some(Call)),
            ("unsafe { return; }", Some(Call)),
            ("return; g()", None),
            ("async { return }", None),
            ("|| return", None),
            ("g()?", None),
            ("if b { return } else { return }", None),
            ("", None),
            ("return; // why\n", Some(Call)),
            // The code can go on behind a block with a label from anywhere in it.
            ("'m: { return }", None),
            ("'m: { if b { break 'm; } return 1; }", None),
            ("'m: { break 'm; }", None),
            ("{ 'm: { return } }", None),
            ("'m: loop { return }", None),
        ] {
            let ways = |body: &str| {
                let opened = inside(&format!("'l: loop {{ {body} }}"));
                let decision = opened.steps()[0].inside[0].ways.iter();
                decision.map(|way| way.leaves).collect::<Vec<_>>()
            };
            assert_eq!(ways(&format!("if a {{ {way} }}")), [leaves, None], "{way}");
            let of_match = ways(&format!("match a {{ B => {{ {way} }} C => (), }}"));
            assert_eq!(of_match, [leaves, None], "{way}");
        }
        for (way, leaves) in [
            ("return", Some(Call)),
            ("break", Some(Loop)),
            ("break 'l (1, 2)", Some(Loop)),
            ("continue 'l", Some(Round)),
        ] {
            check_w(&format!("'l: loop {{ match w {{ B => {way} }} }}"), leaves);
        }
    }

    /// D-179.
    #[test]
    fn a_jump_leaves_what_it_goes_to() {
        use Leaves::*;
        for (body, leaves) in [
            // Nothing, which no compiler takes.
            ("if w { break }", None),
            ("if w { continue }", None),
            ("if w { break 'a }", None),
            ("'a: { if w { break } }", None),
            ("'a: { if w { continue 'a } }", None),
            // A loop.
            ("loop { if w { break } }", Some(Loop)),
            ("while c { if w { break } }", Some(Loop)),
            ("while let S(x) = c { if w { continue } }", Some(Round)),
            ("for x in y { if w { continue } }", Some(Round)),
            ("'a: loop { loop { if w { break } } }", Some(Loop)),
            ("'a: loop { loop { if w { break 'a } } }", Some(Loop)),
            ("'a: loop { loop { if w { continue 'a } } }", Some(Round)),
            ("'a: { loop { if w { continue } } }", Some(Round)),
            // A block.
            ("'a: { if w { break 'a } g() }", Some(Block)),
            ("'a: { loop { if w { break 'a } } }", Some(Block)),
            ("loop { 'a: { if w { break 'a } g() } }", Some(Block)),
            ("loop { 'a: { if w { break } g() } }", Some(Loop)),
            // The inner one of two with the same label.
            ("'a: loop { 'a: { if w { break 'a } } }", Some(Block)),
            ("'a: { 'a: loop { if w { break 'a } } }", Some(Loop)),
            ("'a: loop { 'a: { } if w { break 'a } }", Some(Loop)),
            // A closure or an `async` block.
            ("rows(|r| { if w { return } })", Some(Callback)),
            ("go(async { if w { return } })", Some(Callback)),
            ("rows(|r| loop { if w { return } })", Some(Callback)),
            ("loop { if w { return } }", Some(Call)),
            ("rows(|r| 1); if w { return }", Some(Call)),
            ("rows(|r| loop { if w { break } })", Some(Loop)),
            ("loop { rows(|r| { if w { break } }) }", None),
            ("'a: loop { rows(|r| { if w { continue 'a } }) }", None),
        ] {
            check_w(body, leaves);
        }
    }

    #[test]
    fn what_a_find_without_a_find_leaves_is_what_a_return_does() {
        for (start, end, leaves) in [
            ("", "", " leaves"),
            ("loop {", "}", " leaves"),
            ("rows(|r|", ")", " leaves callback"),
            ("go(async {", "})", " leaves callback"),
        ] {
            let body = format!("{start} a.ok_or(f(1))? > 3 {end}");
            let lines = written(&inside(&body));
            let way = lines.iter().find(|line| line.contains("[none]")).unwrap();
            assert_eq!(way.trim(), format!("[none]{leaves}"), "{body}");
        }
    }

    #[test]
    fn the_value_of_a_way_counts_as_that_of_the_whole_does() {
        let ways = |step: &str| {
            vec![
                "diamond a".into(),
                "  [yes]".into(),
                format!("    {step}"),
                "  [no]".into(),
                "    cube g (g)".into(),
            ]
        };
        let is = |body: &str, expected: Vec<String>| {
            assert_eq!(written(&inside(body)), expected, "{body}")
        };
        for body in [
            "let x = if a { b + 1 } else { g() };",
            "if a { b + 1 } else { g() }",
            "x = if a { b + 1 } else { g() };",
            "return if a { b + 1 } else { g() };",
            "let x = { if a { { b + 1 } } else { g() } };",
        ] {
            let mut expected = ways("cube b + 1");
            if body.starts_with("let") {
                expected[0] += " = x";
            }
            if body.starts_with("x") {
                expected[0] += " = x";
            }
            is(body, expected);
        }
        check(
            "let y = if a { b + 1 } else { 2 }.max(1);",
            &["diamond a", "  [yes]", "  [no]", "cube max = y (max)"],
        );
        check(
            "if a { b + 1 } else { 2 };",
            &["diamond a", "  [yes]", "  [no]"],
        );
        check(
            "f(if a { b + 1 } else { 2 });",
            &["diamond a", "  [yes]", "  [no]", "cube f (f)"],
        );
        check(
            "f(|x| match x { A => x + 1 });",
            &["cube f (f)", "  diamond x", "    [A]", "      cube x + 1"],
        );
        check("a = match b { C => 1 };", &["diamond b = a", "  [C]"]);
    }

    #[test]
    fn what_only_reads_or_is_a_macro_in_a_way_goes_by_what_the_whole_is() {
        check(
            "match a { B => m!(), C => self.x.clear() }\ng();",
            &[
                "diamond a",
                "  [B]",
                "    cube m!",
                "  [C]",
                "cube g (g)",
                "left out: clear",
            ],
        );
        check(
            "match a { B => m!(), };",
            &["diamond a", "  [B]", "    cube m!"],
        );
        check(
            "if a { x.clear(); }",
            &["diamond a", "  [yes]", "    cube clear (clear)", "  [no]"],
        );
        check(
            "f(match a { B => m!() });",
            &["diamond a", "  [B]", "cube f (f)"],
        );
        check(
            "for a in b { if a { m!() } }",
            &[
                "loop for a in b",
                "  diamond a",
                "    [yes]",
                "      cube m!",
                "    [no]",
            ],
        );
        check("for a in b { m!() }", &["loop for a in b", "  cube m!"]);
        check(
            "match a { B => x.clear(), C => {} };",
            &["diamond a", "  [B]", "  [C]", "left out: clear"],
        );
        check(
            "for a in b { x.clear() }",
            &["loop for a in b", "left out: clear"],
        );
        check(
            "(if a { x.clear() } else { b });",
            &["diamond a", "  [yes]", "  [no]", "left out: clear"],
        );
        check(
            "(if a { m!() } else { b });",
            &["diamond a", "  [yes]", "    cube m!", "  [no]"],
        );
    }

    #[test]
    fn a_decision_in_something_stands_before_it() {
        check(
            "f(if a { b() } else { c() }, d());",
            &[
                "diamond a",
                "  [yes]",
                "    cube b (b)",
                "  [no]",
                "    cube c (c)",
                "cube d (d)",
                "cube f (f)",
            ],
        );
        check(
            "let x = match a { B => b() }.go(1)?;",
            &["diamond a", "  [B]", "    cube b (b)", "cube go = x ? (go)"],
        );
        check_texts("let x = &f(if a { 1 } else { 2 });", &["a", "& f ( … )"]);
        check(
            "total += if a { b() } else { 0 };",
            &[
                "diamond a",
                "  [yes]",
                "    cube b (b)",
                "  [no]",
                "cube total +=",
            ],
        );
    }
}

mod loops {
    use super::*;

    #[test]
    fn each_loop_is_a_hexagon_by_its_word_and_header_with_its_steps_inside() {
        check(
            "for mut a in b.c { f(a); }",
            &["loop for a in b.c", "  cube f (f)"],
        );
        check(
            "while a.b > 1 { f() }",
            &["loop while a.b > 1", "  cube f (f)"],
        );
        check(
            "while let Some(a) = b.pop() { f(a) }",
            &["loop while let Some(a) = b.pop() (pop)", "  cube f (f)"],
        );
        check(
            "'x: loop { f(1); break 'x; }",
            &["loop loop", "  cube f (f)"],
        );
        check(
            "let a = loop { break f(1) };",
            &["loop loop = a", "  cube f (f)"],
        );
    }

    #[test]
    fn a_break_with_a_value_in_brackets_is_no_call() {
        check("loop { break (a, f(1)); }", &["loop loop", "  cube f (f)"]);
        check("loop { break (a + 1) }", &["loop loop", "  cube a + 1"]);
        check("loop { break (); }", &["loop loop"]);
        check(
            "'a: loop { break 'a (b + 1) }",
            &["loop loop", "  cube b + 1"],
        );
    }

    #[test]
    fn what_a_for_goes_through_stands_before_it() {
        check(
            "for a in load(b).iter().filter(f) { g(a) }",
            &[
                "cube load (load, iter)",
                "funnel filter (filter)",
                "loop for a in load(b).iter().filter(f)",
                "  cube g (g)",
            ],
        );
        check(
            "for a in b.iter() {}",
            &["loop for a in b.iter()", "left out: iter"],
        );
        check(
            "for i in 0..n { f(i) }",
            &["loop for i in 0..n", "  cube f (f)"],
        );
        check(
            "for i in 0..n.len() {}",
            &["loop for i in 0..n.len()", "left out: len"],
        );
        check_texts(
            "for a in load(b).iter().filter(f) {}",
            &["load ( b ) . iter ( )", "… . filter ( f )", "a in …"],
        );
        check(
            "for A::<{ n(1) }>(b) in c {}",
            &["loop for A::<{ n(1) }>(b) in c", "left out: n"],
        );
    }

    #[test]
    fn a_header_has_its_calls_and_a_list_call_in_it_stands_before() {
        check(
            "while !xs.iter().any(f) && g(1) { h() }",
            &[
                "wedge any (iter, any)",
                "loop while !xs.iter().any(f) && g(1) (g)",
                "  cube h (h)",
            ],
        );
        let opened = inside("\nwhile f(a)\n && b {\n g()\n}\nloop {\n h() }");
        assert_eq!(
            texts(&opened),
            ["3-4 f ( a ) && b", "5-5 g ( )", "7-7 ", "8-8 h ( )"]
        );
        check("while a + b > c {}", &["loop while a + b > c"]);
        check_texts("f(loop { break 1 });", &["", "f ( … )"]);
    }
}

mod in_a_condition {
    use super::*;

    const WAYS: [&str; 2] = ["  [yes]", "  [no]"];

    /// The steps before the diamond, and the diamond itself.
    #[track_caller]
    fn check_condition(condition: &str, before: &[&str], diamond: &str) {
        let expected = [before, &[diamond], &WAYS].concat();
        check(&format!("if {condition} {{}}"), &expected);
    }

    #[test]
    fn the_runs_of_calls_belong_to_the_diamond() {
        check_condition(
            "a(b(1)).c(2) && x.len() > d(3)",
            &[],
            "diamond a(b(1)).c(2) && x.len() > d(3) (b, a, c, len, d)",
        );
        check_condition("Some(a(1)) == b", &[], "diamond Some(a(1)) == b (a, Some)");
        check_condition("m!(a(1))", &[], "diamond m!(a(1))");
        check_condition("(self.f)(x)", &[], "diamond (self.f)(x) ((self.f))");
        check_condition(
            "x.ok_or(f(1)) == b",
            &[],
            "diamond x.ok_or(f(1)) == b (f, ok_or)",
        );
        check_condition(
            "[a(1), b(2)].contains(&x)",
            &[],
            "diamond [a(1), b(2)].contains(&x) (a, b, contains)",
        );
    }

    #[test]
    fn a_list_call_stands_before_and_takes_the_reading_calls_beside_it() {
        check_condition(
            "xs.iter().any(f)",
            &["wedge any (iter, any)"],
            "diamond xs.iter().any(f)",
        );
        check_condition(
            "load(a).iter().any(f)",
            &["wedge any (any)"],
            "diamond load(a).iter().any(f) (load, iter)",
        );
        check_condition(
            "xs.iter().max().is_some()",
            &["wedge max (iter, max, is_some)"],
            "diamond xs.iter().max().is_some()",
        );
        check_condition(
            "xs.iter().max().go(g(1))",
            &["wedge max (iter, max)"],
            "diamond xs.iter().max().go(g(1)) (g, go)",
        );
        check_condition(
            "xs.iter().skip(first(n)).any(f)",
            &[
                "cube first (first)",
                "funnel skip (iter, skip)",
                "wedge any (any)",
            ],
            "diamond xs.iter().skip(first(n)).any(f)",
        );
    }

    #[test]
    fn the_own_text_of_a_condition_on_nothing_but_a_list_call_is_a_gap() {
        let opened = inside("if xs\n.iter()\n.any(f)\n{ g(1) }");
        assert_eq!(
            texts(&opened),
            ["2-4 xs . iter ( ) . any ( f )", "2-4 …", "5-5 g ( 1 )"]
        );
        check_texts(
            "if !xs.iter().any(f) {}",
            &["xs . iter ( ) . any ( f )", "! …"],
        );
        check_texts(
            "if load(a).iter().any(f) {}",
            &["… . any ( f )", "load ( a ) . iter ( ) …"],
        );
        check_texts("if !x.ok_or(E)? {}", &["x . ok_or ( E ) ?", "! …"]);
    }

    #[test]
    fn list_calls_after_one_another_each_have_their_own_part_of_the_text() {
        check_texts(
            "if load(a).iter().filter(f).count() > 0 {}",
            &[
                "… . filter ( f )",
                "… . count ( )",
                "load ( a ) . iter ( ) … > 0",
            ],
        );
        check_texts(
            "if s.split(',').map(g).skip(1).any(h) {}",
            &[
                "… . map ( g )",
                "… . skip ( 1 )",
                "… . any ( h )",
                "s . split ( ',' ) …",
            ],
        );
        check_texts(
            "if xs.iter().map(f).go(1).skip(2).rev().any(g) {}",
            &[
                "xs . iter ( ) . map ( f )",
                "… . skip ( 2 )",
                "… . rev ( ) . any ( g )",
                "… . go ( 1 ) …",
            ],
        );
        let opened = inside("if load(a)\n.iter()\n.filter(f)\n.count()\n> 0 {}");
        assert_eq!(
            texts(&opened),
            [
                "4-4 … . filter ( f )",
                "5-5 … . count ( )",
                "2-6 load ( a ) . iter ( ) … > 0",
            ]
        );
    }

    #[test]
    fn an_index_right_before_a_list_call_belongs_to_that() {
        check(
            "let c = rows(a)[idx(b)].count();",
            &[
                "cube rows (rows)",
                "cube idx (idx)",
                "wedge count = c (count)",
            ],
        );
        check_condition(
            "rows(a)[idx(b)].count() > 0",
            &["cube idx (idx)", "wedge count (count)"],
            "diamond rows(a)[idx(b)].count() > 0 (rows)",
        );
        check_texts(
            "if rows(a)[idx(b)].count() > 0 {}",
            &["idx ( b )", "… [ … ] . count ( )", "rows ( a ) … > 0"],
        );
        check_condition(
            "xs[idx(b)].iter().count() > 0",
            &["cube idx (idx)", "wedge count (iter, count)"],
            "diamond xs[idx(b)].iter().count() > 0",
        );
        check_condition(
            "rows(a)[i(1)][j(2)].count() > 0",
            &["cube i (i)", "cube j (j)", "wedge count (count)"],
            "diamond rows(a)[i(1)][j(2)].count() > 0 (rows)",
        );
        check_texts(
            "if rows(a)[i(1)][j(2)].count() > 0 {}",
            &[
                "i ( 1 )",
                "j ( 2 )",
                "… [ … ] [ … ] . count ( )",
                "rows ( a ) … > 0",
            ],
        );
        // Behind the list call it belongs to the diamond, and so before a call that does.
        check_condition(
            "xs.iter().max()[idx(b)]",
            &["wedge max (iter, max)"],
            "diamond xs.iter().max()[idx(b)] (idx)",
        );
        check_condition(
            "rows(a)[idx(b)].go(1).iter().count() > 0",
            &["wedge count (count)"],
            "diamond rows(a)[idx(b)].go(1).iter().count() > 0 (idx, rows, go, iter)",
        );
    }

    #[test]
    fn a_second_part_that_is_of_the_condition_ends_the_text_of_the_next_list_call() {
        check_texts(
            "if load(a).iter().map(f).go(1).iter().max() > b {}",
            &[
                "… . map ( f )",
                "… . max ( )",
                "load ( a ) . iter ( ) … . go ( 1 ) . iter ( ) … > b",
            ],
        );
    }

    #[test]
    fn a_match_guard_is_a_part_of_the_diamond_but_not_of_its_text() {
        let body = "match a { B if c.iter().any(f) && g(1) => {} C => {} }";
        check(
            body,
            &[
                "wedge any (iter, any)",
                "diamond a (g)",
                "  [B if c.iter().any(f) && g(1)]",
                "  [C]",
            ],
        );
        check_texts(body, &["c . iter ( ) . any ( f )", "a"]);
        check(
            "match load(a).iter().max() { b if b.iter().all(f) => {} }",
            &[
                "wedge max (max)",
                "wedge all (iter, all)",
                "diamond load(a).iter().max() (load, iter)",
                "  [b if b.iter().all(f)]",
            ],
        );
    }

    #[test]
    fn a_closure_lies_in_the_step_that_has_its_call() {
        check(
            "if a.is_some_and(|x| f(x)) { g() }",
            &[
                "diamond a.is_some_and(|x| f(x)) (is_some_and)",
                "  cube f (f)",
                "  [yes]",
                "    cube g (g)",
                "  [no]",
            ],
        );
        check(
            "if xs.iter().any(|x| f(x)) {}",
            &[
                "wedge any (iter, any)",
                "  cube f (f)",
                "diamond xs.iter().any(|x| f(x))",
                "  [yes]",
                "  [no]",
            ],
        );
    }

    #[test]
    fn a_decision_stands_before_and_a_block_is_read_as_if_its_braces_were_not_there() {
        check_condition(
            "if a { b(1) } else { c }",
            &["diamond a", "  [yes]", "    cube b (b)", "  [no]"],
            "diamond if a { b(1) } else { c }",
        );
        check_condition(
            "{ let g = lock(1); g.ok() }",
            &["cube lock = g (lock)"],
            "diamond { let g = lock(1); g.ok() } (ok)",
        );
        check_condition(
            "a.ok_or(E)? > 1",
            &["diamond a.ok_or(E) ? (ok_or)", "  [none] leaves"],
            "diamond a.ok_or(E)? > 1",
        );
        check(
            "match { f(1); g(2) } { A => {} }",
            &["cube f (f)", "diamond { f(1); g(2) } (g)", "  [A]"],
        );
    }

    /// D-179, 6: the call if there is one for it, whatever stands first.
    #[test]
    fn a_question_mark_in_a_step_leaves_the_call_or_a_callback() {
        use Leaves::*;
        for (body, leaves) in [
            ("f(1);", vec![None]),
            ("f(1)?;", vec![Some(Call)]),
            ("f(x?);", vec![Some(Call)]),
            ("f(|| x?);", vec![Some(Callback)]),
            ("f(async { x? });", vec![Some(Callback)]),
            ("f(gen { x?; });", vec![Some(Callback)]),
            ("f(|| || x?);", vec![Some(Callback)]),
            ("f(x?, || x?);", vec![Some(Call)]),
            ("f(|| x?, x?);", vec![Some(Call)]),
            ("f(|| x?)?;", vec![Some(Call)]),
            ("f(|| x?, 1);", vec![Some(Callback)]),
            // One in a Function of its own doesn't run here.
            ("f({ fn g() { x?; } 1 });", vec![None]),
            ("f({ fn g() { || x?; } 1 });", vec![None]),
            ("f(|| { fn g() { x?; } 1 });", vec![None]),
            ("f({ fn g() { x?; } x? });", vec![Some(Call)]),
            // Each step has those of its own text.
            ("f(|| g(x?));", vec![None, Some(Callback)]),
            ("f(async { g(1)? });", vec![Some(Callback), None]),
            ("f(|| g(1), x?);", vec![Some(Call), None]),
            ("f(|| g(|| x?));", vec![None, Some(Callback)]),
            ("loop { f(x?); }", vec![None, Some(Call)]),
        ] {
            let opened = inside(body);
            let may_leave: Vec<_> = opened.in_order().map(|step| step.may_leave).collect();
            assert_eq!(may_leave, leaves, "{body}");
        }
        let method = "impl A { fn f(&self) { g(x?); } }";
        let opened = open(method, "A::f").unwrap();
        assert_eq!(opened.steps()[0].may_leave, Some(Call));
    }

    #[test]
    fn a_question_mark_in_it_may_leave() {
        check_condition("f(1)?", &[], "diamond f(1)? ? (f)");
        check_condition("a?", &[], "diamond a? ?");
        check("if a { b? }", &["diamond a", "  [yes]", "  [no]"]);
        check("while a? { }", &["loop while a? ?"]);
        check("match a { b if b? => {} }", &["diamond a", "  [b if b?]"]);
    }
}

/// Where the values come from (D-119, D-172).
///
/// Each step is a line: its name, and behind a colon what it uses, first what goes in and then the
/// steps, each by its name.
mod what_a_step_uses {
    use super::*;

    fn used(inside: &Inside) -> Vec<String> {
        let steps: Vec<_> = inside.in_order().collect();
        let name = |source: &Source| match source {
            Source::Input(input) => &inside.takes()[input.get() as usize - 1].name,
            Source::Step(step) => &steps[step.get() as usize - 1].name,
        };
        let line = |step: &&InnerStep| {
            let line = format!("{}: {}", step.name, joined(step.uses.iter().map(name)));
            line.trim_end().to_owned()
        };
        steps.iter().map(line).collect()
    }

    /// The same, with what only the closures of a step name in brackets (D-180).
    fn marked(inside: &Inside) -> Vec<String> {
        let steps: Vec<_> = inside.in_order().collect();
        let name = |source: &Source| match source {
            Source::Input(input) => &inside.takes()[input.get() as usize - 1].name,
            Source::Step(step) => &steps[step.get() as usize - 1].name,
        };
        let line = |step: &&InnerStep| {
            let used =
                step.uses
                    .iter()
                    .map(|source| match step.only_in_closures.contains(source) {
                        true => format!("({})", name(source)),
                        false => name(source).to_string(),
                    });
            let used: Vec<_> = used.collect();
            let line = format!("{}: {}", step.name, used.join(", "));
            line.trim_end().to_owned()
        };
        steps.iter().map(line).collect()
    }

    /// In a Function with these inputs.
    #[track_caller]
    fn check(body: &str, expected: &[&str]) {
        let source = format!("fn t(self, a: A, b: B, c: C, xs: X) {{\n{body}\n}}");
        assert_eq!(used(&open(source, "t").unwrap()), expected, "{body}");
    }

    #[test]
    fn claims_for_routed_before_and_after_565() {
        use super::claims_for_routed::{BASE, HEAD};
        assert_eq!(
            used(&open(BASE, "claims_for_routed").unwrap()),
            [
                "!ctx.token_scopes.allows(required): ctx, spec",
                "missing_scope: spec",
                "filter: ctx, spec",
                "scope.motif() == audience: spec, filter",
                "checked_add · and_then: now",
                "ScopeClaims::new: ctx, spec, now, filter, checked_add · and_then",
            ]
        );
        assert_eq!(
            used(&open(HEAD, "claims_for_routed").unwrap()),
            [
                "!ctx.token_scopes.allows(required): ctx, spec",
                "missing_scope: spec",
                "checked_add · and_then: now",
                "std::iter::once: spec",
                "ScopeClaims::new: ctx, spec, now, checked_add · and_then, std::iter::once",
            ]
        );
    }

    #[test]
    fn a_step_uses_each_input_and_each_step_that_gave_a_value_named_in_its_code() {
        check("f(a);", &["f: a"]);
        check("f(b, a, b);", &["f: a, b"]);
        check("f(1);", &["f:"]);
        check("self.go(a);", &["go: self, a"]);
        check("self.b.go(1);", &["go: self"]);
        check("f(self);", &["f: self"]);
        check("a.b.go(c.d(), &mut b, !1);", &["go: a, b, c"]);
        check("let x = f(a); g(x, b);", &["f: a", "g: b, f"]);
        check("f(S { a, b: c, ..b });", &["f: a, b, c"]);
        check("f([a, 1], (b,), a[c]);", &["f: a, b, c"]);
        check("f(a as u8, *b, -c);", &["f: a, b, c"]);
        check("f(return a);", &["f:"]);
        check("let x = a + g(b) * c;", &["a + g(b) * c: a, b, c"]);
        check("let x = (a + b)[c];", &["(a + b)[c]: a, b, c"]);
        check(
            "let x = (a + b)[f(c)];",
            &["f: c", "(a + b)[f(c)]: a, b, f"],
        );
        check("a.go()[b].on(c);", &["on: a, b, c"]);
        check("(a.b)(c);", &["(a.b): a, c"]);
    }

    #[test]
    fn a_name_that_is_not_bound_or_stands_in_a_macro_gives_no_line() {
        check("f(MOST, d, S::A, a::b);", &["f:"]);
        check("S { a: 1 }.go(1);", &["go:"]);
        check("f(x.a, a.x);", &["f: a"]);
        check("x.a(1);", &["a:"]);
        check("a::f::<b>(1);", &["a::f:"]);
        check("f(m!(a), 1 as a);", &["f:"]);
        check("m!(a);", &["m!:"]);
        check("let x = m!(a)[b]; f(x);", &["m!: b", "f: m!"]);
        check("fn g(a: u8) { h(a) }", &[]);
        check("let x: [u8; a] = f(b);", &["f: b"]);
    }

    #[test]
    fn a_bare_name_that_is_called_is_used_if_it_is_bound() {
        check("a(1);", &["a: a"]);
        check("let g = f(a); g(b);", &["f: a", "g: b, f"]);
        check(
            "let g = |x| f(x, a); g(b);",
            &["closure: a", "f: a, closure", "g: b, closure"],
        );
        check("let g = |x| x.y; h(g);", &["h:"]);
        check("let g = || a.b; h(g);", &["h: a"]);
    }

    #[test]
    fn a_step_that_is_given_to_another_is_used_by_it() {
        check("f(g(a), h(b));", &["g: a", "h: b", "f: g, h"]);
        check("f(S { x: g(a) });", &["g: a", "f: g"]);
        check("f(xs.iter().any(g));", &["any: xs", "f: any"]);
        check("f({ g(a); h(b) });", &["g: a", "h: b", "f: h"]);
        check("f({ g(a); b });", &["g: a", "f: b"]);
        check("f(if a { g(b) } else { c });", &["a: a", "g: b", "f: a"]);
        check("f(|| g(a));", &["f: a", "g: a"]);
        check("f(a.ok_or(b)?);", &["a.ok_or(b): a, b", "f: a.ok_or(b)"]);
        check("f(Some(g(a)), Box::new(b));", &["g: a", "f: b, g"]);
    }

    #[test]
    fn a_step_of_a_cut_chain_uses_the_one_before_it() {
        check(
            "load(a).iter().map(f).filter(b).go(c).on();",
            &["load: a", "map: load", "filter: b, map", "go: c, filter"],
        );
        check(
            "xs.iter().map(f).max().unwrap_or(b);",
            &["map: xs", "max: b, map"],
        );
        check(
            "xs.iter().max().unwrap_or(f(b)).c;",
            &["f: b", "max: xs, f"],
        );
        check(
            "rows(a)[g(b)].iter().max();",
            &["g: b", "rows: a, g", "max: rows"],
        );
        check(
            "rows(a)[g(b)][c].count();",
            &["rows: a", "g: b", "count: c, rows, g"],
        );
    }

    #[test]
    fn a_list_call_in_a_condition_uses_what_the_part_before_it_was_read_from() {
        check(
            "if load(a).iter().any(b) { }",
            &["any: a, b", "load(a).iter().any(b): a, any"],
        );
        check(
            "if rows(a)[g(b)].count() > c { }",
            &[
                "g: b",
                "count: a, g",
                "rows(a)[g(b)].count() > c: a, c, count",
            ],
        );
        check(
            "if load(a).iter().max().is(b) { }",
            &["max: a", "load(a).iter().max().is(b): a, b, max"],
        );
        check(
            "if xs.iter().any(a) && f(b) { }",
            &["any: a, xs", "xs.iter().any(a) && f(b): b, any"],
        );
        check("if f(g(a)) { }", &["f(g(a)): a"]);
        check(
            "if f(if a { b } else { c }) { }",
            &["a: a", "f(if a { b } else { c }): a"],
        );
        check(
            "let x = load(a).iter().max() + b;",
            &["max: a", "load(a).iter().max() + b: a, b, max"],
        );
        // What `load` was given a closure for has the condition's own step in it.
        check(
            "if load(|x| g(x, a)).iter().skip(f(b)).any(c) { }",
            &[
                "f: b",
                "skip: a, f",
                "any: c, skip",
                "load(|x| g(x, a)).iter().skip(f(b)).any(c): a, any",
                "g: a, load(|x| g(x, a)).iter().skip(f(b)).any(c)",
            ],
        );
    }

    #[test]
    fn what_a_closure_names_is_used_by_the_step_it_is_given_to_at_any_depth() {
        check("xs.iter().map(|x| g(x, a));", &["map: a, xs", "g: a, map"]);
        check(
            "f(|x| g(|y| h(x, y, a)));",
            &["f: a", "g: a, f", "h: a, f, g"],
        );
        check(
            "f(|x| { let y = g(x); h(y, b) });",
            &["f: b", "g: f", "h: b, g"],
        );
        check(
            "f(|x| if x { g(a) } else { b });",
            &["f: a, b", "x: f", "g: a"],
        );
        check(
            "f(|x| for y in a { g(y, b) });",
            &["f: a, b", "for y in a: a", "g: b, for y in a"],
        );
        check("f(a, |x| x.y).z(|x| x);", &["f · z: a"]);
        check(
            "f(|x| g(x)).z(|y| h(y));",
            &["f · z:", "g: f · z", "h: f · z"],
        );
        check(
            "a.ok_or_else(|| f(b))?;",
            &["a.ok_or_else(|| f(b)): a, b", "f: b"],
        );
        check(
            "a.unwrap_or_else(|e| f(e, b)).c;",
            &["unwrap_or_else: a, b", "f: b, unwrap_or_else"],
        );
        check("let x = a.unwrap_or_else(|e| e.b); f(x);", &["f: a"]);
        check("let x = a.unwrap_or_else(|| b); f(x);", &["f: a, b"]);
        check(
            "xs.iter().max().unwrap_or_else(|| f(b));",
            &["max: xs", "unwrap_or_else: b, max", "f: b"],
        );
        check("|| f(a);", &["closure: a", "f: a"]);
        check(
            "let x = (|| f(a))[g(b)]; h(x);",
            &["g: b", "closure: a, g", "f: a", "h: closure"],
        );
        check("f(async move { g(a).await });", &["g: a", "f: g"]);
    }

    #[test]
    fn a_step_says_what_only_its_closures_name() {
        let check = |body: &str, expected: &[&str]| {
            let source = format!("fn t(self, a: A, b: B, c: C, xs: X) {{\n{body}\n}}");
            assert_eq!(marked(&open(source, "t").unwrap()), expected, "{body}");
        };
        check(
            "xs.iter().map(|x| g(x, a));",
            &["map: (a), xs", "g: a, map"],
        );
        check(
            "pick(b, |x| g(x, a, b));",
            &["pick: (a), b", "g: a, b, pick"],
        );
        // What a closure hands back is named in it too, and so is all that belongs to no step.
        check("f(|| { g(a); b });", &["f: (a), (b)", "g: a"]);
        check("f(c, async { g(a); b });", &["g: a", "f: b, c"]);
        // Without a step in the closures there is none that asks.
        check("f(a, |x| x.go(b).c);", &["f: a, (b)", "go: b, f"]);
        check("f(a, |x| x[b]);", &["f: a, b"]);
        // One closure in another, and each step has its own.
        check(
            "f(a, |x| g(b, |y| h(y, c)));",
            &["f: a, (b), (c)", "g: b, (c)", "h: c, g"],
        );
        check(
            "f(|x| g(a, |y| h(a))); p(a);",
            &["f: (a)", "g: a", "h: a", "p: a"],
        );
        check(
            "f(|x| g(x, a)); p(b, |y| h(y));",
            &["f: (a)", "g: a, f", "p: b", "h: p"],
        );
        // Two closures in one chain are given to the one step.
        check(
            "f(|x| g(x, a)).then(|y| h(y, b)).on(c);",
            &[
                "f · then · on: (a), (b), c",
                "g: a, f · then · on",
                "h: b, f · then · on",
            ],
        );
        // One that has a name is read where it is written, and again where that is given on.
        check(
            "let k = |x| g(x, a); f(k, |y| h(y, b));",
            &[
                "closure: (a)",
                "g: a, closure",
                "f: (b), closure",
                "h: b, f",
            ],
        );
        check(
            "let k = |x| x[a]; f(k, |y| h(y, a, b));",
            &["f: a, (b)", "h: a, b, f"],
        );
        // What it was read from before, by another name.
        check(
            "let n = (a, b); f(n, |x| g(x, b, c));",
            &["f: a, b, (c)", "g: b, c, f"],
        );
        check(
            "let n = p(a); f(b, |x| g(x, n));",
            &["p: a", "f: b, (p)", "g: p, f"],
        );
    }

    #[test]
    fn a_decision_and_a_loop_say_it_of_the_closures_in_what_they_ask() {
        let check = |body: &str, expected: &[&str]| {
            let source = format!("fn t(self, a: A, b: B, c: C, xs: X) {{\n{body}\n}}");
            assert_eq!(marked(&open(source, "t").unwrap()), expected, "{body}");
        };
        check(
            "match a.and_then(|x| g(x, b)) { S(y) => h(y), _ => p(c) }",
            &[
                "a.and_then(|x| g(x, b)): a, (b)",
                "g: b, a.and_then(|x| g(x, b))",
                "h: a.and_then(|x| g(x, b))",
                "p: c",
            ],
        );
        check(
            "while let S(y) = a.next(|x| g(x, b)) { h(y, c); }",
            &[
                "while let S(y) = a.next(|x| g(x, b)): a, (b)",
                "g: b, while let S(y) = a.next(|x| g(x, b))",
                "h: c, while let S(y) = a.next(|x| g(x, b))",
            ],
        );
        // The first closure's name comes to `any` by the value, and not by a closure of its own.
        check(
            "if a.open(|q| g(q, b)).iter().any(|x| h(x, c)) { p(a); }",
            &[
                "any: a, b, (c)",
                "h: c, any",
                "a.open(|q| g(q, b)).iter().any(|x| h(x, c)): a, (b), any",
                "g: b, a.open(|q| g(q, b)).iter().any(|x| h(x, c))",
                "p: a",
            ],
        );
        // This closure is a way, so none is left that asks.
        check(
            "a.ok_or_else(|| missing(c))?;",
            &["a.ok_or_else(|| missing(c)): a, c", "missing: c"],
        );
        // What stands on a way or in the body is no closure's.
        check("if a { g(b) }", &["a: a", "g: b"]);
        check(
            "for x in a { g(x, b); }",
            &["for x in a: a", "g: b, for x in a"],
        );
        // A list call in the condition is a step of its own, and its closure is its own.
        check(
            "if let S(x) = a && x.iter().any(|y| g(y, b)) { h(c); }",
            &[
                "any: a, (b)",
                "g: b, any",
                "let S(x) = a && x.iter().any(|y| g(y, b)): a, any",
                "h: c",
            ],
        );
        check(
            "if xs.iter().any(|x| g(x, a)) { h(b); }",
            &[
                "any: (a), xs",
                "g: a, any",
                "xs.iter().any(|x| g(x, a)): any",
                "h: b",
            ],
        );
    }

    #[test]
    fn a_value_that_is_left_out_passes_on_what_it_was_read_from() {
        check("let x = a.b; f(x);", &["f: a"]);
        check(
            "let x = a.b(); let y = &x.c; let z = Some(y); f(z);",
            &["f: a"],
        );
        check(
            "let x = (a, g(b)); let y = [x, c]; f(y);",
            &["g: b", "f: a, c, g"],
        );
        check("let x = xs[a]; f(x);", &["f: a, xs"]);
        check("let x = xs[g(a)]; f(x);", &["g: a", "f: xs, g"]);
        check("let x = { g(a); b }; f(x);", &["g: a", "f: b"]);
        check("let x = { let y = g(a); y.b }; f(x);", &["g: a", "f: g"]);
        check("let x = 1; f(x);", &["f:"]);
        check("let x = match a { }; f(x);", &["f: a"]);
        let mut body = "let x = a;".to_owned();
        body += &"let x = x.b();".repeat(1_000);
        check(&(body + "f(x);"), &["f: a"]);
    }

    #[test]
    fn a_name_bound_to_a_decision_or_a_loop_leads_to_that_alone() {
        check(
            "let x = if a { f(b) } else { c }; g(x);",
            &["a: a", "f: b", "g: a"],
        );
        check(
            "let x = loop { break f(a); }; g(x);",
            &["loop:", "f: a", "g: loop"],
        );
        check(
            "let x = (match a { _ => b })[c]; g(x);",
            &["a: a", "g: c, a"],
        );
    }

    #[test]
    fn the_nearer_of_two_names_counts_and_none_outside_its_block() {
        check(
            "let x = f(a); let x = g(b); h(x);",
            &["f: a", "g: b", "h: g"],
        );
        check("let a = f(1); g(a);", &["f:", "g: f"]);
        check("let a = f(a); g(a);", &["f: a", "g: f"]);
        check("let a = a.trim(); g(a);", &["g: a"]);
        check("let a = 1; g(a);", &["g:"]);
        check("let a; g(a);", &["g:"]);
        check(
            "let x = f(a); { let x = g(b); p(x); } h(x);",
            &["f: a", "g: b", "p: g", "h: f"],
        );
        check("{ let x = f(a); } g(x);", &["f: a", "g:"]);
        check("{ let a = f(b); let a = 1; } g(a);", &["f: b", "g: a"]);
        check("unsafe { let a = f(b); } g(a);", &["f: b", "g: a"]);
        check("f(|a| g(a), a);", &["f: a", "g: f"]);
        check("f(|a: A| g(a), a);", &["f: a", "g: f"]);
        check("let a(x) = b; g(a);", &["g: a"]);
        check("f(|a, b| g(a, b)); g(a);", &["f:", "g: f", "g: a"]);
        check("f(|x| { let a = g(x); }); h(a);", &["f:", "g: f", "h: a"]);
        check(
            "for a in b { g(a); } h(a);",
            &["for a in b: b", "g: for a in b", "h: a"],
        );
        check(
            "for x in b { let a = g(x); } h(a);",
            &["for x in b: b", "g: for x in b", "h: a"],
        );
        check("if b { let a = f(1); } g(a);", &["b: b", "f:", "g: a"]);
        check(
            "while b { let a = f(1); } g(a);",
            &["while b: b", "f:", "g: a"],
        );
        check(
            "match b { _ => { let a = f(1); } } g(a);",
            &["b: b", "f:", "g: a"],
        );
    }

    #[test]
    fn a_name_that_a_decision_binds_leads_to_it_in_its_way_alone() {
        check(
            "match b { S(a) => f(a), _ => g(a) }",
            &["b: b", "f: b", "g: a"],
        );
        check(
            "match f(b) { (a, c) => g(c), x => h(x), NONE => p(a) } q(c);",
            &["f(b): b", "g: f(b)", "h: f(b)", "p: a", "q: c"],
        );
        check(
            "if let Some(a) = b { f(a) } else { g(a) } h(a);",
            &["let Some(a) = b: b", "f: let Some(a) = b", "g: a", "h: a"],
        );
        check(
            "while let Some(a) = b { f(a) } g(a);",
            &[
                "while let Some(a) = b: b",
                "f: while let Some(a) = b",
                "g: a",
            ],
        );
        check(
            "if let Some(a) = b { if let S(c) = a { f(a, c) } }",
            &[
                "let Some(a) = b: b",
                "let S(c) = a: let Some(a) = b",
                "f: let Some(a) = b, let S(c) = a",
            ],
        );
        check("if let a = f(b) { }", &["let a = f(b): b"]);
        check(
            "let x = match a { S(b) => b, _ => c }; f(x);",
            &["a: a", "f: a"],
        );
    }

    #[test]
    fn a_guard_uses_what_its_names_and_the_value_were_read_from() {
        // The diamond doesn't use itself.
        check(
            "match a { Some(s) if b.contains(s) => g(s), _ => h(1) }",
            &["a: a, b", "g: a", "h:"],
        );
        check(
            "match a { Some(s) if xs.iter().any(|x| x.is(s)) => g(s), _ => h(1) }",
            &["any: a, xs", "is: a, any", "a: a, any", "g: a", "h:"],
        );
        // An outer one with that name isn't meant.
        check(
            "match a { Some(b) if xs.go(b) => g(b), _ => h(b) }",
            &["a: a, xs", "g: a", "h: b"],
        );
        check(
            "match a { Some(b) if xs.iter().any(|x| x.is(b)) => g(1), _ => h(b) }",
            &["any: a, xs", "is: a, any", "a: a, any", "g:", "h: b"],
        );
        // `any` and `same` stand before the diamond that has `order`.
        check(
            "match xs.binary_search_by(|x| order(x)) { \
             Ok(i) if a.iter().any(|a| same(a, i)) => g(i), _ => h(a) }",
            &[
                "any: a, xs",
                "same: xs, any",
                "xs.binary_search_by(|x| order(x)): xs, any",
                "order: xs.binary_search_by(|x| order(x))",
                "g: xs.binary_search_by(|x| order(x))",
                "h: a",
            ],
        );
        check(
            "match b { x if let S(a) = xs => f(a, x), _ => g(a) }",
            &["b: b, xs", "f: b", "g: a"],
        );
        check(
            "match b { x if let S(y) = x && c.iter().any(y) => f(y), _ => g(1) }",
            &["any: b, c", "b: b, any", "f: b", "g:"],
        );
        check(
            "match b { _ if let S(a) = xs && let c = 1 => f(a, c), _ => g(a, c) }",
            &["b: b, xs", "f: b", "g: a, c"],
        );
        // What a guard names is not what the value was read from, for it and for the next ones.
        check(
            "match a { Some(s) if s.k(b) => 1, Some(t) if xs.iter().any(t) => 2, _ => 3 }",
            &["any: a, xs", "a: a, b, any"],
        );
        check(
            "match a { Some(s) if c.has(b) && xs.iter().any(s) => 1, _ => 2 }",
            &["any: a, xs", "a: a, b, c, any"],
        );
        // The names of one guard mean nothing in the next one.
        check(
            "match b { a if a.c => f(a), _ if xs.iter().any(a) => g(a), _ => h(1) }",
            &["any: a, xs", "b: b, any", "f: b", "g: a", "h:"],
        );
        // One in a condition of its own keeps its names to itself.
        check(
            "match b { _ if let a = xs => f(1), _ if a.c => g(1), _ => h(1) }",
            &["b: a, b, xs", "f:", "g:", "h:"],
        );
    }

    #[test]
    fn a_name_in_a_condition_leads_to_its_value_there_and_to_the_diamond_behind_it() {
        check(
            "if let Some(x) = a && let Some(y) = x.b && xs.iter().any(y) { f(x, y) }",
            &[
                "any: a, xs",
                "let Some(x) = a && let Some(y) = x.b && xs.iter().any(y): a, any",
                "f: let Some(x) = a && let Some(y) = x.b && xs.iter().any(y)",
            ],
        );
        check(
            "if c && let S(a) = b { f(a, c) }",
            &["c && let S(a) = b: b, c", "f: c, c && let S(a) = b"],
        );
        check(
            "while let Some(x) = a.pop() && b.iter().any(x) { f(x) } g(x);",
            &[
                "any: a, b",
                "while let Some(x) = a.pop() && b.iter().any(x): a, any",
                "f: while let Some(x) = a.pop() && b.iter().any(x)",
                "g:",
            ],
        );
        check(
            "if let Some(a) = a && f(a) { g(a) } h(a);",
            &[
                "let Some(a) = a && f(a): a",
                "g: let Some(a) = a && f(a)",
                "h: a",
            ],
        );
        check(
            "if let Some(b) = g(a) && h(b) { f(b) } else { p(b) }",
            &[
                "let Some(b) = g(a) && h(b): a",
                "f: let Some(b) = g(a) && h(b)",
                "p: b",
            ],
        );
        check(
            "let s = f(c); if let Some(s) = pick(a, |x| good(x)) && b.iter().any(|y| same(y, s)) { }",
            &[
                "f: c",
                "any: a, b",
                "same: a, any",
                "let Some(s) = pick(a, |x| good(x)) && b.iter().any(|y| same(y, s)): a, any",
                "good: let Some(s) = pick(a, |x| good(x)) && b.iter().any(|y| same(y, s))",
            ],
        );
        // `f` and `any` are read for the diamond, and `s` was read from something in it.
        check(
            "if let Some(s) = pick(a, |x| good(x)) && b.iter().skip(f(s)).any(|y| same(y, s)) { }",
            &[
                "f: a",
                "skip: b, f",
                "any: a, skip",
                "same: a, any",
                "let Some(s) = pick(a, |x| good(x)) && b.iter().skip(f(s)).any(|y| same(y, s)): \
                 a, any",
                "good: let Some(s) = pick(a, |x| good(x)) \
                 && b.iter().skip(f(s)).any(|y| same(y, s))",
            ],
        );
    }

    /// `P` is a pattern with the names `m` and `n`, and no other.
    #[test]
    fn each_name_in_a_pattern_leads_to_the_step_that_gave_the_value() {
        for pattern in [
            "(m, n)",
            "Some((m, n))",
            "a::S(m, n)",
            "S::<c>(m, n)",
            "S { m, n }",
            "S { m, c: n, .. }",
            "S { mut m, ref n }",
            "a::S { m: Some(m), ref mut n }",
            "(mut m, ref n)",
            "[m, .., ref mut n]",
            "[m, n @ ..]",
            "&(m, &mut n)",
            "m @ Some(n)",
            "m @ S { n, .. }",
            "(m, 1..=2, NONE, n, _)",
            "(m, c::d, n)",
            "[S(m, n) | T(n, m)]",
        ] {
            let used = |body: String| {
                let source = format!("fn t(c: C) {{ {body} }}");
                used(&open(&source, "t").unwrap())
            };
            let body = format!("let {pattern} = f(1); g(m); g(n); h(c); h(NONE); h(d);");
            assert_eq!(
                used(body),
                ["f:", "g: f", "g: f", "h: c", "h:", "h:"],
                "{pattern}"
            );
            let body = format!("f(|{pattern}| {{ g(m); g(n); h(c); }});");
            assert_eq!(used(body), ["f: c", "g: f", "g: f", "h: c"], "{pattern}");
            let body = format!("for {pattern} in f(1) {{ g(m); g(n); h(c); }}");
            let each = &used(body)[1..];
            assert!(each[0].ends_with("f(1): f"), "{each:?}");
            let each = each[1..].iter().map(|line| line.split_once(": ").unwrap());
            let each: Vec<_> = each.map(|(_, used)| used.starts_with("for ")).collect();
            assert_eq!(each, [true, true, false], "{pattern}");
        }
    }

    #[test]
    fn each_name_in_what_goes_in_leads_there() {
        let source = "fn t((a, S { b, .. }): P, mut c: C, _: D, #[x] d: E, &e: &F) { \
                      f(b); g(c); h(d); i(a, e); }";
        assert_eq!(
            used(&open(source, "t").unwrap()),
            [
                "f: (a, S { b, .. })",
                "g: c",
                "h: d",
                "i: (a, S { b, .. }), &e"
            ]
        );
        let source = "impl T { fn t(&mut self, a: A) { self.go(1); f(a); } }";
        assert_eq!(used(&open(source, "T::t").unwrap()), ["go: self", "f: a"]);
    }

    #[test]
    fn a_let_else_uses_the_value_and_its_names_lead_to_what_gave_it() {
        check(
            "let Some(x) = f(a) else { return g(b); }; h(x);",
            &["f: a", "Some(x): f", "g: b", "h: f"],
        );
        check(
            "let Some(a) = a.b else { return g(a); }; h(a);",
            &["Some(a): a", "g: a", "h: a"],
        );
    }

    #[test]
    fn a_loop_uses_what_it_goes_through_and_what_its_header_names() {
        check(
            "for x in f(a) { g(x) }",
            &["f: a", "for x in f(a): f", "g: for x in f(a)"],
        );
        check("for x in a..b.len() { }", &["for x in a..b.len(): a, b"]);
        check("while a.b(c) { f(b) }", &["while a.b(c): a, c", "f: b"]);
        check("while let S = a + b { }", &["while let S = a + b: a, b"]);
        check(
            "while xs.iter().any(a) { }",
            &["any: a, xs", "while xs.iter().any(a): any"],
        );
        check("loop { f(a) }", &["loop:", "f: a"]);
    }

    #[test]
    fn a_match_uses_its_value_and_what_its_guards_name() {
        check(
            "match f(a) { S if b.go(c) => g(1), _ => h(xs) }",
            &["f(a): a, b, c", "g:", "h: xs"],
        );
    }

    #[test]
    fn an_assignment_uses_its_right_side_and_what_else_its_left_side_names() {
        check("x = a;", &["x =: a"]);
        check("a = b;", &["a =: b"]);
        check("(a) = b;", &["(a) =: b"]);
        check("(a, _) = b;", &["(a, _) =: b"]);
        check("[a, c.b] = b;", &["[a, c.b] =: b, c"]);
        check("S { a, x: c } = b;", &["S { a, x: c } =: b"]);
        check("Some(a) = b;", &["Some(a) =: b"]);
        check("xs[(a, c).a] = b;", &["xs[(a, c).a] =: a, b, c, xs"]);
        check("a.b = b;", &["a.b =: a, b"]);
        check("xs[a] = b;", &["xs[a] =: a, b, xs"]);
        check("*a = b;", &["*a =: a, b"]);
        check("a += b;", &["a +=: a, b"]);
        check("a.b += f(b);", &["f: b", "a.b +=: a, f"]);
        check("a.b = f(b);", &["f: b"]);
        check("*a.entry(b) = f(c);", &["f: c", "entry: a, b"]);
        check("xs[f(a)] = b;", &["f: a", "xs[f(a)] =: b, xs, f"]);
    }

    /// The last step of a body uses these.
    #[track_caller]
    fn last(body: &str, expected: &str) {
        let source = format!("fn t(self, a: A, b: B, c: C, xs: X) {{\n{body}\n}}");
        let used = used(&open(source, "t").unwrap());
        assert_eq!(used.last().unwrap(), expected, "{body}");
    }

    #[test]
    fn a_name_that_is_assigned_again_leads_to_that_step_below_it() {
        check(
            "let mut x = f(a); g(x); x = h(b); g(x);",
            &["f: a", "g: f", "h: b", "g: h"],
        );
        check(
            "let mut x = f(a); x = g(x); h(x);",
            &["f: a", "g: f", "h: g"],
        );
        check("let x; x = f(a); g(x);", &["f: a", "g: f"]);
        check("a = b; f(a);", &["a =: b", "f: a ="]);
        check("a += b; f(a);", &["a +=: a, b", "f: a +="]);
        check("yield a + b;", &["a + b: a, b"]);
        check("if c || return b { }", &["c || return b: b, c"]);
        check("(a, b) = f(c); g(a); h(b);", &["f: c", "g: f", "h: f"]);
        check(
            "(a, [_, S { m: b }]) = f(c); g(a); h(b);",
            &["f: c", "g: f", "h: f"],
        );
        check("S { b } = f(c); g(b);", &["f: c", "g: f"]);
        check("Some(b) = f(c); g(b);", &["f: c", "g: f"]);
        check("x = f(a); g(x);", &["f: a", "g:"]);
        // The nearer one is meant, and only that.
        check(
            "let x = f(1); { let x = g(1); x = h(1); p(x); } q(x);",
            &["f:", "g:", "h:", "p: h", "q: f"],
        );
        check("{ a = f(1); } g(a);", &["f:", "g: f"]);
        // A value that is left out keeps what it was read from.
        check("let y = a.b; a = f(1); g(y);", &["f:", "g: a"]);
    }

    #[test]
    fn a_change_inside_a_value_changes_nothing() {
        last("a.b = f(1); g(a);", "g: a");
        last("a[0] = f(1); g(a);", "g: a");
        last("*a = f(1); g(a);", "g: a");
        last("a.push(f(1)); g(a);", "g: a");
        last("f(&mut a); g(a);", "g: a");
        last("a.b += 1; g(a);", "g: a");
    }

    #[test]
    fn behind_a_decision_a_name_has_the_value_of_each_way_that_goes_on() {
        let x = "let mut x = f(1);";
        last(&format!("{x} if c {{ x = g(1); }} h(x);"), "h: f, g");
        last(
            &format!("{x} if c {{ x = g(1); }} else {{ x = p(1); }} h(x);"),
            "h: g, p",
        );
        last(
            &format!("{x} if c {{ x = g(1); }} else {{ p(1); }} h(x);"),
            "h: f, g",
        );
        last(&format!("{x} if c {{ x = g(1); return; }} h(x);"), "h: f");
        last(
            &format!("{x} if c {{ x = g(1); }} else {{ return; }} h(x);"),
            "h: g",
        );
        last(
            &format!("{x} if c {{ x = g(1); if a {{ return 1; }} else {{ return 2; }} }} h(x);"),
            "h: f",
        );
        last(
            &format!("{x} match a {{ 1 => x = g(1), 2 => {{ x = p(1); }}, _ => return }} h(x);"),
            "h: g, p",
        );
        last(
            &format!("{x} match a {{ 1 => x = g(1), 2 => {{ x = p(1); }}, _ => {{}} }} h(x);"),
            "h: f, g, p",
        );
        // In the ways themselves, and in what a way does behind its assignment.
        check(
            "let x = f(1); if c { x = g(1); h(x); } else { p(x); }",
            &["f:", "c: c", "g:", "h: g", "p: f"],
        );
        last(
            &format!("{x} if c {{ if b {{ x = g(1); }} else {{ x = p(1); }} }} h(x);"),
            "h: f, g, p",
        );
        last(
            &format!("{x} let S = a else {{ x = g(1); return; }}; h(x);"),
            "h: f",
        );
        last(
            &format!("'a: {{ {x} let S = a else {{ x = g(1); break 'a; }}; h(x); }}"),
            "h: f",
        );
        last(
            &format!("{x} if c {{ let S = a else {{ return; }}; x = g(1); }} h(x);"),
            "h: f, g",
        );
        // A macro isn't seen.
        last(
            &format!("{x} if c {{ x = g(1); panic!() }} h(x);"),
            "h: f, g",
        );
        // Behind all ways that leave nothing is reached, and it is read all the same.
        last(
            &format!("{x} if c {{ return; }} else {{ return; }} h(x);"),
            "h: f",
        );
    }

    #[test]
    fn behind_a_loop_a_name_has_what_it_can_have_when_the_loop_is_left() {
        let x = "let mut x = f(1);";
        // A way that may leave what was there before the round, first and last.
        for (one, other) in [("p", "q"), ("q", "p")] {
            let ways = ["x = p(1);", "if b { x = q(1); }"];
            let [yes, no] = if one == "p" { ways } else { [ways[1], ways[0]] };
            let body = format!(
                "{x} loop {{ if a {{ {yes} }} else {{ {no} }} if c {{ break; }} x = g(1); }} h(x);"
            );
            last(&body, &format!("h: f, {one}, {other}, g"));
        }
        last(
            &format!("{x} loop {{ x = p(1); if c {{ break; }} x = g(1); }} h(x);"),
            "h: p",
        );
        last(
            &format!("{x} loop {{ if c {{ break; }} x = g(1); }} h(x);"),
            "h: f, g",
        );
        last(
            &format!("{x} loop {{ if b {{ x = p(1); }} if c {{ break; }} x = g(1); }} h(x);"),
            "h: f, p, g",
        );
        last(&format!("{x} while c {{ x = g(1); }} h(x);"), "h: f, g");
        last(&format!("{x} for y in a {{ x = g(1); }} h(x);"), "h: f, g");
        last(
            &format!("{x} for y in a {{ x = p(1); if c {{ continue; }} x = g(1); }} h(x);"),
            "h: f, p, g",
        );
        last(
            &format!(
                "{x} loop {{ if b {{ break; }} x = p(1); if c {{ continue; }} x = g(1); }} h(x);"
            ),
            "h: f, p, g",
        );
        last(
            &format!("{x} for y in a {{ x = p(1); if c {{ return; }} x = g(1); }} h(x);"),
            "h: f, g",
        );
        last(
            &format!("{x} for y in a {{ x = p(1); if c {{ break; }} x = g(1); }} h(x);"),
            "h: f, p, g",
        );
        last(&format!("{x} loop {{ x = p(1); break; }} h(x);"), "h: p");
        last(
            &format!("{x} loop {{ x = p(1); break g(x); }} h(x);"),
            "h: p",
        );
        // Behind a loop that nothing leaves.
        last(
            &format!("{x} if c {{ x = g(1); loop {{ }} }} h(x);"),
            "h: f",
        );
        // In the loop itself, rounds aren't followed.
        check(
            "let mut cur = f(1); let mut prev = 1; loop { prev = cur; cur = g(1); } ",
            &["f:", "loop:", "prev =: f", "g:"],
        );
        check(
            "let mut cur = f(1); let mut prev = 1; while c { prev = cur; cur = g(1); } h(prev);",
            &["f:", "while c: c", "prev =: f", "g:", "h: prev ="],
        );
        check(
            "while a.b(c) { a = f(a); } g(a);",
            &["while a.b(c): a, c", "f: a", "g: a, f"],
        );
    }

    #[test]
    fn a_jump_takes_what_it_has_to_where_it_goes() {
        let x = "let mut x = f(1);";
        // A `break` leaves the innermost of two with the same label that is still open.
        last(
            &format!("{x} 'a: {{ 'a: {{ if c {{ x = g(1); break 'a; }} x = q(1); }} h(x); }}"),
            "h: g, q",
        );
        last(
            &format!(
                "{x} 'a: {{ 'a: {{ q(1); }} if c {{ x = g(1); break 'a; }} x = p(1); }} h(x);"
            ),
            "h: g, p",
        );
        last(
            &format!("{x} 'a: {{ if c {{ x = g(1); break 'a; }} x = p(1); }} h(x);"),
            "h: g, p",
        );
        // The body of D-172, 8, and one where each round starts with a value of its own.
        last(
            &format!(
                "{x} 'a: {{ for y in b {{ if c {{ break 'a; }} x = g(y); }} x = p(1); }} h(x);"
            ),
            "h: f, g, p",
        );
        last(
            &format!(
                "{x} 'a: {{ for y in b {{ x = q(1); if c {{ break 'a; }} x = g(y); }} x = p(1); }} h(x);"
            ),
            "h: q, p",
        );
        // Out of two loops: the outer one is left with what the inner one's rounds end with.
        last(
            &format!("{x} 'o: loop {{ loop {{ if c {{ break 'o; }} x = g(1); }} }} h(x);"),
            "h: f, g",
        );
        last(
            &format!(
                "{x} 'o: loop {{ x = p(1); loop {{ if c {{ break 'o; }} x = g(1); }} }} h(x);"
            ),
            "h: p, g",
        );
        last(
            &format!(
                "{x} 'o: loop {{ if b {{ break; }} loop {{ x = g(1); continue 'o; }} x = p(1); }} h(x);"
            ),
            "h: f, g",
        );
        last(
            &format!(
                "{x} 'o: while b {{ while c {{ x = g(1); if a {{ continue 'o; }} x = p(1); }} x = q(1); }} h(x);"
            ),
            "h: f, g, q",
        );
        // A `break` without a label passes a block by, and one in a closure stays there.
        last(
            &format!("{x} loop {{ 'a: {{ x = g(1); break; }} x = p(1); }} h(x);"),
            "h: g",
        );
        // Three loops deep.
        last(
            &format!(
                "{x} 'a: loop {{ loop {{ loop {{ if c {{ break 'a; }} x = g(1); }} }} }} h(x);"
            ),
            "h: f, g",
        );
        last(
            &format!(
                "{x} 'a: loop {{ x = p(1); loop {{ for y in b {{ if c {{ break 'a; }} }} x = g(1); }} }} h(x);"
            ),
            "h: p, g",
        );
    }

    #[test]
    fn a_block_with_a_label_gives_what_a_break_gives_it() {
        check(
            "let x = 'a: { q(b); if c { break 'a f(1); } g(1) }; h(x);",
            &["q: b", "c: c", "f:", "g:", "h: f, g"],
        );
        last("let x = 'a: { if c { break 'a b; } a }; h(x);", "h: a, b");
        last("let x = 'a: { loop { break 'a b; } }; h(x);", "h: b, loop");
        last("let x = 'a: { loop { break b; } a }; h(x);", "h: a");
        last("h('a: { if c { break 'a (a, b); } 1 });", "h: a, b");
    }

    #[test]
    fn a_closure_may_run_or_not_and_what_leaves_it_goes_on_behind_it() {
        let x = "let mut x = f(1);";
        last(
            &format!("{x} a.each(|y| {{ x = g(y); }}); h(x);"),
            "h: f, g",
        );
        last(
            &format!("{x} a.each(|y| {{ x = g(y); if y {{ return; }} x = p(1); }}); h(x);"),
            "h: f, g, p",
        );
        last(
            &format!("{x} a.each(|y| {{ x = g(y); q(y)?; x = p(1); }}); h(x);"),
            "h: f, g, p",
        );
        last(
            &format!("{x} a.each(|y| {{ x = g(y); y?; x = p(1); }}); h(x);"),
            "h: f, g, p",
        );
        last(
            &format!("{x} a.each(|y| {{ x = g(y); q(y); x = p(1); }}); h(x);"),
            "h: f, p",
        );
        last(
            &format!(
                "{x} a.each(|y| {{ for z in y {{ if z {{ return; }} x = g(1); }} x = p(1); }}); h(x);"
            ),
            "h: f, g, p",
        );
        last(
            &format!(
                "{x} a.each(|y| {{ for z in y {{ x = q(1); z?; x = g(1); }} x = p(1); }}); h(x);"
            ),
            "h: f, q, p",
        );
        // An `async` block runs, and is left by what leaves a closure.
        last(
            &format!("{x} async {{ x = g(1); a?; x = p(1); }}.await; h(x);"),
            "h: g, p",
        );
        last(
            &format!("{x} async {{ x = g(1); if c {{ return; }} x = p(1); }}.await; h(x);"),
            "h: g, p",
        );
        last(
            &format!("{x} gen {{ x = g(1); if c {{ return; }} x = p(1); }}; h(x);"),
            "h: g, p",
        );
        // A `?` leaves the innermost closure alone.
        last(
            &format!("{x} k(|| {{ x = g(1); m(|| {{ a?; }}); x = p(1); }}); h(x);"),
            "h: f, p",
        );
        // No other jump leaves a closure. Rust refuses this one, but a File can have it.
        last(
            &format!(
                "{x} loop {{ k(|| {{ x = g(1); break; }}); if c {{ break; }} x = p(1); }} h(x);"
            ),
            "h: f, p",
        );
        // In the Function itself what a `?` leaves with goes nowhere.
        last(&format!("{x} x = g(1); a?; x = p(1); h(x);"), "h: p");
        last(
            &format!("{x} if c {{ x = g(1); a?; x = p(1); }} h(x);"),
            "h: f, p",
        );
        // What a call is given closes over the name first and reads it then.
        check(
            "let o = a; f(|x| { o = g(x); }, h(o));",
            &["h: a", "f: h", "g: f"],
        );
        check(
            "let o = a; let y = rows(|r| { o = g(r); })[idx(o)]; p(o);",
            &["idx: a", "rows: idx", "g: rows", "p: a, g"],
        );
    }

    #[test]
    fn the_right_side_of_and_and_or_may_not_run() {
        let x = "let mut x = f(1);";
        for sign in ["&&", "||"] {
            last(
                &format!("{x} let y = c {sign} {{ x = g(1); b }}; h(x);"),
                "h: f, g",
            );
            last(
                &format!("{x} if c {sign} {{ x = g(1); b }} {{ }} h(x);"),
                "h: f, g",
            );
        }
        last(&format!("{x} let y = c + {{ x = g(1); b }}; h(x);"), "h: g");
        last(&format!("{x} let y = c..{{ x = g(1); b }}; h(x);"), "h: g");
        last(
            &format!("{x} let y = (c, {{ x = g(1); b }}); h(x);"),
            "h: g",
        );
        last(
            &format!("{x} let y = {{ x = g(1); b }} && c; h(x);"),
            "h: g",
        );
        last(
            &format!("{x} if let S = a && {{ x = g(1); b }} && {{ x = p(1); c }} {{ }} h(x);"),
            "h: f, g, p",
        );
        last(
            &format!("{x} match a {{ _ if {{ x = g(1); b }} => {{ }} _ => {{ }} }} h(x);"),
            "h: f, g",
        );
    }

    /// A Function made up at random, and what its steps use when it is run in every way it can.
    mod made_up {
        use std::collections::{BTreeMap, BTreeSet};

        use super::*;

        /// What a statement does. Names are single letters, and the first few are what goes in.
        /// Each step has its number in its text.
        #[derive(Debug, Clone)]
        enum Does {
            /// `let a = [b, c];`
            Name(char, Vec<char>),
            /// `let a = s1(b, c);`
            Step(usize, char, Vec<char>),
            /// `a = s1(b, c);`
            Assign(usize, char, Vec<char>),
            /// `s1(b, |a| { … });`
            Closure(usize, char, char, Vec<Does>),
            /// `{ … }`, with a label.
            Block(usize, Vec<Does>),
            /// `loop { … }`, with a label.
            Loop(usize, Vec<Does>),
            /// `for a in (b, 1) { … }`, with a label.
            For(usize, char, char, Vec<Does>),
            /// `if (a, 1) { … } else { … }`
            If(usize, char, Vec<Does>, Vec<Does>),
            /// `if let S(a) = (b, 1) && (a, c) { … } else { … }`, or the same as a `match`.
            Binds(usize, bool, (char, char, Vec<char>), Vec<Does>, Vec<Does>),
            /// `if (a, 1) { break 'l2; }`, to one of the parts around, or what else leaves one.
            Leap(usize, char, How, usize),
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        enum How {
            Break,
            Continue,
            Return,
            /// `s1(a)?;`
            Try,
        }

        fn body() -> impl Strategy<Value = Vec<Does>> {
            let name = || prop::sample::select(vec!['a', 'b', 'c', 'd']);
            let names = move || prop::collection::vec(name(), 0..3);
            let how = prop::sample::select(vec![
                How::Break,
                How::Break,
                How::Continue,
                How::Return,
                How::Try,
            ]);
            let leaf = prop_oneof![
                (name(), names()).prop_map(|(name, of)| Does::Name(name, of)),
                (name(), names()).prop_map(|(name, of)| Does::Step(0, name, of)),
                (name(), names()).prop_map(|(name, of)| Does::Assign(0, name, of)),
                (name(), names()).prop_map(|(name, of)| Does::Assign(0, name, of)),
                (name(), how, 0..4_usize).prop_map(|(of, how, to)| Does::Leap(0, of, how, to)),
            ];
            let one = leaf.prop_recursive(5, 30, 5, move |inner| {
                let some = || prop::collection::vec(inner.clone(), 0..5);
                let binds = || (name(), name(), names());
                prop_oneof![
                    some().prop_map(|all| Does::Block(0, all)),
                    some().prop_map(|all| Does::Loop(0, all)),
                    (name(), name(), some())
                        .prop_map(|(it, of, all)| Does::Closure(0, it, of, all)),
                    (name(), name(), some()).prop_map(|(it, of, all)| Does::For(0, it, of, all)),
                    (name(), some(), some()).prop_map(|(of, yes, no)| Does::If(0, of, yes, no)),
                    (any::<bool>(), binds(), some(), some())
                        .prop_map(|(is, binds, yes, no)| Does::Binds(0, is, binds, yes, no)),
                ]
            });
            prop::collection::vec(one, 1..8)
        }

        /// Writes the code, and gives each step its number and each jump its target.
        #[derive(Default)]
        struct Writer {
            code: String,
            count: usize,
            /// The parts around that can be left, by number, and whether they are loops.
            around: Vec<(usize, bool)>,
        }

        fn list(of: &[char]) -> String {
            of.iter().map(|name| format!("{name}, ")).collect()
        }

        impl Writer {
            fn all(&mut self, all: &mut [Does], end: &str) {
                all.iter_mut().for_each(|it| self.write(it));
                self.code += end;
            }

            fn part(&mut self, is_loop: bool, number: usize, all: &mut [Does]) {
                self.around.push((number, is_loop));
                self.all(all, "}\n");
                self.around.pop();
            }

            fn write(&mut self, does: &mut Does) {
                self.count += 1;
                let count = self.count;
                match does {
                    Does::Name(name, of) => {
                        self.code += &format!("let {name} = [{}];\n", list(of));
                    }
                    Does::Step(number, name, of) => {
                        *number = count;
                        self.code += &format!("let {name} = s{count}({});\n", list(of));
                    }
                    Does::Assign(number, name, of) => {
                        *number = count;
                        self.code += &format!("{name} = s{count}({});\n", list(of));
                    }
                    Does::Closure(number, name, of, all) => {
                        *number = count;
                        self.code += &format!("s{count}({of}, |{name}| {{\n");
                        let around = std::mem::take(&mut self.around);
                        self.all(all, "});\n");
                        self.around = around;
                    }
                    Does::Block(number, all) => {
                        *number = count;
                        self.code += &format!("'l{count}: {{\n");
                        self.part(false, count, all);
                    }
                    Does::Loop(number, all) => {
                        *number = count;
                        self.code += &format!("'l{count}: loop {{\n");
                        self.part(true, count, all);
                    }
                    Does::For(number, name, of, all) => {
                        *number = count;
                        self.code += &format!("'l{count}: for {name} in ({of}, {count}) {{\n");
                        self.part(true, count, all);
                    }
                    Does::If(number, of, yes, no) => {
                        *number = count;
                        self.code += &format!("if ({of}, {count}) {{\n");
                        self.all(yes, "} else {\n");
                        self.all(no, "}\n");
                    }
                    Does::Binds(number, is_match, (name, of, also), yes, no) => {
                        *number = count;
                        let also = list(also);
                        if *is_match {
                            self.code +=
                                &format!("match ({of}, {count}) {{ S({name}) if ({also}) => {{\n");
                            self.all(yes, "} _ => {\n");
                            self.all(no, "} }\n");
                        } else {
                            self.code +=
                                &format!("if let S({name}) = ({of}, {count}) && ({also}) {{\n");
                            self.all(yes, "} else {\n");
                            self.all(no, "}\n");
                        }
                    }
                    Does::Leap(number, of, how, to) => {
                        *number = count;
                        let fits = |it: &&(usize, bool)| *how != How::Continue || it.1;
                        let fitting: Vec<_> = self.around.iter().filter(fits).collect();
                        let target = fitting.get(*to % fitting.len().max(1));
                        if target.is_none() && *how != How::Try {
                            *how = How::Return;
                        }
                        // Without a label it is the innermost loop.
                        let innermost = self.around.iter().rfind(|it| it.1);
                        let label = target.map_or(String::new(), |target| match target {
                            target if Some(*target) == innermost => String::new(),
                            target => format!(" 'l{}", target.0),
                        });
                        *to = target.map_or(0, |target| target.0);
                        let word = match how {
                            How::Break => format!("break{label}"),
                            How::Continue => format!("continue{label}"),
                            How::Return => "return".to_owned(),
                            How::Try => {
                                self.code += &format!("s{count}({of})?;\n");
                                return;
                            }
                        };
                        self.code += &format!("if ({of}, {count}) {{ {word}; }}\n");
                    }
                }
            }
        }

        /// Each input by its letter, each step by its number.
        type Sources = BTreeSet<String>;

        /// What each name has, in each scope around.
        type State = Vec<BTreeMap<char, Sources>>;
        type States = BTreeSet<State>;

        /// Runs the code from all states that it can be in at once.
        #[derive(Default)]
        struct Run {
            /// The steps with a closure around.
            closures: Vec<usize>,
            used: BTreeMap<String, Sources>,
            /// The same without what only its closures read.
            itself: BTreeMap<String, Sources>,
            /// With what the code goes on somewhere else.
            leaps: BTreeMap<(How, usize), States>,
            /// Whether every loop around is in its first round. What a step uses is what it uses
            /// there.
            is_first: bool,
            /// Something can't be reached, or there are too many states.
            is_unfit: bool,
        }

        fn read(state: &State, name: char) -> Sources {
            let bound = state.iter().rev().find_map(|scope| scope.get(&name));
            bound.cloned().unwrap_or_default()
        }

        fn read_all(state: &State, names: &[char]) -> Sources {
            names.iter().flat_map(|name| read(state, *name)).collect()
        }

        impl Run {
            fn uses(&mut self, step: Option<usize>, sources: &Sources) {
                if !self.is_first {
                    return;
                }
                if let Some(step) = step {
                    for used in [&mut self.used, &mut self.itself] {
                        let used = used.entry(step.to_string()).or_default();
                        used.extend(sources.iter().cloned());
                    }
                }
                for closure in &self.closures {
                    // Those in it have higher numbers.
                    let is_before =
                        |it: &&String| it.parse().map_or(true, |it: usize| it < *closure);
                    let outer = sources.iter().filter(is_before).cloned();
                    self.used
                        .entry(closure.to_string())
                        .or_default()
                        .extend(outer);
                }
            }

            /// A step reads these names in each state.
            fn step(&mut self, step: Option<usize>, names: &[char], states: &States) {
                for state in states {
                    self.uses(step, &read_all(state, names));
                }
            }

            /// The same states in a scope with this name.
            fn scope(states: &States, name: Option<(char, usize)>) -> States {
                let scope = name.map(|(name, step)| (name, [step.to_string()].into()));
                let scope: BTreeMap<_, _> = scope.into_iter().collect();
                let with = |state: &State| [&state[..], std::slice::from_ref(&scope)].concat();
                states.iter().map(with).collect()
            }

            fn block(
                &mut self,
                name: Option<(char, usize)>,
                all: &[Does],
                from: &States,
            ) -> States {
                let Some(depth) = from.first().map(Vec::len) else {
                    self.is_unfit |= self.is_first;
                    return States::new();
                };
                let mut states = Self::scope(from, name);
                for does in all {
                    states = self.run(does, states);
                    self.is_unfit |= states.len() > 300;
                    if self.is_unfit {
                        return States::new();
                    }
                }
                back(states, depth)
            }

            /// What leaves the part with this number so.
            fn left(&mut self, how: How, part: usize, depth: usize) -> States {
                back(self.leaps.remove(&(how, part)).unwrap_or_default(), depth)
            }

            fn repeat(
                &mut self,
                part: usize,
                name: Option<(char, usize)>,
                is_endless: bool,
                all: &[Does],
                states: States,
            ) -> States {
                let depth = states.first().map_or(0, Vec::len);
                let was_first = self.is_first;
                let (mut seen, mut ends, mut next) = (States::new(), States::new(), states);
                while !next.is_empty() && !self.is_unfit {
                    seen.extend(next.iter().cloned());
                    if !is_endless {
                        ends.extend(next.iter().cloned());
                    }
                    let mut round = self.block(name, all, &next);
                    round.extend(self.left(How::Continue, part, depth));
                    ends.extend(self.left(How::Break, part, depth));
                    next = &round - &seen;
                    self.is_first = false;
                }
                self.is_first = was_first;
                ends
            }

            fn run(&mut self, does: &Does, states: States) -> States {
                if states.is_empty() {
                    self.is_unfit |= self.is_first;
                    return states;
                }
                let depth = states.first().unwrap().len();
                let with = |name: char, sources: &dyn Fn(&State) -> Sources| -> States {
                    let bind = |state: &State| {
                        let value = sources(state);
                        let mut state = state.clone();
                        state.last_mut().unwrap().insert(name, value);
                        state
                    };
                    states.iter().map(bind).collect()
                };
                match does {
                    Does::Name(name, of) => {
                        self.step(None, of, &states);
                        with(*name, &|state| read_all(state, of))
                    }
                    Does::Step(step, name, of) => {
                        self.step(Some(*step), of, &states);
                        with(*name, &|_| [step.to_string()].into())
                    }
                    Does::Assign(step, name, of) => {
                        self.step(Some(*step), of, &states);
                        let assign = |mut state: State| {
                            let bound = state.iter_mut().rev().find_map(|it| it.get_mut(name));
                            if let Some(bound) = bound {
                                *bound = [step.to_string()].into();
                            }
                            state
                        };
                        states.into_iter().map(assign).collect()
                    }
                    Does::Closure(step, name, of, all) => {
                        self.step(Some(*step), &[*of], &states);
                        self.closures.push(*step);
                        let leaps = std::mem::take(&mut self.leaps);
                        let mut ends = self.block(Some((*name, *step)), all, &states);
                        ends.extend(self.left(How::Return, 0, depth));
                        self.leaps = leaps;
                        self.closures.pop();
                        &ends | &states
                    }
                    Does::Block(part, all) => {
                        let mut ends = self.block(None, all, &states);
                        ends.extend(self.left(How::Break, *part, depth));
                        ends
                    }
                    Does::Loop(part, all) => self.repeat(*part, None, true, all, states),
                    Does::For(step, name, of, all) => {
                        self.step(Some(*step), &[*of], &states);
                        self.repeat(*step, Some((*name, *step)), false, all, states)
                    }
                    Does::If(step, of, yes, no) => {
                        self.step(Some(*step), &[*of], &states);
                        &self.block(None, yes, &states) | &self.block(None, no, &states)
                    }
                    Does::Binds(step, _, (name, of, also), yes, no) => {
                        self.step(Some(*step), &[*of], &states);
                        self.step(Some(*step), also, &with(*name, &|state| read(state, *of)));
                        let yes = self.block(Some((*name, *step)), yes, &states);
                        &yes | &self.block(None, no, &states)
                    }
                    Does::Leap(step, of, how, to) => {
                        self.step(Some(*step), &[*of], &states);
                        let how = match how {
                            How::Try => How::Return,
                            how => *how,
                        };
                        let to = if how == How::Return { 0 } else { *to };
                        let leaps = self.leaps.entry((how, to)).or_default();
                        leaps.extend(states.iter().cloned());
                        states
                    }
                }
            }
        }

        /// The same states without the scopes that end.
        fn back(states: States, depth: usize) -> States {
            let ended = states.into_iter().map(|mut state| {
                state.truncate(depth);
                state
            });
            ended.collect()
        }

        /// What each step may leave, and each of its ways, by its number (D-179).
        type Leaving = BTreeMap<String, (Option<Leaves>, Vec<Option<Leaves>>)>;

        /// The same by the rules alone. `loops` has the number of each loop around.
        fn leaving(all: &[Does], loops: &[usize], out_of_here: Leaves, found: &mut Leaving) {
            let both = [None, None];
            for does in all {
                let (step, ways) = match does {
                    Does::Name(..) => continue,
                    Does::Step(step, ..) | Does::Assign(step, ..) => (step, vec![]),
                    Does::Closure(step, _, _, all) => {
                        leaving(all, &[], Leaves::Callback, found);
                        (step, vec![])
                    }
                    Does::Block(_, all) => {
                        leaving(all, loops, out_of_here, found);
                        continue;
                    }
                    Does::Loop(part, all) => {
                        leaving(all, &[loops, &[*part]].concat(), out_of_here, found);
                        continue;
                    }
                    Does::For(step, _, _, all) => {
                        leaving(all, &[loops, &[*step]].concat(), out_of_here, found);
                        (step, vec![])
                    }
                    Does::If(step, _, yes, no) | Does::Binds(step, _, _, yes, no) => {
                        leaving(yes, loops, out_of_here, found);
                        leaving(no, loops, out_of_here, found);
                        (step, both.to_vec())
                    }
                    Does::Leap(step, _, How::Try, _) => {
                        found.insert(step.to_string(), (Some(out_of_here), vec![]));
                        continue;
                    }
                    Does::Leap(step, _, how, to) => {
                        let leaves = match how {
                            How::Continue => Leaves::Round,
                            How::Break if loops.contains(to) => Leaves::Loop,
                            How::Break => Leaves::Block,
                            How::Return | How::Try => out_of_here,
                        };
                        (step, vec![Some(leaves), None])
                    }
                };
                found.insert(step.to_string(), (None, ways));
            }
        }

        fn as_opened(inside: &Inside) -> Leaving {
            let steps = inside.in_order().map(|step| {
                let ways = step.ways.iter().map(|way| way.leaves);
                (number(step), (step.may_leave, ways.collect()))
            });
            steps.filter(|(step, _)| !step.is_empty()).collect()
        }

        /// The number that a step has in its name. A `loop` has none.
        fn number(step: &InnerStep) -> String {
            let name = step.name.as_str();
            name.chars().filter(char::is_ascii_digit).collect()
        }

        fn used(inside: &Inside) -> BTreeMap<String, Sources> {
            let steps: Vec<_> = inside.in_order().collect();
            let name = |source: &Source| match source {
                Source::Input(input) => inside.takes()[input.get() as usize - 1].name.to_string(),
                Source::Step(step) => number(steps[step.get() as usize - 1]),
            };
            let line = |step: &&InnerStep| (number(step), step.uses.iter().map(name).collect());
            let lines = steps.iter().map(line);
            lines.filter(|(step, _)| !step.is_empty()).collect()
        }

        /// What of that only its closures name, as each step says it and as the run has it. One
        /// without a step inside says nothing (D-180).
        fn only_in_closures(inside: &Inside, run: &Run) -> [BTreeMap<String, Sources>; 2] {
            let steps: Vec<_> = inside.in_order().collect();
            let name = |source: &Source| match source {
                Source::Input(input) => inside.takes()[input.get() as usize - 1].name.to_string(),
                Source::Step(step) => number(steps[step.get() as usize - 1]),
            };
            let (mut said, mut expected) = (BTreeMap::new(), BTreeMap::new());
            for step in steps.iter().filter(|step| !number(step).is_empty()) {
                let own = number(step);
                let only = match step.inside.is_empty() {
                    true => Sources::new(),
                    false => &run.used[&own] - &run.itself[&own],
                };
                said.insert(
                    own.clone(),
                    step.only_in_closures.iter().map(name).collect(),
                );
                expected.insert(own, only);
            }
            [said, expected]
        }

        #[test]
        fn each_step_uses_what_it_can_read_in_any_run_and_says_what_it_leaves() {
            let config = ProptestConfig {
                failure_persistence: None,
                ..ProptestConfig::with_cases(2_000)
            };
            let fit = std::cell::Cell::new(0);
            let closures = std::cell::Cell::new(0);
            let check = |mut body: Vec<Does>| {
                let mut writer = Writer::default();
                writer.all(&mut body, "");
                let mut run = Run {
                    is_first: true,
                    ..Run::default()
                };
                let inputs = ['a', 'b'].map(|name| (name, [name.to_string()].into()));
                run.block(None, &body, &[vec![inputs.into()]].into());
                let source = format!("fn f(a: A, b: B) {{\n{}}}", writer.code);
                let opened = open(&source, "f").unwrap();
                let mut expected = Leaving::new();
                leaving(&body, &[], Leaves::Call, &mut expected);
                prop_assert_eq!(as_opened(&opened), expected, "{}", source);
                if !run.is_unfit {
                    fit.set(fit.get() + 1);
                    prop_assert_eq!(&used(&opened), &run.used, "{}", source);
                    let [said, expected] = only_in_closures(&opened, &run);
                    closures.set(
                        closures.get() + expected.values().filter(|it| !it.is_empty()).count(),
                    );
                    prop_assert_eq!(said, expected, "{}", source);
                }
                Ok(())
            };
            TestRunner::new(config).run(&body(), check).unwrap();
            assert!(fit.get() > 500, "{}", fit.get());
            assert!(closures.get() > 100, "{}", closures.get());
        }
    }
}

/// Every call is in one place and one only.
mod nothing_is_missing {
    use super::*;
    use tree_sitter::{Node, Parser};

    /// Where each call stands and its last name, sorted.
    fn calls(inside: &Inside) -> Vec<(u32, u32, String)> {
        let of_steps = inside.in_order().flat_map(|step| &step.calls);
        let mut calls: Vec<_> = of_steps
            .chain(inside.left_out())
            .map(|call| {
                (
                    call.place.line.get(),
                    call.place.column.get(),
                    call.name.to_string(),
                )
            })
            .collect();
        calls.sort();
        calls
    }

    /// What can stand where an expression can. `E` is one more of them, `@` starts a call that
    /// has to be found, and `$` one that must not be.
    const EXPRESSIONS: [&str; 64] = [
        "a",
        "1",
        "self.b",
        "\"$no(1) \"",
        "@f()",
        "@f(E, E)",
        "@A::g(E)",
        "@Some(E)",
        "@Vec::from(E)",
        "a.@len()",
        "self.@go(E)",
        "(E).@map(E).@go()",
        "xs.@iter().@map(E).@go(E).@any(E)",
        "xs.@iter().@max().@ok_or(E)?",
        "(E)[E].@iter().@count()",
        "@f(E)[E].@count()",
        "@f(E)[E][E].@count()",
        "@f(E)[E].@iter().@max()[E].@go(E).@iter().@any(E)",
        "(E).@ok_or_else(|| E)?",
        "(E).@map_err(|e| E)?.b.@len()",
        "@f(E).@iter().@rev().@filter(|x| E).@count()",
        "(E)?",
        "(E).await",
        "&(E)",
        "!(E)",
        "(E) as u8",
        "(E) + (E)",
        "!(xs.@iter().@any(E) && @f(E))",
        "(E)..(E)",
        "a[E]",
        "(E)[E].@go()",
        "(a, E)",
        "[E, E]",
        "S { a: E, ..E }",
        "|x| E",
        "@f(|x| E)",
        "xs.@iter().@map(|x| E).@any(|a| E)",
        "x.@go(E, x)",
        "{ let x = E; @f(x) }",
        "match (E) { S(x) if @f(x) => E, _ => x }",
        "match (E) { S(x) if xs.@iter().@any(|y| @f(x, y)) => E, _ => x }",
        "match (E) { x if let Some(a) = x.@g() && @f(a, x) => a, _ => a }",
        "move |x: [u8; @n()]| -> u8 { E }",
        "async { E }",
        "unsafe { E; E }",
        "{ E }",
        "{ let x = E; x }",
        "{ E; }",
        "if (E) { E } else { E }",
        "if let Some(x) = (E) { E }",
        "if let Some(x) = (E) && let Some(b) = x.@g() && xs.@iter().@any(b) { E }",
        "match (E) { A if (E) => E, B => E, _ => E }",
        "match (E) {}",
        "loop { E }",
        "break (E)",
        "return E",
        "return",
        "vec![$f(1)]",
        "(E)@(E)",
        "(self.f)@(E)",
        "@parse::<[u8; @n()]>(E)",
        "a = E",
        "a += E",
        "*(E) = E",
    ];
    const STATEMENTS: [&str; 21] = [
        "E;",
        "let x = E;",
        "let mut x: [u8; @n()] = E;",
        "let Some(x) = (E) else { E };",
        "a = E;",
        "a -= E;",
        "if (E) { E; } else if (E) { E }",
        "while (E) { E; }",
        "while let Some(x) = (E) { E }",
        "while let Some(x) = (E) && xs.@iter().@skip(@f(x)).@any(|y| @g(x, y)) { E }",
        "for x in (E) { E; E }",
        "'a: loop { E; }",
        "m!($f(1), $g());",
        "fn inner() { $f(1); }",
        "const C: u8 = @f(1);",
        "a.@clear();",
        "match (E) { A => m!($f()), B if (E) => { E; } }",
        "struct S([u8; @n()]);",
        "unsafe { E }",
        "(E).await;",
        "impl T { const A: u8 = @f(); fn g() { $h() } }",
    ];

    fn expression() -> impl Strategy<Value = String> {
        let any = || prop::sample::select(EXPRESSIONS.as_slice());
        let leaf = prop::sample::select(vec!["a", "1", "@f()", "a.@len()", "@Some(b)", "$no!()"]);
        let leaf = leaf.prop_map(|leaf| match leaf {
            "$no!()" => "m!($f())".to_owned(),
            leaf => leaf.to_owned(),
        });
        leaf.prop_recursive(4, 40, 5, move |inner| {
            (any(), prop::collection::vec(inner, 5)).prop_map(|(form, inner)| fill(form, &inner))
        })
    }

    /// The form with what goes in for each `E` that is a word.
    fn fill(form: &str, inner: &[String]) -> String {
        let mut inner = inner.iter();
        let mut filled = String::new();
        for (at, char) in form.char_indices() {
            let beside = |other: Option<char>| other.is_some_and(char::is_alphanumeric);
            let is_word =
                !beside(form[..at].chars().next_back()) && !beside(form[at + 1..].chars().next());
            match char {
                'E' if is_word => filled += inner.next().unwrap(),
                _ => filled.push(char),
            }
        }
        filled
    }

    fn body() -> impl Strategy<Value = String> {
        let statement = (
            prop::sample::select(STATEMENTS.as_slice()),
            prop::collection::vec(expression(), 5),
        );
        let statement = statement.prop_map(|(form, inner)| fill(form, &inner));
        let last = prop::option::of(expression());
        (prop::collection::vec(statement, 0..5), last).prop_map(|(statements, last)| {
            format!("{}\n{}", statements.join("\n"), last.unwrap_or_default())
        })
    }

    #[test]
    fn each_call_in_a_generated_body_is_in_one_step_or_left_out() {
        let config = ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::with_cases(2_000)
        };
        let opened_all = std::cell::Cell::new(0);
        let check = |body: String| {
            let marked = format!("fn f(a: A, b: B, xs: X) {{\n{body}\n}}");
            let mut source = String::new();
            let mut expected = vec![];
            for char in marked.chars() {
                match char {
                    '@' => {
                        let line = source.matches('\n').count() + 1;
                        let column = source.len() - source.rfind('\n').map_or(0, |at| at + 1);
                        expected.push((line as u32, column as u32));
                    }
                    '$' => {}
                    char => source.push(char),
                }
            }
            let opened = match open(&source, "f") {
                Err(NotOpened::TooDeep) => return Ok(()),
                opened => {
                    opened.map_err(|why| TestCaseError::fail(format!("{why:?}: {source}")))?
                }
            };
            opened_all.set(opened_all.get() + 1);
            // Each call is in the own text of its step, but for those in the guard of a `match`.
            for step in opened.in_order() {
                let has_guard = step
                    .ways
                    .iter()
                    .any(|way| way.answer.as_str().contains(" if "));
                for call in &step.calls {
                    let is_there = step.text.as_str().contains(call.text.as_str());
                    prop_assert!(
                        is_there || has_guard,
                        "{} in {}: {}",
                        call.text,
                        step.text,
                        source
                    );
                }
            }
            let found = calls(&opened);
            let places: Vec<_> = found.iter().map(|call| (call.0, call.1)).collect();
            prop_assert_eq!(places, expected, "{}", source);
            for (line, column, name) in &found {
                let row = source.lines().nth(*line as usize - 1).unwrap();
                let at = &row[*column as usize..];
                let first = name.split("::").next().unwrap();
                prop_assert!(
                    at.starts_with(first) || at.starts_with('('),
                    "{name}: {source}"
                );
            }
            Ok(())
        };
        TestRunner::new(config).run(&body(), check).unwrap();
        assert!(opened_all.get() > 1_900, "{opened_all:?}");
    }

    /// The nodes of this tree from the top down, without what is below those `into` says no to.
    fn nodes<'t>(root: Node<'t>, into: impl Fn(Node) -> bool) -> Vec<Node<'t>> {
        let mut waiting = vec![root];
        let mut found = vec![];
        while let Some(node) = waiting.pop() {
            found.push(node);
            if into(node) {
                let mut cursor = node.walk();
                let children: Vec<_> = node.children(&mut cursor).collect();
                waiting.extend(children.into_iter().rev());
            }
        }
        found
    }

    fn tree(source: &str) -> tree_sitter::Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        parser.parse(source, None).unwrap()
    }

    /// Where a plain search of the tree finds a call of this Function: at the name that is called
    /// last, or at what the call is given if it is of no name.
    fn searched(source: &str) -> Vec<(u32, u32)> {
        let tree = tree(source);
        let function = tree.root_node().child(0).unwrap();
        let body = function.child_by_field_name("body").unwrap();
        let all = nodes(body, |node| node.kind() != "function_item");
        let mut places: Vec<_> = all
            .iter()
            .filter(|node| node.kind() == "call_expression")
            .map(|call| {
                let mut called = call.child_by_field_name("function").unwrap();
                if called.kind() == "generic_function" {
                    called = called.child_by_field_name("function").unwrap();
                }
                let at = match called.kind() {
                    "field_expression" => called.child_by_field_name("field").unwrap(),
                    "identifier" | "scoped_identifier" => called,
                    _ => call.child_by_field_name("arguments").unwrap(),
                };
                let at = at.start_position();
                (at.row as u32 + 1, at.column as u32)
            })
            .collect();
        places.sort();
        places
    }

    /// The text of every Rust File of this workspace.
    fn files() -> Vec<String> {
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let mut waiting = vec![crates.to_owned()];
        let mut files = vec![];
        while let Some(path) = waiting.pop() {
            if path.is_dir() {
                let entries = std::fs::read_dir(path).unwrap();
                waiting.extend(entries.map(|entry| entry.unwrap().path()));
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(std::fs::read_to_string(path).unwrap());
            }
        }
        files.sort();
        files
    }

    #[test]
    fn each_call_in_every_function_of_this_workspace_is_in_one_step_or_left_out() {
        let mut functions = 0;
        for file in files() {
            for node in nodes(tree(&file).root_node(), |_| true) {
                if node.kind() != "function_item" {
                    continue;
                }
                // On its own, so that not each of them takes a parse of the whole File.
                let source = &file[node.byte_range()];
                let name = node.child_by_field_name("name").unwrap();
                let opened = open(source, &file[name.byte_range()]).unwrap();
                let places: Vec<_> = calls(&opened).iter().map(|call| (call.0, call.1)).collect();
                assert_eq!(places, searched(source), "{source}");
                functions += 1;
            }
        }
        assert!(functions > 1_000, "{functions}");
    }

    #[test]
    fn the_last_function_of_each_file_of_this_workspace_opens_by_its_name_in_it() {
        for file in files() {
            let path = RepoPath::new("a.rs").unwrap();
            let parsed = RustIndexer.parse(&path, file.as_bytes()).unwrap();
            let has_body = |node: &Node| node.kind() == "function_item";
            let tree = tree(&file);
            let last = nodes(tree.root_node(), |_| true)
                .into_iter()
                .rfind(has_body);
            let mut named = parsed
                .functions()
                .iter()
                .filter(|function| function.lines.body().is_some());
            let (Some(node), Some(named)) = (last, named.next_back()) else {
                continue;
            };
            let name = node.child_by_field_name("name").unwrap();
            let alone = open(&file[node.byte_range()], &file[name.byte_range()]).unwrap();
            let in_file = open(&file, named.name.as_str()).unwrap();
            assert_eq!(in_file.text(), alone.text(), "{}", named.name);
            assert_eq!(written(&in_file), written(&alone), "{}", named.name);
        }
    }
}

mod limits {
    use super::*;

    fn opened(body: &str) -> Result<usize, NotOpened> {
        open(format!("fn f() {{ {body} }}"), "f").map(|inside| inside.in_order().count())
    }

    #[test]
    fn a_function_with_2001_steps_is_not_opened() {
        for (statement, steps) in [
            ("f();", 1),
            ("a = b;", 1),
            ("if a { f() }", 2),
            ("f(|x| g(x));", 2),
        ] {
            let most = 2_000 / steps;
            assert_eq!(opened(&statement.repeat(most)), Ok(2_000), "{statement}");
            assert_eq!(
                opened(&statement.repeat(most + 1)),
                Err(NotOpened::TooManySteps),
                "{statement}"
            );
        }
    }

    #[test]
    fn a_function_with_33_levels_is_not_opened() {
        for (start, inner, end) in [
            ("f(|| ", "f()", ")"),
            ("|| ", "f()", ""),
            ("loop { ", "f()", " }"),
            ("while a { ", "f()", " }"),
            ("for a in b { ", "f()", " }"),
            ("if a { ", "f()", " }"),
            ("if a {} else ", "{ f() }", ""),
            ("match a { b => ", "f(), ", " }"),
            ("let Some(a) = b else { ", "f()", " };"),
            ("a.ok_or_else(|| ", "f()", ")?"),
        ] {
            let nested = |levels: usize| {
                opened(&format!(
                    "{}{inner}{}",
                    start.repeat(levels - 1),
                    end.repeat(levels - 1)
                ))
            };
            assert_eq!(nested(32), Ok(32), "{start}");
            assert_eq!(nested(33), Err(NotOpened::TooDeep), "{start}");
        }
    }

    #[test]
    fn what_is_no_step_has_no_limit_of_its_own() {
        assert_eq!(opened(&"a.len();".repeat(100)), Ok(100));
        assert_eq!(opened(&"let b = a.len();".repeat(3_000)), Ok(0));
        assert_eq!(
            opened(&format!("{}f(){}", "{".repeat(100), "}".repeat(100))),
            Ok(1)
        );
        assert_eq!(
            opened(&format!("{}f(){}", "f(".repeat(100), ")".repeat(100))),
            Ok(101)
        );
    }
}

mod security {
    use std::time::{Duration, Instant};

    use super::*;

    /// How many lines of what is used there are in the Function `f` of this source.
    fn lines_of_use(source: &str) -> Result<usize, NotOpened> {
        let inside = open(source, "f")?;
        Ok(inside.in_order().map(|step| step.uses.len()).sum())
    }

    /// So many names, each with a comma behind it.
    fn names(count: usize) -> String {
        (0..count).map(|name| format!("a{name},")).collect()
    }

    #[test]
    fn given_steps_that_use_more_than_100000_values_when_opened_then_it_says_so() {
        let source = |inputs: usize, steps: usize, more: &str| {
            let names = names(inputs);
            let takes = names.replace(',', ":T,");
            let uses = "g(t);".repeat(steps);
            format!("fn f({takes}) {{ let t = ({names}); {uses} {more} }}")
        };
        assert_eq!(lines_of_use(&source(1_000, 100, "")), Ok(100_000));
        let one_more = source(1_000, 100, "g(a0);");
        assert_eq!(lines_of_use(&one_more), Err(NotOpened::TooMuchUsed));
        let far_more = source(100_000, 2_000, "");
        assert_eq!(lines_of_use(&far_more), Err(NotOpened::TooMuchUsed));
    }

    #[test]
    fn given_100000_names_in_one_pattern_when_opened_then_each_is_bound() {
        let names = names(100_000);
        let source =
            format!("fn f(x: T) {{ let ({names}) = x; g(a99999); let ({names}) = (); g(a0); }}");
        assert_eq!(lines_of_use(&source), Ok(1));
        let source = format!("fn f(x: T) {{ g(|({names})| h(a99999)); }}");
        assert_eq!(lines_of_use(&source), Ok(1));
    }

    #[test]
    fn given_values_that_are_passed_on_100000_times_when_opened_then_an_answer_comes_back() {
        // Each of the steps goes through all that is before it.
        let pass = "let a = (a, b); let b = (a, b);";
        let all = |steps: usize| {
            let steps = "g(a);".repeat(steps);
            format!("fn f(a: T, b: T) {{ {} {steps} }}", pass.repeat(50_000))
        };
        assert_eq!(lines_of_use(&all(10)), Ok(20));
        assert_eq!(lines_of_use(&all(2_000)), Err(NotOpened::TooMuchUsed));
        let same = format!("fn f(a: T) {{ let t = ({}); g(t); }}", "a,".repeat(500_000));
        assert_eq!(lines_of_use(&same), Ok(1));
    }

    #[test]
    fn given_names_in_100000_closures_or_scopes_when_opened_then_an_answer_comes_back() {
        for (start, end) in [("|a| ", ""), ("{ let a = a; ", "}"), ("||{let b=a;", ";b}")] {
            let (start, end) = (start.repeat(100_000), end.repeat(100_000));
            let source = format!("fn f(a: T) {{ let x = {start} a {end}; g(x, a); }}");
            assert_eq!(lines_of_use(&source), Ok(1), "{start:.10}");
        }
    }

    #[test]
    fn given_many_ways_that_leave_a_loop_behind_50000_assigned_names_then_an_answer_comes_back() {
        let names = names(50_000);
        let assign = format!("({names}) = h(x);");
        let of = |before: &str, inside: &str, ways: String| {
            format!(
                "fn f(x: T) {{ let ({names}) = x; {before} loop {{ {inside} match x {{ {ways} }} }} \
                 g(a1); }}"
            )
        };
        let before = of(&assign, "", "1=>break,".repeat(100_000));
        assert_eq!(lines_of_use(&before), Ok(3));
        let few = of("", &assign, "1=>break,".repeat(10));
        assert_eq!(lines_of_use(&few), Ok(3));
        for way in ["1=>break,", "1=>continue,"] {
            let many = of("", &assign, way.repeat(50_000));
            assert_eq!(lines_of_use(&many), Err(NotOpened::TooMuchUsed), "{way}");
        }
    }

    #[test]
    fn given_100000_parts_with_their_own_end_when_opened_then_an_answer_comes_back() {
        let nested = |start: &str, inner: &str, end: &str| {
            let (start, end) = (start.repeat(100_000), end.repeat(100_000));
            format!("fn f(x: T) {{ {start} {inner} {end}; g(x); }}")
        };
        for (start, inner, end, lines) in [
            ("'a: {", "x = h(1); break 'a;", "}", 1),
            ("async {", "x = h(1); return;", "}", 1),
            ("(1 && ", "{ x = h(1); 1 }", ")", 2),
        ] {
            assert_eq!(
                lines_of_use(&nested(start, inner, end)),
                Ok(lines),
                "{start}"
            );
        }
        // Handing 1,000 names on 100,000 times is given up.
        let names = names(1_000);
        let source = format!(
            "fn f(x: T) {{ let ({names}) = x; {} ({names}) = h(1); {} g(a1); }}",
            "'a: { if x { break 'a; }".repeat(1_900),
            "}".repeat(1_900)
        );
        assert_eq!(lines_of_use(&source), Err(NotOpened::TooMuchUsed));
    }

    /// Looking for where a jump goes through all that is open around it took time by the square.
    #[test]
    fn given_100000_jumps_in_as_many_open_parts_when_opened_then_an_answer_comes_back() {
        let began = Instant::now();
        let nested = |start: &str, jump: &str, end: &str| {
            format!(
                "fn f(x: T) {{ {} {} {} }}",
                start.repeat(40_000),
                jump.repeat(100_000),
                end.repeat(40_000)
            )
        };
        for source in [
            format!(
                "fn f(x: T) {{ if let S = x {} {{ }} }}",
                "&& x? ".repeat(100_000)
            ),
            nested("'a: { ", "x?; ", "} "),
            // These go out of all blocks, to the end of the one around.
            format!(
                "fn f(x: T) {{ async {{ {} {} {} }}; }}",
                "'a: { ".repeat(60_000),
                "x?; ".repeat(200_000),
                "} ".repeat(60_000)
            ),
            nested("'a: { ", "break; ", "} "),
            nested("'a: { ", "break 'b; ", "} "),
            format!(
                "fn f(x: T) {{ {} {{ {} 1 }} {}; }}",
                "(1 && ".repeat(40_000),
                "x?; ".repeat(100_000),
                ")".repeat(40_000)
            ),
            format!(
                "fn f(x: T) {{ 'b: {{ {} {} {} }} }}",
                "'a: { ".repeat(40_000),
                "if x { break 'b; } ".repeat(1_900),
                "} ".repeat(40_000)
            ),
        ] {
            let lines = lines_of_use(&source);
            assert!(lines.is_ok(), "{lines:?} {}", &source[..40]);
        }
        assert!(began.elapsed() < Duration::from_secs(60));
    }

    /// Each jump waits at each of the loops, which don't get deeper in each other's headers.
    #[test]
    fn given_jumps_to_10000_labels_out_of_1900_loops_when_opened_then_it_says_so() {
        let of = |labels: usize, loops: usize| {
            let start: String = (0..labels).map(|at| format!("'a{at}: {{ ")).collect();
            let jumps: String = (0..labels)
                .map(|at| format!("1 && break 'a{at}; "))
                .collect();
            format!(
                "fn f(x: T) {{ {start} {} {{ {jumps} 1 }} {} {} }}",
                "while ".repeat(loops),
                "{} ".repeat(loops),
                "} ".repeat(labels)
            )
        };
        assert_eq!(lines_of_use(&of(10_000, 10)), Ok(9));
        assert_eq!(lines_of_use(&of(10, 1_900)), Ok(1_899));
        assert_eq!(
            lines_of_use(&of(10_000, 1_900)),
            Err(NotOpened::TooMuchUsed)
        );
    }

    /// What a way leaves is found without a search through all that is around it.
    #[test]
    fn given_ways_that_leave_from_40000_deep_when_opened_then_each_says_what() {
        use Leaves::*;
        let began = Instant::now();
        let ways = 1_900;
        for (start, way, end, leaves) in [
            ("'a: { ", "if w { break 'a; }", "} ", Some(Block)),
            ("'a: { ", "if w { break; }", "} ", None),
            ("loop { ", "if w { break; }", "} ", Some(Loop)),
            ("|| { ", "if w { return; }", "} ", Some(Callback)),
            ("{ ", "if w { return; }", "} ", Some(Call)),
        ] {
            // Those that are steps can't be as deep.
            let depth = match start {
                "loop { " | "|| { " => 20,
                _ => 40_000,
            };
            let [open, close] = [start, end].map(|it| it.repeat(depth));
            let opened = inside(&format!("{open} {} {close}", way.repeat(ways)));
            let decisions = opened.in_order().filter(|step| !step.ways.is_empty());
            let all: Vec<_> = decisions.map(|step| step.ways[0].leaves).collect();
            assert_eq!(all, vec![leaves; ways], "{start} {way}");
        }
        let deep = |start: &str, end: &str| {
            let [open, close] = [start, end].map(|it| it.repeat(100_000));
            check_w(&format!("if w {{ {open} return {close} }}"), Some(Call));
        };
        deep("{ ", "} ");
        deep("unsafe { ", "} ");
        assert!(began.elapsed() < Duration::from_secs(60));
    }

    /// What a round of a loop leaves behind goes with each jump out of it. It counts when the jump
    /// leaves the loop and when it arrives.
    #[test]
    fn given_360_jumps_out_of_a_loop_with_2000_names_when_opened_then_it_says_so() {
        let names = names(2_000);
        let of = |labels: usize| {
            let start: String = (0..labels).map(|at| format!("'a{at}: {{ ")).collect();
            let jumps: String = (0..labels)
                .map(|at| format!("1 && break 'a{at}; "))
                .collect();
            format!(
                "fn f(x: T) {{ let ({names}) = x; {start} loop {{ {jumps} ({names}) = x; }} {} }}",
                "} ".repeat(labels)
            )
        };
        assert_eq!(lines_of_use(&of(300)), Ok(1));
        assert_eq!(lines_of_use(&of(360)), Err(NotOpened::TooMuchUsed));
    }

    /// A step that names what stands in a call that it is read for looks through all that it is
    /// read for, and loops lie in each other's headers as deep as there are steps.
    #[test]
    fn given_600_steps_in_100_headers_that_use_600_values_when_opened_then_it_says_so() {
        let names = names(600);
        let given = names.replace(',', "=g(r);");
        let of = |headers: usize| {
            format!(
                "fn f(x: T) {{ let ({names}) = x; rows(|r| {{ {given} }}, {{ let o = ({names}); \
                 {} {{ {} 1 }} {} }}); }}",
                "while ".repeat(headers),
                "idx(o);".repeat(600),
                "{} ".repeat(headers)
            )
        };
        assert!(lines_of_use(&of(10)).is_ok());
        assert_eq!(lines_of_use(&of(100)), Err(NotOpened::TooMuchUsed));
    }

    /// Handing values on and looking for what is used share the one limit (D-173).
    #[test]
    fn given_two_halves_of_too_many_moves_when_opened_then_they_count_together() {
        let names = names(8_000);
        let both = |blocks: usize, steps: usize| {
            format!(
                "fn f(x: T) {{ let ({names}) = x; 'a: {{ ({names}) = x; }} let t = ({names}); \
                 {} ({names}) = x; {} {} }}",
                "'a: {".repeat(blocks),
                "}".repeat(blocks),
                "g(t);".repeat(steps),
            )
        };
        assert_eq!(lines_of_use(&both(100, 1)), Ok(3));
        assert_eq!(lines_of_use(&both(1, 800)), Ok(802));
        assert_eq!(lines_of_use(&both(100, 800)), Err(NotOpened::TooMuchUsed));
    }

    /// To find what only its closures name, a step is searched a second time (D-180). That counts as
    /// moves, and what it finds is no line of use.
    #[test]
    fn given_steps_with_a_step_in_a_closure_when_opened_then_the_second_search_counts_its_moves() {
        let of = |count: usize, steps: usize, closure: &str| {
            let names = names(count);
            let takes = names.replace(',', ":T,");
            let steps = format!("g(t, {closure});").repeat(steps);
            format!("fn f({takes}) {{ let t = ({names}); {steps} }}")
        };
        assert_eq!(lines_of_use(&of(1_000, 100, "|x| x.b")), Ok(100_000));
        assert_eq!(lines_of_use(&of(999, 100, "|x| h(x)")), Ok(100_000));
        // One value by so many names that to look for it twice is too much.
        let names = names(8_000);
        let of = |closure: &str| {
            let steps = format!("g(t, {closure});").repeat(800);
            format!(
                "fn f(x: T) {{ let ({names}) = x; 'a: {{ ({names}) = x; }} let t = ({names}); \
                 {steps} }}"
            )
        };
        // The assignment is a step too.
        assert_eq!(lines_of_use(&of("|x| x.b")), Ok(801));
        assert_eq!(lines_of_use(&of("|x| h(x)")), Err(NotOpened::TooMuchUsed));
    }

    /// The grammar nests such a condition though it shows it flat.
    #[test]
    fn given_a_condition_of_100000_parts_with_a_let_when_opened_then_an_answer_comes_back() {
        // It took over three minutes in a debug build when the time grew by the square.
        let began = Instant::now();
        for (start, part) in [("let S(x) = a", " && a"), ("a", " && let S(x) = x")] {
            let source = format!(
                "fn f(a: T, x: T) {{ if {start}{} {{ g(x); }} }}",
                part.repeat(100_000)
            );
            assert_eq!(
                lines_of_use(&source),
                Ok(if start == "a" { 3 } else { 2 }),
                "{part}"
            );
        }
        assert!(began.elapsed() < Duration::from_secs(60));
    }

    /// Pieces of Rust, sound and not.
    const PIECES: [&str; 48] = [
        "fn f() {",
        "fn f(self, a: T) -> U {",
        "}",
        "{",
        "(",
        ")",
        "[",
        "]",
        "|",
        "|x| ",
        ";",
        ",",
        ".",
        "?",
        ".await",
        "=",
        "+=",
        "&&",
        "..",
        "=>",
        "::<",
        ">",
        "&mut ",
        "!",
        " a ",
        "self",
        "Some(",
        ".iter()",
        ".map(",
        ".ok_or(E)?",
        "if ",
        "else ",
        "match ",
        "let ",
        "loop {",
        "while ",
        "for a in ",
        "break ",
        "return ",
        "m!(",
        "// c\n",
        "/*",
        "\"",
        "r#\"",
        "'a",
        "é",
        "\0",
        "async ",
    ];

    fn for_any(cases: u32, bytes: impl Strategy<Value = (Vec<u8>, String)>) {
        let config = ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::with_cases(cases)
        };
        let check = |(bytes, name): (Vec<u8>, String)| {
            let path = RepoPath::new("a.rs").unwrap();
            let Ok(name) = QualifiedName::new(&name) else {
                return Ok(());
            };
            let opened = RustOpener.open(&path, &bytes, &name).unwrap();
            // No other reason than a syntax error, or a wrong inside would go unseen.
            if opened == Err(NotOpened::NotUnderstood) {
                prop_assert!(has_error(&bytes), "{}", String::from_utf8_lossy(&bytes));
            }
            Ok(())
        };
        TestRunner::new(config).run(&bytes, check).unwrap();
    }

    #[test]
    fn given_a_file_of_any_bytes_and_any_name_when_it_is_opened_then_nothing_panics() {
        let bytes = prop::collection::vec(any::<u8>(), 0..60);
        for_any(2_000, (bytes.clone(), any::<String>()));
        let in_a_body = bytes.prop_map(|bytes| [b"fn f() {", &bytes[..], b"}"].concat());
        for_any(5_000, (in_a_body, Just("f".to_owned())));
    }

    #[test]
    fn given_pieces_of_rust_in_any_order_when_they_are_opened_then_nothing_panics() {
        let pieces = || prop::collection::vec(prop::sample::select(PIECES.as_slice()), 0..25);
        let few = || prop::collection::vec(prop::sample::select(PIECES.as_slice()), 1..6);
        let body =
            few().prop_map(|pieces| format!("fn f() {{ {} }}", pieces.concat()).into_bytes());
        for_any(10_000, (body, Just("f".to_owned())));
        let file = pieces().prop_map(|pieces| pieces.concat().into_bytes());
        for_any(5_000, (file, Just("f".to_owned())));
    }

    fn has_error(source: &[u8]) -> bool {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        parser.parse(source, None).unwrap().root_node().has_error()
    }

    /// Opens a Function with `inner` in 100,000 of `start` and `end`, for each row.
    #[track_caller]
    fn check_nested(rows: &[(&str, &str, &str, Result<usize, NotOpened>)]) {
        let times = 100_000;
        for (start, inner, end, expected) in rows {
            let source = format!(
                "fn f() {{ {}{inner}{} }}",
                start.repeat(times),
                end.repeat(times)
            );
            let opened = open(source, "f").map(|inside| inside.in_order().count());
            assert_eq!(opened, *expected, "{start} {end}");
        }
    }

    const TOO_DEEP: Result<usize, NotOpened> = Err(NotOpened::TooDeep);
    const TOO_MANY: Result<usize, NotOpened> = Err(NotOpened::TooManySteps);

    #[test]
    fn given_closures_nested_100000_deep_when_opened_then_an_answer_comes_back() {
        check_nested(&[
            ("f(|| ", "g()", ")", TOO_DEEP),
            ("|| ", "g()", "", TOO_DEEP),
            ("a.b(|| ", "g()", ")", TOO_DEEP),
            // Whether one is a step depends on what is in it.
            ("a.expect(|| ", "g()", ")", TOO_DEEP),
            ("a.expect(|| ", "a", ")", Ok(0)),
        ]);
    }

    #[test]
    fn given_blocks_and_brackets_nested_100000_deep_when_opened_then_an_answer_comes_back() {
        check_nested(&[
            ("{", "f()", "}", Ok(1)),
            ("async {", "f()", "}", Ok(1)),
            ("{ let a = ", "f()", "; a }", Ok(1)),
            ("(", "f()", ")", Ok(1)),
            ("[", "f()", "]", Ok(1)),
            ("S { a: ", "f()", " }", Ok(1)),
            ("m!(", "f()", ")", Ok(1)),
            ("fn g() {", "f()", "}", Ok(0)),
        ]);
    }

    #[test]
    fn given_calls_and_types_nested_100000_deep_when_opened_then_an_answer_comes_back() {
        check_nested(&[
            ("f(", "g()", ")", TOO_MANY),
            ("a.b(", "g()", ")", TOO_MANY),
            ("a.max(", "a", ")", TOO_MANY),
            ("Some(", "g()", ")", Ok(1)),
            ("a::<{", "g()", "}>()", Ok(1)),
            ("|a: [u8; ", "g()", "]| 1", Ok(0)),
        ]);
    }

    #[test]
    fn given_chains_of_100000_when_opened_then_an_answer_comes_back() {
        check_nested(&[
            ("", "f()", ".a()", Ok(1)),
            ("", "f()", ".a(b)", Ok(1)),
            ("", "f()", ".b", Ok(1)),
            ("", "f()", "()", Ok(1)),
            ("", "f()", "[0]", Ok(1)),
            ("", "f()", "?", Ok(1)),
            ("", "f()", ".iter().max()", TOO_MANY),
        ]);
    }

    #[test]
    fn given_operators_nested_100000_deep_when_opened_then_an_answer_comes_back() {
        check_nested(&[
            ("a + ", "f()", "", Ok(1)),
            ("", "f()", " + a", Ok(1)),
            ("a = ", "f()", "", TOO_MANY),
            ("a += ", "f()", "", TOO_MANY),
            ("!", "f()", "", Ok(1)),
            ("&", "f()", "", Ok(1)),
            ("", "f()", " as T", Ok(1)),
            ("a.ok_or(", "f()", ")?", TOO_MANY),
        ]);
    }

    #[test]
    fn given_decisions_nested_100000_deep_when_opened_then_an_answer_comes_back() {
        check_nested(&[
            ("if a { ", "f()", " }", TOO_DEEP),
            ("if a {} else ", "{ f() }", "", TOO_DEEP),
            ("if ", "f()", "{}", TOO_MANY),
            ("match ", "f()", "{}", Ok(1)),
            ("match a { b => ", "f()", " }", TOO_DEEP),
            ("a.ok_or_else(|| ", "f()", ")?", TOO_DEEP),
        ]);
    }

    #[test]
    fn given_loops_nested_100000_deep_when_opened_then_an_answer_comes_back() {
        check_nested(&[
            ("loop { ", "f()", " }", TOO_DEEP),
            ("while a { ", "f()", " }", TOO_DEEP),
            ("for a in b { ", "f()", " }", TOO_DEEP),
            ("for a in ", "f()", "{}", TOO_MANY),
        ]);
    }

    #[test]
    fn given_text_that_would_take_gigabytes_when_it_is_opened_then_it_is_given_up() {
        // The texts of IDX-0001's test.
        let costly = ";-".repeat(10_000);
        for text in [
            format!("/*{}*/{costly}", "x ".repeat(100_000)),
            format!("{}{costly}", "fn g() { a(1, 2); }\n".repeat(10_000)),
            costly,
            ";-                    ".repeat(10_000),
            ";-/*x x x x x /* x */ x x*/".repeat(10_000),
            ";-//x x x x x x x x x x\n".repeat(10_000),
            "(;".repeat(10_000),
            "[;r#\"x \" y \"#".repeat(10_000),
            "r#\"".repeat(100_000),
        ] {
            let start: String = text.chars().take(30).collect();
            let opened = open(format!("fn f() {{}}\n{text}"), "f");
            assert_eq!(opened, Err(NotOpened::NotUnderstood), "{start}");
        }
    }

    #[test]
    fn given_macros_and_attributes_that_name_programs_when_opened_then_they_are_only_text() {
        let source = "
            #[runner(\"/bin/false\")]
            fn f() {
                #[run = \"/bin/false\"] g();
                run! { \"/bin/false\" }
                env!(\"PATH\")
            }
        ";
        assert_eq!(
            written(&open(source, "f").unwrap()),
            ["cube g (g)", "cube run!", "cube env!"]
        );
    }
}
