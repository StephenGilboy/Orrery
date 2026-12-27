//! The steps inside Rust Functions.
//!
//! An inside is written as one line for each step: its symbol, its name, what it is bound to
//! behind a `=`, a `?` if it may leave, and its calls in brackets. What lies in it is one deeper,
//! and so are its ways, each with its answer in square brackets. The last line has the calls that
//! were left out.
#![cfg(test)]

use core_rules::inside::{CodeText, Each, InnerStep, Inside, NotOpened, Opener, Symbol};
use core_rules::model::{Indexer, QualifiedName, RepoPath};
use index::functions::rust::RustIndexer;
use index::inside::rust::RustOpener;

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
        if step.may_leave {
            line += " ?";
        }
        if !step.calls.is_empty() {
            line += &format!(" ({})", joined(step.calls.iter().map(|call| &call.name)));
        }
        lines.push(line);
        write(&step.inside, indent + 1, lines);
        for way in &step.ways {
            let leaves = if way.leaves { " leaves" } else { "" };
            let indent = "  ".repeat(indent + 1);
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
        check("a = b..(c(1));", &["cube c (c)"]);
        check(
            "loop { break (f(1), g(1)); }",
            &["cube f (f)", "cube g (g)"],
        );
        check("loop { break (f(1)).h(); }", &["cube f (f)", "cube h (h)"]);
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

mod names_and_texts {
    use super::*;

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
    fn mut_before_a_name_is_not_in_the_name_and_stays_in_the_text() {
        check("let mut a = f(&mut b);", &["cube f = a (f)"]);
        check(
            "let (mut a, S { mut b, ref mut c }) = f(1);",
            &["cube f = (a, S { b, ref c }) (f)"],
        );
        check_texts(
            "let a = f(&mut b, |mut c| d);",
            &["f ( & mut b , | mut c | d )"],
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
    fn the_lines_of_a_step_are_those_of_its_own_tokens() {
        let opened = inside(
            "let a = load(\n  b,\n)\n.iter()\n.filter(|x| {\n  x > 1\n})\n.map(\n  g(1),\n);",
        );
        assert_eq!(
            texts(&opened),
            [
                "2-5 load ( b ) . iter ( )",
                "6-8 … . filter ( | x | { x > 1 } )",
                "10-10 g ( 1 )",
                "9-11 … . map ( … )",
            ]
        );
    }

    #[test]
    fn a_question_mark_in_a_closure_or_an_async_block_does_not_leave() {
        check("f(|x| g(x)?);", &["cube f (f)", "  cube g ? (g)"]);
        check("f(|x| x?);", &["cube f (f)"]);
        check("f(x?);", &["cube f ? (f)"]);
        check("f(async { x? });", &["cube f (f)"]);
        check(
            "let a = |x| { f(x); x? };",
            &["cube closure = a", "  cube f (f)"],
        );
        check(
            "f(1)?.iter().map(g);",
            &["cube f ? (f, iter)", "hexagon map (map)"],
        );
        check(
            "f(1).iter().map(g)?;",
            &["cube f (f, iter)", "hexagon map ? (map)"],
        );
        check("f({ fn g() { x? } 1 });", &["cube f (f)"]);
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
    }
}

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

    #[test]
    fn a_function_with_2001_steps_or_33_levels_is_not_opened() {
        let opened = |body: String| {
            open(format!("fn f() {{ {body} }}"), "f").map(|inside| inside.in_order().count())
        };
        assert_eq!(opened("f();".repeat(2_000)), Ok(2_000));
        assert_eq!(opened("f();".repeat(2_001)), Err(NotOpened::TooManySteps));
        let nested = |levels: usize| {
            opened(format!(
                "{}f(){}",
                "f(|| ".repeat(levels - 1),
                ")".repeat(levels - 1)
            ))
        };
        assert_eq!(nested(32), Ok(32));
        assert_eq!(nested(33), Err(NotOpened::TooDeep));
    }
}
