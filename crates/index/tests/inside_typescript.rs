//! The steps inside TypeScript Functions.
//!
//! An inside is written as in the tests for Rust: one line for each step with its symbol, its name,
//! what it is bound to behind a `=`, and its calls in brackets. What lies in it is one deeper, and
//! so are its ways, each with its answer in square brackets. The last line has the calls that were
//! left out.
#![cfg(test)]

use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestRunner};

use core_rules::inside::{CodeText, Each, InnerStep, Inside, NotOpened, Opener, Symbol};
use core_rules::model::{Indexer, QualifiedName, RepoPath};
use index::functions::typescript::TypeScriptIndexer;
use index::inside::typescript::TypeScriptOpener;

fn open_at(path: &str, source: impl AsRef<[u8]>, name: &str) -> Option<Result<Inside, NotOpened>> {
    let path = RepoPath::new(path).unwrap();
    let name = QualifiedName::new(name).unwrap();
    TypeScriptOpener.open(&path, source.as_ref(), &name)
}

fn open(source: impl AsRef<[u8]>, name: &str) -> Result<Inside, NotOpened> {
    open_at("src/a.ts", source, name).unwrap()
}

/// The inside of a Function with this body.
fn inside(body: &str) -> Inside {
    open(format!("async function f() {{\n{body}\n}}"), "f").unwrap()
}

/// The same in a File that may have JSX.
fn inside_tsx(body: &str) -> Inside {
    let source = format!("async function f() {{\n{body}\n}}");
    open_at("src/a.tsx", source, "f").unwrap().unwrap()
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
        check("const x = now();", &["cube now = x (now)"]);
        check("const x = load<T, U>(a);", &["cube load = x (load)"]);
        check("super(a);", &["cube super (super)"]);
        check("const m = import(\"a\");", &["cube import = m (import)"]);
        check("load!(a);", &["cube load (load)"]);
    }

    #[test]
    fn a_new_is_a_free_call_by_its_word_and_what_it_makes() {
        check("const m = new Map();", &["cube new Map = m (new Map)"]);
        check("const m = new Map;", &["cube new Map = m (new Map)"]);
        check(
            "const m = new Map<K, V>(a);",
            &["cube new Map = m (new Map)"],
        );
        check("new a.b.C(1);", &["cube new a.b.C (new a.b.C)"]);
        check("new  X!(a);", &["cube new X (new X)"]);
        check(
            "const u = new URL(a).pathname.slice(1);",
            &["cube new URL · slice = u (new URL, slice)"],
        );
        check(
            "new (f(1))(a);",
            &["cube new (f(1)) (new (f(1)))", "left out: f"],
        );
    }

    #[test]
    fn a_call_on_a_bare_name_with_a_capital_is_free_unless_it_is_a_constant() {
        check(
            "const k = Object.keys(x);",
            &["cube Object.keys = k (Object.keys)"],
        );
        check(
            "const k = Number.parse!<T>(x);",
            &["cube Number.parse = k (Number.parse)"],
        );
        check(
            "const k = Kinds.map(f);",
            &["cube Kinds.map = k (Kinds.map)"],
        );
        check(
            "const k = Kinds!.now();",
            &["cube Kinds!.now = k (Kinds!.now)"],
        );
        for name in ["JSON", "URL", "CSS"] {
            check(
                &format!("const k = {name}.a();"),
                &[&format!("cube {name}.a = k ({name}.a)")],
            );
        }
        check("const k = KEYS.map(f);", &["hexagon map = k (map)"]);
        check("const k = KEYS_2.values();", &["left out: values"]);
        check("const k = Keys.all.map(f);", &["hexagon map = k (map)"]);
        check("const k = keys.map(f);", &["hexagon map = k (map)"]);
        check("const k = Number(x);", &["cube Number = k (Number)"]);
    }

    #[test]
    fn a_tagged_template_is_a_call_that_is_given_something() {
        check("return db.sql``;", &["cube sql (sql)"]);
        check("const r = sql`a`;", &["cube sql = r (sql)"]);
        check(
            "const r = db.sql`a ${f(1)} b`;",
            &["cube f (f)", "cube sql = r (sql)"],
        );
    }

    #[test]
    fn a_run_of_calls_is_one_cube_that_is_called_by_those_that_work() {
        check(
            "const e = now.get().add(L)?.trim().then(g)!;",
            &["cube add · then = e (get, add, trim, then)"],
        );
        check(
            "load(a).b!.go(1)[2]?.len();",
            &["cube load · go (load, go, len)"],
        );
        check(
            "const a = (load(a) as T).go(1) satisfies U;",
            &["cube load · go = a (load, go)"],
        );
        check("const a = !load(a);", &["cube load = a (load)"]);
        check("void load(a);", &["cube load (load)"]);
        check("const a = typeof load(a);", &["cube load = a (load)"]);
        check("const a = <T>load(a);", &["cube load = a (load)"]);
    }

    #[test]
    fn a_chain_that_only_reads_is_left_out_unless_it_is_awaited_a_statement_or_on_this() {
        check("const a = x.trim();", &["left out: trim"]);
        check("return x.name().motif();", &["left out: name, motif"]);
        check("const a = await x.text();", &["cube text = a (text)"]);
        check(
            "const a = (await x.text()).trim();",
            &["cube trim = a (text, trim)"],
        );
        check("x.close();", &["cube close (close)"]);
        check("x.close()", &["cube close (close)"]);
        check("(x.close());", &["cube close (close)"]);
        check("const a = this.close();", &["cube close = a (close)"]);
        check("const a = super.close();", &["cube close = a (close)"]);
        check("const a = this!.close();", &["cube close = a (close)"]);
        check("const a = this.x.close();", &["left out: close"]);
        check("yield x.close();", &["left out: close"]);
    }

    #[test]
    fn a_wrapper_is_left_out_unless_its_closure_has_a_step() {
        for name in ["all", "allSettled", "resolve"] {
            check(
                &format!("const a = await Promise.{name}(xs);"),
                &[&format!("left out: Promise.{name}")],
            );
            check(
                &format!("const a = await Promise.{name}(xs.map(f));"),
                &["hexagon map (map)", &format!("left out: Promise.{name}")],
            );
        }
        check(
            "const a = Promise.all(xs.map(f));",
            &["hexagon map (map)", "left out: Promise.all"],
        );
        check(
            "const a = Promise.race(xs);",
            &["cube Promise.race = a (Promise.race)"],
        );
        check(
            "const a = Promise.resolve(() => f());",
            &["cube Promise.resolve = a (Promise.resolve)", "  cube f (f)"],
        );
    }

    #[test]
    fn what_has_no_call_is_no_step() {
        for body in [
            "const a = b;",
            "const a = b.c[1]!;",
            "await fut;",
            "return x;",
            "let a;",
            ";",
            "",
            "const a = { b, c: 1, ...d };",
            "type A = B<typeof import(\"x\")>;",
            "interface A { [b(1)]: c }",
            "let a: { [b(1)]: c };",
            "let a: import(\"x\").T;",
            "let a: typeof import(\"x\");",
            "debugger;",
        ] {
            check(body, &[]);
        }
    }

    #[test]
    fn what_a_call_is_given_comes_before_it() {
        check(
            "a(b(c(1)), d(2));",
            &["cube c (c)", "cube b (b)", "cube d (d)", "cube a (a)"],
        );
        check(
            "f({ a: [g(1)], [h(1)]: 1, ...i(1) }, ...j(1), `${k(1)}`);",
            &[
                "cube g (g)",
                "cube h (h)",
                "cube i (i)",
                "cube j (j)",
                "cube k (k)",
                "cube f (f)",
            ],
        );
        check("x[g(1)].h(2);", &["cube g (g)", "cube h (h)"]);
        check(
            "const [a, b] = await Promise.all([f(1), g(1)]);",
            &["cube f (f)", "cube g (g)", "left out: Promise.all"],
        );
    }

    #[test]
    fn a_call_of_something_that_is_no_name_goes_by_what_is_called() {
        // But not if a call or a closure is in it.
        for value in [
            "(a || new B())",
            "(a || (() => b))",
            "(a || function () {})",
            "(a || function* () {})",
        ] {
            let steps = written(&inside(&format!("{value}(1);")));
            assert_eq!(steps.last().unwrap(), "cube () (())", "{value}");
        }
        check("(this.f)(x);", &["cube (this.f) ((this.f))"]);
        check("kinds[k]!();", &["cube kinds[k] (kinds[k])"]);
        check("f()(1);", &["cube f · () (f, ())"]);
        check("this.#go(1);", &["cube #go (#go)"]);
        check("a.b?.(1);", &["cube b (b)"]);
        check("a?.[k]?.(1);", &["cube a?.[k] (a?.[k])"]);
        check(
            "(() => h(1))();",
            &["cube closure", "  cube h (h)", "cube () (())"],
        );
    }

    #[test]
    fn the_value_of_a_name_is_kept_beside_the_step_that_gave_it() {
        check(
            "const { a, b: [c] } = load(1);",
            &["cube load = { a, b: [c] } (load)"],
        );
        check("const a = b, c = d(1);", &["cube d = c (d)"]);
        check("let a: T<U> = d(1);", &["cube d = a (d)"]);
        check("const a = d(1).b;", &["cube d = a (d)"]);
        check("const a = d(1)[0];", &["cube d = a (d)"]);
        check("const a = d(1) as T;", &["cube d = a (d)"]);
        check("const a = d(1)<T>;", &["cube d = a (d)"]);
        check("const a = [d(1)];", &["cube d (d)"]);
        check("return d(1);", &["cube d (d)"]);
        check("const a = yield d(1);", &["cube d (d)"]);
        check("{ d(1); }", &["cube d (d)"]);
    }
}

mod list_calls {
    use super::*;

    #[test]
    fn each_name_has_its_symbol_on_anything() {
        for (name, symbol) in [
            ("filter", "funnel"),
            ("map", "hexagon"),
            ("flatMap", "hexagon"),
            ("forEach", "hexagon"),
            ("reduce", "wedge"),
            ("reduceRight", "wedge"),
            ("some", "wedge"),
            ("every", "wedge"),
            ("find", "wedge"),
            ("findIndex", "wedge"),
            ("findLast", "wedge"),
            ("findLastIndex", "wedge"),
            ("join", "wedge"),
            // Rust's names say nothing here, and neither does what is nearly one.
            ("fold", "cube"),
            ("count", "cube"),
            ("sort", "cube"),
            ("includes", "cube"),
            ("filterMap", "cube"),
        ] {
            check(
                &format!("const a = xs.{name}(f);"),
                &[&format!("{symbol} {name} = a ({name})")],
            );
        }
        check("const a = map(xs);", &["cube map = a (map)"]);
    }

    #[test]
    fn a_chain_is_cut_at_each_list_call() {
        check(
            "const a = load(1).items().filter(f).map(g).slice(1);",
            &[
                "cube load (load, items)",
                "funnel filter (filter)",
                "hexagon map (map)",
                "cube slice = a (slice)",
            ],
        );
        check(
            "const a = xs.values().map(g).toArray();",
            &["hexagon map = a (values, map, toArray)"],
        );
        check(
            "const a = (await load(1)).map(g);",
            &["cube load (load)", "hexagon map = a (map)"],
        );
        check(
            "const a = rows(b)[idx(c)].some(f);",
            &[
                "cube rows (rows)",
                "cube idx (idx)",
                "wedge some = a (some)",
            ],
        );
    }

    #[test]
    fn the_steps_of_a_closure_lie_in_the_step_of_its_call() {
        check(
            "xs.forEach((x) => { g(x); h(x); });",
            &["hexagon forEach (forEach)", "  cube g (g)", "  cube h (h)"],
        );
        check(
            "xs.map(async x => await g(x));",
            &["hexagon map (map)", "  cube g (g)"],
        );
        check(
            "xs.map(function (x) { return g(x); });",
            &["hexagon map (map)", "  cube g (g)"],
        );
        check(
            "xs.map(function* (x) { yield g(x); });",
            &["hexagon map (map)", "  cube g (g)"],
        );
        check("xs.map((x) => x.y);", &["hexagon map (map)"]);
        check(
            "xs.map((x) => x.y());",
            &["hexagon map (map)", "left out: y"],
        );
        check("return (x) => g(x);", &["cube closure", "  cube g (g)"]);
    }

    #[test]
    fn the_calls_in_what_a_closure_takes_are_listed() {
        check(
            "xs.map((x = d(1), { y = e(1) }) => g(x));",
            &["hexagon map (map)", "  cube g (g)", "left out: d, e"],
        );
    }
}

mod functions_of_their_own {
    use super::*;

    #[test]
    fn they_are_not_entered() {
        for own in [
            "const g = () => h(1);",
            "const g = (() => h(1)) as T;",
            "const g = function () { h(1); };",
            "const g = async function* () { h(1); };",
            "function g() { h(1); }",
            "function* g() { h(1); }",
            "function g(a = h(1)): void;",
            "const o = { g: () => h(1) };",
            "const o = { g() { h(1); } };",
            "const o = { get g() { return h(1); } };",
            "class A { g() { h(1); } }",
            "class A { g = () => h(1); }",
            "class A { [d(1)]() { h(1); } }",
        ] {
            check(own, &[]);
        }
        check("a(function g() { h(1); });", &["cube a (a)"]);
    }

    #[test]
    fn one_whose_name_has_no_room_is_one_too() {
        let long = "x".repeat(1_001);
        check(
            &format!("const {long} = () => h(1); g(1);"),
            &["cube g (g)"],
        );
    }

    #[test]
    fn a_closure_that_the_indexer_gives_no_name_is_read() {
        check(
            "const { g } = () => h(1);",
            &["cube closure = { g }", "  cube h (h)"],
        );
        check("[() => h(1)];", &["cube closure", "  cube h (h)"]);
    }

    #[test]
    fn calls_that_do_not_run_with_the_function_are_listed() {
        check(
            "class A extends b(1) { static { c(1); } @d(1) x = e(1); }",
            &["left out: b, c, d, e"],
        );
        check("const A = class { static { b(1); } };", &["left out: b"]);
        check("abstract class A { static { b(1); } }", &["left out: b"]);
        check("module A { b(1); }", &["left out: b"]);
        check("enum A { B = c(1) }", &["left out: c"]);
        check("namespace A { b(1); }", &["left out: b"]);
        check("const { a = b(1), [c(1)]: d } = e;", &["left out: b, c"]);
        check("const [a = b(1)] = e;", &["left out: b"]);
        check(
            "class A { x = <import(\"a\").B>c(1) as import(\"d\").E; }",
            &["left out: c"],
        );
    }
}

mod misread {
    use super::*;

    #[test]
    fn a_call_with_type_arguments_behind_a_sign() {
        check(
            "const r = await db.first<T>(a);",
            &["cube first = r (first)"],
        );
        check("const r = await db.all<T>();", &["cube all = r (all)"]);
        check("const r = await xs.map<T>(f);", &["hexagon map = r (map)"]);
        check(
            "const r = await db.run<T>(a).then(b);",
            &["cube run · then = r (run, then)"],
        );
        check(
            "const r = (await db.run<T>(a)).trim();",
            &["cube run = r (run, trim)"],
        );
        check("const r = !has<T>(a);", &["cube has = r (has)"]);
        check("const r = -has<A, B<C>>(a);", &["cube has = r (has)"]);
        check("g(a + has<T>(b));", &["cube has (has)", "cube g (g)"]);
        check(
            "const r = await load<import(\"m\").T>(a);",
            &["cube load = r (load)"],
        );
        check(
            "g(a < b && c, wire<A<B<import(\"m\").T>>>(d));",
            &["cube wire (wire)", "cube g (g)"],
        );
        check(
            "const r = wire<import(\"m\").T, `a${B}`>(d);",
            &["cube wire = r (wire)"],
        );
        check(
            "const r = wire<import(\"m\").T>(a);",
            &["cube wire = r (wire)"],
        );
    }

    #[test]
    fn a_sign_behind_a_value() {
        check("g(a + b!.c(d));", &["cube c (c)", "cube g (g)"]);
        check("g(a || xs!.map(f));", &["hexagon map (map)", "cube g (g)"]);
        check("const r = !b!.c(d);", &["cube c = r (c)"]);
        check("const r = -b!.c();", &["left out: c"]);
        check("const r = <T>b!.c(d);", &["cube c = r (c)"]);
        check("const r = new X!(a);", &["cube new X = r (new X)"]);
        check(
            "const r = new X!(a).go(1);",
            &["cube new X · go = r (new X, go)"],
        );
    }

    #[test]
    fn what_is_misread_in_what_was_read_again_is_put_right_too() {
        check(
            "const r = f(a < b!, g(1)!(c) > (d));",
            &["cube g · () (g, ())", "cube f = r (f)"],
        );
        check(
            "g(-f<A>(a).b!.c<T>(1), !h<T>(a + d!.e(1)));",
            &[
                "cube f · c (f, c)",
                "cube e (e)",
                "cube h (h)",
                "cube g (g)",
            ],
        );
    }

    #[test]
    fn a_function_that_has_to_be_read_too_often_does_not_open_and_others_do() {
        // This one is read three times more.
        check(
            "f(a<T, U>(a) < b!, a > (b), y);",
            &["cube a (a)", "cube f (f)"],
        );
        // And this one would have to be read a fourth time.
        let often = "g(b<T, U>(b[a])<T, U>(a) < typeof b!.p[b], f(1) > `t`);";
        let source = format!("async function g() {{ {often} }}\nfunction h() {{ i(-a!.b(1)); }}");
        assert_eq!(open(&source, "g"), Err(NotOpened::NotUnderstood));
        assert_eq!(
            written(&open(&source, "h").unwrap()),
            ["cube b (b)", "cube i (i)"]
        );
    }

    #[test]
    fn all_signs_of_one_chain_are_read_together() {
        let signs = "!.x[0]".repeat(100);
        let body = format!("const r = a + b{signs}.c<T>(d)!.e<U>(f){signs}.g(h);");
        let name = body.trim_start_matches("const r = ").trim_end_matches(';');
        check(&body, &[&format!("cube {name} = r (c, e, g)")]);
        let body = format!("const r = await b{signs}[0]!.c<T>(d)!.e<U>(f);");
        check(&body, &["cube c · e = r (c, e)"]);
    }

    #[test]
    fn a_tagged_template_with_type_arguments() {
        for types in [
            "T",
            "import(\"m\").T[]",
            "A<B>",
            "A, B",
            "T[]",
            "{ a: string }",
            "A | B",
        ] {
            check(
                &format!("rows.map((r) => sql<{types}>`x ${{f(r)}}`);"),
                &["hexagon map (map)", "  cube f (f)", "  cube sql (sql)"],
            );
        }
        check("const r = await sql<T>`x`;", &["cube sql = r (sql)"]);
        check(
            "const r = db.sql<A<B>>`x`.then(g);",
            &["cube sql · then = r (sql, then)"],
        );
        // The grammar takes `>>>` for one sign if nothing stands behind it.
        let opened = open("const f = () => sql<A<B<C>>>`x`", "f").unwrap();
        assert_eq!(written(&opened), ["cube sql (sql)"]);
        assert_eq!(opened.text().as_str(), "sql < A < B < C > > > ` x `");
        check(
            "g(sql<A extends B ? C : D>`x`);",
            &["cube sql (sql)", "cube g (g)"],
        );
        check(
            "g((r) => sql<readonly (A | B)[]>`x`);",
            &["cube g (g)", "  cube sql (sql)"],
        );
    }

    #[test]
    fn what_starts_a_comparison_takes_no_call_out() {
        check("g(!c < -1, f(1) > (c));", &["cube f (f)", "cube g (g)"]);
    }

    #[test]
    fn names_and_texts_of_comparisons_are_as_written() {
        for body in [
            "(x.a < y.b && x.c > (y.d + 1))(1);",
            "(x.a < y.b || x.c > (y.d + 1))(1);",
            "(x.a < y.b, x!.c > (y.d + 1))(1);",
        ] {
            let name = body.strip_suffix("(1);").unwrap();
            let opened = inside(body);
            assert_eq!(written(&opened), [format!("cube {name} ({name})")]);
            let text = opened.steps()[0].text.as_str().to_owned();
            let signs = |text: &str| text.replace(' ', "");
            assert_eq!(signs(&text), signs(body.trim_end_matches(';')));
            assert!(!text.contains("& &") && !text.contains("| |"), "{text}");
        }
    }

    #[test]
    fn two_comparisons_stay_what_they_are() {
        for (first, call) in [
            ("a < b && c", None),
            ("a < b.c && c", None),
            ("a < b.c || c", None),
            ("a < (b) && c", None),
            ("a < b[0] || c", None),
            ("a! < b && c", None),
            ("a < b!.c && c", None),
            ("a < Math.min(x), c", Some("Math.min")),
            ("a < (n - 1), c", None),
            ("a < sql`x`, c", Some("sql")),
            ("a < g(b), c", Some("g")),
            ("a < xs[k(0)], c", Some("k")),
            ("a < this.n, c", None),
            ("a < xs[0].n, c", None),
            ("a < (b).c, c", None),
            ("a < [x, y].length, c", None),
            ("a < -r, c", None),
            ("a < (-r), c", None),
            ("a < xs[-r], c", None),
            ("a < (x ? 1 : 2), c", None),
            ("a < xs[x ? 0 : 1], c", None),
            ("a < (x > y), c", None),
            ("a < (k in o), c", None),
            ("a < (void 0), c", None),
            ("a < xs!.length, c", None),
            ("a < this.xs!.length, c", None),
            ("a < super.size, c", None),
            ("a < -1, g(x)", Some("g")),
            ("1 < typeof b, a && c", None),
            ("a < typeof g(b), c", Some("g")),
            ("a < b || c", None),
            ("a < import.meta.x, c", None),
            ("a < new.target, c", None),
        ] {
            for second in ["(d)", "`m`"] {
                for (start, end) in [("[", "]"), ("h(", ")")] {
                    let body = format!("const r = {start}{first} > {second}{end};");
                    let call = call.map(|name| format!("cube {name} ({name})"));
                    let around = (start == "h(").then_some("cube h = r (h)");
                    let decision = if first.contains('?') {
                        &["diamond x", "  [yes]", "  [no]"][..]
                    } else {
                        &[]
                    };
                    let calls = call.as_deref().into_iter().chain(around);
                    let expected: Vec<_> = decision.iter().copied().chain(calls).collect();
                    check(&body, &expected);
                }
            }
        }
    }

    #[test]
    fn type_arguments_that_look_like_two_comparisons_are_some() {
        for given in ["f(i < n, j > (m))", "f(i < xs[j], k > (m))"] {
            let body = format!("const r = {given};");
            check(&body, &["cube i (i)", "cube f = r (f)"]);
        }
    }

    #[test]
    fn a_call_has_its_name_its_place_and_its_text() {
        let body = "const r = await db.first<T>(a);\nconst s = g(a + b!.c!(d)!);\n\
                    import(a);\n!super(a);\n!new X!(a);\n!(a)<T>(b);\n!Object!.keys(a);\n!JSON.a<T>(b);";
        let calls: Vec<_> = inside(body)
            .in_order()
            .flat_map(|step| step.calls.clone())
            .collect();
        let calls: Vec<_> = calls
            .iter()
            .map(|call| {
                let (line, column) = (call.place.line.get(), call.place.column.get());
                format!("{line}:{column} {} {}", call.name, call.text)
            })
            .collect();
        assert_eq!(
            calls,
            [
                "2:19 first await db . first < T > ( a )",
                "3:19 c b ! . c ! ( d )",
                "3:10 g g ( a + … )",
                "4:0 import import ( a )",
                "5:1 super ! super ( a )",
                "6:1 new X ! new X ! ( a )",
                "7:7 (a) ! ( a ) < T > ( b )",
                "8:1 Object!.keys ! Object ! . keys ( a )",
                "9:1 JSON.a ! JSON . a < T > ( b )",
            ]
        );
    }

    #[test]
    fn what_was_taken_out_stays_in_the_texts() {
        check_texts(
            "const r = await db.first<T>(a);",
            &["await db . first < T > ( a )"],
        );
        check_texts("g(a + b!.c(d));", &["b ! . c ( d )", "g ( a + … )"]);
        check_texts(
            "g((r) => sql<T>`x`);",
            &["g ( ( r ) => … )", "sql < T > ` x `"],
        );
        // At the end of what the step is, and at the end of a line.
        check_texts(
            "g((r) => sql<T>`x`, a + h(1)!);",
            &["h ( 1 ) !", "g ( ( r ) => … , a + … )", "sql < T > ` x `"],
        );
        check_texts("g(await a(1)!);", &["await a ( 1 ) !", "g ( … )"]);
        let opened = inside("const n = await b(\n1\n) /* c */ !;");
        assert_eq!(texts(&opened), ["2-4 await b ( 1 ) !"]);
    }

    #[test]
    fn a_call_has_the_same_text_whether_a_sign_behind_it_was_taken_out_or_not() {
        for body in ["x(a(1)!);", "x(b + a(1)!);", "x(-a(1)! .c);"] {
            let opened = inside(body);
            let step = opened.steps().iter().find(|step| step.name.as_str() == "a");
            let text = step.unwrap().calls[0].text.as_str();
            assert_eq!(text.trim_start_matches("- "), "a ( 1 )", "{body}");
        }
    }

    #[test]
    fn another_layout_of_types_that_were_taken_out_changes_no_name_and_no_text() {
        for (one, other) in [
            ("sql<T>`x`", "sql<\n  T\n>`x`"),
            ("sql<A<B>, C>`x`", "sql<\n  A<\n    B\n  >,\n  C,\n>`x`"),
            (
                "sql<C, A<B<D>>>`x`",
                "sql<\n  C,\n  A<\n    B<\n      D\n    >\n  >\n>`x`",
            ),
            ("wire<import(\"m\").T>(a)", "wire<\n  import(\"m\").T\n>(a)"),
            (
                "wire<C, A<import(\"m\").T>>(a)",
                "wire<\n  C,\n  A<\n    import(\"m\").T\n  >,\n>(a)",
            ),
            (
                "wire<A<B<import(\"m\").T>>>(a)",
                "wire<\n  A<\n    B<\n      import(\"m\").T\n    >\n  >\n>(a)",
            ),
            ("sql<A<B>>`x`", "sql<\n  A<\n    B\n  >\n>`x`"),
            (
                "sql<A<B<C>>>`x`",
                "sql<\n  A<\n    B<\n      C\n    >\n  >\n>`x`",
            ),
            (
                "wire<typeof import(\"x\")>(a)",
                "wire<\n  typeof import(\"x\"),\n>(a)",
            ),
            ("-f<T>(a)", "-f<\n  T,\n>(\n  a,\n)"),
        ] {
            let one = inside(&format!("const {{ a = {one} }} = load(1);\ng(-b!, {one});"));
            let other = inside(&format!(
                "const {{ a = {other} }} = load(1);\ng(-b!, {other});"
            ));
            assert_eq!(written(&one), written(&other));
            assert_eq!(one.text(), other.text());
        }
        check(
            "const { a = sql< T >`x` } = load(1);",
            &["cube load = { a = sql<T>`x` } (load)", "left out: sql"],
        );
    }

    #[test]
    fn what_is_taken_out_keeps_the_lines_of_all_others() {
        let opened = inside("const r = await db.first<{\n  a: string;\r\n}>(x);\ng(1);");
        assert_eq!(
            texts(&opened),
            [
                "2-4 await db . first < { a : string ; } > ( x )",
                "5-5 g ( 1 )"
            ]
        );
        let line = |step: &InnerStep| step.calls[0].place.line.get();
        assert_eq!(line(&opened.steps()[1]), 5);
    }

    #[test]
    fn a_function_that_ends_in_what_was_taken_out_is_still_found() {
        for value in [
            "(k) => a + b(k)!",
            "(k) => a + b(k) /* c */ !",
            "(k) => !b(k)!",
            "(k) => a - b(k)<T>",
        ] {
            let source = format!("function f() {{ const g = {value};\nh(1); }}");
            let opened = open(&source, "f.g").unwrap();
            let name = value.trim_start_matches("(k) => ").replace("/* c */ ", "");
            let name = if name.starts_with('!') { "b" } else { &name };
            let expected = format!("cube {name} (b)");
            assert_eq!(written(&opened), [expected], "{value}");
            let around = open(&source, "f").unwrap();
            assert_eq!(written(&around), ["cube h (h)"], "{value}");
        }
        let text = |value: &str| {
            let opened = open(format!("const g = () => {value};"), "g").unwrap();
            opened.text().as_str().to_owned()
        };
        assert_eq!(text("a + b!"), "a + b !");
        assert_eq!(text("a + b"), "a + b");
    }

    #[test]
    fn a_function_expression_with_something_behind_it_is_one_of_its_own() {
        check(
            "x(function g() { i(1); }.bind(h(1)));",
            &["cube h (h)", "cube bind (bind)", "cube x (x)"],
        );
        check(
            "x(-a!.b, function g() { i(1); }.bind(h(1)));",
            &["cube h (h)", "cube bind (bind)", "cube x (x)"],
        );
    }

    #[test]
    fn only_what_is_in_the_function_is_read_again() {
        let source = "const a = () => { g(-x!.b(1)); };\nconst c = () => d(1);\nx = -y!.z;";
        assert_eq!(written(&open(source, "c").unwrap()), ["cube d (d)"]);
        assert_eq!(
            written(&open(source, "a").unwrap()),
            ["cube b (b)", "cube g (g)"]
        );
    }
}

mod operators {
    use super::*;

    #[test]
    fn one_whose_value_is_bound_assigned_given_back_or_all_of_a_closure_is_a_cube() {
        for sign in [
            "+",
            "-",
            "*",
            "/",
            "%",
            "**",
            "<<",
            ">>",
            ">>>",
            "&",
            "|",
            "^",
            "==",
            "!=",
            "===",
            "!==",
            "<",
            ">",
            "<=",
            ">=",
            "&&",
            "||",
            "??",
            "in",
            "instanceof",
        ] {
            check(
                &format!("const r = a {sign} b;"),
                &[&format!("cube a {sign} b = r")],
            );
        }
        check("r = a + b;", &["cube a + b = r"]);
        check("return a + b;", &["cube a + b"]);
        check("yield a + b;", &["cube a + b"]);
        check("f((x) => x + 1);", &["cube f (f)", "  cube x + 1"]);
        check(
            "f((x) => { return x + 1; });",
            &["cube f (f)", "  cube x + 1"],
        );
        check("const r = a + b * c - d;", &["cube a + b * c - d = r"]);
    }

    #[test]
    fn one_anywhere_else_is_as_if_it_were_not_there() {
        check("f(a + g(b));", &["cube g (g)", "cube f (f)"]);
        check("(a + g(b)).h(1);", &["cube g (g)", "cube h (h)"]);
        check("g((a + b)[f(1)]);", &["cube f (f)", "cube g (g)"]);
        check("const s = { a: b + c.at() };", &["left out: at"]);
        check("const s = `${a + g(b)}`;", &["cube g (g)"]);
        check("a + b;", &[]);
        check("r += a + b;", &["cube r +="]);
    }

    #[test]
    fn the_runs_of_calls_in_its_sides_belong_to_it() {
        check(
            "const r = f(g(1)) + x.at() * h(2);",
            &["cube f(g(1)) + x.at() * h(2) = r (g, f, at, h)"],
        );
        check(
            "const r = await f(1) ?? new B(2);",
            &["cube await f(1) ?? new B(2) = r (f, new B)"],
        );
        check(
            "const r = f((x) => g(x)) == b;",
            &["cube f((x) => g(x)) == b = r (f)", "  cube g (g)"],
        );
    }

    #[test]
    fn a_list_call_in_a_side_stands_before_it() {
        check(
            "const r = !load(a).some(f) && b;",
            &["wedge some (some)", "cube !load(a).some(f) && b = r (load)"],
        );
        check(
            "const r = xs[f(1)].map(g).at(h(1)) > 1;",
            &[
                "cube f (f)",
                "hexagon map (map)",
                "cube xs[f(1)].map(g).at(h(1)) > 1 = r (h, at)",
            ],
        );
        let opened = inside("const r = a && load(b).some(c).at(1);");
        assert_eq!(
            texts(&opened),
            ["2-2 … . some ( c )", "2-2 a && load ( b ) … . at ( 1 )"]
        );
    }

    #[test]
    fn what_stands_around_it_is_looked_through() {
        check("const r = !(a && b);", &["cube !(a && b) = r"]);
        check("const r = (a & 1) as T;", &["cube (a & 1) as T = r"]);
        check("const r = await (a ?? b);", &["cube await (a ?? b) = r"]);
        check("const r = (a ?? b)!.c;", &["cube (a ?? b)!.c = r"]);
        check(
            "const r = (a + b)[f(1)];",
            &["cube f (f)", "cube (a + b)[f(1)] = r"],
        );
        check_texts("const r = (a + b)[f(1)];", &["f ( 1 )", "( a + b ) [ … ]"]);
    }

    #[test]
    fn what_the_grammar_misreads_in_one_is_put_right() {
        check("const r = a + b!.c(d);", &["cube a + b!.c(d) = r (c)"]);
        check(
            "const r = a + has<T>(b);",
            &["cube a + has<T>(b) = r (has)"],
        );
        check(
            "const r = i < xs.length && c > (d);",
            &["cube i < xs.length && c > (d) = r"],
        );
        check(
            "const r = i < xs!.length || c > (d + e);",
            &["cube i < xs!.length || c > (d + e) = r"],
        );
        check_texts("const r = a + b!;", &["a + b !"]);
        check_texts("const r = i < n && c > (d);", &["i < n && c > ( d )"]);
    }

    #[test]
    fn a_name_has_one_space_for_a_gap() {
        check(
            "const r = a\n    // why\n    && ( b\n || c );",
            &["cube a && (b || c) = r"],
        );
    }
}

mod assignments {
    use super::*;

    #[test]
    fn one_binds_the_step_that_gives_its_value_and_is_a_cube_without_one() {
        check("a = b;", &["cube a ="]);
        check("a = f(1);", &["cube f = a (f)"]);
        check("a.b[1] = f(1);", &["cube f = a.b[1] (f)"]);
        check("this.a = b + 1;", &["cube b + 1 = this.a"]);
        check("a = b.at();", &["cube a =", "left out: at"]);
        check("a = await b.at();", &["cube at = a (at)"]);
        check("a = xs.map(f);", &["hexagon map = a (map)"]);
        check("a = { b: f(1) };", &["cube f (f)", "cube a ="]);
        check("a = (x) => f(x);", &["cube closure = a", "  cube f (f)"]);
        check("f((x) => (a = x));", &["cube f (f)", "  cube a ="]);
        check(
            "f(a = (x) => g(x));",
            &["cube closure = a", "  cube g (g)", "cube f (f)"],
        );
        check("f((x) => { a = x; });", &["cube f (f)", "  cube a ="]);
        check("(a as T) = f(1);", &["cube f = (a as T) (f)"]);
        check("a! = f(1);", &["cube f = a! (f)"]);
        check_texts("a = b;", &["a = b"]);
    }

    #[test]
    fn the_left_side_runs_first() {
        check("a[f()] = g();", &["cube f (f)", "cube g = a[f()] (g)"]);
        check("a.get(k).b = c;", &["cube get (get)", "cube a.get(k).b ="]);
        check("(a || b).c = d;", &["cube (a || b).c ="]);
        check(
            "f(((x) => g(x)).b = 1);",
            &[
                "cube closure",
                "  cube g (g)",
                "cube ((x) => g(x)).b =",
                "cube f (f)",
            ],
        );
        check("b.at().c = d;", &["cube b.at().c =", "left out: at"]);
        check(
            "a[f()] += g();",
            &["cube f (f)", "cube g (g)", "cube a[f()] +="],
        );
        check("delete a[f()];", &["cube f (f)", "cube delete a[f()]"]);
        check("a[i++] = f();", &["cube i++", "cube f = a[i++] (f)"]);
        check(
            "a[f()] = b[g()] = h();",
            &["cube f (f)", "cube g (g)", "cube h = a[f()] = b[g()] (h)"],
        );
        check_texts("a[f()] = b;", &["f ( )", "a [ … ] = b"]);
    }

    #[test]
    fn a_step_has_all_the_names_that_its_value_gets() {
        check("a = b = f();", &["cube f = a = b (f)"]);
        check("a = b.c = d[1] = f();", &["cube f = a = b.c = d[1] (f)"]);
        check("const x = (y = f());", &["cube f = x = y (f)"]);
        check("const x = (y = z);", &["cube y = = x"]);
        check("a = b = c;", &["cube b = = a"]);
        check("a = b += f();", &["cube f (f)", "cube b += = a"]);
        check("const x = (y = f()).z;", &["cube f = x = y (f)"]);
        check(
            "const x = (y = f()).go(1);",
            &["cube f = y (f)", "cube go = x (go)"],
        );
        check(
            "const x = (y = f())[g()];",
            &["cube f = x = y (f)", "cube g (g)"],
        );
        check("const x = await (y = f());", &["cube f = x = y (f)"]);
        check("return (a = f());", &["cube f = a (f)"]);
        check("g(a = f());", &["cube f = a (f)", "cube g (g)"]);
        check("g(a = b);", &["cube a =", "cube g (g)"]);
        // This one is not given the value, only something in it.
        check("a = [b = f()];", &["cube f = b (f)", "cube a ="]);
    }

    #[test]
    fn names_over_1000_bytes_together_are_the_first_one_alone() {
        for (more, expected) in [(0, "a = b"), (1, "a")] {
            let long = "b".repeat(999 + more);
            let expected = expected.replace('b', &long);
            check(
                &format!("a = {long} = f();"),
                &[&format!("cube f = {expected} (f)")],
            );
        }
        // Each of these names holds all that lie in it.
        let times = 300;
        let text = format!("\"{}\"", "x".repeat(10_000));
        let body = format!(
            "{}{text}{};",
            "a[".repeat(times),
            "] = b = f()".repeat(times)
        );
        let opened = inside(&body);
        assert_eq!(opened.steps().len(), times);
        for step in opened.steps() {
            let name = step.bound_to.as_ref().unwrap().as_str();
            assert!(name.starts_with("a[") && name.ends_with(']'), "{name}");
        }
    }

    #[test]
    fn a_compound_one_is_a_cube_of_its_own() {
        for sign in [
            "+=", "-=", "*=", "/=", "%=", "**=", "&=", "|=", "^=", "<<=", ">>=", ">>>=",
        ] {
            check(&format!("a {sign} 1;"), &[&format!("cube a {sign}")]);
        }
        check("total += f(x);", &["cube f (f)", "cube total +="]);
        check("at += b.at() + 1;", &["cube at +=", "left out: at"]);
        check("const x = (y += 1);", &["cube y += = x"]);
    }

    #[test]
    fn a_count_up_or_down_and_a_delete_are_cubes_as_written() {
        for body in [
            "i++",
            "i--",
            "++i",
            "--i",
            "++a.b",
            "a[0]--",
            "delete a.b",
            "delete a[b]",
            "++a!.b",
            "delete a![b]",
            "a!.b++",
        ] {
            check(&format!("{body};"), &[&format!("cube {body}")]);
            check(
                &format!("const x = {body};"),
                &[&format!("cube {body} = x")],
            );
            check(
                &format!("f({body});"),
                &[&format!("cube {body}"), "cube f (f)"],
            );
            check(
                &format!("f(() => {body});"),
                &["cube f (f)", &format!("  cube {body}")],
            );
        }
        check("const x = -i++;", &["cube i++ = x"]);
        check("const x = !delete a.b;", &["cube delete a.b = x"]);
        check("delete f(x).y;", &["cube f (f)", "cube delete f(x).y"]);
        check_texts("delete a![b];", &["delete a ! [ b ]"]);
        check_texts("++a!.b;", &["++ a ! . b"]);
        check_texts("const x = i++;", &["i ++"]);
        // These don't change anything.
        check("const x = typeof a;", &[]);
        check("void a;", &[]);
    }

    #[test]
    fn what_a_pattern_on_the_left_has_is_listed() {
        check(
            "[a, b = f()] = g();",
            &["cube g = [a, b = f()] (g)", "left out: f"],
        );
        check(
            "({ a, b: c[f()] } = g());",
            &["cube g = { a, b: c[f()] } (g)", "left out: f"],
        );
        check("[a = f()] = b;", &["cube [a = f()] =", "left out: f"]);
    }

    #[test]
    fn a_using_binds() {
        check("using x = f();", &["cube f = x (f)"]);
        check("await using x = f();", &["cube f = x (f)"]);
        check("using x = y;", &[]);
        check(
            "using x = f(), y = g();",
            &["cube f = x (f)", "cube g = y (g)"],
        );
    }

    #[test]
    fn in_a_side_of_an_operator_one_is_a_part_of_it() {
        check(
            "const r = (m = next(s)) !== null;",
            &["cube (m = next(s)) !== null = r (next)"],
        );
        check(
            "const r = a && (m[f(1)] += g(1));",
            &["cube a && (m[f(1)] += g(1)) = r (f, g)"],
        );
        check("const r = i++ + --j;", &["cube i++ + --j = r"]);
        check(
            "const r = a && delete b[f(1)];",
            &["cube a && delete b[f(1)] = r (f)"],
        );
        check(
            "const r = a && ([b = f(1)] = g(1));",
            &["cube a && ([b = f(1)] = g(1)) = r (g)", "left out: f"],
        );
        check(
            "const r = a && (m = xs.map(f));",
            &["hexagon map (map)", "cube a && (m = xs.map(f)) = r"],
        );
        // A closure in it is read for itself.
        check(
            "const r = f(() => { m = g(1); i++; }) && b;",
            &[
                "cube f(() => { m = g(1); i++; }) && b = r (f)",
                "  cube g = m (g)",
                "  cube i++",
            ],
        );
    }
}

mod sequences_and_throws {
    use super::*;

    #[test]
    fn all_but_the_last_of_a_sequence_are_statements() {
        check("a.at(), b.at();", &["cube at (at)", "cube at (at)"]);
        check(
            "const x = (a.at(), i++, b, f(1));",
            &["cube at (at)", "cube i++", "cube f = x (f)"],
        );
        check(
            "const x = (a.at(), b.at());",
            &["cube at (at)", "left out: at"],
        );
        check("const x = (f(1), b);", &["cube f (f)"]);
        check("return f(1), a + b;", &["cube f (f)", "cube a + b"]);
        check("g((a.at(), b + c));", &["cube at (at)", "cube g (g)"]);
        check(
            "const x = (a + b, c + d)[f(1)];",
            &["cube c + d = x", "cube f (f)"],
        );
        check("f((a, (x) => g(x)));", &["cube f (f)", "  cube g (g)"]);
    }

    #[test]
    fn in_a_side_of_an_operator_a_sequence_is_a_part_of_it() {
        check(
            "const r = (f(1), b.at()) > 1;",
            &["cube (f(1), b.at()) > 1 = r (f, at)"],
        );
    }

    #[test]
    fn a_thrown_new_only_wraps() {
        check(
            "throw new Limit(f(1));",
            &["cube f (f)", "left out: new Limit"],
        );
        check("throw new Limit;", &["left out: new Limit"]);
        check("throw (new Limit(a) as T);", &["left out: new Limit"]);
        check(
            "throw (f(1), new Limit(a));",
            &["cube f (f)", "left out: new Limit"],
        );
        check(
            "throw new Limit((x) => f(x));",
            &["cube new Limit (new Limit)", "  cube f (f)"],
        );
        check(
            "throw new Limit(a).with(b);",
            &["cube with (new Limit, with)"],
        );
        // Only the one that is thrown.
        check(
            "throw new Limit(new Map(a));",
            &["cube new Map (new Map)", "left out: new Limit"],
        );
        check(
            "throw f(() => new Limit(a));",
            &["cube f (f)", "  cube new Limit (new Limit)"],
        );
        check(
            "throw (e = new Limit(a));",
            &["cube new Limit = e (new Limit)"],
        );
        check("return new Limit(a);", &["cube new Limit (new Limit)"]);
    }

    #[test]
    fn what_else_is_thrown_is_given_back() {
        check("throw f(1);", &["cube f (f)"]);
        check("throw a;", &[]);
        check(
            "throw a ?? new Limit(b);",
            &["cube a ?? new Limit(b) (new Limit)"],
        );
        check("throw (a + b)[0];", &["cube (a + b)[0]"]);
        check(
            "throw (a + b)[f(1)];",
            &["cube f (f)", "cube (a + b)[f(1)]"],
        );
    }
}

mod decisions {
    use super::*;

    #[test]
    fn an_if_has_both_ways_always_and_else_if_lies_on_its_way_no() {
        check(
            "if (a) { f(); }",
            &["diamond a", "  [yes]", "    cube f (f)", "  [no]"],
        );
        check(
            "if (a) f();",
            &["diamond a", "  [yes]", "    cube f (f)", "  [no]"],
        );
        check(
            "if (a) {} else f();",
            &["diamond a", "  [yes]", "  [no]", "    cube f (f)"],
        );
        check("if (a) ; else ;", &["diamond a", "  [yes]", "  [no]"]);
        check(
            "if (a(1)) { b(); } else if (c) { d(); } else { e(); }",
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
            "if ((a) && b) {}",
            &["diamond (a) && b", "  [yes]", "  [no]"],
        );
        check_texts("if (a /* why */ && b) {}", &["a && b"]);
    }

    #[test]
    fn a_ternary_is_one_by_its_condition() {
        check(
            "const x = a ? f(1) : b;",
            &["diamond a = x", "  [yes]", "    cube f (f)", "  [no]"],
        );
        check(
            "const x = a ? b : c ? f(1) : g(1);",
            &[
                "diamond a = x",
                "  [yes]",
                "  [no]",
                "    diamond c",
                "      [yes]",
                "        cube f (f)",
                "      [no]",
                "        cube g (g)",
            ],
        );
        check(
            "f(a ? { b } : c, `${a ? 1 : 2}`);",
            &[
                "diamond a",
                "  [yes]",
                "  [no]",
                "diamond a",
                "  [yes]",
                "  [no]",
                "cube f (f)",
            ],
        );
        check(
            "const x = (a ? b : c).go(1);",
            &["diamond a", "  [yes]", "  [no]", "cube go = x (go)"],
        );
        check_texts("const x = f(a ? 1 : 2);", &["a", "f ( … )"]);
    }

    #[test]
    fn a_switch_has_a_way_for_each_case_by_its_value() {
        check(
            "switch (f(1)) { case A.b: a(); break; case g(2): { b(); } default: return; }",
            &[
                "diamond f(1) (f, g)",
                "  [A.b]",
                "    cube a (a)",
                "  [g(2)]",
                "    cube b (b)",
                "  [default] leaves",
            ],
        );
        check(
            "switch (a) { case 1: f(); g(); h(); }",
            &[
                "diamond a",
                "  [1]",
                "    cube f (f)",
                "    cube g (g)",
                "    cube h (h)",
            ],
        );
        check("switch (f(1)) {}", &["cube f (f)"]);
        check("switch (a) { default: }", &["diamond a", "  [default]"]);
        let body = "switch (a) { case xs.map(f): b(); case c ? 1 : 2: }";
        check(
            body,
            &[
                "hexagon map (map)",
                "diamond c",
                "  [yes]",
                "  [no]",
                "diamond a",
                "  [xs.map(f)]",
                "    cube b (b)",
                "  [c ? 1 : 2]",
            ],
        );
        check_texts(body, &["xs . map ( f )", "c", "a", "b ( )"]);
    }

    #[test]
    fn a_case_without_statements_is_one_way_with_the_next() {
        check(
            "switch (a) { case \"a\": case \"b\": f(); break; case \"c\": default: g(); }",
            &[
                "diamond a",
                "  [\"a\", \"b\"]",
                "    cube f (f)",
                "  [\"c\", default]",
                "    cube g (g)",
            ],
        );
        // One whose statements run on into the next has only its own.
        check(
            "switch (a) { case 1: f(); case 2: g(); case 3: }",
            &[
                "diamond a",
                "  [1]",
                "    cube f (f)",
                "  [2]",
                "    cube g (g)",
                "  [3]",
            ],
        );
        check(
            "switch (a) { case 1: // why\n case 2: {} case 3: ; case 4: case 5: }",
            &["diamond a", "  [1, 2]", "  [3]", "  [4, 5]"],
        );
    }

    #[test]
    fn a_catch_is_one_with_one_way_and_all_else_of_a_try_is_as_if_it_were_not_there() {
        check(
            "try { f(); } catch ({ a = g() }) { h(); } finally { i(); }",
            &[
                "cube f (f)",
                "diamond try",
                "  [catch]",
                "    cube h (h)",
                "cube i (i)",
                "left out: g",
            ],
        );
        check(
            "try { f(); } finally { i(); }",
            &["cube f (f)", "cube i (i)"],
        );
        check(
            "try {} catch { return; }",
            &["diamond try", "  [catch] leaves"],
        );
        check(
            "for (;;) try {} catch { break; }",
            &["loop for (;;)", "  diamond try", "    [catch] leaves"],
        );
        check_texts("try {} catch (e) { f(); }", &["catch", "f ( )"]);
    }

    #[test]
    fn an_operator_that_is_a_statement_is_one_if_its_right_side_may_not_run() {
        for (sign, answer) in [("&&", "yes"), ("||", "no"), ("??", "missing")] {
            let way = &format!("  [{answer}]");
            check(
                &format!("a {sign} f();"),
                &["diamond a", way, "    cube f (f)"],
            );
            check(
                &format!("(a {sign} b.at());"),
                &["diamond a", way, "    cube at (at)"],
            );
            check(&format!("a {sign} b;"), &["diamond a", way]);
            check(
                &format!("const x = a {sign} b;"),
                &[&format!("cube a {sign} b = x")],
            );
            check(
                &format!("f(() => a {sign} b());"),
                &["cube f (f)", &format!("  cube a {sign} b() (b)")],
            );
        }
        check(
            "a && b(1) && f();",
            &["diamond a && b(1) (b)", "  [yes]", "    cube f (f)"],
        );
        check(
            "a || (b = f());",
            &["diamond a", "  [no]", "    cube f = b (f)"],
        );
        check(
            "xs.some(f) && g();",
            &[
                "wedge some (some)",
                "diamond xs.some(f)",
                "  [yes]",
                "    cube g (g)",
            ],
        );
        check(
            "open && ws!.close();",
            &["diamond open", "  [yes]", "    cube close (close)"],
        );
        check(
            "a.b(c) || await d!.e<T>(f);",
            &["diamond a.b(c) (b)", "  [no]", "    cube e (e)"],
        );
        check("a + f();", &["cube f (f)"]);
        check_texts("a && f();", &["a", "f ( )"]);
        check_texts("f(() => { a && b; });", &["f ( ( ) => { … ; } )", "a"]);
        check(
            "a && b, c || d();",
            &[
                "diamond a",
                "  [yes]",
                "diamond c",
                "  [no]",
                "    cube d (d)",
            ],
        );
    }

    #[test]
    fn an_assignment_that_asks_first_is_one() {
        for (sign, answer) in [("??=", "missing"), ("||=", "no"), ("&&=", "yes")] {
            let way = &format!("  [{answer}]");
            check(
                &format!("a {sign} f(1);"),
                &["diamond a", way, "    cube f = a (f)"],
            );
            let body = format!("a.b {sign} c;");
            check(
                &body,
                &["diamond a.b", way, &format!("    cube a.b {sign}")],
            );
            check_texts(&body, &["a . b", &format!("{sign} c")]);
        }
        check(
            "const x = (y ??= f(1));",
            &["diamond y = x", "  [missing]", "    cube f = y (f)"],
        );
        check(
            "x = y ??= z;",
            &["diamond y = x", "  [missing]", "    cube y ??="],
        );
        check(
            "x ??= y ??= f(1);",
            &[
                "diamond x",
                "  [missing]",
                "    diamond y = x",
                "      [missing]",
                "        cube f = y (f)",
            ],
        );
        check(
            "a[f(1)].at(2).b ??= c + 1;",
            &[
                "diamond a[f(1)].at(2).b (f, at)",
                "  [missing]",
                "    cube c + 1 = a[f(1)].at(2).b",
            ],
        );
        check(
            "xs.find(f)!.a ||= g(1);",
            &[
                "wedge find (find)",
                "diamond xs.find(f)!.a",
                "  [no]",
                "    cube g = xs.find(f)!.a (g)",
            ],
        );
        check_texts("f(a ??= b);", &["a", "??= b", "f ( … )"]);
    }

    #[test]
    fn a_way_leaves_if_it_ends_in_one_of_these() {
        // Each as the way of an `if`, and as a `case`.
        for (way, of_if, of_case) in [
            ("return;", true, true),
            ("return f(1);", true, true),
            ("g(); return", true, true),
            ("throw a;", true, true),
            ("continue;", true, true),
            ("break;", true, false),
            ("g(); break;", true, false),
            ("{ break; }", true, false),
            ("break l;", true, true),
            ("continue l;", true, true),
            ("{ return; }", true, true),
            ("return; g();", false, false),
            ("return; ;", true, true),
            ("return; // why\n", true, true),
            ("return h; function h() {}", true, true),
            ("return h; function* h() {}", true, true),
            ("return h; async function h() {}", true, true),
            ("if (b) return; else return;", false, false),
            ("if (b) break;", false, false),
            ("() => { return; };", false, false),
            ("try { return; } catch {}", false, false),
            ("try { return; } finally {}", true, true),
            ("try { break; } finally {}", true, false),
            ("try {} finally { return; }", true, true),
            ("try {} catch {} finally { return; }", true, true),
            ("try {} catch { return; }", false, false),
            (
                "try { try { return; } finally {} } finally { f(); }",
                true,
                true,
            ),
            ("g();", false, false),
            ("{}", false, false),
        ] {
            let source = |body: &str| format!("function f() {{ l: for (;;) {{ {body} }} }}");
            let ways = |body: &str| {
                let opened = open(source(body), "f").unwrap();
                let decision = opened.steps()[0].inside[0].ways.iter();
                decision.map(|way| way.leaves).collect::<Vec<_>>()
            };
            assert_eq!(
                ways(&format!("if (a) {{ {way}\n }}")),
                [of_if, false],
                "{way}"
            );
            assert_eq!(
                ways(&format!("if (a) {{}} else {{ {way}\n }}")),
                [false, of_if],
                "{way}"
            );
            assert_eq!(
                ways(&format!("switch (a) {{ case 1: {way}\n case 2: f(); }}")),
                [of_case, false],
                "{way}"
            );
        }
        check("if (a) return;", &["diamond a", "  [yes] leaves", "  [no]"]);
        // In a `case` a `break` leaves if it doesn't end it.
        check(
            "switch (a) { case 1: if (b) break; f(); }",
            &[
                "diamond a",
                "  [1]",
                "    diamond b",
                "      [yes] leaves",
                "      [no]",
                "    cube f (f)",
            ],
        );
    }

    #[test]
    fn the_value_of_a_way_counts_as_that_of_the_whole_does() {
        for (start, bound, end) in [
            ("const x = ", " = x", ";"),
            ("x = ", " = x", ";"),
            ("return ", "", ";"),
            ("return (", "", ");"),
            ("const x = (y, ", " = x", ");"),
        ] {
            check(
                &format!("{start}a ? b + 1 : c.at(){end}"),
                &[
                    &format!("diamond a{bound}"),
                    "  [yes]",
                    "    cube b + 1",
                    "  [no]",
                    "left out: at",
                ],
            );
        }
        check(
            "f((x) => x ? x + 1 : 2);",
            &[
                "cube f (f)",
                "  diamond x",
                "    [yes]",
                "      cube x + 1",
                "    [no]",
            ],
        );
        check(
            "f(a ? b + 1 : c.at());",
            &[
                "diamond a",
                "  [yes]",
                "  [no]",
                "cube f (f)",
                "left out: at",
            ],
        );
        // As a statement, both are statements.
        check(
            "a ? b + 1 : c.at();",
            &["diamond a", "  [yes]", "  [no]", "    cube at (at)"],
        );
        check(
            "a ? b && c.at() : 1;",
            &[
                "diamond a",
                "  [yes]",
                "    diamond b",
                "      [yes]",
                "        cube at (at)",
                "  [no]",
            ],
        );
        check(
            "throw a ? new A(1) : new B(f(1));",
            &[
                "diamond a",
                "  [yes]",
                "  [no]",
                "    cube f (f)",
                "left out: new A, new B",
            ],
        );
    }

    #[test]
    fn a_decision_in_something_stands_before_it() {
        check(
            "f(a ? b() : c(), d());",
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
            "total += a ? b() : 0;",
            &[
                "diamond a",
                "  [yes]",
                "    cube b (b)",
                "  [no]",
                "cube total +=",
            ],
        );
        check(
            "const x = (a ? b() : 0) + 1;",
            &[
                "diamond a",
                "  [yes]",
                "    cube b (b)",
                "  [no]",
                "cube (a ? b() : 0) + 1 = x",
            ],
        );
        check_texts("const x = (a ? 1 : 0) + 1;", &["a", "( … ) + 1"]);
    }
}

mod loops {
    use super::*;

    #[test]
    fn each_is_a_hexagon_by_its_word_and_header_with_its_steps_inside() {
        for header in [
            "for (const a of b.c)",
            "for (a of b)",
            "for (const [k, v] of b)",
            "for await (const a of b)",
            "for (const k in b)",
            "for (let i = 0, n = 1; i < n; i++, n--)",
            "for (i = 0; i < n;)",
            "for (;;)",
            "while (a.b > 1)",
        ] {
            for body in ["f();", "{ f(); }"] {
                check(
                    &format!("{header} {body}"),
                    &[&format!("loop {header}"), "  cube f (f)"],
                );
            }
        }
        check(
            "l: for (;;) { f(); break l; }",
            &["loop for (;;)", "  cube f (f)"],
        );
        check("for (;;);", &["loop for (;;)"]);
        check(
            "for (const a of b) for (const c of a) f(c);",
            &[
                "loop for (const a of b)",
                "  loop for (const c of a)",
                "    cube f (f)",
            ],
        );
        check_texts("for (;;) {}", &["( ; ; )"]);
        check_texts("for await (const a of b) {}", &["await ( const a of b )"]);
        check_texts(
            "for /* c */ (const a of b) /* d */ {}",
            &["( const a of b )"],
        );
    }

    #[test]
    fn a_do_is_called_by_what_it_asks_and_has_the_lines_of_that() {
        check(
            "do { f(); } while (a !== b);",
            &["loop do … while (a !== b)", "  cube f (f)"],
        );
        check(
            "do f(); while (g(1));",
            &["loop do … while (g(1)) (g)", "  cube f (f)"],
        );
        check(
            "do { f(); } while (xs.some(g));",
            &[
                "wedge some (some)",
                "loop do … while (xs.some(g))",
                "  cube f (f)",
            ],
        );
        let opened = inside("do {\nf();\n} while (\na\n);");
        assert_eq!(texts(&opened), ["4-6 ( a )", "3-3 f ( )"]);
    }

    #[test]
    fn what_one_goes_through_stands_before_it() {
        check(
            "for (const a of load(b).filter(f)) { g(a); }",
            &[
                "cube load (load)",
                "funnel filter (filter)",
                "loop for (const a of load(b).filter(f))",
                "  cube g (g)",
            ],
        );
        check(
            "for (const a of b.values()) {}",
            &["loop for (const a of b.values())", "left out: values"],
        );
        check(
            "for (const a of b + c) {}",
            &["loop for (const a of b + c)"],
        );
        check(
            "for (const { a = f() } of b) {}",
            &["loop for (const { a = f() } of b)", "left out: f"],
        );
        check(
            "for (var a = f() in b) {}",
            &["loop for (var a = f() in b)", "left out: f"],
        );
        check_texts(
            "for (const a of load(b).filter(f)) {}",
            &["load ( b )", "… . filter ( f )", "( const a of … )"],
        );
    }

    #[test]
    fn a_header_has_its_calls_and_nothing_is_bound_beside_it() {
        check(
            "while ((m = next(s)) !== null) { f(m); }",
            &["loop while ((m = next(s)) !== null) (next)", "  cube f (f)"],
        );
        check("while (a = next()) {}", &["loop while (a = next()) (next)"]);
        check(
            "while (i--, f(1), b ??= g(1)) {}",
            &["loop while (i--, f(1), b ??= g(1)) (f, g)"],
        );
        check(
            "for (let i = f(1), { b = z() } = g(); i < h(i); i += k(1), j++) { l(); }",
            &[
                "loop for (let i = f(1), { b = z() } = g(); i < h(i); i += k(1), j++) (f, g, h, k)",
                "  cube l (l)",
                "left out: z",
            ],
        );
        check(
            "for (let i = xs.map(f); a ? b : c; ) {}",
            &[
                "hexagon map (map)",
                "diamond a",
                "  [yes]",
                "  [no]",
                "loop for (let i = xs.map(f); a ? b : c;)",
            ],
        );
        check(
            "while (!xs.some(f) && g(1)) { h(); }",
            &[
                "wedge some (some)",
                "loop while (!xs.some(f) && g(1)) (g)",
                "  cube h (h)",
            ],
        );
        check(
            "while (a.every((x) => f(x))) {}",
            &[
                "wedge every (every)",
                "  cube f (f)",
                "loop while (a.every((x) => f(x)))",
            ],
        );
        check(
            "for (let i = a + f(1); ; ) {}",
            &["loop for (let i = a + f(1); ;) (f)"],
        );
        let opened = inside("while (f(a)\n && b) {\n g();\n}");
        assert_eq!(texts(&opened), ["2-3 ( f ( a ) && b )", "4-4 g ( )"]);
    }

    #[test]
    fn the_last_thing_in_one_is_a_statement() {
        check("for (;;) a.at();", &["loop for (;;)", "  cube at (at)"]);
        check(
            "for (;;) a && f();",
            &[
                "loop for (;;)",
                "  diamond a",
                "    [yes]",
                "      cube f (f)",
            ],
        );
    }
}

mod in_a_condition {
    use super::*;

    /// The steps before the diamond, and the diamond itself, in each place that is a condition.
    #[track_caller]
    fn check_condition(condition: &str, before: &[&str], diamond: &str) {
        let ways = ["  [yes]", "  [no]"];
        let expected = [before, &[diamond], &ways].concat();
        check(&format!("if ({condition}) {{}}"), &expected);
        let last = format!("{diamond} = r");
        let last = match diamond.split_once(" (") {
            Some((name, calls)) if diamond.ends_with(')') && !name.contains('(') => {
                format!("{name} = r ({calls}")
            }
            _ => last,
        };
        if !diamond.contains('(') {
            let expected = [before, &[last.as_str()], &ways].concat();
            check(&format!("const r = {condition} ? a : b;"), &expected);
        }
    }

    #[test]
    fn the_runs_of_calls_belong_to_the_diamond() {
        check_condition(
            "a(b(1)).c(2) && x.at() > d(3)",
            &[],
            "diamond a(b(1)).c(2) && x.at() > d(3) (b, a, c, at, d)",
        );
        check_condition("await f(1)", &[], "diamond await f(1) (f)");
        check_condition("new A(f(1))", &[], "diamond new A(f(1)) (f, new A)");
        check_condition("(a.b!)(x)", &[], "diamond (a.b!)(x) ((a.b!))");
        check_condition("a < b.c && c > (d)", &[], "diamond a < b.c && c > (d)");
        check_condition(
            "(m = f(1)) && (i++, g(1))",
            &[],
            "diamond (m = f(1)) && (i++, g(1)) (f, g)",
        );
        check("f(1) ? a : b;", &["diamond f(1) (f)", "  [yes]", "  [no]"]);
        check(
            "const r = (m = f(1)) ? a : b;",
            &["diamond (m = f(1)) = r (f)", "  [yes]", "  [no]"],
        );
    }

    #[test]
    fn a_list_call_stands_before_and_takes_the_reading_calls_beside_it() {
        check_condition(
            "load(a).values().some(f)",
            &["wedge some (some)"],
            "diamond load(a).values().some(f) (load, values)",
        );
        check_condition(
            "xs.values().some(f)",
            &["wedge some (values, some)"],
            "diamond xs.values().some(f)",
        );
        check_condition(
            "xs.find(f)?.go(g(1))",
            &["wedge find (find)"],
            "diamond xs.find(f)?.go(g(1)) (g, go)",
        );
        check_condition(
            "xs.filter(first(n)).some(f)",
            &[
                "cube first (first)",
                "funnel filter (filter)",
                "wedge some (some)",
            ],
            "diamond xs.filter(first(n)).some(f)",
        );
        check_texts("if (!xs.some(f)) {}", &["xs . some ( f )", "! …"]);
        check_texts("if (xs.some(f)) {}", &["xs . some ( f )", "…"]);
        let opened = inside("if (xs\n.some(f)\n) { g(1); }");
        assert_eq!(
            texts(&opened),
            ["2-3 xs . some ( f )", "2-3 …", "4-4 g ( 1 )"]
        );
    }

    #[test]
    fn an_index_right_before_a_list_call_belongs_to_that() {
        check(
            "const c = rows(a)[idx(b)].some(f);",
            &[
                "cube rows (rows)",
                "cube idx (idx)",
                "wedge some = c (some)",
            ],
        );
        let before = ["cube idx (idx)", "wedge some (some)"];
        check_condition(
            "rows(a)[idx(b)].some(f) > 0",
            &before,
            "diamond rows(a)[idx(b)].some(f) > 0 (rows)",
        );
        check_texts(
            "if (rows(a)[idx(b)].some(f) > 0) {}",
            &["idx ( b )", "… [ … ] . some ( f )", "rows ( a ) … > 0"],
        );
        let of = |last: &'static str| [&before[..], &[last]].concat();
        check(
            "const r = rows(a)[idx(b)].some(f) > 0;",
            &of("cube rows(a)[idx(b)].some(f) > 0 = r (rows)"),
        );
        check(
            "while (rows(a)[idx(b)].some(f)) {}",
            &of("loop while (rows(a)[idx(b)].some(f)) (rows)"),
        );
        check(
            "do {} while (rows(a)[idx(b)].some(f));",
            &of("loop do … while (rows(a)[idx(b)].some(f)) (rows)"),
        );
        check(
            "for (; rows(a)[idx(b)].some(f); ) {}",
            &of("loop for (; rows(a)[idx(b)].some(f);) (rows)"),
        );
        check(
            "switch (rows(a)[idx(b)].some(f)) { default: }",
            &[
                &of("diamond rows(a)[idx(b)].some(f) (rows)")[..],
                &["  [default]"],
            ]
            .concat(),
        );
        check(
            "switch (a) { case rows(a)[idx(b)].some(f): }",
            &[
                &of("diamond a (rows)")[..],
                &["  [rows(a)[idx(b)].some(f)]"],
            ]
            .concat(),
        );
        check(
            "rows(a)[idx(b)].some(f) && g();",
            &[
                &of("diamond rows(a)[idx(b)].some(f) (rows)")[..],
                &["  [yes]", "    cube g (g)"],
            ]
            .concat(),
        );
        check(
            "rows(a)[idx(b)].find(f)!.c ??= 1;",
            &[
                "cube idx (idx)",
                "wedge find (find)",
                "diamond rows(a)[idx(b)].find(f)!.c (rows)",
                "  [missing]",
                "    cube rows(a)[idx(b)].find(f)!.c ??=",
            ],
        );
    }

    #[test]
    fn a_closure_lies_in_the_step_that_has_its_call() {
        check(
            "if (a((x) => { m = f(x); })) { g(); }",
            &[
                "diamond a((x) => { m = f(x); }) (a)",
                "  cube f = m (f)",
                "  [yes]",
                "    cube g (g)",
                "  [no]",
            ],
        );
    }

    #[test]
    fn a_decision_in_one_stands_before_it() {
        check(
            "if (a ? b(1) : c) {}",
            &[
                "diamond a",
                "  [yes]",
                "    cube b (b)",
                "  [no]",
                "diamond a ? b(1) : c",
                "  [yes]",
                "  [no]",
            ],
        );
    }

    #[test]
    fn a_list_call_on_an_assignment_in_one_stands_before_it_and_so_does_that() {
        check(
            "while ((xs = await next()).filter(f).length) {}",
            &[
                "cube next = xs (next)",
                "funnel filter (filter)",
                "loop while ((xs = await next()).filter(f).length)",
            ],
        );
    }
}

/// `refill` of Polyphony at #538, a Function that people wrote.
mod refill {
    use super::*;

    const SOURCE: &str = "
export async function refill(env: Env, log: FermataLog, db: D1Database, now: number): Promise<void> {
  const facts = await safetyFacts(db, now - REFILL_SECONDS);
  if (!facts.ok) {
    logFermata(log, \"safety_log_failed\");
    return;
  }
  const there = new Set<string>();
  try {
    const bucket = env[\"SAFETY_LOG\"] as SafetyBucket;
    for (const kind of new Set(facts.value.map((f) => f.kind))) {
      let cursor: string | undefined;
      do {
        const page = await bucket.list({ prefix: `${SAFETY_LOG_PREFIX}${kind}/`, ...(cursor === undefined ? {} : { cursor }) });
        for (const o of page.objects) there.add(o.key);
        cursor = page.truncated ? page.cursor : undefined;
      } while (cursor !== undefined);
    }
  } catch {
    logFermata(log, \"safety_log_failed\");
    return;
  }
  await record(env, log, facts.value.filter((f) => !there.has(safetyKey(f))));
}
";

    #[test]
    fn its_steps_are_those_that_were_read_by_hand() {
        let opened = open(SOURCE, "refill").unwrap();
        assert_eq!(
            written(&opened),
            [
                "cube safetyFacts = facts (safetyFacts)",
                "diamond !facts.ok",
                "  [yes] leaves",
                "    cube logFermata (logFermata)",
                "  [no]",
                "cube new Set = there (new Set)",
                "hexagon map (map)",
                "cube new Set (new Set)",
                "loop for (const kind of new Set(facts.value.map((f) => f.kind)))",
                "  loop do … while (cursor !== undefined)",
                "    diamond cursor === undefined",
                "      [yes]",
                "      [no]",
                "    cube list = page (list)",
                "    loop for (const o of page.objects)",
                "      cube add (add)",
                "    diamond page.truncated = cursor",
                "      [yes]",
                "      [no]",
                "diamond try",
                "  [catch] leaves",
                "    cube logFermata (logFermata)",
                "funnel filter (filter)",
                "  cube safetyKey (safetyKey)",
                "  cube has (has)",
                "cube record (record)",
            ]
        );
        assert_eq!(
            texts(&opened),
            [
                "3-3 await safetyFacts ( db , now - REFILL_SECONDS )",
                "4-4 ! facts . ok",
                "5-5 logFermata ( log , \"safety_log_failed\" )",
                "8-8 new Set < string > ( )",
                "11-11 facts . value . map ( ( f ) => f . kind )",
                "11-11 new Set ( … )",
                "11-11 ( const kind of … )",
                "17-17 ( cursor !== undefined )",
                "14-14 cursor === undefined",
                "14-14 await bucket . list ( { prefix : ` ${ SAFETY_LOG_PREFIX } ${ kind } / ` , ... ( … ) } )",
                "15-15 ( const o of page . objects )",
                "15-15 there . add ( o . key )",
                "16-16 page . truncated",
                "19-19 catch",
                "20-20 logFermata ( log , \"safety_log_failed\" )",
                "23-23 facts . value . filter ( ( f ) => … )",
                "23-23 safetyKey ( f )",
                "23-23 ! there . has ( … )",
                "23-23 await record ( env , log , … )",
            ]
        );
        let takes: Vec<_> = opened
            .takes()
            .iter()
            .map(|input| input.name.to_string())
            .collect();
        assert_eq!(takes, ["env", "log", "db", "now"]);
        assert_eq!(opened.gives().unwrap().as_str(), "Promise<void>");
        assert!(opened.left_out().is_empty());
    }
}

mod limits {
    use super::*;

    fn opened(body: &str) -> Result<usize, NotOpened> {
        open(format!("function f() {{ {body} }}"), "f").map(|inside| inside.in_order().count())
    }

    #[test]
    fn a_function_with_2001_steps_is_not_opened() {
        for (statement, steps) in [
            ("f();", 1),
            ("a = b;", 1),
            ("i++;", 1),
            ("a ??= b;", 2),
            ("if (a) f();", 2),
            ("a && f();", 2),
            ("for (;;) f();", 2),
            ("try {} catch { f(); }", 2),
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
            ("f(() => ", "f()", ")"),
            ("() => ", "f()", ""),
            ("while (a) { ", "f();", " }"),
            ("do ", "f();", " while (a);"),
            ("for (;;) ", "f();", ""),
            ("for (const a of b) ", "f();", ""),
            ("if (a) ", "f();", ""),
            ("if (a) {} else ", "f();", ""),
            ("switch (a) { case 1: ", "f();", " }"),
            ("a ? 1 : ", "f()", ""),
            ("a ??= ", "f()", ""),
            ("a && (", "f()", ")"),
            ("try {} catch { ", "f();", " }"),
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
}

mod texts_as_written {
    use super::*;

    #[test]
    fn another_layout_changes_no_name_and_no_text() {
        let one = inside(
            "const { a, b } = load(x, { c: [1, 2], d }, (e) => g(e))?.go(`a ${h(1)} b`, [i]);\n\
             xs.map<T>((x) => x.y).filter(Boolean);\n\
             new Map<K, V>([[k, v]]);",
        );
        let other = inside(
            "// before\nconst {\n  a,\n  b,\n} = load(\n  x, // x\n  {\n    c: [\n      1,\n      2,\n    ],\n    d,\n  },\n  \
             (\n    e,\n  ) => g(\n    e,\n  ),\n)\n  ?.go(\n    `a ${\n      h(1)\n    } b`,\n    [\n      i,\n    ],\n  );\n\
             xs\n  .map<\n    T\n  >(\n    (x) => x.y,\n  )\n  /* c */\n  .filter(\n    Boolean,\n  );\n\
             new Map<\n  K,\n  V\n>(\n  [\n    [\n      k,\n      v,\n    ],\n  ],\n);",
        );
        assert_eq!(written(&one), written(&other));
        let texts = |inside: &Inside| -> Vec<_> {
            inside.in_order().map(|step| step.text.clone()).collect()
        };
        assert_eq!(texts(&one), texts(&other));
        assert_eq!(one.text(), other.text());
    }

    #[test]
    fn names_have_a_space_for_a_gap_and_none_at_brackets_and_dots() {
        check(
            "xs [ `a${ b }` ] ?. ( );",
            &["cube xs [`a${b}`] (xs [`a${b}`])"],
        );
        check("const { a , b } = f(1);", &["cube f = { a, b } (f)"]);
        for (value, name) in [
            ("(a as B)", "(a as B)"),
            ("( <B>a )", "(<B>a)"),
            ("(a ?? { ...b . c })", "(a ?? { ...b.c })"),
            ("[ `a${ b }` , c ]", "[`a${b}`, c]"),
            ("(a as B< C , D >[ ])", "(a as B<C, D>[])"),
            ("(a as < T >( b: T ) => T)", "(a as <T>(b: T) => T)"),
        ] {
            let named = format!("cube {name} ({name})");
            check(&format!("{value}<T>!(1);"), &[&named]);
        }
        let named = "(a ? { b: c } : d?.e)";
        check(
            "(a ? { b: c } : d ?. e)(1);",
            &[
                "diamond a",
                "  [yes]",
                "  [no]",
                &format!("cube {named} ({named})"),
            ],
        );
        let named = "(<A b={c}>{d}<B/> <C></C></A>)";
        assert_eq!(
            written(&inside_tsx(
                "(<A b={ c } >\n{ d }\n<B  /> <C></C>\n</A>)(1);"
            )),
            [format!("cube {named} ({named})")]
        );
        let named = "(a ? <b/> : c)";
        assert_eq!(
            written(&inside_tsx("(a ? <b/> : c)(1);")).last(),
            Some(&format!("cube {named} ({named})"))
        );
        check("const [ , a , , ] = f(1);", &["cube f = [, a,,] (f)"]);
        check("const [,, a, ] = f(1);", &["cube f = [,, a] (f)"]);
    }

    #[test]
    fn a_change_in_a_literal_a_sign_or_an_await_shows_in_the_text() {
        check_texts("f(\"a  b\", /x  y/g);", &["f ( \"a  b\" , /x  y/g )"]);
        check_texts("f(`a  ${b} `);", &["f ( ` a   ${ b }   ` )"]);
        check_texts("await f(a!);", &["await f ( a ! )"]);
        check_texts(
            "f(a?.b, [,], [,,], [a,]);",
            &["f ( a ?. b , [ , ] , [ , , ] , [ a ] )"],
        );
    }

    #[test]
    fn jsx_text_says_the_same_however_it_is_broken_over_lines() {
        let text = |jsx: &str| inside_tsx(&format!("f({jsx});")).text().as_str().to_owned();
        let plain = text("<p>hello</p>");
        assert_eq!(plain, "{ f ( < p > hello </ p > ) ; }");
        assert_eq!(text("<p>\n  hello\n</p>"), plain);
        assert_eq!(text("<p>\r\n  hello\r\n</p>"), plain);
        assert_eq!(text("<p>a\n  b</p>"), text("<p>a b</p>"));
        assert_eq!(text("<p>\n  {a}\n</p>"), text("<p>{a}</p>"));
        assert_ne!(text("<p>hello {b}</p>"), text("<p>hello{b}</p>"));
        assert_ne!(text("<p> {b}</p>"), text("<p>{b}</p>"));
        // An entity and what is beside it are one text.
        assert_eq!(text("<p>a &amp; b</p>"), text("<p>a &amp;\n  b</p>"));
        assert_ne!(text("<p>a &amp; b</p>"), text("<p>a &amp;b</p>"));
        // Only what JSX itself takes for a gap is one.
        assert_ne!(text("<p>\u{a0}a</p>"), text("<p> a</p>"));
    }

    #[test]
    fn jsx_has_its_calls_and_the_same_name_in_another_layout() {
        let opened = |jsx: &str| written(&inside_tsx(&format!("const a = ({jsx})[f(1)](2);")));
        let one = "<A b={g(1)} {...h(1)}>x {i(1)} <C /></A>";
        let other = "<A\n  b={g(1)}\n  {...h(1)}\n>\n  x {i(1)} <C/>\n</A>";
        assert_eq!(opened(one), opened(other));
        assert_eq!(opened(one).len(), 5);
        assert_eq!(opened(one)[..3], ["cube g (g)", "cube h (h)", "cube i (i)"]);
        let plain = "const a = (<b c={ d }>\n  x\n</b>)(1);";
        let name = "(<b c={d}>x</b>)";
        assert_eq!(
            written(&inside_tsx(plain)),
            [format!("cube {name} = a ({name})")]
        );
    }

    #[test]
    fn a_step_in_another_is_a_gap_in_its_text_and_an_await_belongs_to_its_call() {
        check_texts(
            "const a = (await load(1)).filter((x) => g(x)).b(2);",
            &[
                "await load ( 1 )",
                "( … ) . filter ( ( x ) => … )",
                "g ( x )",
                "… . b ( 2 )",
            ],
        );
    }
}

mod what_goes_in_and_out {
    use super::*;

    fn signature(source: &str, name: &str) -> (Vec<String>, Option<String>) {
        let opened = open(source, name).unwrap();
        let takes = opened
            .takes()
            .iter()
            .map(|input| match &input.written_type {
                Some(written_type) => format!("{}: {written_type}", input.name),
                None => input.name.to_string(),
            });
        let gives = opened.gives().map(ToString::to_string);
        (takes.collect(), gives)
    }

    #[track_caller]
    fn check_signature(source: &str, takes: &[&str], gives: Option<&str>) {
        let found = signature(source, "f");
        let takes: Vec<_> = takes.iter().map(ToString::to_string).collect();
        assert_eq!(found, (takes, gives.map(ToOwned::to_owned)), "{source}");
    }

    #[test]
    fn each_parameter_has_its_name_or_pattern_and_its_type_as_written() {
        check_signature(
            "function f(a, b?: B, { c, d }: { c: C; d: D }, ...e: E[]): Promise<void> {}",
            &["a", "b: B", "{ c, d }: { c: C; d: D }", "...e: E[]"],
            Some("Promise<void>"),
        );
        check_signature("function f() {}", &[], None);
        check_signature("const f = x => x;", &["x"], None);
        check_signature(
            "const f = (x: X = d(1)): x is Y => x;",
            &["x: X"],
            Some("x is Y"),
        );
        check_signature("function f(x): asserts x {}", &["x"], Some("asserts x"));
    }

    #[test]
    fn words_before_a_parameter_are_no_part_of_it() {
        let source = "class A { constructor(@I(1) private readonly a: B, public c = 1) {} }";
        let found = signature(source, "A.constructor");
        assert_eq!(found, (vec!["a: B".to_owned(), "c".to_owned()], None));
    }

    #[test]
    fn this_goes_in_once_if_the_body_names_it() {
        check_signature("function f(a) { this.b(); }", &["this", "a"], None);
        check_signature("function f() { x.map(() => this.b); }", &["this"], None);
        check_signature("function f() { x(open && this!.b(1)); }", &["this"], None);
        check_signature("async function f() { await this<T>(1); }", &["this"], None);
        check_signature("function f() { const g = () => this.b; }", &["this"], None);
        check_signature(
            "function f(a, this: T) { this.b(); }",
            &["a", "this: T"],
            None,
        );
        check_signature("function f(this: T) {}", &["this: T"], None);
        for inner in [
            "function g() { this.b; }",
            "function* g() { this.b; }",
            "x(function () { this.b; });",
            "x(function* () { this.b; });",
            "x({ g() { this.b; } });",
            "class A { b = this.c; }",
            "let a: this;",
            "",
        ] {
            check_signature(&format!("function f() {{ {inner} }}"), &[], None);
        }
        check_signature(
            "function f() { class A extends this.B {} }",
            &["this"],
            None,
        );
    }

    #[test]
    fn a_default_is_in_the_text_of_the_whole_and_its_calls_are_listed() {
        let source = "function f(a = g(1), { b = h(1) } = i(1), @d(1) c) { j(1); }";
        let opened = open(source, "f").unwrap();
        assert_eq!(written(&opened), ["cube j (j)", "left out: g, h, i, d"]);
        let texts: Vec<_> = opened
            .left_out()
            .iter()
            .map(|call| call.text.as_str())
            .collect();
        assert_eq!(texts, ["g ( 1 )", "h ( 1 )", "i ( 1 )", "d ( 1 )"]);
        assert_eq!(opened.text().as_str(), "g ( 1 ) i ( 1 ) { j ( 1 ) ; }");
    }
}

mod which_functions_open {
    use super::*;

    #[test]
    fn each_function_opens_by_the_name_that_the_indexer_gives() {
        let source = "\
            export default () => a(1);\n\
            class C { m() { b(1); } get p() { return c(1); } q = () => d(1); }\n\
            const o = { r: () => e(1), 's t'() { f(1); } };\n\
            function u() { const v = () => g(1); }\n\
            function u() { h(1); }\n";
        let found = |name| written(&open(source, name).unwrap());
        assert_eq!(found("default"), ["cube a (a)"]);
        assert_eq!(found("C.m"), ["cube b (b)"]);
        assert_eq!(found("C.p"), ["cube c (c)"]);
        assert_eq!(found("C.q"), ["cube d (d)"]);
        assert_eq!(found("o.r"), ["cube e (e)"]);
        assert_eq!(found("o.s t"), ["cube f (f)"]);
        assert_eq!(found("u.v"), ["cube g (g)"]);
        assert_eq!(found("u#2"), ["cube h (h)"]);
    }

    #[test]
    fn what_can_not_be_opened_says_why() {
        let source = "function f(a: A): B;\nfunction f(a) { g(1); }\nabstract class C { abstract m(): void; }";
        assert_eq!(open(source, "f"), Err(NotOpened::NoBody));
        assert!(open(source, "f#2").is_ok());
        assert_eq!(open(source, "C.m"), Err(NotOpened::NoBody));
        assert_eq!(open(source, "g"), Err(NotOpened::NoSuchFunction));
        assert_eq!(open(b"\0", "f"), Err(NotOpened::NoSuchFunction));
        let broken = "function f() { g(; }";
        assert_eq!(open(broken, "f"), Err(NotOpened::NotUnderstood));
    }

    #[test]
    fn only_the_function_with_the_syntax_error_does_not_open() {
        let source = "\
            function a() { x(1); }\n\
            function b() { x(; }\n\
            function c() { x(await y<T>(1)); }\n";
        assert_eq!(written(&open(source, "a").unwrap()), ["cube x (x)"]);
        assert_eq!(open(source, "b"), Err(NotOpened::NotUnderstood));
        assert_eq!(
            written(&open(source, "c").unwrap()),
            ["cube y (y)", "cube x (x)"]
        );
    }

    #[test]
    fn an_error_elsewhere_does_not_keep_one_from_opening_that_is_read_again() {
        let sound = "function c() { x(a + y!.z(1)); }";
        let broken = "function b() { x(; }";
        for source in [format!("{broken}\n{sound}"), format!("{sound}\n{broken}")] {
            let opened = open(&source, "c").unwrap();
            assert_eq!(written(&opened), ["cube z (z)", "cube x (x)"], "{source}");
        }
    }

    #[test]
    fn one_opens_whose_error_goes_when_it_is_read_again() {
        check(
            "g(f<typeof import(\"x\")>(a));",
            &["cube f (f)", "cube g (g)"],
        );
        check("const r = sql<T[]>`x`;", &["cube sql = r (sql)"]);
    }

    #[test]
    fn the_endings_are_those_of_the_indexer() {
        let source = "function f() { g(1); }";
        for path in ["a.ts", "a.tsx", "a.mts", "a.cts", "b/c.d.ts"] {
            let opened = open_at(path, source, "f").unwrap().unwrap();
            assert_eq!(written(&opened), ["cube g (g)"], "{path}");
        }
        for path in ["a.js", "a.jsx", "a.rs", "ts", "a.TS"] {
            let opened = open_at(path, source, "f");
            assert_eq!(opened, Some(Err(NotOpened::NotUnderstood)), "{path}");
        }
        // `<T>x` is JSX in one and a type in the other.
        let source = "function f() { return <T>g(1); }";
        assert!(open(source, "f").is_ok());
        let opened = open_at("a.tsx", source, "f");
        assert_eq!(opened, Some(Err(NotOpened::NotUnderstood)));
    }

    #[test]
    fn the_lines_are_those_of_the_file() {
        let opened = open("\n\nexport async function f(\n) {\n  g(\n  1);\n}\n", "f").unwrap();
        assert_eq!(texts(&opened), ["5-6 g ( 1 )"]);
    }
}

mod nothing_is_missing {
    use super::*;
    use tree_sitter::{Language, Node, Parser, Tree};

    /// Where each call stands and its name, sorted.
    fn calls(inside: &Inside) -> Vec<(u32, u32, String)> {
        let of_steps = inside.in_order().flat_map(|step| &step.calls);
        let calls = of_steps.chain(inside.left_out()).map(|call| {
            let place = &call.place;
            let name = call.name.to_string();
            (place.line.get(), place.column.get(), name)
        });
        let mut calls: Vec<_> = calls.collect();
        calls.sort();
        calls
    }

    /// What can stand where an expression can. `E` is one more of them, `@` starts a call that
    /// has to be found, and `$` one that must not be.
    const EXPRESSIONS: [&str; 73] = [
        "a",
        "1",
        "this.b",
        "\"$no(1) \"",
        "/$no(1)/g",
        "@f()",
        "@f(E, ...E)",
        "@Some.g(E)",
        "IDS.@values()",
        "IDS.@map(E)",
        "@new Map()",
        "@new Map<K, V>(E).@go(E)",
        "@new a.B",
        "@import(E)",
        "@Promise.all(E)",
        "a.@at()",
        "a?.@at?.(E)",
        "this.@go(E)",
        "super.@go(E)",
        "(E).@map(E).@go()",
        "xs.@filter(E).@go(E).@some(E)",
        "(E)[E].@flatMap(E)",
        "@f(E)[E].@at()",
        "@f(E)[E][E].@join()",
        "@f(E)[E].@map(E)[E].@go(E).@some(E)",
        "@f(E).@reverse().@filter((x) => E).@at()",
        "a[E]",
        "(E)[E].@go()",
        "(E)@(E)",
        "@sql`a ${E} $no(1) ${E}`",
        "`a ${E} $no(1)`",
        "(await (E))",
        "(typeof (E))",
        "(void (E))",
        "(-(E))",
        "!(E)",
        "(E)!",
        "(E)!.@go(E)",
        "((E) as T)",
        "((E) satisfies T)",
        "((E) + (E))",
        "((E) ?? (E))",
        "(!xs.@some(E) && @f(E))",
        "(a + b!.@go(E))",
        "(a - b![E]!.c)",
        "(-b!.@at())",
        "(await db.@first<T>(E))",
        "(await db.@all<A, B<C>>())",
        "(a || !@has<T>(E))",
        "@sql<A<B>>`x ${E}`",
        "(x) => @sql<T>`x`",
        "[i < xs.length && c > (E)]",
        "[i < xs!.length, c > (E)]",
        "[E, , E]",
        "({ a, b: (1, E), ...E, [E]: 1 })",
        "({ get: () => $f(1), go() { $g(); } })",
        "((x) => E)",
        "(async (x = @f(1)) => { E; return E; })",
        "(function (x) { E; })",
        "(function* () { yield E; })",
        "((E) ? (E) : (E))",
        "(a = E)",
        "(a[E] = b = E)",
        "((E).b += E)",
        "(a ??= E)",
        "([a, b = @f(1)] = E)",
        "(i++)",
        "(--a[E])",
        "(++a!.b)",
        "(delete a[E])",
        "(delete a![E])",
        "(E, E, E)",
        "(class { a = @f(1); go() { $g(1); } })",
    ];
    const STATEMENTS: [&str; 27] = [
        "E;",
        "const x = (E, E);",
        "const x = @f(E), y = (1, E);",
        "let x: A<B> = @f<T>(E);",
        "const { a = @f(1), ...b } = (E);",
        "using x = (E);",
        "await using x = (E);",
        "a = E;",
        "a[E] = b = E;",
        "a -= E;",
        "a.@clear();",
        "E, E;",
        "return E;",
        "throw @new A(E);",
        "throw E;",
        "{ E; }",
        "if (E) { E; } else if (E) E; else { E; }",
        "while (E) { E; }",
        "do { E; } while (E);",
        "for (const x of (E)) { E; }",
        "for (let i = (1, E); E; E) { E; }",
        "for (;;) { E; break; }",
        "switch (E) { case E: E; break; default: E; }",
        "try { E; } catch (e) { E; } finally { E; }",
        "function inner() { $f(1); }",
        "class A { a = @f(1); go() { $g(1); } }",
        "const inner = () => $f(1);",
    ];
    const MARKUP: [&str; 3] = [
        "<A b={E} c=\"$no(1)\" {...E}>$no(1) {E}</A>",
        "<a.b c={@f(1)} />",
        "<>{E}</>",
    ];
    const CASTS: [&str; 3] = ["(<T>(E))", "(<A<B>>b!.@go(E))", "(<T>a.@at())"];

    fn expression(forms: Vec<&'static str>) -> impl Strategy<Value = String> {
        let leaves = vec!["a", "1", "@f()", "a.@at()", "@new B(b)", "i++"];
        let leaf = prop::sample::select(leaves).prop_map(str::to_owned);
        leaf.prop_recursive(4, 40, 4, move |inner| {
            let form = prop::sample::select(forms.clone());
            (form, prop::collection::vec(inner, 6)).prop_map(|(form, inner)| fill(form, &inner))
        })
    }

    /// The form with what goes in for each `E`.
    fn fill(form: &str, inner: &[String]) -> String {
        let mut inner = inner.iter();
        let mut filled = String::new();
        for char in form.chars() {
            match char {
                'E' => filled += inner.next().unwrap(),
                _ => filled.push(char),
            }
        }
        filled
    }

    fn body(own: [&'static str; 3]) -> impl Strategy<Value = String> {
        let forms = [&EXPRESSIONS[..], &own].concat();
        let statement = (
            prop::sample::select(STATEMENTS.as_slice()),
            prop::collection::vec(expression(forms), 5),
        );
        let statement = statement.prop_map(|(form, inner)| fill(form, &inner));
        prop::collection::vec(statement, 0..5).prop_map(|statements| statements.join("\n"))
    }

    /// The source without its marks, and where the calls stand that have to be found.
    fn without_marks(marked: &str) -> (String, Vec<(u32, u32)>) {
        let mut source = String::new();
        let mut expected = vec![];
        let mut chars = marked.chars().peekable();
        while let Some(char) = chars.next() {
            match char {
                '@' => {
                    let line = source.matches('\n').count() + 1;
                    let column = source.len() - source.rfind('\n').map_or(0, |at| at + 1);
                    expected.push((line as u32, column as u32));
                }
                '$' if chars.peek() != Some(&'{') => {}
                char => source.push(char),
            }
        }
        (source, expected)
    }

    fn check_generated(path: &str, own: [&'static str; 3]) {
        let config = ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::with_cases(1_500)
        };
        let check = |body: String| {
            let (source, expected) = without_marks(&format!("async function f() {{\n{body}\n}}"));
            let opened = open_at(path, &source, "f").unwrap();
            let opened = opened.map_err(|why| TestCaseError::fail(format!("{why:?}: {source}")))?;
            // Each call is in the own text of its step, but for those behind a `case`.
            for step in opened.in_order() {
                let has_cases = step.symbol == Symbol::Diamond
                    && !matches!(
                        step.ways[0].answer.as_str(),
                        "yes" | "no" | "missing" | "catch"
                    );
                for call in &step.calls {
                    let is_there = step.text.as_str().contains(call.text.as_str());
                    prop_assert!(
                        is_there || has_cases,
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
                let is_named = at.starts_with(name.as_str());
                prop_assert!(is_named || at.starts_with('('), "{name}: {source}");
            }
            Ok(())
        };
        TestRunner::new(config).run(&body(own), check).unwrap();
    }

    #[test]
    fn each_call_in_a_generated_body_is_in_one_step_or_left_out() {
        check_generated("src/a.ts", CASTS);
    }

    #[test]
    fn each_call_in_a_generated_body_with_markup_is_in_one_step_or_left_out() {
        check_generated("src/a.tsx", MARKUP);
    }

    fn nodes(tree: &Tree) -> Vec<Node<'_>> {
        let mut waiting = vec![tree.root_node()];
        let mut found = vec![];
        while let Some(node) = waiting.pop() {
            found.push(node);
            let mut cursor = node.walk();
            waiting.extend(node.children(&mut cursor));
        }
        found
    }

    fn tree(language: &Language, source: &str) -> Tree {
        let mut parser = Parser::new();
        parser.set_language(language).unwrap();
        parser.parse(source, None).unwrap()
    }

    /// What is written in each string of the tests for the Indexer.
    fn texts_of_the_indexer() -> Vec<String> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/functions_typescript.rs");
        let source = std::fs::read_to_string(path).unwrap();
        let tree = tree(&tree_sitter_rust::LANGUAGE.into(), &source);
        let strings = nodes(&tree).into_iter().filter_map(|node| {
            let text = &source[node.byte_range()];
            match node.kind() {
                "string_literal" => Some(
                    text.trim_matches('"')
                        .replace("\\n", "\n")
                        .replace("\\\"", "\"")
                        .replace("\\\\", "\\"),
                ),
                "raw_string_literal" => {
                    let text = text.trim_start_matches('r').trim_matches('#');
                    Some(text.trim_matches('"').to_owned())
                }
                _ => None,
            }
        });
        strings.collect()
    }

    /// Where the call of this node may stand: at the path, the name or what it is given.
    fn places(call: Node) -> Vec<(u32, u32)> {
        let field = |node: Node<'_>, name| {
            let at = node.child_by_field_name(name)?.start_position();
            Some((at.row as u32 + 1, at.column as u32))
        };
        let at = call.start_position();
        let called = call.child_by_field_name("function").unwrap_or(call);
        let places = [
            Some((at.row as u32 + 1, at.column as u32)),
            field(call, "arguments"),
            field(called, "property"),
        ];
        places.into_iter().flatten().collect()
    }

    #[test]
    fn each_call_in_the_texts_of_the_indexer_is_in_one_step_or_left_out() {
        let (mut files, mut functions, mut all_calls) = (0, 0, 0);
        for text in texts_of_the_indexer() {
            // All of it is in a Function, so each call in it is in that or in one of its own.
            let source = format!("async function* f() {{\n{text}\n}}");
            let tree = tree(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(), &source);
            // The grammar misreads some type arguments, so the tree is no measure for those.
            if tree.root_node().has_error() || text.contains(">(") {
                continue;
            }
            files += 1;
            let path = RepoPath::new("a.ts").unwrap();
            let parsed = TypeScriptIndexer.parse(&path, source.as_bytes()).unwrap();
            let mut found = vec![];
            for function in parsed.functions() {
                match open(&source, function.name.as_str()) {
                    Ok(inside) => found.extend(calls(&inside)),
                    Err(why) => assert_eq!(why, NotOpened::NoBody, "{source}"),
                }
                functions += 1;
            }
            // The one that another is called on comes first, since both may start in one place.
            let of_calls = nodes(&tree)
                .into_iter()
                .rev()
                .filter(|node| matches!(node.kind(), "call_expression" | "new_expression"));
            for call in of_calls {
                let places = places(call);
                let at = found.iter().position(|it| places.contains(&(it.0, it.1)));
                let at = at.unwrap_or_else(|| panic!("{} in {source}", call.start_position()));
                found.remove(at);
                all_calls += 1;
            }
            assert_eq!(found, [], "{source}");
        }
        assert!(
            files > 300 && functions > 500 && all_calls > 40,
            "{files} {functions} {all_calls}"
        );
    }
}

mod security {
    use super::*;

    /// Pieces of TypeScript and JSX, sound and not.
    const PIECES: [&str; 64] = [
        "function f() {",
        "async function* f(this: T, a?: T) {",
        "const f = ",
        "class A {",
        "}",
        "{",
        "(",
        ")",
        "[",
        "]",
        "${",
        "`",
        "=> ",
        "(x) => ",
        ";",
        ",",
        ".",
        "?.",
        "...",
        "=",
        "+=",
        "??=",
        "==",
        "&&",
        "??",
        "+",
        "-",
        "++",
        "--",
        "delete ",
        "typeof ",
        "await ",
        "yield ",
        "new ",
        "using ",
        "throw ",
        "return ",
        "!",
        "<",
        ">",
        "<T>",
        "<A, B<C>>",
        "</a>",
        "<a b=",
        "/>",
        " as T",
        "a: b",
        " a ",
        "this",
        "super",
        "import(",
        "f(1)",
        ".map(",
        "if (",
        "else ",
        "case a:",
        "switch (a) {",
        "do ",
        "while (",
        "for (const a of ",
        "// c\n",
        "/*",
        "\"",
        "é",
    ];

    fn for_any(cases: u32, bytes: impl Strategy<Value = (Vec<u8>, String)>) {
        let config = ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::with_cases(cases)
        };
        let check = |(bytes, name): (Vec<u8>, String)| {
            let Ok(name) = QualifiedName::new(&name) else {
                return Ok(());
            };
            for (path, language) in [
                ("a.ts", tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
                ("a.tsx", tree_sitter_typescript::LANGUAGE_TSX.into()),
            ] {
                let opened = open_at(path, &bytes, name.as_str()).unwrap();
                // No other reason than a syntax error, or a wrong inside would go unseen. What may
                // be read again can have one only then.
                let is_read_again = bytes.contains(&b'!') || bytes.contains(&b'<');
                if opened == Err(NotOpened::NotUnderstood) && !is_read_again {
                    let source = String::from_utf8_lossy(&bytes);
                    prop_assert!(has_error(language, &bytes), "{source}");
                }
            }
            Ok(())
        };
        TestRunner::new(config).run(&bytes, check).unwrap();
    }

    fn has_error(language: tree_sitter::Language, source: &[u8]) -> bool {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&language).unwrap();
        parser.parse(source, None).unwrap().root_node().has_error()
    }

    #[test]
    fn given_a_file_of_any_bytes_and_any_name_when_it_is_opened_then_nothing_panics() {
        let bytes = prop::collection::vec(any::<u8>(), 0..60);
        for_any(1_000, (bytes.clone(), any::<String>()));
        let in_a_body = bytes.prop_map(|bytes| [b"function f() {", &bytes[..], b"}"].concat());
        for_any(3_000, (in_a_body, Just("f".to_owned())));
    }

    #[test]
    fn given_pieces_of_typescript_in_any_order_when_they_are_opened_then_nothing_panics() {
        let pieces = |many| prop::collection::vec(prop::sample::select(PIECES.as_slice()), many);
        let body = pieces(1..6)
            .prop_map(|pieces| format!("function f() {{ {} }}", pieces.concat()).into_bytes());
        for_any(6_000, (body, Just("f".to_owned())));
        let file = pieces(0..25).prop_map(|pieces| pieces.concat().into_bytes());
        for_any(3_000, (file, Just("f".to_owned())));
    }

    /// Opens a Function with `inner` in 100,000 of `start` and `end`, for each row.
    #[track_caller]
    fn check_nested(path: &str, rows: &[(&str, &str, &str, Result<usize, NotOpened>)]) {
        let times = 100_000;
        for (start, inner, end, expected) in rows {
            let (starts, ends) = (start.repeat(times), end.repeat(times));
            let source = format!("function f() {{ {starts}{inner}{ends} }}");
            let opened = open_at(path, source, "f").unwrap();
            let opened = opened.map(|inside| inside.in_order().count());
            assert_eq!(opened, *expected, "{start} {end}");
        }
    }

    const TOO_DEEP: Result<usize, NotOpened> = Err(NotOpened::TooDeep);
    const TOO_MANY: Result<usize, NotOpened> = Err(NotOpened::TooManySteps);

    #[test]
    fn given_closures_blocks_and_brackets_nested_100000_deep_when_opened_then_an_answer_comes_back()
    {
        check_nested(
            "a.ts",
            &[
                ("f(() => ", "g()", ")", TOO_DEEP),
                ("() => ", "g()", "", TOO_DEEP),
                ("Promise.all(() => ", "a", ")", Ok(0)),
                ("{", "f()", "}", Ok(1)),
                ("(", "f()", ")", Ok(1)),
                ("[", "f()", "]", Ok(1)),
                ("({ a: ", "f()", " })", Ok(1)),
                ("`${", "f()", "}`", Ok(1)),
            ],
        );
    }

    #[test]
    fn given_calls_and_chains_of_100000_when_opened_then_an_answer_comes_back() {
        check_nested(
            "a.ts",
            &[
                ("f(", "g()", ")", TOO_MANY),
                ("new A(", "g()", ")", TOO_MANY),
                ("Promise.all(", "g()", ")", Ok(1)),
                ("", "f()", ".a()", Ok(1)),
                ("", "f()", ".a(b)", Ok(1)),
                ("", "f()", "?.b", Ok(1)),
                ("", "f()", "()", Ok(1)),
                ("", "f()", "[0]", Ok(1)),
                ("", "f()", ".map(a)", TOO_MANY),
                ("", "a", "`b`", Ok(1)),
            ],
        );
    }

    #[test]
    fn given_operators_and_assignments_of_100000_when_opened_then_an_answer_comes_back() {
        check_nested(
            "a.ts",
            &[
                ("a + ", "f()", "", Ok(1)),
                ("", "f()", " + a", Ok(1)),
                ("", "a", " && f()", Ok(2)),
                ("!", "f()", "", Ok(1)),
                ("await ", "f()", "", Ok(1)),
                ("", "f()", " as T", Ok(1)),
                ("a = ", "f()", "", Ok(1)),
                ("a += ", "f()", "", TOO_MANY),
                ("a ??= ", "f()", "", TOO_DEEP),
                ("a, ", "f()", "", Ok(1)),
                ("(", "f()", ", a)", Ok(1)),
                ("delete ", "a", "", TOO_MANY),
                ("a[i++, ", "f()", "]", TOO_MANY),
            ],
        );
    }

    #[test]
    fn given_decisions_and_loops_of_100000_when_opened_then_an_answer_comes_back() {
        check_nested(
            "a.ts",
            &[
                ("if (a) { ", "f();", " }", TOO_DEEP),
                ("if (a) {} else ", "f();", "", TOO_DEEP),
                ("if (a) return;", "", "", TOO_MANY),
                ("a ? b : ", "f()", "", TOO_DEEP),
                ("(", "f()", " ? a : b)", TOO_MANY),
                ("switch(a){default:", "f();", "}", TOO_DEEP),
                ("switch (f()) {} ", "", "", TOO_MANY),
                ("try { ", "f();", " } finally {}", Ok(1)),
                ("try { ", "f();", " } catch {}", TOO_MANY),
                ("try {} catch { ", "f();", " }", TOO_DEEP),
                ("while (a) ", "f();", "", TOO_DEEP),
                ("do ", "f();", " while (a);", TOO_DEEP),
                ("for (;;) ", "f();", "", TOO_DEEP),
                ("for (const a of b) ", "f();", "", TOO_DEEP),
            ],
        );
    }

    #[test]
    fn given_markup_nested_100000_deep_when_opened_then_an_answer_comes_back() {
        check_nested(
            "a.tsx",
            &[
                ("<a>", "{f()}", "</a>", Ok(1)),
                ("<a b={", "f()", "}/>", Ok(1)),
            ],
        );
    }

    #[test]
    fn given_100000_cases_when_opened_then_they_are_one_way_with_all_their_values() {
        let cases = "case 1: ".repeat(100_000);
        let opened = inside(&format!("switch (a) {{ {cases} f(); }}"));
        let [way] = &opened.steps()[0].ways[..] else {
            panic!("not one way");
        };
        assert_eq!(way.answer.as_str().len(), "1, ".len() * 100_000 - 2);
        assert_eq!(way.steps.len(), 1);
    }

    #[test]
    fn given_text_that_would_take_gigabytes_when_it_is_opened_then_it_is_given_up() {
        // The texts of IDX-0003's test.
        let costly = ";-".repeat(10_000);
        for text in [
            costly.clone(),
            ";-                    ".repeat(10_000),
            ";-/*x x x x x x x x x*/".repeat(10_000),
            ";-//x x x x x x x x x x\n".repeat(10_000),
            format!("/*{}*/{costly}", "x ".repeat(100_000)),
            format!("{}{costly}", "function g() { a(1, 2); }\n".repeat(10_000)),
            "@a <".repeat(10_000),
        ] {
            let start: String = text.chars().take(30).collect();
            let opened = open(format!("function f() {{}}\n{text}"), "f");
            assert_eq!(opened, Err(NotOpened::NotUnderstood), "{start}");
        }
    }

    #[test]
    fn given_code_that_names_programs_when_it_is_opened_then_it_is_only_text() {
        check(
            "@run(\"/bin/false\") class A {}\nawait import(\"/bin/false\"); sh`/bin/false`;",
            &["cube import (import)", "cube sh (sh)", "left out: run"],
        );
    }
}
