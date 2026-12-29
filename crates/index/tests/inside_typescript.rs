//! The steps inside TypeScript Functions.
//!
//! An inside is written as in the tests for Rust: one line for each step with its symbol, its name,
//! what it is bound to behind a `=`, and its calls in brackets. What lies in it is one deeper, and
//! so are its ways, each with its answer in square brackets. The last line has the calls that were
//! left out.
#![cfg(test)]

use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestRunner};

use core_rules::inside::{
    CodeText, Each, InnerStep, Inside, Leaves, NotOpened, Opener, Source, Symbol,
};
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
            &["cube f = a (f)", "cube g = b (g)", "left out: Promise.all"],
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
    fn a_closure_on_a_way_of_what_a_call_is_given_is_not_given_to_the_call() {
        check(
            "f(a ? () => g(1) : h);",
            &[
                "diamond a",
                "  [yes]",
                "    cube closure",
                "      cube g (g)",
                "  [no]",
                "cube f (f)",
            ],
        );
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
        check(
            "switch (a) { default: case 1: f(); }",
            &["diamond a", "  [default, 1]", "    cube f (f)"],
        );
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
            &["loop for (;;)", "  diamond try", "    [catch] leaves loop"],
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
        use Leaves::*;
        // Each as the way of an `if`, and as a `case`.
        for (way, of_if, of_case) in [
            ("return;", Some(Call), Some(Call)),
            ("return f(1);", Some(Call), Some(Call)),
            ("g(); return", Some(Call), Some(Call)),
            ("throw a;", Some(Call), Some(Call)),
            ("continue;", Some(Round), Some(Round)),
            ("break;", Some(Loop), None),
            ("g(); break;", Some(Loop), None),
            ("{ break; }", Some(Loop), None),
            ("break l;", Some(Loop), Some(Loop)),
            ("continue l;", Some(Round), Some(Round)),
            ("{ return; }", Some(Call), Some(Call)),
            ("return; g();", None, None),
            ("return; ;", Some(Call), Some(Call)),
            ("return; // why\n", Some(Call), Some(Call)),
            ("return h; function h() {}", Some(Call), Some(Call)),
            ("return h; function* h() {}", Some(Call), Some(Call)),
            ("return h; async function h() {}", Some(Call), Some(Call)),
            ("if (b) return; else return;", None, None),
            ("if (b) break;", None, None),
            ("() => { return; };", None, None),
            ("try { return; } catch {}", None, None),
            ("try { return; } finally {}", Some(Call), Some(Call)),
            ("try { break; } finally {}", Some(Loop), None),
            ("try {} finally { return; }", Some(Call), Some(Call)),
            (
                "try {} catch {} finally { return; }",
                Some(Call),
                Some(Call),
            ),
            ("try {} catch { return; }", None, None),
            (
                "try { try { return; } finally {} } finally { f(); }",
                Some(Call),
                Some(Call),
            ),
            // What stands in a `finally` runs last.
            ("try { return; } finally { break; }", Some(Loop), None),
            (
                "try { return; } finally { break l; }",
                Some(Loop),
                Some(Loop),
            ),
            (
                "try { break; } finally { continue; }",
                Some(Round),
                Some(Round),
            ),
            (
                "try { continue; } finally { throw a; }",
                Some(Call),
                Some(Call),
            ),
            (
                "try { break; } finally { if (b) return; }",
                Some(Loop),
                None,
            ),
            // Behind a label the code can go on from anywhere in what has it.
            ("m: { return; }", None, None),
            ("m: { if (b) break m; return; }", None, None),
            ("break m;", None, None),
            ("continue m;", None, None),
            ("g();", None, None),
            ("{}", None, None),
        ] {
            let source = |body: &str| format!("function f() {{ l: for (;;) {{ {body} }} }}");
            let ways = |body: &str| {
                let opened = open(source(body), "f").unwrap();
                let decision = opened.steps()[0].inside[0].ways.iter();
                decision.map(|way| way.leaves).collect::<Vec<_>>()
            };
            assert_eq!(
                ways(&format!("if (a) {{ {way}\n }}")),
                [of_if, None],
                "{way}"
            );
            assert_eq!(
                ways(&format!("if (a) {{}} else {{ {way}\n }}")),
                [None, of_if],
                "{way}"
            );
            assert_eq!(
                ways(&format!("switch (a) {{ case 1: {way}\n case 2: f(); }}")),
                [of_case, None],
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
                "      [yes] leaves switch",
                "      [no]",
                "    cube f (f)",
            ],
        );
    }

    /// D-179.
    #[test]
    fn a_jump_leaves_what_it_goes_to() {
        use Leaves::*;
        for (body, leaves) in [
            // Nothing, which no compiler takes.
            ("if (w) break;", None),
            ("if (w) continue;", None),
            ("if (w) break l;", None),
            ("l: { if (w) break; }", None),
            ("l: { if (w) continue l; }", None),
            ("switch (a) { case 1: if (w) continue; f(); }", None),
            // A loop.
            ("for (;;) { if (w) break; }", Some(Loop)),
            ("while (a) { if (w) continue; }", Some(Round)),
            ("do { if (w) break; } while (a);", Some(Loop)),
            ("for (const x of a) { if (w) continue; }", Some(Round)),
            ("for (const x in a) { if (w) break; }", Some(Loop)),
            ("l: for (;;) { for (;;) { if (w) break; } }", Some(Loop)),
            ("l: for (;;) { for (;;) { if (w) break l; } }", Some(Loop)),
            (
                "l: for (;;) { for (;;) { if (w) continue l; } }",
                Some(Round),
            ),
            ("m: l: for (;;) { if (w) continue m; }", Some(Round)),
            ("m: l: for (;;) { if (w) break l; }", Some(Loop)),
            // A `switch`, by its own word only.
            ("switch (a) { case 1: if (w) break; f(); }", Some(Switch)),
            ("l: switch (a) { case 1: if (w) break; f(); }", Some(Switch)),
            (
                "l: switch (a) { case 1: if (w) break l; f(); }",
                Some(Block),
            ),
            ("l: switch (w) { case 1: break l; }", Some(Block)),
            ("switch (w) { case 1: break; }", None),
            (
                "for (;;) { switch (a) { case 1: if (w) break; f(); } }",
                Some(Switch),
            ),
            (
                "for (;;) { switch (a) { case 1: if (w) continue; f(); } }",
                Some(Round),
            ),
            (
                "l: for (;;) { switch (a) { case 1: if (w) break l; f(); } }",
                Some(Loop),
            ),
            (
                "switch (a) { case 1: for (;;) { if (w) break; } }",
                Some(Loop),
            ),
            (
                "l: switch (a) { case 1: for (;;) { if (w) break l; } }",
                Some(Block),
            ),
            ("for (;;) { switch (w) { case 1: break; } }", None),
            // Anything else with a label.
            ("l: { if (w) break l; f(); }", Some(Block)),
            ("l: { for (;;) { if (w) break l; } }", Some(Block)),
            ("for (;;) { l: { if (w) break; f(); } }", Some(Loop)),
            ("l: if (w) break l;", Some(Block)),
            ("l: if (w) { f(); break l; }", Some(Block)),
            ("l: if (w) continue l;", None),
            ("l: try { if (w) break l; } finally { }", Some(Block)),
            // A closure.
            ("rows(() => { if (w) return; });", Some(Callback)),
            ("rows(function () { if (w) return; });", Some(Callback)),
            ("rows(() => { if (w) throw a; });", Some(Callback)),
            (
                "rows(() => { for (;;) { if (w) return; } });",
                Some(Callback),
            ),
            ("rows(() => { for (;;) { if (w) break; } });", Some(Loop)),
            ("for (;;) { if (w) return; }", Some(Call)),
            ("rows(() => 1); if (w) return;", Some(Call)),
            ("for (;;) { rows(() => { if (w) break; }); }", None),
            ("l: for (;;) { rows(() => { if (w) continue l; }); }", None),
        ] {
            check_w(body, leaves);
        }
    }

    /// D-179: to the `catch` of the innermost `try` that has one and whose body it stands in.
    #[test]
    fn a_throw_goes_to_the_catch_around_it_or_out_of_the_call() {
        use Leaves::*;
        let w = "if (w) throw a;";
        for (start, end, leaves) in [
            ("", "", Call),
            ("try {", "} catch { }", Catch),
            ("try {", "} catch (e) { f(e); }", Catch),
            ("try {", "} finally { }", Call),
            ("try {", "} catch { } finally { }", Catch),
            ("try { } catch {", "}", Call),
            ("try { } catch {", "} finally { }", Call),
            ("try { } catch { } finally {", "}", Call),
            ("try { } finally {", "}", Call),
            ("try { } catch { }", "", Call),
            ("try { for (;;) {", "} } catch { }", Catch),
            // One in another.
            ("try { try {", "} finally { } } catch { }", Catch),
            ("try { try {", "} catch { } } finally { }", Catch),
            ("try { try { } catch {", "} } catch { }", Catch),
            ("try { try { } catch { } finally {", "} } catch { }", Catch),
            ("try { try { } finally {", "} } catch { }", Catch),
            ("try { try { } catch { }", "} catch { }", Catch),
            ("try { try { } catch {", "} } finally { }", Call),
            ("try { } catch { try {", "} catch { } }", Catch),
            ("try { } catch { try { } catch {", "} }", Call),
            // Who calls a closure isn't known.
            ("rows(() => {", "});", Callback),
            ("try { rows(() => {", "}); } catch { }", Callback),
            ("rows(() => { try {", "} catch { } });", Catch),
            ("rows(() => { try { } catch {", "} });", Callback),
            ("rows(() => { try {", "} finally { } });", Callback),
            (
                "try { rows(() => { try { } catch {",
                "} }); } catch { }",
                Callback,
            ),
            ("try { rows(() => 1);", "} catch { }", Catch),
        ] {
            check_w(&format!("{start} {w} {end}"), Some(leaves));
        }
        // Nothing else goes there.
        check_w("try { if (w) return; } catch { }", Some(Call));
        check_w("for (;;) { try { if (w) break; } catch { } }", Some(Loop));
        // One at the end of a `try` in the way itself, which has no `catch` of its own.
        let nested = "if (w) { try { throw a; } finally { } }";
        check_w(nested, Some(Call));
        check_w(&format!("try {{ {nested} }} catch {{ }}"), Some(Catch));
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

    pub(super) const SOURCE: &str = "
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

/// Names that take apart what `Promise.all` gives (D-197).
///
/// A step is written with what it is bound to behind a `=` and with what it uses behind a `:`.
mod names_taken_from_a_promise_all {
    use super::*;

    fn lines(source: &str, name: &str) -> Vec<String> {
        let inside = open(source, name).unwrap();
        let steps: Vec<_> = inside.in_order().collect();
        let name = |source: &Source| match source {
            Source::Input(input) => &inside.takes()[input.get() as usize - 1].name,
            Source::Step(step) => &steps[step.get() as usize - 1].name,
        };
        let line = |step: &&InnerStep| {
            let bound = step.bound_to.as_ref().map(|it| format!(" = {it}"));
            let bound = bound.unwrap_or_default();
            let uses = joined(step.uses.iter().map(name));
            let line = format!("{}{bound}: {uses}", step.name);
            line.trim_end().to_owned()
        };
        steps.iter().map(line).collect()
    }

    /// In a Function with these inputs.
    #[track_caller]
    fn check(body: &str, expected: &[&str]) {
        let source = format!("async function t(a, b, c, xs) {{\n{body}\n}}");
        assert_eq!(lines(&source, "t"), expected, "{body}");
    }

    /// Both names of the pattern in a declaration of these two.
    #[track_caller]
    fn check_pair(pattern: &str, value: &str, expected: &[&str]) {
        check(&format!("const {pattern} = {value}; h(p); i(q);"), expected);
    }

    /// The same for an assignment to names that are there.
    #[track_caller]
    fn check_assigned(pattern: &str, value: &str, expected: &[&str]) {
        check(
            &format!("let p, q; {pattern} = {value}; h(p); i(q);"),
            expected,
        );
    }

    const EACH_ITS_OWN: [&str; 4] = ["f = p: a", "g = q: b", "h: f", "i: g"];

    #[test]
    fn each_name_stands_at_its_own_step_and_leads_to_no_other() {
        for call in ["all", "allSettled"] {
            let value = format!("await Promise.{call}([f(a), g(b)])");
            for word in ["const", "let", "var"] {
                let body = format!("{word} [p, q] = {value}; h(p); i(q);");
                check(&body, &EACH_ITS_OWN);
            }
            check_assigned("[p, q]", &value, &EACH_ITS_OWN);
            check_assigned("var [p, q]", &value, &EACH_ITS_OWN);
        }
        let body = "const [p, q] = await Promise.all([f(a), g(b)]);";
        super::check(
            body,
            &["cube f = p (f)", "cube g = q (g)", "left out: Promise.all"],
        );
        let body = format!("let p, q; {}", &body[6..]);
        super::check(
            &body,
            &["cube f = p (f)", "cube g = q (g)", "left out: Promise.all"],
        );
    }

    #[test]
    fn what_stands_around_the_call_or_the_list_and_gives_the_same_value_changes_nothing() {
        for value in [
            "await Promise.all<[A, B]>([f(a), g(b)])",
            "(await Promise.all([f(a), g(b)]))",
            "(await Promise.all([f(a), g(b)])) as [A, B]",
            "(await Promise.all([f(a), g(b)]))!",
            "(await Promise.all([f(a), g(b)])) satisfies C",
            "<C>(await Promise.all([f(a), g(b)]))",
            "await (Promise.all([f(a), g(b)]) as C)",
            "await await Promise.all([f(a), g(b)])",
            "await Promise.all([f(a), g(b)] as const)",
            "await Promise.all(([f(a), g(b)]))",
            "await Promise.all([f(a), g(b)] satisfies C)",
            "await Promise.all([f(a), g(b)]!)",
            "await Promise.all([f(a), g(b), ],)",
            "await Promise.all([ /* , */ f(a), /* , */ g(b) /* , */ ])",
        ] {
            check_pair("[p, q]", value, &EACH_ITS_OWN);
            check_pair("[p, q]: C", value, &EACH_ITS_OWN);
        }
        check_pair(
            "[p /* , */, /* , */ q, ]",
            "await Promise.all([f(a), g(b)])",
            &EACH_ITS_OWN,
        );
    }

    #[test]
    fn an_entry_with_several_steps_gives_its_name_to_the_one_whose_value_it_is() {
        for (entry, steps, leads_to) in [
            ("f(k(a))", &["k: a", "f = p: k"][..], "f"),
            ("f(a).map(k)", &["f: a", "map = p: f"], "map"),
            ("await f(a)", &["f = p: a"], "f"),
            ("(f(a) as T)", &["f = p: a"], "f"),
            (
                "c > 1 ? f(a) : k(b)",
                &["c > 1 = p: c", "f: a", "k: b"],
                "c > 1",
            ),
            ("(k(c), f(a))", &["k: c", "f = p: a"], "f"),
            ("this.f(a)", &["f = p: this, a"], "f"),
        ] {
            let mut expected = steps.to_vec();
            let h = format!("h: {leads_to}");
            expected.extend(["g = q: b", &h, "i: g"]);
            let value = format!("await Promise.all([{entry}, g(b)])");
            check_pair("[p, q]", &value, &expected);
            // The names have changed places, and so have the entries.
            let value = format!("await Promise.all([g(b), {entry}])");
            let mut expected = vec!["g = q: b"];
            expected.extend(steps);
            expected.extend([&h, "i: g"]);
            check_pair("[q, p]", &value, &expected);
        }
        check(
            "let s; const [p, q] = await Promise.all([s = f(a), g(b)]); h(p); i(s);",
            &["f = p = s: a", "g = q: b", "h: f", "i: f"],
        );
    }

    #[test]
    fn an_entry_that_is_no_step_takes_nothing_from_its_neighbours() {
        for (entry, before, used) in [
            ("1", None, "h:"),
            ("c", None, "h: c"),
            ("c.trim()", None, "h: c"),
            ("k0 + c", None, "h: c"),
            ("Promise.resolve(c)", None, "h: c"),
            ("{ s: f(a), t: c }", Some("f: a"), "h: c, f"),
            ("[f(a), c]", Some("f: a"), "h: c, f"),
            ("f(a) + 1", Some("f: a"), "h: f"),
        ] {
            let steps = before.into_iter();
            let mut expected: Vec<_> = steps.clone().collect();
            expected.extend(["g = q: b", used, "i: g"]);
            let value = format!("await Promise.all([{entry}, g(b)])");
            check_pair("[p, q]", &value, &expected);
            let mut expected = vec!["g = q: b"];
            expected.extend(steps);
            expected.extend([used, "i: g"]);
            let value = format!("await Promise.all([g(b), {entry}])");
            check_pair("[q, p]", &value, &expected);
        }
        // Their steps stand further up, and have a name of their own.
        check(
            "const s = f(a); const t = k(b);
             const [p, q] = await Promise.all([s, t]); h(p); i(q);",
            &["f = s: a", "k = t: b", "h: f", "i: k"],
        );
        // All of the inner list, whose names aren't taken apart.
        check(
            "const [[p, r], q] = await Promise.all([Promise.all([f(a), k(c)]), g(b)]);
             h(p); i(q); j(r);",
            &["f: a", "k: c", "g = q: b", "h: f, k", "i: g", "j: f, k"],
        );
    }

    #[test]
    fn an_assignment_has_a_cube_only_for_what_no_step_gives() {
        check_assigned(
            "[p, q]",
            "await Promise.all([f(a), c])",
            &["f = p: a", "[p, q] =: c", "h: f", "i: [p, q] ="],
        );
        check_assigned(
            "[p, q]",
            "await Promise.all([c, g(b)])",
            &["g = q: b", "[p, q] =: c", "h: [p, q] =", "i: g"],
        );
        check_assigned(
            "[p, q]",
            "await Promise.all([a, { b, s: f(c) }])",
            &["f: c", "[p, q] =: a, b, f", "h: [p, q] =", "i: [p, q] ="],
        );
        // What stands at a gap goes nowhere, and what gives nothing is given all the same.
        check_assigned(
            "[p, , q]",
            "await Promise.all([f(a), b, c])",
            &["f = p: a", "[p,, q] =: c", "h: f", "i: [p,, q] ="],
        );
        check_assigned(
            "[p, , q]",
            "await Promise.all([f(a), b, g(b)])",
            &EACH_ITS_OWN,
        );
        check_assigned(
            "[p, q]",
            "await Promise.all([f(a), ,])",
            &["f = p: a", "[p, q] =:", "h: f", "i: [p, q] ="],
        );
        let cube = [
            "cube g = q (g)",
            "cube [p = d(1), q] =",
            "left out: d, Promise.all",
        ];
        super::check(
            "let p, q; [p = d(1), q] = await Promise.all([c, g(1)]);",
            &cube,
        );
        check_assigned(
            "[p = d(1), q]",
            "await Promise.all([f(a), g(b)])",
            &EACH_ITS_OWN,
        );
        check_texts(
            "[p, q] = await Promise.all([f(1), c]);",
            &["f ( 1 )", "[ p , q ] = await Promise . all ( [ … , c ] )"],
        );
    }

    #[test]
    fn an_assignment_binds_a_member_too_and_no_line_comes_from_what_that_names() {
        check(
            "let q; [c.x, q] = await Promise.all([f(a), g(b)]); i(q);",
            &["f = c.x: a", "g = q: b", "i: g"],
        );
        check(
            "let q; [c.x, q] = await Promise.all([a, g(b)]); i(q, c);",
            &["g = q: b", "[c.x, q] =: a", "i: c, g"],
        );
        check(
            "[this.x, xs[c]] = await Promise.all([f(a), g(b)]);",
            &["f = this.x: a", "g = xs[c]: b"],
        );
    }

    #[test]
    fn names_that_the_list_uses_get_their_new_value_behind_it() {
        check(
            "[a, b] = await Promise.all([f(b), g(a)]); h(a); i(b);",
            &["f = a: b", "g = b: a", "h: f", "i: g"],
        );
        check(
            "[a, b] = await Promise.all([f(a), g(a)]); h(a); i(b);",
            &["f = a: a", "g = b: a", "h: f", "i: g"],
        );
        check(
            "[a, b] = await Promise.all([b, g(a)]); h(a); i(b);",
            &["g = b: a", "[a, b] =: b", "h: [a, b] =", "i: g"],
        );
        // Above its line a name leads to nothing.
        check_pair(
            "[p, q]",
            "await Promise.all([f(a), g(b, p)])",
            &EACH_ITS_OWN,
        );
    }

    #[test]
    fn a_gap_moves_no_name_to_another_step() {
        let three = "await Promise.all([f(a), k(c), g(b)])";
        check_pair(
            "[p, , q]",
            three,
            &["f = p: a", "k: c", "g = q: b", "h: f", "i: g"],
        );
        check(
            &format!("const [, , p] = {three}; h(p);"),
            &["f: a", "k: c", "g = p: b", "h: g"],
        );
        check(
            &format!("const [, p, , ] = {three}; h(p);"),
            &["f: a", "k = p: c", "g: b", "h: k"],
        );
        check(
            "const [p, r, q] = await Promise.all([f(a), , g(b)]); h(p); i(q); j(r);",
            &["f = p: a", "g = q: b", "h: f", "i: g", "j:"],
        );
        check(
            "const [r, p] = await Promise.all([, f(a)]); h(p); j(r);",
            &["f = p: a", "h: f", "j:"],
        );
    }

    #[test]
    fn a_pattern_in_the_pattern_gives_its_step_all_its_names() {
        check(
            "const [{ p, s: [r], ...o }, q] = await Promise.all([f(a), g(b)]);
             h(p); h(r); h(o); i(q);",
            &[
                "f = { p, s: [r], ...o }: a",
                "g = q: b",
                "h: f",
                "h: f",
                "h: f",
                "i: g",
            ],
        );
        check(
            "const [[p], q] = await Promise.all([f(a), g(b)]); h(p); i(q);",
            &["f = [p]: a", "g = q: b", "h: f", "i: g"],
        );
        check_assigned(
            "[[p], { s: q }]",
            "await Promise.all([f(a), g(b)])",
            &["f = [p]: a", "g = { s: q }: b", "h: f", "i: g"],
        );
    }

    #[test]
    fn a_default_is_no_part_of_the_name() {
        super::check(
            "const [p = k(1), { q } = {}] = await Promise.all([f(1), g(1)]);",
            &[
                "cube f = p (f)",
                "cube g = { q } (g)",
                "left out: k, Promise.all",
            ],
        );
        check_pair(
            "[p = c, q = p]",
            "await Promise.all([f(a), g(b)])",
            &EACH_ITS_OWN,
        );
    }

    #[test]
    fn where_names_and_steps_do_not_pair_up_all_is_as_it_was() {
        let both = ["f: a", "g: b", "h: f, g", "i: f, g"];
        for (pattern, value) in [
            ("[p, ...q]", "await Promise.all([f(a), g(b)])"),
            ("[p, q, ...r]", "await Promise.all([f(a), g(b)])"),
            ("[p, q, r]", "await Promise.all([f(a), g(b)])"),
            ("[p, q, , ]", "await Promise.all([f(a), g(b)])"),
            ("[p, q]", "await Promise.all([f(a), g(b), , ])"),
            ("[p, q]", "await Promise.all([f(a), g(b), 1])"),
            ("{ 0: p, 1: q }", "await Promise.all([f(a), g(b)])"),
            ("[p, q]", "Promise.all([f(a), g(b)])"),
            ("[p, q]", "await Promise.resolve([f(a), g(b)])"),
            ("[p, q]", "await Promise.all([f(a), g(b)], 1)"),
            ("[p, q]", "await Promise.all(...[f(a), g(b)])"),
            ("[p, q]", "await Promise.all(await [f(a), g(b)])"),
            ("[p, q]", "await Promise.all([f(a), g(b)].flat())"),
            ("[p, q]", "await Promise.all({ s: [f(a), g(b)] })"),
            ("[p, q]", "await [f(a), g(b)]"),
            ("[p, q]", "(await Promise.all([f(a), g(b)])).values()"),
            ("[p, q]", "(await Promise.all([f(a), g(b)])).x"),
            ("[p, q]", "(await Promise.all([f(a), g(b)]))[0]"),
        ] {
            check_pair(pattern, value, &both);
        }
        check_pair(
            "[p, q]",
            "await Promise.all([f(a), ...xs])",
            &["f: a", "h: xs, f", "i: xs, f"],
        );
        check_pair("[p, q]", "await Promise.all(xs)", &["h: xs", "i: xs"]);
        check_pair(
            "[p, q]",
            "await Promise.all(xs.map(f))",
            &["map: xs", "h: map", "i: map"],
        );
        check(
            "const p = await Promise.all([f(a), g(b)]); h(p);",
            &["f: a", "g: b", "h: f, g"],
        );
        for name in ["race", "any"] {
            let race = format!("Promise.{name}");
            check_pair(
                "[p, q]",
                &format!("await {race}([f(a), g(b)])"),
                &[
                    "f: a",
                    "g: b",
                    &format!("{race} = [p, q]: f, g"),
                    &format!("h: {race}"),
                    &format!("i: {race}"),
                ],
            );
        }
        check_pair(
            "[p, q]",
            "await Promise.all([f(a), g(b)]).then(k)",
            &["f: a", "g: b", "then = [p, q]: f, g", "h: then", "i: then"],
        );
        check(
            "[] = await Promise.all([]); [, ] = await Promise.all([f(a)]);",
            &["[] =:", "f: a", "[,] =: f"],
        );
        check_assigned(
            "[p, ...q]",
            "await Promise.all([f(a), g(b)])",
            &[
                "f: a",
                "g: b",
                "[p, ...q] =: f, g",
                "h: [p, ...q] =",
                "i: [p, ...q] =",
            ],
        );
    }

    #[test]
    fn a_call_that_is_a_step_itself_has_the_name_of_the_whole() {
        for (pattern, name) in [("const [p, q]", "[p, q]"), ("[p, q]", "[p, q]")] {
            check_assigned(
                pattern,
                "await Promise.all([g(b), () => f(a)])",
                &[
                    "g: b",
                    &format!("Promise.all = {name}: a, g"),
                    "f: a",
                    "h: Promise.all",
                    "i: Promise.all",
                ],
            );
        }
    }

    #[test]
    fn a_promise_of_its_own_is_not_the_one_of_the_language() {
        let both = ["f: a", "g: b", "h: Promise, f, g", "i: Promise, f, g"];
        let source = |inputs: &str, body: &str| {
            format!(
                "async function t(a, b, {inputs}) {{ {body} [p, q] = \
                 await Promise.all([f(a), g(b)]); h(p); i(q); }}"
            )
        };
        assert_eq!(lines(&source("Promise", "const"), "t"), both);
        check(
            "const [p, q] = await Promise.all([f(a), g(b)]); h(p); i(q); const Promise = k(c);",
            &["f: a", "g: b", "h: f, g", "i: f, g", "k = Promise: c"],
        );
        check(
            "xs.map(async (Promise) => {
                 const [p, q] = await Promise.all([f(a), g(b)]); h(p); i(q); });",
            &[
                "map: a, b, xs",
                "f: a",
                "g: b",
                "h: map, f, g",
                "i: map, f, g",
            ],
        );
        let assigned = lines(&source("Promise", "let p, q;"), "t");
        assert_eq!(assigned[2], "[p, q] =: Promise, f, g");
        // One that means nothing where the list stands.
        check(
            "{ const Promise = k(c); } const [p, q] = await Promise.all([f(a), g(b)]); h(p); i(q);",
            &["k = Promise: c", "f = p: a", "g = q: b", "h: f", "i: g"],
        );
    }

    #[test]
    fn a_part_of_something_else_is_as_it_was() {
        let list = "[p, q] = await Promise.all([f(a), g(b)])";
        check(
            &format!("let p, q; const s = ({list}); h(p); j(s);"),
            &[
                "f: a",
                "g: b",
                "[p, q] = = s: f, g",
                "h: [p, q] =",
                "j: [p, q] =",
            ],
        );
        check(
            &format!("let p, q; if ({list}) {{ h(p); }}"),
            &[&format!("{list}: a, b"), &format!("h: {list}")],
        );
        check(
            &format!("for (let {list}; p;) {{ h(q); }}"),
            &[
                &format!("for (let {list}; p;): a, b"),
                &format!("h: for (let {list}; p;)"),
            ],
        );
    }

    #[test]
    fn it_holds_wherever_the_statement_stands() {
        let list = "[p, q] = await Promise.all([f(a), g(b)]);";
        check(
            &format!("let p = k(c), q; if (c.ok) {{ {list} }} h(p); i(q);"),
            &[
                "k = p: c", "c.ok: c", "f = p: a", "g = q: b", "h: k, f", "i: g",
            ],
        );
        check(
            &format!("let p = k(c), q; try {{ {list} }} catch {{ h(p); i(q); }}"),
            &[
                "k = p: c", "f = p: a", "g = q: b", "try:", "h: k, f", "i: g",
            ],
        );
        check(
            &format!("xs.map(async (a) => {{ const {list} h(p); i(q); }});"),
            &["map: b, xs", "f = p: map", "g = q: b", "h: f", "i: g"],
        );
        check(
            &format!("for (const b of xs) {{ const {list} h(p); i(q); }}"),
            &[
                "for (const b of xs): xs",
                "f = p: a",
                "g = q: for (const b of xs)",
                "h: f",
                "i: g",
            ],
        );
        check(
            &format!(
                "let p, q; if (c) {list} h(p); c.ok && ({}); i(q);",
                &list[..list.len() - 1]
            ),
            &[
                "c: c", "f = p: a", "g = q: b", "h: f", "c.ok: c", "f = p: a", "g = q: b",
                "i: g, g",
            ],
        );
    }

    /// The shape of `startEnrolment` in #538 of Polyphony, where this was missed first.
    #[test]
    fn given_five_answers_when_two_are_asked_then_the_decision_has_lines_from_those_two() {
        let source = "
export async function begin(request: Request, c: Context, kit: Kit): Promise<Response> {
  const session = await ownerOf(request, c);
  const [key, sealKey, mark, token, backupKey] = await Promise.all([
    keyFor(c.env, c.db),
    sealKeyFrom(c.env),
    markOf(c.env),
    tokenOf(request),
    backupKeyFrom(c.env),
  ]);
  if (key === null || token === null) return kit.elsewhere(\"/\");
  if (sealKey === null || mark === null) return kit.again(session);
  const sealed = await seal(sealKey, session);
  return kit.done(await checked(c.db, { key, backupKey, sealed }));
}";
        assert_eq!(
            lines(source, "begin"),
            [
                "ownerOf = session: request, c",
                "keyFor = key: c",
                "sealKeyFrom = sealKey: c",
                "markOf = mark: c",
                "tokenOf = token: request",
                "backupKeyFrom = backupKey: c",
                "key === null || token === null: keyFor, tokenOf",
                "elsewhere: kit",
                "sealKey === null || mark === null: sealKeyFrom, markOf",
                "again: kit, ownerOf",
                "seal = sealed: ownerOf, sealKeyFrom",
                "checked: c, keyFor, backupKeyFrom, seal",
                "done: kit, checked",
            ]
        );
    }
}

/// The lines from a step to what it uses (D-119, D-172, D-178).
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
    fn used_in(path: &str, body: &str) -> Vec<String> {
        let source = format!("async function* t(a, b, c, xs) {{\n{body}\n}}");
        used(&open_at(path, source, "t").unwrap().unwrap())
    }

    #[track_caller]
    fn check(body: &str, expected: &[&str]) {
        assert_eq!(used_in("a.ts", body), expected, "{body}");
    }

    /// The last step of a body uses these.
    #[track_caller]
    fn last(body: &str, expected: &str) {
        assert_eq!(used_in("a.ts", body).last().unwrap(), expected, "{body}");
    }

    #[test]
    fn refill_of_538() {
        assert_eq!(
            used(&open(super::refill::SOURCE, "refill").unwrap()),
            [
                "safetyFacts: db, now",
                "!facts.ok: safetyFacts",
                "logFermata: log",
                "new Set:",
                "map: safetyFacts",
                "new Set: map",
                "for (const kind of new Set(facts.value.map((f) => f.kind))): new Set",
                "do … while (cursor !== undefined):",
                "cursor === undefined:",
                "list: env, for (const kind of new Set(facts.value.map((f) => f.kind))), \
                 cursor === undefined",
                "for (const o of page.objects): list",
                "add: new Set, for (const o of page.objects)",
                "page.truncated: list",
                "try:",
                "logFermata: log",
                "filter: safetyFacts, new Set",
                "safetyKey: filter",
                "has: new Set, safetyKey",
                "record: env, log, filter",
            ]
        );
    }

    #[test]
    fn a_step_uses_each_input_and_each_step_that_gave_a_value_named_in_its_code() {
        check("f(a);", &["f: a"]);
        check("f(b, a, b);", &["f: a, b"]);
        check("f(1, \"a\", /a/, `a`);", &["f:"]);
        check("f(`${a} ${b.c}`);", &["f: a, b"]);
        check("sql`${a}`;", &["sql: a"]);
        check("a.b.go(c.d(), !b, typeof xs);", &["go: a, b, c, xs"]);
        check("a?.b?.go(c!);", &["go: a, c"]);
        check("const x = f(a); g(x, b);", &["f: a", "g: b, f"]);
        check("f([a, , ...b], xs[c]);", &["f: a, b, c, xs"]);
        check("f(a as T, b satisfies T, c!);", &["f: a, b, c"]);
        check("f(c ? a : b);", &["c: c", "f: c"]);
        check("const x = a + g(b) * c;", &["a + g(b) * c: a, b, c"]);
        check(
            "const x = (a + b)[f(c)];",
            &["f: c", "(a + b)[f(c)]: a, b, f"],
        );
        check("(a.b, c)(xs);", &["(a.b, c): c, xs"]);
        check("yield f(a);", &["f: a"]);
        check("await f(await a);", &["f: a"]);
        check("throw new E(f(a), b);", &["f: a"]);
        check("throw a ?? new E(b);", &["a ?? new E(b): a, b"]);
        check("delete a[b];", &["delete a[b]: a, b"]);
    }

    #[test]
    fn a_key_is_no_name_but_one_that_stands_for_its_value_is() {
        check("f({ a: 1 });", &["f:"]);
        check("f({ a });", &["f: a"]);
        check("f({ a: b, \"c\": 1, ...xs });", &["f: b, xs"]);
        check("f({ [a]: 1 });", &["f: a"]);
        check("f({ a() { return b; }, get c() { return b; } });", &["f:"]);
        check("f(b.a, xs[0].c);", &["f: b, xs"]);
        check("const x = { b, c: a }; f(x.a);", &["f: a, b"]);
    }

    #[test]
    fn what_is_not_bound_or_no_value_gives_no_line() {
        check("f(MOST, d, undefined, arguments);", &["f:"]);
        check("f(x.a);", &["f:"]);
        check("f<a>(1 as a, <T>b);", &["f: b"]);
        check("f(1 as typeof a);", &["f:"]);
        check("type A = a.B; f((x: a.B) => 1);", &["f:"]);
        for text in [
            "type A = a.B;",
            "type A = typeof a;",
            "interface A { b: typeof a; }",
            "let x: a.B, y: typeof a;",
            "g<typeof a>;",
            "1 as a.B;",
            "class A { b = a; }",
            "function g() { return a; }",
        ] {
            check(&format!("f(() => {{ {text} }});"), &["f:"]);
        }
        check("function g(x) { h(a, x); }", &[]);
        check("class A { a = b; c() { f(a); } }", &[]);
        check("super.go(1);", &["go:"]);
        // The name of a Function, and one that is a Function of its own.
        check("const g = () => f(a); h(g);", &["h:"]);
        // A `const` in a Type or a loop's label is none either.
        check("a: f(b);", &["f: b"]);
    }

    #[test]
    fn a_step_says_what_only_its_closures_name() {
        let check = |body: &str, expected: &[&str]| {
            let source = format!("async function* t(a, b, c, xs) {{\n{body}\n}}");
            assert_eq!(marked(&open(&source, "t").unwrap()), expected, "{body}");
        };
        check("xs.map((x) => g(x, a));", &["map: (a), xs", "g: a, map"]);
        check(
            "db.transaction(async (tx) => { g(tx, a); return b; });",
            &["transaction: (a), (b)", "g: a, transaction"],
        );
        check(
            "f(a, function (x) { g(x, a, b); });",
            &["f: a, (b)", "g: a, b, f"],
        );
        // Without a step in the closures there is none that asks.
        check("f(a, (x) => x[b]);", &["f: a, b"]);
        check(
            "f(a, (x) => g(b, (y) => h(y, c)));",
            &["f: a, (b), (c)", "g: b, (c)", "h: c, g"],
        );
        check(
            "db.select((x) => x.eq(a)).then((y) => g(y));",
            &[
                "select · then: (a)",
                "eq: a, select · then",
                "g: select · then",
            ],
        );
        check(
            "xs.filter((x) => x.eq(a)).map((y) => g(y, b));",
            &[
                "filter: (a), xs",
                "eq: a, filter",
                "map: (b), filter",
                "g: b, map",
            ],
        );
        check(
            "const k = [(x) => g(x, a)]; f(k, (y) => h(y, b));",
            &[
                "closure: (a)",
                "g: a, closure",
                "f: (b), closure",
                "h: b, f",
            ],
        );
        check(
            "const n = [a, b]; f(n, (x) => g(x, b, c));",
            &["f: a, b, (c)", "g: b, c, f"],
        );
    }

    #[test]
    fn a_decision_and_a_loop_say_it_of_the_closures_in_what_they_ask() {
        let check = |body: &str, expected: &[&str]| {
            let source = format!("async function* t(a, b, c, xs) {{\n{body}\n}}");
            assert_eq!(marked(&open(&source, "t").unwrap()), expected, "{body}");
        };
        check(
            "let r; if ((r = await a.first((q) => q.eq(b)))) { g(r); }",
            &[
                "(r = await a.first((q) => q.eq(b))): a, (b)",
                "eq: b, (r = await a.first((q) => q.eq(b)))",
                "g: (r = await a.first((q) => q.eq(b)))",
            ],
        );
        check(
            "for (let r = a.open((q) => q.eq(b)); r; r = c) { g(r); }",
            &[
                "for (let r = a.open((q) => q.eq(b)); r; r = c): a, (b), c",
                "eq: b, for (let r = a.open((q) => q.eq(b)); r; r = c)",
                "g: for (let r = a.open((q) => q.eq(b)); r; r = c)",
            ],
        );
        // What `x` was read from in the condition is named by `some` itself.
        check(
            "let x; if ((x = a) && x.some((y) => g(y, b))) { h(x); }",
            &[
                "some: a, (b)",
                "g: b, some",
                "(x = a) && x.some((y) => g(y, b)): a, some",
                "h: (x = a) && x.some((y) => g(y, b))",
            ],
        );
        check(
            "while (a.next((q) => q.eq(b))) { g(c); }",
            &[
                "while (a.next((q) => q.eq(b))): a, (b)",
                "eq: b, while (a.next((q) => q.eq(b)))",
                "g: c",
            ],
        );
        check(
            "switch (a.go((q) => q.eq(b))) { case 1: g(c); }",
            &[
                "a.go((q) => q.eq(b)): a, (b)",
                "eq: b, a.go((q) => q.eq(b))",
                "g: c",
            ],
        );
        check(
            "for (const x of a) { g(x, b); }",
            &["for (const x of a): a", "g: b, for (const x of a)"],
        );
    }

    #[test]
    fn this_is_what_goes_in_but_in_a_function_that_has_its_own() {
        check("this.go(a);", &["go: this, a"]);
        check("f(this.b);", &["f: this"]);
        check("f(() => g(this));", &["f: this", "g: this"]);
        check(
            "f(this, [function () { g(this, a); }]);",
            &["f: this, a", "g: a"],
        );
        check("const { b: x } = this; f(x);", &["f: this"]);
    }

    #[test]
    fn markup_names_what_it_shows_and_a_tag_in_small_letters_nothing() {
        let check = |body: &str, expected: &[&str]| {
            assert_eq!(used_in("a.tsx", body), expected, "{body}");
        };
        check(
            "const Row = b.Row; f(<Row a={a}>{c}</Row>);",
            &["f: a, b, c"],
        );
        check("const Row = b.Row; f(<Row />);", &["f: b"]);
        check("f(<a b=\"c\">b</a>);", &["f:"]);
        check("f(<a />);", &["f:"]);
        check("f(<a.B {...c} />);", &["f: a, c"]);
        check("f(<x:a b:c={xs} />);", &["f: xs"]);
        check("f(<x a={() => g(a)} />);", &["f: a", "g: a"]);
    }

    #[test]
    fn what_is_called_is_used_by_its_first_name_if_that_is_bound() {
        check("a(1);", &["a: a"]);
        check("const g = f(a); g(b);", &["f: a", "g: b, f"]);
        check(
            "const Kinds = f(a); Kinds.of(b);",
            &["f: a", "Kinds.of: b, f"],
        );
        check(
            "const Kinds = f(a); new Kinds(b);",
            &["f: a", "new Kinds: b, f"],
        );
        check("new a.B.C(b);", &["new a.B.C: a, b"]);
        check(
            "Object.keys(a); new Set(b);",
            &["Object.keys: a", "new Set: b"],
        );
        check("a`x`;", &["a: a"]);
        check("a!(b);", &["a: a, b"]);
        check("new (a!).B(b);", &["new (a!).B: a, b"]);
        // What is made is no step, whatever it is.
        check("new a[b](c);", &["new a[b]: a, b, c"]);
        check("new (a[b])(c);", &["new (a[b]): a, b, c"]);
        check("new a.b[c].D(xs);", &["new a.b[c].D: a, c, xs"]);
        check("new (f(a))(b);", &["new (f(a)): a, b"]);
        check("new a[f(c)](b);", &["new a[f(c)]: a, b, c"]);
        check("new (f((a) => a))(b);", &["new (f((a) => a)): b"]);
        check("new (c as b.C)(a);", &["new (c as b.C): a, c"]);
        check(
            "new (c satisfies b.C)(a);",
            &["new (c satisfies b.C): a, c"],
        );
        check("new (f<b.C>(a))(c);", &["new (f(a)): a, c"]);
        check(
            "new (class extends a {})(b);",
            &["new (class extends a {}): b"],
        );
    }

    #[test]
    fn a_chain_is_used_from_step_to_step() {
        check("f(g(a), h(b));", &["g: a", "h: b", "f: g, h"]);
        check(
            "load(a).map(b).filter(f).go(c).on();",
            &["load: a", "map: b, load", "filter: map", "go: c, filter"],
        );
        check("f(a).x[g(b)].map(c);", &["f: a", "g: b", "map: c, f, g"]);
        check(
            "const x = Promise.all([f(a), b]); g(x);",
            &["f: a", "g: b, f"],
        );
        check("const x = a.b.c(); const y = [x, c]; f(y);", &["f: a, c"]);
        let mut body = "let x = a;".to_owned();
        body += &"{ const y = x.b(); x = y;".repeat(500);
        body += &"}".repeat(500);
        last(&body, "x =: x =");
    }

    #[test]
    fn a_list_call_in_a_condition_uses_what_the_part_before_it_was_read_from() {
        check(
            "if (load(a).map(b).x) { }",
            &["map: a, b", "load(a).map(b).x: a, map"],
        );
        check(
            "while (xs.some((x) => f(x, a)) && g(b)) { }",
            &[
                "some: a, xs",
                "f: a, some",
                "while (xs.some((x) => f(x, a)) && g(b)): b, some",
            ],
        );
        check(
            "switch (a) { case xs.find(b): case c: f(1); }",
            &["find: b, xs", "a: a, c, find", "f:"],
        );
    }

    #[test]
    fn what_a_callback_names_is_used_by_the_step_it_is_given_to_at_any_depth() {
        check("xs.map((x) => g(x, a));", &["map: a, xs", "g: a, map"]);
        check("xs.map(x => g(x, a));", &["map: a, xs", "g: a, map"]);
        check(
            "xs.map(async function (x) { await g(x, a); });",
            &["map: a, xs", "g: a, map"],
        );
        check(
            "f((x) => g((y) => h(x, y, a)));",
            &["f: a", "g: a, f", "h: a, f, g"],
        );
        check(
            "f(({ x, y: [z] }, ...r) => { g(x); h(z); p(r); });",
            &["f:", "g: f", "h: f", "p: f"],
        );
        check("return () => { f(a); };", &["closure: a", "f: a"]);
        // What a default names isn't followed.
        check("f((x = a) => g(x));", &["f:", "g: f"]);
        // One with a name is a Function of its own, and means nothing outside.
        check(
            "const g = b; f([function g(x) { h(g, x); }]); p(g);",
            &["f:", "p: b"],
        );
    }

    /// So a name that gets a value in one of them leads to that alone behind it.
    #[test]
    fn all_parts_of_what_is_no_condition_run() {
        for part in [
            "[a, (m = b)]",
            "{ a, b: (m = b) }",
            "a + (m = b)",
            "(a, (m = b))",
            "`${a}${(m = b)}`",
        ] {
            check(
                &format!("let m = f(1); if (({part}).c) {{ }} g(m);"),
                &[
                    "f:",
                    &format!("({part}).c: a, b"),
                    &format!("g: ({part}).c"),
                ],
            );
        }
        assert_eq!(
            used_in(
                "a.tsx",
                "let m = f(1); if (h(<A b={a} c={(m = b)}/>)) { } g(m);"
            ),
            [
                "f:",
                "h(<A b={a} c={(m = b)}/>): a, b",
                "g: h(<A b={a} c={(m = b)}/>)"
            ]
        );
    }

    #[test]
    fn a_name_means_something_only_in_its_block_and_hides_a_farther_one() {
        check(
            "const x = f(a); { const x = g(b); p(x); } h(x);",
            &["f: a", "g: b", "p: g", "h: f"],
        );
        check("{ const x = f(a); } g(x);", &["f: a", "g:"]);
        check("{ let a = f(b); } g(a);", &["f: b", "g: a"]);
        check("f((a) => g(a), a);", &["f: a", "g: f"]);
        check(
            "f((x) => { const a = g(x); }); h(a);",
            &["f:", "g: f", "h: a"],
        );
        check(
            "for (const a of b) { g(a); } h(a);",
            &["for (const a of b): b", "g: for (const a of b)", "h: a"],
        );
        check(
            "for (const k in a) { const b = f(k); } g(b);",
            &["for (const k in a): a", "f: for (const k in a)", "g: b"],
        );
        check(
            "for (let a = f(b); a < c; a++) g(a); h(a);",
            &[
                "for (let a = f(b); a < c; a++): b, c",
                "g: for (let a = f(b); a < c; a++)",
                "h: a",
            ],
        );
        check(
            "if (b) { const a = f(1); g(a); } else { h(a); } p(a);",
            &["b: b", "f:", "g: f", "h: a", "p: a"],
        );
        check("try { const a = f(1); } finally { g(a); }", &["f:", "g: a"]);
        check(
            "switch (b) { case 1: const a = f(1); g(a); } h(a);",
            &["b: b", "f:", "g: f", "h: a"],
        );
        // What a `switch` asks stands outside its block, and what a `case` asks in it.
        check(
            "const x = f(1); switch (x) { case 1: const x = g(1); h(x); }",
            &["f:", "x: f", "g:", "h: g"],
        );
        check(
            "switch (p(a)) { case a: const a = g(1); h(a); }",
            &["p(a): a", "g:", "h: g"],
        );
        check(
            "switch (b) { case a: default: const a = f(1); g(a); }",
            &["b: b", "f:", "g: f"],
        );
        // Classes and Functions have names too.
        for item in [
            "class a {}",
            "function a() {}",
            "function* a() {}",
            "enum a { B }",
            "abstract class a {}",
        ] {
            check(&format!("{{ {item} f(a); }} g(a);"), &["f:", "g: a"]);
        }
        check("{ using a = f(1); g(a); } h(a);", &["f:", "g: f", "h: a"]);
        check(
            "{ await using a = f(1); g(a); } h(a);",
            &["f:", "g: f", "h: a"],
        );
    }

    #[test]
    fn a_name_leads_to_nothing_above_the_line_that_gives_it_a_value() {
        check(
            "{ f(() => g(a)); const a = h(1); p(a); }",
            &["f:", "g:", "h:", "p: h"],
        );
        check("{ f(a); let a; g(a); }", &["f:", "g:"]);
        check(
            "switch (b) { case 1: f(a); break; default: let a = g(1); h(a); }",
            &["b: b", "f:", "g:", "h: g"],
        );
        check(
            "for (const x of xs) { f(a); const a = g(x); }",
            &["for (const x of xs): xs", "f:", "g: for (const x of xs)"],
        );
        check("let x; x = f(a); g(x);", &["f: a", "g: f"]);
    }

    #[test]
    fn a_var_means_something_in_the_whole_function() {
        check(
            "f(x); { if (b) { var x = g(1); } h(x); } p(x);",
            &["f:", "b: b", "g:", "h: g", "p: g"],
        );
        check(
            "const y = f(1); xs.map(() => { p(y); { var y = g(1); } h(y); }); q(y);",
            &["f:", "map: xs", "p:", "g:", "h: g", "q: f"],
        );
        // One in another Function means nothing here.
        check(
            "function g() { var a = 1; } f(() => { var b = 1; }); h(a, b);",
            &["f:", "h: a, b"],
        );
        check("class A { x() { var a = 1; } } h(a);", &["h: a"]);
        // It is the same as what goes in, and says nothing if it gives no value.
        check("var a; f(a); var a = g(1); h(a);", &["f: a", "g:", "h: g"]);
        check("f((x) => { var x; g(x); });", &["f:", "g: f"]);
        check("var x = f(1); var x; g(x);", &["f:", "g: f"]);
        check(
            "for (var x of xs) { f(x); } g(x);",
            &[
                "for (var x of xs): xs",
                "f: for (var x of xs)",
                "g: for (var x of xs)",
            ],
        );
        check(
            "for (var i = a; ; ) { f(i); } g(i);",
            &[
                "for (var i = a; ;): a",
                "f: for (var i = a; ;)",
                "g: for (var i = a; ;)",
            ],
        );
        check(
            "var { x, ...y } = f(1); g(x); h(y);",
            &["f:", "g: f", "h: f"],
        );
    }

    #[test]
    fn each_name_in_a_pattern_leads_to_the_step_that_gave_the_value() {
        for pattern in [
            "x",
            "{ x }",
            "{ y, ...x }",
            "{ y: x }",
            "{ x = 1 }",
            "{ y: x = b }",
            "{ y: { z: [, x] } }",
            "{ \"y\": x, [b]: z }",
            "[x]",
            "[y, ...x]",
            "[x = b]",
            "[{ x }, y]",
            "[...[y, x]]",
        ] {
            check(&format!("const {pattern} = f(a); g(x);"), &["f: a", "g: f"]);
            check(&format!("({pattern} = f(a)); g(x);"), &["f: a", "g:"]);
            check(
                &format!("let x, y, z; ({pattern} = f(a)); g(x);"),
                &["f: a", "g: f"],
            );
            check(&format!("const {pattern} = a.b; g(x);"), &["g: a"]);
            let source = format!("function t({pattern}: T) {{ g(x); }}");
            assert_eq!(used(&open(source, "t").unwrap()), [format!("g: {pattern}")]);
        }
        // Neither a key nor what a default names is bound.
        check("const { a: x, y = b } = f(1); g(a, b);", &["f:", "g: a, b"]);
        // An optional one, one with words before it, and what is left.
        let source = "class A { t(private a?: T, readonly b = 1, ...c) { f(a); g(b); h(c); } }";
        assert_eq!(
            used(&open(source, "A.t").unwrap()),
            ["f: a", "g: b", "h: ...c"]
        );
    }

    #[test]
    fn a_name_bound_to_a_decision_or_a_closure_leads_to_that_alone() {
        check("const x = a ? f(b) : c; g(x);", &["a: a", "f: b", "g: a"]);
        check(
            "const g = [(x) => f(x, a)]; h(g);",
            &["closure: a", "f: a, closure", "h: closure"],
        );
        check(
            "const x = a && f(b); g(x);",
            &["a && f(b): a, b", "g: a && f(b)"],
        );
    }

    #[test]
    fn the_name_in_a_catch_leads_to_nothing() {
        check("try { } catch (a) { f(a); } g(a);", &["try:", "f:", "g: a"]);
        check(
            "try { } catch ({ a, b: [x] }) { f(a, x, b); }",
            &["try:", "f: b"],
        );
        check(
            "try { } catch (e) { e = f(e); g(e); }",
            &["try:", "f:", "g: f"],
        );
        check("try { } catch { f(a); }", &["try:", "f: a"]);
    }

    #[test]
    fn a_name_that_is_assigned_again_leads_to_that_step_below_it() {
        check(
            "let x = f(a); g(x); x = h(b); g(x);",
            &["f: a", "g: f", "h: b", "g: h"],
        );
        check("let x = f(a); x = g(x); h(x);", &["f: a", "g: f", "h: g"]);
        check("a = b; f(a);", &["a =: b", "f: a ="]);
        check("a += f(b); g(a);", &["f: b", "a +=: a, f", "g: a +="]);
        check("a++; f(a);", &["a++: a", "f: a++"]);
        check("--a; f(a);", &["--a: a", "f: --a"]);
        check(
            "a! = f(b); (c as T) = g(b); h(a, c);",
            &["f: b", "g: b", "h: f, g"],
        );
        check(
            "(<T>a) = f(b); (c satisfies T) = g(b); h(a, c);",
            &["f: b", "g: b", "h: f, g"],
        );
        check("const y = a.b; a = f(1); g(y);", &["f:", "g: a"]);
        last("let x = f(1); if (c) { x = g(1); } h(x);", "h: f, g");
        last(
            "let x = f(1); if (c) x = g(1); else x = p(1); h(x);",
            "h: g, p",
        );
        last("let x = f(1); c && (x = g(1)); h(x);", "h: f, g");
        last(
            "let x = f(1); xs.map((v) => { x = g(v); }); h(x);",
            "h: f, g",
        );
        last(
            "let x = f(1); const y = c ? (x = g(1)) : 1; h(x);",
            "h: f, g",
        );
    }

    #[test]
    fn a_change_inside_a_value_changes_nothing_and_its_cube_uses_what_the_left_side_names() {
        check("a.b = c;", &["a.b =: a, c"]);
        check("a[b] = c;", &["a[b] =: a, b, c"]);
        check("a.b = f(c);", &["f: c"]);
        check("a[f(b)] = c;", &["f: b", "a[f(b)] =: a, c, f"]);
        check("a[f(b)] = g(c);", &["f: b", "g: c"]);
        check("a.b += c;", &["a.b +=: a, c"]);
        check("a.b++;", &["a.b++: a"]);
        last("a.b = f(1); g(a);", "g: a");
        last("a[0]++; g(a);", "g: a");
        last("delete a.b; g(a);", "g: a");
        last("a.push(f(1)); g(a);", "g: a");
        // One in a pattern isn't read, but it gets its value all the same.
        check(
            "[a, c.b] = xs; f(a); g(c);",
            &["[a, c.b] =: xs", "f: [a, c.b] =", "g: c"],
        );
        check(
            "[xs[a], xs[b]] = [xs[b], xs[a]];",
            &["[xs[a], xs[b]] =: a, b, xs"],
        );
        // A closure around has it too.
        check("f(() => { a.b = c; });", &["f: a, c", "a.b =: a, c"]);
        check("f(() => { a = c; });", &["f: c", "a =: c"]);
    }

    #[test]
    fn an_assignment_as_a_value_leads_to_what_its_name_leads_to() {
        check(
            "const x = (a = f(b)); g(x); h(a);",
            &["f: b", "g: f", "h: f"],
        );
        check("a = b = f(c); g(a); h(b);", &["f: c", "g: f", "h: f"]);
        check("const x = (a = b); g(x);", &["a =: b", "g: a ="]);
        check("g(a = f(b));", &["f: b", "g: f"]);
        check("g(a = b, a);", &["a =: b", "g: a ="]);
        check("const x = a++; g(x);", &["a++: a", "g: a++"]);
        check("const x = (f(a), b); g(x);", &["f: a", "g: b"]);
        check("const x = (a.b = c); g(x);", &["a.b =: a, c", "g: a.b ="]);
    }

    #[test]
    fn an_assignment_that_asks_first_may_not_run() {
        for sign in ["??=", "||=", "&&="] {
            check(
                &format!("let x = f(1); x {sign} g(b); h(x);"),
                &["f:", "x: f", "g: b", "h: f, g"],
            );
            check(
                &format!("a {sign} b; h(a);"),
                &["a: a", &format!("a {sign}: b"), &format!("h: a, a {sign}")],
            );
            check(
                &format!("const y = (a {sign} f(b)); g(y);"),
                &["a: a", "f: b", "g: a"],
            );
            check(
                &format!("a.b {sign} f(c); g(a);"),
                &["a.b: a", "f: c", "g: a"],
            );
            // What it was read from is changed on that way too.
            last(&format!("a {sign} (b = f(1)); g(b);"), "g: b, f");
        }
    }

    #[test]
    fn a_name_assigned_in_a_condition_leads_to_that_step_behind_it() {
        check(
            "let m = f(1); if ((m += b) && xs.some(m)) { }",
            &["f:", "some: b, xs, f", "(m += b) && xs.some(m): b, f, some"],
        );
        check(
            "let m; if ((m = f(a)) && (xs.some(m) ? 1 : 2)) { }",
            &[
                "some: a, xs",
                "xs.some(m): some",
                "(m = f(a)) && (xs.some(m) ? 1 : 2): a, xs.some(m)",
            ],
        );
        check(
            "let m; while ((m = f(a)) !== null) { g(m); } h(m);",
            &[
                "while ((m = f(a)) !== null): a",
                "g: while ((m = f(a)) !== null)",
                "h: while ((m = f(a)) !== null)",
            ],
        );
        check(
            "let m = p(1); if ((m = a) && f(m)) { g(m); } else { h(m); }",
            &[
                "p:",
                "(m = a) && f(m): a",
                "g: (m = a) && f(m)",
                "h: (m = a) && f(m)",
            ],
        );
        // In the rest of it, also in a step that stands before it, it leads to what it was read from.
        check(
            "let m; if ((m = f(a)) && xs.some((x) => x === m) && g(() => h(m))) { }",
            &[
                "some: a, xs",
                "x === m: a, some",
                "(m = f(a)) && xs.some((x) => x === m) && g(() => h(m)): a, some",
                "h: a",
            ],
        );
        // Of what gives the value there may be a step of its own.
        check(
            "let m; if ((m = xs.find(a))) { g(m); }",
            &[
                "find: a, xs",
                "(m = xs.find(a)): find",
                "g: (m = xs.find(a))",
            ],
        );
        // What a list call is called on is one.
        check(
            "let m; while ((m = f(a)).filter(b).length) { g(m); }",
            &[
                "f: a",
                "filter: b, f",
                "while ((m = f(a)).filter(b).length): filter",
                "g: f",
            ],
        );
        // The header of a loop, an operator, and what a `switch` asks are the same.
        check(
            "let i, n; for (i = a, n = f(b); i < n; i++) { g(i, n); } h(i);",
            &[
                "for (i = a, n = f(b); i < n; i++): a, b",
                "g: for (i = a, n = f(b); i < n; i++)",
                "h: for (i = a, n = f(b); i < n; i++)",
            ],
        );
        check(
            "let m; const y = (m = a) + m; f(m); g(y);",
            &["(m = a) + m: a", "f: (m = a) + m", "g: (m = a) + m"],
        );
        check(
            "let m; switch (m = a) { case b: f(m); }",
            &["m = a: a, b", "f: m = a"],
        );
        check("const y = a++ + b; f(a);", &["a++ + b: a, b", "f: a++ + b"]);
        check(
            "let m = f(1); if (m += b) { g(m); }",
            &["f:", "m += b: b, f", "g: m += b"],
        );
        // What the left side names besides is used by the step.
        check("if (a[b] = c) { f(a); }", &["a[b] = c: a, b, c", "f: a"]);
        check(
            "let m = f(1), n; if ((n = m)) { m = g(1); h(n); }",
            &["f:", "(n = m): f", "g:", "h: (n = m)"],
        );
    }

    #[test]
    fn behind_what_may_not_run_in_a_condition_a_name_keeps_what_it_had() {
        // On the way `yes` this is a line too many (D-172, 8).
        check(
            "let m = f(1); if (a && (m = g(b))) { h(m); }",
            &["f:", "a && (m = g(b)): a, b", "h: f, a && (m = g(b))"],
        );
        for sign in ["??=", "||=", "&&="] {
            check(
                &format!("let m = f(1); if ((m {sign} b) && g(m)) {{ h(m); }}"),
                &[
                    "f:",
                    &format!("(m {sign} b) && g(m): b, f"),
                    &format!("h: f, (m {sign} b) && g(m)"),
                ],
            );
        }
        last(
            "let m = f(1); if (a(b ? (m = g(1)) : 1)) { } h(m);",
            "h: f, g",
        );
    }

    #[test]
    fn the_variable_of_a_loop_leads_to_it_also_one_that_is_there_already() {
        check(
            "for (a of b) { f(a); } g(a);",
            &["for (a of b): b", "f: for (a of b)", "g: a, for (a of b)"],
        );
        check(
            "for ([a, c.d] of b) { f(a, c); }",
            &["for ([a, c.d] of b): b", "f: c, for ([a, c.d] of b)"],
        );
        check(
            "for (const [k, { v = a }] of xs) f(k, v);",
            &[
                "for (const [k, { v = a }] of xs): xs",
                "f: for (const [k, { v = a }] of xs)",
            ],
        );
    }

    #[test]
    fn in_code_that_is_read_again_names_are_the_same() {
        check(
            "f(a!, b!.c); g<A<B>>(await c.d<T>(xs!));",
            &["f: a, b", "d: c, xs", "g: d"],
        );
        check("const x = f<A, B>(a)!; g(x!);", &["f: a", "g: f"]);
    }

    /// `h` uses these behind this body, in a Function where `x` leads to `z` before it.
    #[track_caller]
    fn behind(body: &str, expected: &str) {
        let expected = format!("h: {expected}");
        last(&format!("let x = z(1); {body} h(x);"), expected.trim_end());
    }

    #[test]
    fn a_jump_takes_what_a_name_has_to_where_the_code_goes_on() {
        // Out of the Function, or of the closure.
        behind("if (a) { x = f(1); return; }", "z");
        behind("if (a) { x = f(1); return g(x); } else { x = p(1); }", "p");
        behind("if (a) { x = f(1); throw x; }", "z");
        behind("if (a) { x = f(1); throw new E(x); }", "z");
        behind(
            "a(() => { if (b) { x = f(1); return; } x = g(1); });",
            "z, f, g",
        );
        behind("a(() => { x = f(1); throw b; });", "z");
        behind("a(() => { if (b) { x = f(1); throw b; } });", "z");
        // A `yield` comes back, and a `catch` may not run.
        behind("if (b) { x = f(1); yield x; }", "z, f");
        behind("try { x = f(1); } catch { x = g(1); }", "f, g");
        // Out of a loop, or to its start.
        behind("for (;;) { x = f(1); if (a) break; x = g(1); }", "f");
        behind("for (;;) { if (a) break; x = g(1); }", "z, g");
        behind(
            "while (a) { x = f(1); if (b) continue; x = g(1); }",
            "z, f, g",
        );
        behind("while (a) { x = f(1); if (b) return; x = g(1); }", "z, g");
        behind("while (a) { x = f(1); if (b) throw 1; x = g(1); }", "z, g");
        behind(
            "for (;;) { x = f(1); for (const y of xs) { if (y) break; } x = g(x); if (a) break; }",
            "g",
        );
        behind(
            "for (const y of xs) { x = f(1); if (y) break; x = g(1); }",
            "z, f, g",
        );
        // One in a closure leaves nothing outside.
        behind(
            "for (;;) { if (a) break; xs.map(() => { break; }); x = f(1); }",
            "z, f",
        );
    }

    #[test]
    fn a_jump_with_a_label_goes_where_that_stands() {
        behind(
            "o: for (;;) { for (const y of xs) { x = f(1); if (y) break o; x = g(1); } x = p(1); }",
            "f",
        );
        behind(
            "o: while (a) { for (const y of xs) { x = f(1); if (y) continue o; x = g(1); } x = p(1); }",
            "z, f, p",
        );
        behind("o: { x = f(1); if (a) break o; x = g(1); }", "f, g");
        behind(
            "o: if (a) { x = f(1); if (b) break o; x = g(1); }",
            "z, f, g",
        );
        behind("o: { for (;;) { x = f(1); break o; } }", "f");
        for start in ["for (const y of xs)", "while (c)"] {
            behind(
                &format!(
                    "p: {{ o: {start} {{ if (b) break p; for (;;) {{ x = f(1); \
                     if (a) continue o; }} }} x = g(1); }}"
                ),
                "z, f, g",
            );
        }
        // Each kind of loop has its label.
        for (start, end) in [
            ("for (const y of xs)", ""),
            ("for (; a; )", ""),
            ("while (a)", ""),
            ("do", "while (a);"),
        ] {
            let left = if start == "do" { "f, g" } else { "z, f, g" };
            behind(
                &format!(
                    "o: {start} {{ for (;;) {{ x = f(1); if (b) continue o; x = g(1); \
                     if (c) break; }} }} {end}"
                ),
                left,
            );
        }
        // Both of two, and the nearer of two that are the same.
        for label in ["o", "p"] {
            behind(
                &format!(
                    "o: p: for (;;) {{ for (;;) {{ x = f(1); if (a) break {label}; x = g(1); }} }}"
                ),
                "f",
            );
            behind(
                &format!(
                    "o: p: while (a) {{ for (;;) {{ x = f(1); if (b) continue {label}; x = g(1); }} }}"
                ),
                "z, f",
            );
            behind(
                &format!("o: p: {{ x = f(1); if (a) break {label}; x = g(1); }}"),
                "f, g",
            );
        }
        behind("o: { o: { x = f(1); break o; } x = g(1); }", "g");
        behind(
            "o: { o: { b(1); } x = f(1); if (a) break o; x = g(1); }",
            "f, g",
        );
        behind(
            "o: switch (a) { default: for (;;) { x = f(1); break o; } }",
            "f",
        );
    }

    #[test]
    fn a_loop_can_be_left_only_where_it_asks() {
        for start in [
            "for (;;)",
            "for (;; b)",
            "for (let i = 1; ; )",
            "while (true)",
        ] {
            behind(&format!("{start} {{ x = f(1); if (a) break; }}"), "f");
        }
        behind(
            "do { x = f(1); if (a) break; x = g(1); } while (true);",
            "f",
        );
        behind(
            "do { x = f(1); if (a) break; x = g(1); } while ((true));",
            "f",
        );
        behind("do { x = f(1); } while (a);", "f");
        behind(
            "do { x = f(1); if (a) continue; x = g(1); } while (b);",
            "f, g",
        );
        behind(
            "do { x = f(1); if (a) break; x = g(1); } while (b);",
            "f, g",
        );
        behind("while (a) { x = f(1); }", "z, f");
        behind("while (!true) { x = f(1); }", "z, f");
        behind("for (; a; ) { x = f(1); }", "z, f");
        behind(
            "for (;;) { if (a) { x = f(1); break; } if (b) { x = g(1); break; } }",
            "f, g",
        );
    }

    #[test]
    fn what_stands_behind_the_body_of_a_loop_runs_after_it() {
        // Also after a `continue`, but not after a `break`.
        behind(
            "for (; a; x = f(1)) { x = g(1); }",
            "z, for (; a; x = f(1))",
        );
        behind(
            "for (; a; x = b) { x = f(1); if (c) continue; x = g(1); }",
            "z, for (; a; x = b)",
        );
        behind(
            "o: for (; a; x = b) { for (;;) { x = f(1); if (c) continue o; } }",
            "z, for (; a; x = b)",
        );
        behind(
            "for (;; x = b) { x = f(1); if (a) continue; x = g(1); if (c) break; }",
            "g",
        );
        check(
            "let x = z(1); for (; a; h(x)) { x = f(1); if (b) continue; x = g(1); }",
            &["z:", "for (; a; h(x)): a", "f:", "b: b", "g:"],
        );
        check(
            "let x = z(1); for (; a; xs.map(x)) { x = f(1); }",
            &["z:", "map: xs", "for (; a; xs.map(x)): a, map", "f:"],
        );
        check(
            "let x; do { x = f(1); } while (xs.some((v) => same(v, x))); h(x);",
            &[
                "some: xs",
                "same: some",
                "do … while (xs.some((v) => same(v, x))): some",
                "f:",
                "h: f",
            ],
        );
        // What gets a value there leads to the loop in the body, and to what was before.
        let loops = "for (let i = f(b); a; i = g(i))";
        check(
            &format!("{loops} {{ p(i); }}"),
            &[&format!("{loops}: a, b"), &format!("p: {loops}")],
        );
        check(
            "let i = f(1); for (; a; i++) { p(i); }",
            &["f:", "for (; a; i++): a, f", "p: f, for (; a; i++)"],
        );
        check(
            "let i = f(1); for (; a; i += b) { p(i); }",
            &[
                "f:",
                "for (; a; i += b): a, b, f",
                "p: f, for (; a; i += b)",
            ],
        );
        check(
            "let i = f(1); for (; a; [i, c.d] = b, c = 1) { p(i); q(c); } p(i, c);",
            &[
                "f:",
                "for (; a; [i, c.d] = b, c = 1): a, b",
                "p: f, for (; a; [i, c.d] = b, c = 1)",
                "q: c, for (; a; [i, c.d] = b, c = 1)",
                "p: c, f, for (; a; [i, c.d] = b, c = 1)",
            ],
        );
        check(
            "let m; do { p(m); } while ((m = f(a)) !== b); q(m);",
            &[
                "do … while ((m = f(a)) !== b): a, b",
                "p: do … while ((m = f(a)) !== b)",
                "q: do … while ((m = f(a)) !== b)",
            ],
        );
        check(
            "let x = z(1), y; for (; a; y = x = f(1)) { p(x); }",
            &[
                "z:",
                "for (; a; y = x = f(1)): a",
                "p: z, for (; a; y = x = f(1))",
            ],
        );
        let start = "let m = z(1), n = y(1);";
        let loops = "for (; a; [m, n] = f(1))";
        for (name, from) in [("m", "z"), ("n", "y")] {
            last(
                &format!("{start} {loops} {{ p({name}); }}"),
                &format!("p: {from}, {loops}"),
            );
        }
        for sign in ["??=", "||=", "&&="] {
            let loops = format!("for (; a; m {sign} f(1))");
            last(
                &format!("{start} {loops} {{ p(m); }}"),
                &format!("p: z, {loops}"),
            );
        }
        // It gives nothing if the body never ends.
        last("let m = z(1); for (; a; m = f(1)) { p(m); break; }", "p: z");
        // If a step of its own gives it, the loop doesn't.
        last(
            "let m = z(1); do { p(m); } while (b && (m = f(a)).filter(c).length); q(m);",
            "q: z, f",
        );
        last(
            "let m = z(1); for (; a; b ? (m = f(1)) : c) { p(m); } q(m);",
            "q: z, f",
        );
        for (loops, end) in [
            ("do", "while (b && (m = f(a)).filter(c).length);"),
            ("do", "while ((m = f(a)).filter(c).length);"),
            ("for (; a; b ? (m = f(1)) : c)", ""),
        ] {
            last(&format!("let m = z(1); {loops} {{ p(m); }} {end}"), "p: z");
        }
        // One in a closure there says nothing ahead.
        check(
            "let m = f(1); do { p(m); } while (b(() => { m = 1; }));",
            &["f:", "do … while (b(() => { m = 1; })): b", "p: f", "m =:"],
        );
    }

    #[test]
    fn a_try_may_stop_anywhere() {
        // Its `catch` starts with all that a name had.
        for (body, from) in [
            ("x = f(1);", "z, f"),
            ("x = f(1); x = g(1);", "z, f, g"),
            ("x = f(1); return;", "z, f"),
            ("return; x = f(1);", "z"),
            ("if (a) { x = f(1); }", "z, f"),
            ("a(() => { x = f(1); });", "z, f"),
            ("while (a) { x = f(1); throw b; }", "z, f"),
            ("if ((x = b)) {}", "z, if"),
            ("try { x = f(1); } catch { x = g(1); }", "z, f, g"),
            ("try { x = f(1); } finally { x = g(1); }", "z, f, g"),
            ("try { } finally { x = f(1); }", "z, f"),
            ("try { x = f(1); return; } finally { }", "z, f"),
            ("try { x = f(1); return; } catch { return; }", "z, f"),
            ("", "z"),
        ] {
            let from = from.replace("if", "(x = b)");
            last(
                &format!("let x = z(1); try {{ {body} }} catch {{ p(x); }}"),
                &format!("p: {from}"),
            );
            last(
                &format!("let x = z(1); try {{ {body} }} finally {{ p(x); }}"),
                &format!("p: {from}"),
            );
        }
        last(
            "let x = z(1); try { x = f(1); } catch { x = g(1); } finally { p(x); }",
            "p: z, f, g",
        );
        last(
            "let x = z(1); try { a(1); } catch { x = g(1); return; } finally { p(x); }",
            "p: z, g",
        );
        // What a `catch` or a `finally` gives isn't there at its start.
        check(
            "let x = z(1); try { x = f(1); } catch { p(x); x = g(1); }",
            &["z:", "f:", "try:", "p: z, f", "g:"],
        );
        check(
            "let x = z(1); try { x = f(1); } finally { p(x); x = g(1); }",
            &["z:", "f:", "p: z, f", "g:"],
        );
        // A name of a block in it means nothing there.
        last("try { const x = f(1); g(x); } catch { p(x); }", "p:");
    }

    #[test]
    fn behind_a_try_a_name_has_what_the_ways_that_go_on_gave_it() {
        behind("try { x = f(1); } catch { x = g(1); }", "f, g");
        behind("try { x = f(1); } catch { }", "z, f");
        behind("try { x = f(1); } catch { return; }", "f");
        behind("try { x = f(1); throw a; } catch { x = g(1); }", "g");
        behind("try { return f(1); } catch { x = g(1); }", "g");
        behind("try { return f(1); } catch { }", "z");
        // Behind a `finally` too, but for what that gives itself.
        behind("try { x = f(1); } finally { a(1); }", "f");
        behind("try { x = f(1); } catch { x = g(1); } finally { }", "f, g");
        behind(
            "try { x = f(1); return; } catch { x = g(1); } finally { }",
            "g",
        );
        behind("try { x = f(1); } finally { x = g(1); }", "g");
        behind("try { x = f(1); } finally { if (a) x = g(1); }", "z, f, g");
        behind(
            "try { x = f(1); } finally { if (a) { x = g(1); return; } }",
            "f",
        );
        behind(
            "try { x = f(1); } finally { try { x = g(1); } finally { a(1); } }",
            "g",
        );
        // What only leaves goes on nowhere.
        behind("if (a) { x = p(1); try { return; } finally { } }", "z");
        behind("if (a) { try { x = f(1); return; } finally { } }", "z");
        behind("if (a) { try { x = f(1); } finally { return; } }", "z");
        // In a loop.
        behind(
            "while (true) { try { x = f(1); break; } catch { x = g(1); } }",
            "f",
        );
        behind(
            "for (;;) { try { if (a) break; x = f(1); } catch { } }",
            "z, f",
        );
        behind(
            "for (;;) { try { if (b) x = f(1); q(1); } catch { break; } x = g(1); }",
            "z, f, g",
        );
        last(
            "let e; for (const y of xs) { try { return f(y); } catch (err) { e = g(err); } } \
             throw h(e);",
            "h: g",
        );
        last("try { f(1); } catch (e) { e = p(e); g(e); }", "g: p");
    }

    #[test]
    fn a_loop_goes_on_behind_a_try_that_ends_in_a_jump() {
        let loops = "for (; a; m = f(1))";
        for body in [
            "p(m); try { return g(1); } catch { }",
            "p(m); try { return g(1); } catch { continue; }",
            "p(m); try { continue; } finally { }",
        ] {
            check(
                &format!("let m = z(1); {loops} {{ {body} }}"),
                &[
                    "z:",
                    &format!("{loops}: a"),
                    &format!("p: z, {loops}"),
                    "g:",
                    "try:",
                ][..if body.contains("catch") { 5 } else { 3 }],
            );
        }
        last(
            &format!("let m = z(1); try {{ return g(1); }} catch {{ }} {loops} {{ p(m); }}"),
            &format!("p: z, {loops}"),
        );
    }

    #[test]
    fn a_case_starts_with_what_was_there_and_with_what_runs_on_into_it() {
        behind("switch (a) { case 1: x = f(1); }", "z, f");
        behind("switch (a) { default: x = f(1); }", "f");
        behind(
            "switch (a) { case 1: x = f(1); break; default: x = g(1); }",
            "f, g",
        );
        behind("switch (a) { case 1: x = f(1); default: x = g(1); }", "g");
        behind("switch (a) { default: x = f(1); case 1: b(1); }", "z, f");
        behind("switch (a) { case 1: x = f(1); return; default: }", "z");
        behind("switch (a) { case 1: x = f(1); break; case 2: }", "z, f");
        check(
            "let x = z(1); switch (a) { case 1: x = f(1); case 2: g(x); case 3: x = p(x); break; \
             case 4: q(x); }",
            &["z:", "a: a", "f:", "g: z, f", "p: z, f", "q: z"],
        );
        check(
            "let x = z(1); switch (a) { case 1: x = f(1); case 2: if (b) { x = p(1); break; } \
             case 3: q(x); } h(x);",
            &["z:", "a: a", "f:", "b: b", "p:", "q: z, f", "h: z, f, p"],
        );
        // Its `break` leaves no loop, and a `continue` in it does.
        behind(
            "for (;;) { switch (a) { case 1: x = f(1); break; default: x = g(1); } if (b) break; x = p(1); }",
            "f, g",
        );
        behind(
            "while (a) { switch (b) { case 1: x = f(1); continue; default: x = g(1); } x = p(1); }",
            "z, f, p",
        );
        behind(
            "for (;;) { switch (a) { case 1: for (;;) { break; } x = f(1); } break; }",
            "z, f",
        );
        // A name of the block is the same in each `case`.
        check(
            "switch (a) { case 1: let y = f(1); case 2: g(y); break; case 3: y = p(1); g(y); }",
            &["a: a", "f:", "g: f", "p:", "g: p"],
        );
    }

    /// A Function made up at random, and what its steps use when it is run in every way it can. It
    /// goes by the rules alone and shares nothing with the code.
    mod made_up {
        use std::collections::{BTreeMap, BTreeSet};

        use core_rules::inside::Leaves as Left;

        use super::*;

        /// What a statement does. Names are single letters, and the first two are what goes in.
        /// Each step has its number in its text.
        #[derive(Debug, Clone)]
        enum Does {
            /// `let a = [b, c];`
            Name(Word, char, Vec<char>),
            /// `let a = s1(b, c);`
            Step(usize, Word, char, Vec<char>),
            /// `a = s1(b, c);`
            Assign(usize, char, Vec<char>),
            /// `a ??= s1(b, c);`, which gives `a` a value or not.
            Ask(usize, char, Vec<char>),
            /// `s1(b, (a) => { … });`
            Closure(usize, char, char, Vec<Does>),
            /// `{ … }`
            Block(Vec<Does>),
            /// `if (…) { … } else { … }`
            If(Asks, Vec<Does>, Vec<Does>),
            /// `while (…) { … }`, or with `true`.
            While(Option<Asks>, Vec<Does>),
            /// `do { … } while (…);`, or with `true`.
            Do(Option<Asks>, Vec<Does>),
            /// `for (const a of [b, 1]) { … }`
            Of(usize, Option<Word>, char, char, Vec<Does>),
            /// `for (let a = [b, 1]; …; …) { … }`
            For(usize, Word, char, char, [Option<Asks>; 2], Vec<Does>),
            /// `switch ([a, 1]) { case 0: … }`, and which one is the `default`.
            Switch(usize, char, Option<usize>, Vec<Vec<Does>>),
            /// `p: { … }` or another statement.
            Labelled(char, Box<Does>),
            /// `try { … } catch (a) { … } finally { … }`, without a `catch` always with the last.
            Try(Vec<Does>, Option<(char, Vec<Does>)>, Option<Vec<Does>>),
            Leave(Jump),
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Jump {
            Break(Option<char>),
            Continue(Option<char>),
            Return,
            Throw,
        }

        /// What a jump can leave.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Leaves {
            Loop,
            Switch,
            Block,
            Closure,
        }

        /// The word that a name is declared with.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Word {
            Let,
            Const,
            Var,
        }

        /// `(a = [b, 1]) && [c, d]`, the first part or the last with or without an assignment.
        #[derive(Debug, Clone)]
        struct Asks {
            step: usize,
            first: (Option<char>, char),
            then: Option<(Option<char>, char)>,
        }

        impl Word {
            fn text(self) -> &'static str {
                match self {
                    Self::Let => "let",
                    Self::Const => "const",
                    Self::Var => "var",
                }
            }
        }

        fn body() -> impl Strategy<Value = Vec<Does>> {
            let name = || prop::sample::select(vec!['a', 'b', 'c', 'd']);
            let names = move || prop::collection::vec(name(), 0..3);
            let word = || prop::sample::select(vec![Word::Let, Word::Const, Word::Var]);
            let part = move || (prop::option::of(name()), name());
            let asks = move || {
                (part(), prop::option::of(part())).prop_map(|(first, then)| Asks {
                    step: 0,
                    first,
                    then,
                })
            };
            let leaf = prop_oneof![
                (word(), name(), names()).prop_map(|(word, name, of)| Does::Name(word, name, of)),
                (word(), name(), names())
                    .prop_map(|(word, name, of)| Does::Step(0, word, name, of)),
                (name(), names()).prop_map(|(name, of)| Does::Assign(0, name, of)),
                (name(), names()).prop_map(|(name, of)| Does::Assign(0, name, of)),
                (name(), names()).prop_map(|(name, of)| Does::Ask(0, name, of)),
            ];
            let label = || prop::option::of(prop::sample::select(vec!['p', 'q']));
            let jump = move || {
                prop_oneof![
                    label().prop_map(Jump::Break),
                    label().prop_map(Jump::Break),
                    label().prop_map(Jump::Continue),
                    Just(Jump::Return),
                    Just(Jump::Throw),
                ]
            };
            let one = leaf.prop_recursive(5, 30, 5, move |inner| {
                let some = || prop::collection::vec(inner.clone(), 0..5);
                let may_leave = || {
                    (some(), prop::option::of(jump())).prop_map(|(mut all, jump)| {
                        all.extend(jump.map(Does::Leave));
                        all
                    })
                };
                let cases = prop::collection::vec(may_leave(), 1..4);
                let may_ask = move || prop::option::of(asks());
                let can_be_left = prop_oneof![
                    (may_ask(), some()).prop_map(|(it, all)| Does::While(it, all)),
                    (may_ask(), some()).prop_map(|(it, all)| Does::Do(it, all)),
                    (word(), name(), name(), [may_ask(), may_ask()], some()).prop_map(
                        |(word, it, of, asks, all)| Does::For(0, word, it, of, asks, all)
                    ),
                    (name(), prop::option::of(0..4_usize), cases)
                        .prop_map(|(of, other, all)| Does::Switch(0, of, other, all)),
                    some().prop_map(Does::Block),
                ]
                .boxed();
                prop_oneof![
                    can_be_left.clone(),
                    (prop::sample::select(vec!['p', 'q']), can_be_left)
                        .prop_map(|(label, it)| Does::Labelled(label, Box::new(it))),
                    (asks(), some(), jump()).prop_map(|(asks, mut yes, jump)| {
                        yes.push(Does::Leave(jump));
                        Does::If(asks, yes, vec![])
                    }),
                    some().prop_map(Does::Block),
                    (name(), name(), some())
                        .prop_map(|(it, of, all)| Does::Closure(0, it, of, all)),
                    (asks(), some(), some()).prop_map(|(asks, yes, no)| Does::If(asks, yes, no)),
                    (
                        may_leave(),
                        prop::option::of((name(), may_leave())),
                        prop::option::of(some())
                    )
                        .prop_map(|(all, catch, finally)| {
                            let finally = match catch {
                                Some(_) => finally,
                                None => Some(finally.unwrap_or_default()),
                            };
                            Does::Try(all, catch, finally)
                        }),
                    (prop::option::of(word()), name(), name(), some())
                        .prop_map(|(word, it, of, all)| Does::Of(0, word, it, of, all)),
                ]
            });
            prop::collection::vec(one, 1..8)
        }

        /// Writes the code, and gives each step its number.
        #[derive(Default)]
        struct Writer {
            code: String,
            count: usize,
            loops: usize,
            /// What a jump can leave in the closure where the writing stands, and its label.
            around: Vec<(Option<char>, Leaves)>,
            label: Option<char>,
        }

        fn list(of: &[char]) -> String {
            let names: Vec<_> = of.iter().map(char::to_string).collect();
            names.join(", ")
        }

        impl Writer {
            fn all(&mut self, all: &mut [Does], end: &str) {
                all.iter_mut().for_each(|it| self.write(it));
                self.code += end;
            }

            fn body(&mut self, all: &mut [Does], end: &str) {
                self.loops += 1;
                self.within(Leaves::Loop, |writer| writer.all(all, end));
                self.loops -= 1;
            }

            /// The label that was just written belongs to this, if any.
            fn within(&mut self, leaves: Leaves, write: impl FnOnce(&mut Self)) {
                let label = self.label.take();
                self.around.push((label, leaves));
                write(self);
                self.around.pop();
            }

            /// The same jump, or a `return` if it has nothing to go to.
            fn jump(&self, jump: Jump) -> Jump {
                let mut around = self.around.iter().rev();
                let mut nearest = |label| around.find(|(own, _)| *own == label).map(|it| it.1);
                let is_there = match jump {
                    Jump::Break(None) => around.any(|(_, leaves)| *leaves != Leaves::Block),
                    Jump::Continue(None) => around.any(|(_, leaves)| *leaves == Leaves::Loop),
                    Jump::Break(label) => nearest(label).is_some(),
                    Jump::Continue(label) => nearest(label) == Some(Leaves::Loop),
                    Jump::Return | Jump::Throw => true,
                };
                if is_there { jump } else { Jump::Return }
            }

            /// Its number stands in its first part.
            fn asks(&self, asks: &mut Asks) -> String {
                self.asks_of(asks, self.count, &format!(", {}", self.count))
            }

            fn asks_of(&self, asks: &mut Asks, step: usize, number: &str) -> String {
                asks.step = step;
                let part = |(to, of): (Option<char>, char), number: &str| match to {
                    Some(to) => format!("({to} = [{of}{number}])"),
                    None => format!("[{of}{number}]"),
                };
                let first = part(asks.first, number);
                match asks.then {
                    Some(then) => format!("{first} && {}", part(then, "")),
                    None => first,
                }
            }

            fn write(&mut self, does: &mut Does) {
                if let Does::Labelled(label, inner) = does {
                    self.code += &format!("{label}: ");
                    self.label = Some(*label);
                    return self.write(inner);
                }
                self.count += 1;
                let count = self.count;
                match does {
                    Does::Name(word, name, of) => {
                        // Rounds are not followed (D-172, 8), so nothing is handed on out of one.
                        if *word == Word::Var && self.loops > 0 {
                            of.clear();
                        }
                        self.code += &format!("{} {name} = [{}];\n", word.text(), list(of));
                    }
                    Does::Step(number, word, name, of) => {
                        *number = count;
                        self.code += &format!("{} {name} = s{count}({});\n", word.text(), list(of));
                    }
                    Does::Assign(number, name, of) => {
                        *number = count;
                        self.code += &format!("{name} = s{count}({});\n", list(of));
                    }
                    Does::Ask(number, name, of) => {
                        *number = count;
                        self.code += &format!("{name} ??= s{count}({});\n", list(of));
                    }
                    Does::Closure(number, name, of, all) => {
                        *number = count;
                        self.code += &format!("s{count}({of}, ({name}) => {{\n");
                        let around = std::mem::take(&mut self.around);
                        self.all(all, "});\n");
                        self.around = around;
                    }
                    Does::Block(all) => {
                        self.code += "{\n";
                        self.within(Leaves::Block, |writer| writer.all(all, "}\n"));
                    }
                    Does::If(asks, yes, no) => {
                        let asks = self.asks(asks);
                        self.code += &format!("if ({asks}) {{\n");
                        self.all(yes, "} else {\n");
                        self.all(no, "}\n");
                    }
                    Does::While(asks, all) => {
                        let asks = asks.as_mut().map(|asks| self.asks(asks));
                        let asks = asks.unwrap_or("true".to_owned());
                        self.code += &format!("while ({asks}) {{\n");
                        self.body(all, "}\n");
                    }
                    Does::Do(asks, all) => {
                        let asks = asks.as_mut().map(|asks| self.asks(asks));
                        let asks = asks.unwrap_or("true".to_owned());
                        self.code += "do {\n";
                        self.body(all, &format!("}} while ({asks});\n"));
                    }
                    Does::Switch(number, of, other, all) => {
                        *number = count;
                        self.code += &format!("switch ([{of}, {count}]) {{\n");
                        self.within(Leaves::Switch, |writer| {
                            for (at, all) in all.iter_mut().enumerate() {
                                writer.code += match *other == Some(at) {
                                    true => "default:\n",
                                    false => "case 0:\n",
                                };
                                writer.all(all, "");
                            }
                        });
                        self.code += "}\n";
                    }
                    Does::Labelled(..) => {}
                    Does::Try(all, catch, finally) => {
                        self.code += "try {\n";
                        self.all(all, "}");
                        if let Some((name, all)) = catch {
                            self.code += &format!(" catch ({name}) {{\n");
                            self.all(all, "}");
                        }
                        if let Some(all) = finally {
                            self.code += " finally {\n";
                            self.all(all, "}");
                        }
                        self.code += "\n";
                    }
                    Does::Leave(jump) => {
                        *jump = self.jump(*jump);
                        let to = |label: Option<char>| label.map_or(String::new(), String::from);
                        self.code += &match *jump {
                            Jump::Break(label) => format!("break {};\n", to(label)),
                            Jump::Continue(label) => format!("continue {};\n", to(label)),
                            Jump::Return => "return;\n".to_owned(),
                            Jump::Throw => "throw 0;\n".to_owned(),
                        };
                    }
                    Does::Of(number, word, name, of, all) => {
                        *number = count;
                        let word = word.map_or("", Word::text);
                        self.code += &format!("for ({word} {name} of [{of}, {count}]) {{\n");
                        self.body(all, "}\n");
                    }
                    Does::For(number, word, name, of, asks, all) => {
                        *number = count;
                        let [asks, behind] = asks.each_mut().map(|asks| {
                            let asks = asks.as_mut();
                            asks.map_or(String::new(), |it| self.asks_of(it, count, ""))
                        });
                        let word = word.text();
                        self.code += &format!(
                            "for ({word} {name} = [{of}, {count}]; {asks}; {behind}) {{\n"
                        );
                        self.body(all, "}\n");
                    }
                }
            }
        }

        /// Each input by its letter, each step by its number.
        type Sources = BTreeSet<String>;
        type Scope = BTreeMap<char, Sources>;

        /// What each name has, in each scope around.
        type State = Vec<Scope>;
        type States = BTreeSet<State>;

        /// Runs the code from all states that it can be in at once.
        #[derive(Default)]
        struct Run {
            /// The steps with a closure around.
            closures: Vec<usize>,
            used: BTreeMap<String, Sources>,
            /// The same without what only its closures read.
            itself: BTreeMap<String, Sources>,
            /// Whether every loop around is in its first round. What a step uses is what it uses
            /// there.
            is_first: bool,
            /// There are too many states, or code that can't be reached.
            is_unfit: bool,
            /// What a jump can go to, in the closure or the Function that runs.
            around: Vec<Around>,
            label: Option<char>,
            /// The states in which each `try` around may stop, the innermost one last, and how many
            /// scopes there are around it.
            stops: Vec<(usize, States)>,
            /// How many `finally` are around.
            finals: usize,
        }

        /// The states in which jumps leave something, or start it again.
        struct Around {
            label: Option<char>,
            leaves: Leaves,
            /// How many scopes there are around it.
            depth: usize,
            left: States,
            again: States,
        }

        /// What a loop does before its body or behind it.
        enum Header<'a> {
            /// It can be left there.
            Asks(&'a Asks),
            Runs(&'a Asks),
            /// It can be left there, and asks nothing that has a name.
            Goes,
            Never,
        }

        fn read(state: &State, name: char) -> Sources {
            let bound = state.iter().rev().find_map(|scope| scope.get(&name));
            bound.cloned().unwrap_or_default()
        }

        fn read_all(state: &State, names: &[char]) -> Sources {
            names.iter().flat_map(|name| read(state, *name)).collect()
        }

        /// The names that these declare in their own block, or with `var` in the whole Function.
        fn declared(all: &[Does]) -> Scope {
            let name = |does: &Does| match does {
                Does::Name(word, name, _) | Does::Step(_, word, name, _) => {
                    (*word != Word::Var).then_some((*name, Sources::new()))
                }
                _ => None,
            };
            all.iter().filter_map(name).collect()
        }

        fn declared_by_var(all: &[Does], scope: &mut Scope) {
            for does in all {
                match does {
                    Does::Name(Word::Var, name, _)
                    | Does::Step(_, Word::Var, name, _)
                    | Does::Of(_, Some(Word::Var), name, ..)
                    | Does::For(_, Word::Var, name, ..) => {
                        scope.entry(*name).or_default();
                    }
                    _ => {}
                }
                match does {
                    Does::Labelled(_, does) => declared_by_var(std::slice::from_ref(does), scope),
                    Does::Switch(.., all) => all.iter().for_each(|it| declared_by_var(it, scope)),
                    Does::Block(all)
                    | Does::While(_, all)
                    | Does::Do(_, all)
                    | Does::Of(.., all)
                    | Does::For(.., all) => declared_by_var(all, scope),
                    Does::If(_, yes, no) => {
                        declared_by_var(yes, scope);
                        declared_by_var(no, scope);
                    }
                    Does::Try(all, catch, finally) => {
                        declared_by_var(all, scope);
                        let catch = catch.iter().map(|(_, all)| all);
                        catch
                            .chain(finally)
                            .for_each(|it| declared_by_var(it, scope));
                    }
                    Does::Name(..)
                    | Does::Step(..)
                    | Does::Assign(..)
                    | Does::Ask(..)
                    | Does::Leave(_)
                    | Does::Closure(..) => {}
                }
            }
        }

        fn to(step: usize) -> Sources {
            [step.to_string()].into()
        }

        /// The nearest name of these gets this in each state.
        fn assign(states: &States, name: char, value: &dyn Fn(&State) -> Sources) -> States {
            let assign = |state: &State| {
                let value = value(state);
                let mut state = state.clone();
                let scope = state.iter_mut().rev().find(|it| it.contains_key(&name));
                if let Some(scope) = scope {
                    scope.insert(name, value);
                    if let Some(untouched) = scope.get_mut(&mark(name)) {
                        untouched.clear();
                    }
                }
                state
            };
            states.iter().map(assign).collect()
        }

        /// Beside each name stands which of the `finally` around didn't assign it yet.
        fn mark(name: char) -> char {
            name.to_ascii_uppercase()
        }

        /// The same states at the start of the `finally` with this number.
        fn untouched(states: States, number: usize) -> States {
            let with = |mut state: State| {
                for scope in &mut state {
                    for name in ['a', 'b', 'c', 'd'] {
                        if scope.contains_key(&name) {
                            scope
                                .entry(mark(name))
                                .or_default()
                                .insert(number.to_string());
                        }
                    }
                }
                state
            };
            states.into_iter().map(with).collect()
        }

        /// The states behind a `finally`. What it assigned on any way is as it left it, and the rest
        /// as it was where the `try` or the `catch` came to its end.
        fn after(ends: &States, finally: &States, number: usize) -> States {
            let number = number.to_string();
            let is_assigned = |at: usize, name: char| {
                let mut marks = finally.iter().filter_map(|own| own[at].get(&mark(name)));
                marks.any(|untouched| !untouched.contains(&number))
            };
            let depth = ends.first().map_or(0, Vec::len);
            let places = (0..depth).flat_map(|at| ['a', 'b', 'c', 'd'].map(|name| (at, name)));
            let assigned: Vec<_> = places
                .filter(|(at, name)| is_assigned(*at, *name))
                .collect();
            let behind = |end: &State, own: &State| {
                let mut state = end.clone();
                for (at, name) in &assigned {
                    state[*at].insert(*name, own[*at][name].clone());
                    if let Some(untouched) = state[*at].get_mut(&mark(*name)) {
                        untouched.clear();
                    }
                }
                state
            };
            let all = |own| ends.iter().map(move |end| behind(end, own));
            finally.iter().flat_map(all).collect()
        }

        /// The same states in one more scope.
        fn within(states: &States, scope: &Scope) -> States {
            let with = |state: &State| [&state[..], std::slice::from_ref(scope)].concat();
            states.iter().map(with).collect()
        }

        /// The same states without the scopes that end.
        fn back(states: States, depth: usize) -> States {
            let ended = states.into_iter().map(|mut state| {
                state.truncate(depth);
                state
            });
            ended.collect()
        }

        impl Run {
            /// This step, or none, reads these names in each state.
            fn step(&mut self, step: Option<usize>, names: &[char], states: &States) {
                if !self.is_first {
                    return;
                }
                for mut sources in states.iter().map(|state| read_all(state, names)) {
                    if let Some(step) = step {
                        // What it asks behind its body can have the values of steps in it.
                        sources.retain(|it| it.parse().map_or(true, |it: usize| it < step));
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
                        let used = self.used.entry(closure.to_string()).or_default();
                        used.extend(outer);
                    }
                }
            }

            fn block(&mut self, scope: &Scope, all: &[Does], from: &States) -> States {
                let depth = from.first().map_or(0, Vec::len);
                let states = within(&within(from, scope), &declared(all));
                back(self.all(all, states), depth)
            }

            /// The code may stop in these states.
            fn may_stop(&mut self, states: &States) {
                if let Some((depth, stops)) = self.stops.last_mut() {
                    stops.extend(back(states.clone(), *depth));
                }
            }

            /// Runs a `try`, which may stop between any two things that it does.
            fn run_try(
                &mut self,
                all: &[Does],
                catch: Option<&(char, Vec<Does>)>,
                finally: Option<&Vec<Does>>,
                states: &States,
            ) -> States {
                let depth = states.first().map_or(0, Vec::len);
                self.stops.push((depth, states.clone()));
                let mut ends = self.block(&Scope::new(), all, states);
                if let Some((name, all)) = catch {
                    let from = self.stops.last().unwrap().1.clone();
                    let scope = [(*name, Sources::new())].into();
                    ends.extend(self.block(&scope, all, &from));
                }
                if let Some(all) = finally {
                    let number = self.finals;
                    let from = untouched(self.stops.last().unwrap().1.clone(), number);
                    self.finals += 1;
                    let own = self.block(&Scope::new(), all, &from);
                    self.finals -= 1;
                    ends = after(&ends, &own, number);
                }
                let (_, stops) = self.stops.pop().unwrap();
                self.may_stop(&stops);
                ends
            }

            fn all(&mut self, all: &[Does], mut states: States) -> States {
                self.may_stop(&states);
                for does in all {
                    self.is_unfit |= states.is_empty() || states.len() > 300;
                    if self.is_unfit {
                        return States::new();
                    }
                    states = self.run(does, states);
                    self.may_stop(&states);
                }
                states
            }

            /// Runs this, and gives the states in which jumps leave it and start it again too.
            fn within(
                &mut self,
                leaves: Leaves,
                depth: usize,
                run: impl FnOnce(&mut Self) -> States,
            ) -> (States, Around) {
                let label = self.label.take();
                self.around.push(Around {
                    label,
                    leaves,
                    depth,
                    left: States::new(),
                    again: States::new(),
                });
                let states = run(self);
                (states, self.around.pop().unwrap())
            }

            fn jump(&mut self, jump: Jump, states: States) {
                let is_continue = matches!(jump, Jump::Continue(_));
                let mut around = self.around.iter_mut().rev();
                let to = match jump {
                    Jump::Break(None) => around.find(|it| it.leaves != Leaves::Block),
                    Jump::Continue(None) => around.find(|it| it.leaves == Leaves::Loop),
                    Jump::Break(label) | Jump::Continue(label) => {
                        around.find(|it| it.label == label)
                    }
                    Jump::Return => around.find(|it| it.leaves == Leaves::Closure),
                    Jump::Throw => None,
                };
                if let Some(to) = to {
                    let states = back(states, to.depth);
                    match is_continue {
                        true => to.again.extend(states),
                        false => to.left.extend(states),
                    }
                }
            }

            /// What is assigned in a condition is there as it was read, and behind it as the step's.
            fn asks(&mut self, asks: &Asks, states: &States) -> States {
                let part = |run: &mut Self, (to, of): (Option<char>, char), states: &States| {
                    run.step(Some(asks.step), &[of], states);
                    match to {
                        Some(to) => assign(states, to, &|state| read(state, of)),
                        None => states.clone(),
                    }
                };
                let behind = |name: Option<char>, states: &States| match name {
                    Some(name) => assign(states, name, &|_| to(asks.step)),
                    None => states.clone(),
                };
                let first = part(self, asks.first, states);
                let Some(then) = asks.then else {
                    return behind(asks.first.0, &first);
                };
                part(self, then, &first);
                let first = behind(asks.first.0, states);
                // The second part may not run.
                &first | &behind(then.0, &first)
            }

            /// Runs a loop from these states until no new one comes.
            fn repeat(
                &mut self,
                mut states: States,
                header: &Header<'_>,
                behind: &Header<'_>,
                mut body: impl FnMut(&mut Self, &States) -> States,
            ) -> States {
                let depth = states.first().map_or(0, Vec::len);
                // What gets a value behind the body leads to the loop in there, ahead of that.
                let asks = match behind {
                    Header::Asks(asks) | Header::Runs(asks) => Some(*asks),
                    Header::Goes | Header::Never => None,
                };
                if let Some(asks) = asks {
                    let names = [asks.first.0, asks.then.and_then(|it| it.0)];
                    for name in names.into_iter().flatten() {
                        let value = |state: &State| &read(state, name) | &to(asks.step);
                        states = assign(&states, name, &value);
                    }
                }
                let was_first = self.is_first;
                let label = self.label.take();
                let (mut seen, mut ends, mut next) = (States::new(), States::new(), states);
                while !next.is_empty() && !self.is_unfit {
                    seen.extend(next.iter().cloned());
                    let asked = self.header(header, next, &mut ends);
                    self.label = label;
                    let (after, jumps) = self.within(Leaves::Loop, depth, |run| body(run, &asked));
                    ends.extend(jumps.left);
                    let after = &after | &jumps.again;
                    // Then what stands behind the body can't be reached.
                    self.is_unfit |= after.is_empty() && asks.is_some();
                    next = &self.header(behind, after, &mut ends) - &seen;
                    self.is_first = false;
                }
                self.is_first = was_first;
                ends
            }

            fn header(&mut self, header: &Header<'_>, states: States, ends: &mut States) -> States {
                let asked = match header {
                    Header::Asks(asks) | Header::Runs(asks) => self.asks(asks, &states),
                    Header::Goes | Header::Never => states,
                };
                self.may_stop(&asked);
                if matches!(header, Header::Asks(_) | Header::Goes) {
                    ends.extend(asked.iter().cloned());
                }
                asked
            }

            fn run(&mut self, does: &Does, states: States) -> States {
                let depth = states.first().map_or(0, Vec::len);
                match does {
                    Does::Name(_, name, of) => {
                        self.step(None, of, &states);
                        assign(&states, *name, &|state| read_all(state, of))
                    }
                    Does::Step(step, _, name, of) | Does::Assign(step, name, of) => {
                        self.step(Some(*step), of, &states);
                        assign(&states, *name, &|_| to(*step))
                    }
                    Does::Ask(step, name, of) => {
                        self.step(None, &[*name], &states);
                        self.step(Some(*step), of, &states);
                        &assign(&states, *name, &|_| to(*step)) | &states
                    }
                    Does::Closure(step, name, of, all) => {
                        self.step(Some(*step), &[*of], &states);
                        self.closures.push(*step);
                        let mut scope = Scope::new();
                        declared_by_var(all, &mut scope);
                        scope.insert(*name, to(*step));
                        let around = std::mem::take(&mut self.around);
                        let run = |run: &mut Self| run.block(&scope, all, &states);
                        let (ends, jumps) = self.within(Leaves::Closure, depth, run);
                        self.around = around;
                        self.closures.pop();
                        &(&ends | &jumps.left) | &states
                    }
                    Does::Block(all) => {
                        let run = |run: &mut Self| run.block(&Scope::new(), all, &states);
                        let (ends, jumps) = self.within(Leaves::Block, depth, run);
                        &ends | &jumps.left
                    }
                    Does::Labelled(label, does) => {
                        self.label = Some(*label);
                        self.run(does, states)
                    }
                    Does::Try(all, catch, finally) => {
                        self.run_try(all, catch.as_ref(), finally.as_ref(), &states)
                    }
                    Does::Leave(jump) => {
                        self.jump(*jump, states);
                        States::new()
                    }
                    Does::Switch(step, of, other, all) => {
                        self.step(Some(*step), &[*of], &states);
                        let scopes = all.iter().flat_map(|all| declared(all));
                        let states = within(&states, &scopes.collect());
                        let (falls, jumps) = self.within(Leaves::Switch, depth, |run| {
                            let none = States::new();
                            all.iter()
                                .fold(none, |falls, all| run.all(all, &states | &falls))
                        });
                        let has_default = other.is_some_and(|it| it < all.len());
                        let none = if has_default { States::new() } else { states };
                        &back(&falls | &none, depth) | &jumps.left
                    }
                    Does::If(asks, yes, no) => {
                        let states = self.asks(asks, &states);
                        let none = Scope::new();
                        &self.block(&none, yes, &states) | &self.block(&none, no, &states)
                    }
                    Does::While(asks, all) => {
                        let asks = asks.as_ref().map_or(Header::Never, Header::Asks);
                        self.repeat(states, &asks, &Header::Never, |run, states| {
                            run.block(&Scope::new(), all, states)
                        })
                    }
                    Does::Do(asks, all) => {
                        let asks = asks.as_ref().map_or(Header::Never, Header::Asks);
                        self.repeat(states, &Header::Never, &asks, |run, states| {
                            run.block(&Scope::new(), all, states)
                        })
                    }
                    Does::Of(step, word, name, of, all) => {
                        self.step(Some(*step), &[*of], &states);
                        let body = |run: &mut Self, states: &States| match word {
                            Some(Word::Let | Word::Const) => {
                                run.block(&[(*name, to(*step))].into(), all, states)
                            }
                            _ => {
                                let states = assign(states, *name, &|_| to(*step));
                                run.block(&Scope::new(), all, &states)
                            }
                        };
                        self.repeat(states, &Header::Goes, &Header::Never, body)
                    }
                    Does::For(step, word, name, of, [asks, behind], all) => {
                        let mut scope = Scope::new();
                        if *word != Word::Var {
                            scope.insert(*name, Sources::new());
                        }
                        let states = within(&states, &scope);
                        self.step(Some(*step), &[*of], &states);
                        let states = assign(&states, *name, &|_| to(*step));
                        let asks = asks.as_ref().map_or(Header::Never, Header::Asks);
                        let behind = behind.as_ref().map_or(Header::Never, Header::Runs);
                        let ends = self.repeat(states, &asks, &behind, |run, states| {
                            run.block(&Scope::new(), all, states)
                        });
                        back(ends, depth)
                    }
                }
            }
        }

        /// What each way of an `if` or a `switch` leaves, by its number (D-151, D-179).
        #[derive(Default)]
        struct Leaving {
            /// What a jump can leave in the closure around, and its label.
            around: Vec<(Option<char>, Leaves)>,
            label: Option<char>,
            is_in_closure: bool,
            /// In the bodies of how many `try` with a `catch` it is, in the closure around.
            caught: usize,
            ways: BTreeMap<String, Vec<Option<Left>>>,
        }

        /// The jump that these end with.
        fn end(all: &[Does]) -> Option<Jump> {
            match all.last()? {
                Does::Leave(jump) => Some(*jump),
                Does::Block(all) => end(all),
                Does::Try(all, catch, finally) => {
                    let of_finally = finally.as_ref().and_then(|all| end(all));
                    of_finally.or_else(|| end(all).filter(|_| catch.is_none()))
                }
                _ => None,
            }
        }

        impl Leaving {
            fn goes_to(&self, jump: Jump) -> Left {
                let mut around = self.around.iter().rev();
                match jump {
                    Jump::Throw if self.caught > 0 => Left::Catch,
                    Jump::Throw | Jump::Return if self.is_in_closure => Left::Callback,
                    Jump::Throw | Jump::Return => Left::Call,
                    Jump::Continue(_) => Left::Round,
                    Jump::Break(None) => match around.find(|it| it.1 != Leaves::Block) {
                        Some((_, Leaves::Switch)) => Left::Switch,
                        _ => Left::Loop,
                    },
                    Jump::Break(label) => match around.find(|it| it.0 == label) {
                        Some((_, Leaves::Loop)) => Left::Loop,
                        _ => Left::Block,
                    },
                }
            }

            fn within(&mut self, leaves: Leaves, all: &[Does]) {
                let label = self.label.take();
                self.around.push((label, leaves));
                self.all(all);
                self.around.pop();
            }

            fn all(&mut self, all: &[Does]) {
                for does in all {
                    self.one(does);
                }
            }

            fn one(&mut self, does: &Does) {
                match does {
                    Does::Labelled(label, does) => {
                        self.label = Some(*label);
                        self.one(does);
                    }
                    Does::If(asks, yes, no) => {
                        let ways = [yes, no].map(|all| end(all).map(|it| self.goes_to(it)));
                        self.ways.insert(asks.step.to_string(), ways.into());
                        self.all(yes);
                        self.all(no);
                    }
                    Does::Switch(step, .., all) => {
                        let label = self.label.take();
                        self.around.push((label, Leaves::Switch));
                        let mut ways = vec![];
                        for (at, case) in all.iter().enumerate() {
                            self.all(case);
                            // One with nothing in it is one with the next.
                            if !case.is_empty() || at + 1 == all.len() {
                                let end = end(case).filter(|it| *it != Jump::Break(None));
                                ways.push(end.map(|it| self.goes_to(it)));
                            }
                        }
                        self.ways.insert(step.to_string(), ways);
                        self.around.pop();
                    }
                    Does::Closure(.., all) => {
                        let around = std::mem::take(&mut self.around);
                        let caught = std::mem::take(&mut self.caught);
                        let is_in_one = std::mem::replace(&mut self.is_in_closure, true);
                        self.all(all);
                        (self.around, self.caught) = (around, caught);
                        self.is_in_closure = is_in_one;
                    }
                    Does::Try(all, catch, finally) => {
                        self.caught += usize::from(catch.is_some());
                        self.all(all);
                        self.caught -= usize::from(catch.is_some());
                        catch.iter().for_each(|(_, all)| self.all(all));
                        finally.iter().for_each(|all| self.all(all));
                    }
                    Does::Block(all) => self.within(Leaves::Block, all),
                    Does::While(_, all)
                    | Does::Do(_, all)
                    | Does::Of(.., all)
                    | Does::For(.., all) => self.within(Leaves::Loop, all),
                    Does::Name(..)
                    | Does::Step(..)
                    | Does::Assign(..)
                    | Does::Ask(..)
                    | Does::Leave(_) => {}
                }
            }
        }

        /// The same as the steps have it. Those that ask before a `??=` and a `try` have no number.
        fn leaving(inside: &Inside) -> BTreeMap<String, Vec<Option<Left>>> {
            let decisions = inside.in_order().filter(|step| !step.ways.is_empty());
            let decisions = decisions.map(|step| {
                let ways = step.ways.iter().map(|way| way.leaves);
                (number(step), ways.collect())
            });
            decisions.filter(|(step, _)| !step.is_empty()).collect()
        }

        /// The number that a step has in its name. One that only asks before a `??=` has none.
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

        /// Some bodies are nested so deep that the run needs more than the stack of a test.
        #[test]
        fn each_step_uses_what_it_can_read_in_any_run_and_each_way_says_what_it_leaves() {
            let thread = std::thread::Builder::new().stack_size(64 << 20);
            thread.spawn(check_all).unwrap().join().unwrap();
        }

        fn check_all() {
            // The gate has not the time for many. By hand it is run with more.
            let cases = std::env::var("MADE_UP").map_or(2_000, |cases| cases.parse().unwrap());
            let config = ProptestConfig {
                failure_persistence: None,
                ..ProptestConfig::with_cases(cases)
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
                let mut scope: Scope = [].into();
                declared_by_var(&body, &mut scope);
                scope.extend(['a', 'b'].map(|name| (name, [name.to_string()].into())));
                run.block(&scope, &body, &[vec![]].into());
                let source = format!("function f(a, b) {{\n{}}}", writer.code);
                let opened = open(&source, "f").unwrap();
                let mut ways = Leaving::default();
                ways.all(&body);
                prop_assert_eq!(leaving(&opened), ways.ways, "{}", source);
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
            assert!(fit.get() > cases / 4, "{}", fit.get());
            assert!(closures.get() > 100, "{}", closures.get());
        }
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
    const EXPRESSIONS: [&str; 74] = [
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
        "(await @Promise.all([E, , E]))",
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
    const STATEMENTS: [&str; 30] = [
        "E;",
        "const x = (E, E);",
        "const x = @f(E), y = (1, E);",
        "let x: A<B> = @f<T>(E);",
        "const { a = @f(1), ...b } = (E);",
        "using x = (E);",
        "await using x = (E);",
        "a = E;",
        "a[E] = b = E;",
        "const [x, { y = @f(1) }] = await @Promise.all([E, E]);",
        "[a, b.c] = await @Promise.all([E, E]);",
        "[a, , b] = await @Promise.allSettled([E, , E]);",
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
            let (source, expected) =
                without_marks(&format!("async function f(a, b, c, i, xs) {{\n{body}\n}}"));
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
    fn each_call_behind_type_arguments_in_the_texts_of_the_indexer_is_in_one_step() {
        for (body, expected) in [
            ("@a(@b<c, d>(e), b<c, d>e);", 2),
            (
                "const a = [<T,>(b: T, c?: d): T => @e(b, (f) => f < c, @g<h, i>(j))];",
                2,
            ),
            (
                "@it('a', async () => { @expect(await @b<C>(d)).@toBe(1); });",
                4,
            ),
        ] {
            let (source, places) = without_marks(&format!("async function f() {{ {body} }}"));
            let found = calls(&open(&source, "f").unwrap());
            let found: Vec<_> = found.iter().map(|call| (call.0, call.1)).collect();
            assert_eq!(found, places, "{source}");
            assert_eq!(found.len(), expected, "{source}");
        }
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
            let uses = "g(t);".repeat(steps);
            format!("function f({names}) {{ const t = [{names}]; {uses} {more} }}")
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
        let known = names.replace(',', "=a99999,");
        for (body, lines) in [
            (format!("const [{names}] = x; g(a99999);"), 1),
            (format!("{{ const {{ {names} }} = x; g(a99999); }}"), 1),
            (format!("{{ g(a0); let {known} z; }}"), 0),
            (format!("var [{names}] = x; g(a99999);"), 1),
            (format!("g(({names}) => h(a99999));"), 1),
            (format!("let {names} z; [{names}] = g(x); h(a99999);"), 2),
            (format!("for (const [{names}] of x) {{ g(a99999); }}"), 2),
            (format!("try {{ g(x); }} catch ([{names}]) {{ g(a0); }}"), 1),
        ] {
            let source = format!("function f(x) {{ {body} }}");
            assert_eq!(lines_of_use(&source), Ok(lines), "{body:.20}");
        }
    }

    #[test]
    fn given_values_that_are_passed_on_100000_times_when_opened_then_an_answer_comes_back() {
        // Each of the steps goes through all that is before it.
        let pass = "var a = [a, b]; var b = [a, b];";
        let all = |steps: usize| {
            let steps = "g(a);".repeat(steps);
            format!("function f(a, b) {{ {} {steps} }}", pass.repeat(50_000))
        };
        assert_eq!(lines_of_use(&all(10)), Ok(20));
        assert_eq!(lines_of_use(&all(2_000)), Err(NotOpened::TooMuchUsed));
        let same = format!(
            "function f(a) {{ const t = [{}]; g(t); }}",
            "a,".repeat(500_000)
        );
        assert_eq!(lines_of_use(&same), Ok(1));
    }

    #[test]
    fn given_names_in_100000_closures_or_scopes_when_opened_then_an_answer_comes_back() {
        for (start, inner, end, lines) in [
            ("{ let b = a; ", "g(b);", " }", 1),
            ("{ const a = [a]; ", "g(a);", " }", 0),
            ("{ var a = a; ", "g(a);", " }", 1),
        ] {
            let (starts, ends) = (start.repeat(100_000), end.repeat(100_000));
            let source = format!("function f(a) {{ {starts} {inner} {ends} }}");
            assert_eq!(lines_of_use(&source), Ok(lines), "{start}");
        }
        // Closures that lie beside each other, each with a `var` deep in it.
        let beside = "()=>{{var a=b}a},".repeat(100_000);
        let source = format!("function f(b) {{ const x = [{beside}]; g(x); }}");
        assert_eq!(lines_of_use(&source), Ok(1));
        let of_patterns = |start: &str, end: &str| {
            let (start, end) = (start.repeat(50_000), end.repeat(50_000));
            lines_of_use(&format!("function f(b) {{ var {start}a{end} = b; g(a); }}"))
        };
        assert_eq!(of_patterns("[", "]"), Ok(1));
        assert_eq!(of_patterns("{ a: ", " }"), Ok(1));
    }

    #[test]
    fn given_100000_parts_that_may_not_run_when_opened_then_an_answer_comes_back() {
        let nested = |start: &str, inner: &str, end: &str, times: usize| {
            let (start, end) = (start.repeat(times), end.repeat(times));
            format!("function f(x) {{ const y = {start}{inner}{end}; g(x); }}")
        };
        for (start, inner, end, lines) in [
            ("(1 && ", "(x = 1)", ")", 2),
            ("(x = ", "1", ")", 1),
            ("", "a", " && (x = 1)", 2),
            ("", "a", " && (x ??= 1)", 3),
        ] {
            let source = nested(start, inner, end, 100_000);
            assert_eq!(lines_of_use(&source), Ok(lines), "{start}{end}");
        }
        // Handing 1,000 names on 100,000 times is given up.
        let names = names(1_000);
        let of = |times: usize| {
            let inner = format!("([{names}] = x)");
            let given = nested("(1 && ", &inner, ")", times);
            given.replacen("{ ", &format!("{{ let {names} z; "), 1)
        };
        assert_eq!(lines_of_use(&of(10)), Ok(2));
        assert_eq!(lines_of_use(&of(100_000)), Err(NotOpened::TooMuchUsed));
    }

    #[test]
    fn given_50000_cases_that_run_on_with_a_name_more_each_when_opened_then_it_says_so() {
        let of = |cases: usize| {
            let cases: String = (0..cases)
                .map(|at| format!("case 0: var a{at} = x;"))
                .collect();
            format!("function f(x) {{ switch (x) {{ {cases} }} g(a0); }}")
        };
        assert_eq!(lines_of_use(&of(1_000)), Ok(2));
        assert_eq!(lines_of_use(&of(50_000)), Err(NotOpened::TooMuchUsed));
        // With the same name in each they only follow each other.
        let same = "case 0: var a = [a, x];".repeat(50_000);
        let source = format!("function f(x) {{ switch (x) {{ {same} }} g(a); }}");
        assert_eq!(lines_of_use(&source), Ok(2));
    }

    #[test]
    fn given_50000_jumps_out_of_loops_with_many_names_when_opened_then_an_answer_comes_back() {
        let names = names(1_000);
        let of = |names: &str, jump: &str, loops: usize| {
            format!(
                "function f(x) {{ let {names} z; o: for (; x; [{names}] = x) {{ {} [{names}] = x; \
                 switch (x) {{ {} }} {} }} g(z); }}",
                "for (; x; ) {".repeat(loops),
                format!("case 0: {jump};").repeat(50_000),
                "}".repeat(loops),
            )
        };
        for jump in [
            "break",
            "continue",
            "break o",
            "continue o",
            "return",
            "throw 0",
        ] {
            for loops in [0, 29] {
                let few = lines_of_use(&of("z,", jump, loops));
                assert!(few.is_ok(), "{few:?} {jump} {loops}");
            }
        }
        for jump in ["continue", "break o", "continue o"] {
            let many = lines_of_use(&of(&names, jump, 29));
            assert_eq!(many, Err(NotOpened::TooMuchUsed), "{jump}");
        }
    }
    /// What a way leaves is found without a search through all that is around it.
    #[test]
    fn given_ways_that_leave_from_20000_deep_when_opened_then_each_says_what() {
        use Leaves::*;
        let ways = 1_900;
        for (start, way, end, leaves) in [
            ("try { ", "if (w) throw a;", "} catch { } ", Some(Catch)),
            ("try { ", "if (w) throw a;", "} finally { } ", Some(Call)),
            ("try { } finally { ", "if (w) throw a;", "} ", Some(Call)),
            ("a: { ", "if (w) break a;", "} ", Some(Block)),
            ("a: { ", "if (w) break;", "} ", None),
            ("() => { ", "if (w) throw a;", "} ", Some(Callback)),
        ] {
            // A closure is a step, and so is a `catch`.
            let depth = match leaves {
                Some(Callback) => 20,
                Some(Catch) => 90,
                _ => 20_000,
            };
            let [open, close] = [start, end].map(|it| it.repeat(depth));
            let opened = inside(&format!("{open} {} {close}", way.repeat(ways)));
            let decisions = opened.in_order().filter(|step| step.name.as_str() == "w");
            let all: Vec<_> = decisions.map(|step| step.ways[0].leaves).collect();
            assert_eq!(all, vec![leaves; ways], "{start} {way}");
        }
        for (start, end) in [
            ("{ ", "} "),
            ("try { ", "} finally { } "),
            ("try { } finally { ", "} "),
            ("try { return; } finally { ", "} "),
        ] {
            let [open, close] = [start, end].map(|it| it.repeat(30_000));
            let body = format!("for (;;) {{ if (w) {{ {open} break; {close} }} }}");
            check_w(&body, Some(Loop));
        }
    }

    #[test]
    fn given_100000_try_and_names_in_many_when_opened_then_an_answer_comes_back() {
        let of = |names: &str, before: &str, within: &str, behind: &str, times: usize| {
            format!(
                "function f(x) {{ let {names} z; {}{within}{} g(z); }}",
                before.repeat(times),
                behind.repeat(times),
            )
        };
        for (before, within, behind) in [
            ("try {", "z = [x];", "} finally {}"),
            ("try {} finally {", "z = [x];", "}"),
            ("try { var y = x;", "", "} finally { y }"),
            ("try {} finally { var y = x;", "", "}"),
            ("try {} finally { let y = x;", "", "}"),
            ("try { let y = x;", "", "} finally {}"),
            ("", "", "try { var y = x; } finally { var y = y; }"),
        ] {
            let few = lines_of_use(&of("", before, within, behind, 40_000));
            assert!(few.is_ok(), "{few:?} {before} {behind}");
        }
        let deep = lines_of_use(&of("", "try{", "z = [x];", "}finally{}", 100_000));
        assert_eq!(deep, Ok(2));
        let names = names(1_000);
        let assigned = format!("[{names}] = x;");
        for (before, behind) in [
            ("try {", "} finally {}"),
            ("try {} finally {", "}"),
            ("try { try {} finally {", "} } finally {}"),
        ] {
            let many = lines_of_use(&of(&names, before, &assigned, behind, 20_000));
            assert_eq!(many, Err(NotOpened::TooMuchUsed), "{before}");
        }
        // Nothing goes on behind these, so only what a `try` noted is handed on.
        let left = format!("{assigned} return;");
        let many = lines_of_use(&of(&names, "try {", &left, "} finally {}", 5_000));
        assert_eq!(many, Err(NotOpened::TooMuchUsed));
        // What the innermost one binds itself isn't.
        let own = format!("{{ let {names} y; }}");
        let few = lines_of_use(&of("", "try {} finally {", &own, "}", 40_000));
        assert!(few.is_ok(), "{few:?}");
    }

    #[test]
    fn given_100000_labels_when_opened_then_an_answer_comes_back() {
        let labels: String = (0..100_000).map(|at| format!("a{at}:")).collect();
        for (body, lines) in [
            (
                format!("{labels} for (;;) {{ if (x) break a0; continue a9; }}"),
                2,
            ),
            (format!("{labels} {{ x = h(x); break a99999; }}"), 2),
            (
                format!(
                    "{} x = h(x); {}",
                    "a: {".repeat(100_000),
                    "break a; }".repeat(100_000)
                ),
                2,
            ),
        ] {
            let source = format!("function f(x) {{ {body} g(x); }}");
            assert_eq!(lines_of_use(&source), Ok(lines), "{body:.10}");
        }
    }

    /// Whether a value was given in a condition that a step is read for is asked for each value and
    /// each condition around it, and conditions lie in each other as deep as there are steps.
    #[test]
    fn given_600_steps_in_100_conditions_that_use_600_values_of_one_when_opened_then_it_says_so() {
        let names = names(600);
        let given = names.replace(',', " = x,");
        let of = |conditions: usize| {
            format!(
                "function f(x) {{ let {names} z; if ([{given}].length) {{ }} const o = [{names}]; \
                 if ({}[{}]{}) {{ }} }}",
                "(".repeat(conditions),
                "xs.some(o),".repeat(600),
                " ? 1 : 2)".repeat(conditions)
            )
        };
        assert!(lines_of_use(&of(10)).is_ok());
        assert_eq!(lines_of_use(&of(100)), Err(NotOpened::TooMuchUsed));
    }

    #[test]
    fn given_100000_answers_of_one_promise_all_when_opened_then_an_answer_comes_back() {
        let names = names(100_000);
        let calls = "h(x),".repeat(100_000);
        let gaps = ",".repeat(100_000);
        for (body, lines) in [
            (
                format!("const [{names}] = await Promise.all([{calls}]); g(a99999);"),
                100_001,
            ),
            (
                format!("const [{names}] = await Promise.all([{gaps}]); g(x);"),
                1,
            ),
            (
                format!("const [{gaps} y] = await Promise.all([{gaps} x]); g(y);"),
                1,
            ),
            (
                format!("let y; [{gaps} y] = await Promise.all([{gaps} x]); g(y);"),
                2,
            ),
        ] {
            let source = format!("async function f(x) {{ {body} }}");
            let expected = match lines > 100_000 {
                // So many steps aren't taken apart.
                true => Err(NotOpened::TooManySteps),
                false => Ok(lines),
            };
            assert_eq!(lines_of_use(&source), expected, "{body:.20}");
        }
    }

    #[test]
    fn given_a_promise_all_in_10000_brackets_or_lists_when_opened_then_an_answer_comes_back() {
        let deep = |open: &str, close: &str| {
            let [open, close] = [open, close].map(|it| it.repeat(10_000));
            let list = format!("{open}[h(x)]{close}");
            let call = format!("{open}await Promise.all([h(x)]){close}");
            [
                format!("const [y] = await Promise.all({list}); g(y);"),
                format!("const [y] = {call}; g(y);"),
            ]
        };
        for body in deep("(", ")").into_iter().chain(deep("(", " as T)")) {
            let source = format!("async function f(x) {{ {body} }}");
            assert_eq!(lines_of_use(&source), Ok(2), "{body:.60}");
        }
        // Each in the list of the one around it, as an entry of its own.
        let (open, close) = ("const [y] = await Promise.all([async () => { ", " }]);");
        let source = format!(
            "async function f(x) {{ const [y] = await {} h(x) {}; g(y); }}",
            "Promise.all([".repeat(10_000),
            "])".repeat(10_000)
        );
        assert_eq!(lines_of_use(&source), Ok(2));
        for (times, answer) in [(10, Ok(11)), (10_000, Err(NotOpened::TooDeep))] {
            let [open, close] = [open, close].map(|it| it.repeat(times));
            let source = format!("async function f(x) {{ {open} h(x); {close} }}");
            assert_eq!(lines_of_use(&source), answer);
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
