//! Functions in TypeScript Files.
//!
//! What the Indexer finds is written as its names, or as one line for each Function: its name, then
//! the lines of its doc comment, its signature and its body. A part it doesn't have is not there.
//! Lines count from 1. Functions come in the order of their first lines, then by name.
#![cfg(test)]

use core_rules::model::{Content, Indexer, LineRange, ParsedFile, ParsedFunction, RepoPath};
use index::functions::typescript::TypeScriptIndexer;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn parse_at(at: &str, source: impl AsRef<[u8]>) -> ParsedFile {
    TypeScriptIndexer.parse(&path(at), source.as_ref())
}

/// The names of the Functions of a File, which has no error in it. None is a test.
fn names_at(at: &str, source: &str) -> Vec<String> {
    let file = parse_at(at, source);
    assert_eq!(file.parse_errors().get(), 0, "{source}");
    let functions = file.functions().iter();
    functions
        .inspect(|function| assert!(!function.is_test, "{source}"))
        .map(|function| function.name.to_string())
        .collect()
}

fn names(source: &str) -> Vec<String> {
    names_at("src/index.ts", source)
}

fn written(function: &ParsedFunction) -> String {
    let part = |name: &str, lines: Option<LineRange>| match lines {
        Some(lines) => format!(" {name} {}-{}", lines.first().get(), lines.last().get()),
        None => String::new(),
    };
    let lines = function.lines;
    let (doc, body) = (part("doc", lines.doc()), part("body", lines.body()));
    let signature = part("sig", lines.signature());
    format!("{}{doc}{signature}{body}", function.name)
}

/// The Functions of a File with their lines. It has no error in it.
fn found(source: &str) -> Vec<String> {
    let file = parse_at("src/index.ts", source);
    assert_eq!(file.parse_errors().get(), 0, "{source}");
    file.functions().iter().map(written).collect()
}

/// Each source, and the names in it with a space between.
fn check(cases: &[(&str, &str)]) {
    for (source, expected) in cases {
        assert_eq!(names(source).join(" "), *expected, "{source}");
    }
}

mod naming {
    use super::*;

    #[test]
    fn the_five_sorts_of_function_are_named_by_what_they_stand_in() {
        let source = "
            export function f() {}
            async function g() {}
            const h = () => 1;
            class Class { method() {} }
            const outer = { method() {} };
        ";
        let expected = ["f", "g", "h", "Class.method", "outer.method"];
        assert_eq!(names(source), expected);
    }

    #[test]
    fn a_function_is_found_in_each_of_its_forms() {
        check(&[
            ("function* f() {}", "f"),
            ("export async function* f() {}", "f"),
            ("declare function f(): void;", "f"),
            ("export declare function f(): void;", "f"),
            ("const f = async () => {};", "f"),
            ("export const f = <T,>(x: T) => x;", "f"),
            ("let f = function () {};", "f"),
            ("var f = async function* () {};", "f"),
            ("const f = () => 1, a = 2, g = () => 3;", "f g"),
        ]);
    }

    #[test]
    fn a_method_is_found_in_each_of_its_forms() {
        let class = "
            export abstract class A {
                constructor(private x: B) {}
                static async s() {}
                *g() {}
                get x() { return 1; }
                #p() {}
                private field = () => 1;
                static other = function () {};
                abstract q(): void;
                [Symbol . iterator /* why */]() {}
                \"in quotes\"() {}
                'single'() {}
                1() {}
                no = 1;
                static { a(); }
            }
        ";
        let expected = [
            "A.constructor",
            "A.s",
            "A.g",
            "A.x",
            "A.#p",
            "A.field",
            "A.other",
            "A.q",
            "A.[Symbol.iterator]",
            "A.in quotes",
            "A.single",
            "A.1",
        ];
        assert_eq!(names(class), expected);
    }

    #[test]
    fn a_property_of_an_object_names_the_function_that_is_its_value() {
        let source = "
            const o = {
                a: () => 1,
                \"b-c\": function () {},
                [d]: async () => {},
                e: { f() {}, g: { h: () => 1 } },
                i: [{ j() {} }],
                k: 1,
                l,
            };
        ";
        let expected = ["o.a", "o.b-c", "o.[d]", "o.e.f", "o.e.g.h", "o.i.j"];
        assert_eq!(names(source), expected);
    }

    #[test]
    fn export_default_gives_a_name_to_what_has_none_and_one_that_is_declared_keeps_its_own() {
        check(&[
            ("export default function handler() {}", "handler"),
            ("export default class A { m() {} }", "A.m"),
            ("export default function () {}", "default"),
            ("export default async function () {}", "default"),
            ("export default () => {};", "default"),
            ("export default { fetch() {} };", "default.fetch"),
            ("export default class { fetch() {} }", "default.fetch"),
            ("export default (function h() {});", "default"),
            (
                "export default { fetch() {} } satisfies B<C>;",
                "default.fetch",
            ),
            ("export default create({ get() {} });", "default.get"),
            ("export default a;", ""),
            ("export { f as default }; export * from 'a';", ""),
            ("export = { f() {} };", "f"),
            ("export = function () {};", ""),
            ("export = function g() {};", "g"),
        ]);
    }

    #[test]
    fn what_is_bound_goes_by_the_name_it_is_bound_to() {
        check(&[
            ("const f = function g() {};", "f"),
            ("const f = function g() { function h() {} };", "f f.h"),
            ("const A = class B { m() {} };", "A.m"),
            ("const A = class { m() {} };", "A.m"),
            ("class A { b = class C { m() {} } }", "A.b.m"),
            ("const o = { f: function g() {} };", "o.f"),
        ]);
    }

    #[test]
    fn what_stands_around_a_value_does_not_matter() {
        for value in [
            "(() => 1)",
            "((() => 1))",
            "(/* why */ () => 1)",
            "(() => 1) as A",
            "(() => 1) satisfies A",
            "(() => 1)!",
            "<A>(() => 1)",
            "< /* why */ A>(() => 1)",
            "((function g() {}) as B as C)!",
        ] {
            assert_eq!(names(&format!("const f = {value};")), ["f"], "{value}");
        }
        let source = "const A = (class B { m() {} }) as C;";
        assert_eq!(names(source), ["A.m"]);
    }

    #[test]
    fn a_function_with_its_own_name_counts_wherever_it_stands() {
        check(&[
            ("function o() { return function inner() {}; }", "o o.inner"),
            ("a.b = function g() {};", "g"),
            ("const C = memo(function D() {});", "C.D"),
            ("run(async function* D() {}, function E() {});", "D E"),
            ("(function main() {})();", "main"),
            ("const a = [function b() {}];", "a.b"),
            ("run(class E { m() {} });", "E.m"),
        ]);
    }

    #[test]
    fn a_function_without_a_name_is_none_and_what_is_in_it_goes_to_what_is_around() {
        check(&[
            ("a.map((b) => b);", ""),
            ("a.b = () => {};", ""),
            ("const a = b.map((c) => c);", ""),
            ("const a = b ? () => 1 : () => 2;", ""),
            ("run(() => { function f() {} });", "f"),
            ("run(() => { const f = () => 1; });", "f"),
            ("const a = run(() => { const f = () => 1; });", "a.f"),
            ("run(class { m() {} });", "m"),
            ("run({ m() {} });", "m"),
        ]);
    }

    #[test]
    fn a_const_gives_its_name_through_a_call_and_one_with_two_names_gives_none() {
        check(&[
            ("const app = create({ get() {} });", "app.get"),
            ("const { a, b } = { c() {} };", "c"),
            ("const [a] = [() => 1];", ""),
        ]);
    }

    #[test]
    fn a_namespace_a_module_and_an_interface_give_their_names() {
        check(&[
            ("namespace A { function f() {} }", "A.f"),
            ("export namespace A . B { export function f() {} }", "A.B.f"),
            (
                "namespace A { namespace B { class C { m() {} } } }",
                "A.B.C.m",
            ),
            ("declare module \"x\" { export function f(): void; }", "x.f"),
            ("declare global { function f(): void; }", "f"),
            (
                "interface I { m(): void; get x(): string; p: () => void; }",
                "I.m I.x",
            ),
        ]);
    }

    #[test]
    fn a_type_is_no_function() {
        check(&[
            ("type A = () => void;", ""),
            ("type A = { m(): void };", ""),
            ("class A { p: { m(): void } }", ""),
            ("interface I { p: { m(): void }; (): void; new (): I; }", ""),
            ("function f(a: { m(): void }) {}", "f"),
        ]);
    }

    #[test]
    fn a_function_inside_another_is_named_after_it() {
        let source = "
            function outer() {
                function inner() { const innermost = () => 1; }
                class A { m() { const o = { n() {} }; } }
                run(() => { function in_callback() {} });
            }
            class B { m() { function inner() {} } p = () => { function inner() {} }; }
            function next() {}
        ";
        let expected = [
            "outer",
            "outer.inner",
            "outer.inner.innermost",
            "outer.A.m",
            "outer.A.m.o.n",
            "outer.in_callback",
            "B.m",
            "B.m.inner",
            "B.p",
            "B.p.inner",
            "next",
        ];
        assert_eq!(names(source), expected);
    }

    #[test]
    fn a_method_of_a_class_that_is_only_declared_counts_like_one_of_an_interface() {
        check(&[
            ("class A { m(a: B): void; m(a: any) {} }", "A.m A.m#2"),
            ("declare class A { m(): void; }", "A.m"),
            ("abstract class A { abstract get x(): B; }", "A.x"),
        ]);
    }

    #[test]
    fn a_name_that_is_empty_keeps_its_quotes() {
        check(&[
            ("run({ \"\"() {} });", "\"\""),
            ("const o = { '': () => 1 };", "o.''"),
        ]);
    }

    #[test]
    fn a_name_in_another_script_is_kept_as_written() {
        assert_eq!(names("const größe = { $名_: () => 1 };"), ["größe.$名_"]);
    }
}

mod ranges {
    use super::*;

    /// Each source, and the one Function in it.
    fn check_one(cases: &[(&str, &str)]) {
        for (source, expected) in cases {
            assert_eq!(found(source), [*expected], "{source}");
        }
    }

    #[test]
    fn a_function_has_its_doc_its_signature_to_the_brace_and_the_rest_as_its_body() {
        let source = "\
import a from 'a';

/**
 * One.
 */
export async function f(
    a: string,
): Promise<void> {
    a();
}

function g()
{
    b();
    c(); }
class A {
    /** Two. */
    private static async m(): void {
        d();
    }
}
const o = {
    /** Three. */
    m() {
    },
    /** Four. */
    get p() {
    },
};
";
        let expected = [
            "f doc 3-5 sig 6-8 body 9-10",
            "g sig 12-13 body 14-15",
            "A.m doc 17-17 sig 18-18 body 19-20",
            "o.m doc 23-23 sig 24-24 body 25-25",
            "o.p doc 26-26 sig 27-27 body 28-28",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn a_function_that_is_bound_starts_with_its_statement_and_ends_with_its_value() {
        let source = "\
/** One. */
export const
f = () => {
    a();
}
;
/** Two. */
export default (
    () => {
        a();
    }
) satisfies A<
    B
>;
class A {
    /** Three. */
    private p =
        async () => {
            a();
        };
}
const o = {
    /** Four. */
    q:
        function () {
            a();
        },
};
";
        let expected = [
            "f doc 1-1 sig 2-3 body 4-5",
            "default doc 7-7 sig 8-9 body 10-14",
            "A.p doc 16-16 sig 17-18 body 19-20",
            "o.q doc 23-23 sig 24-25 body 26-27",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn without_a_brace_the_signature_runs_to_the_arrow() {
        check_one(&[
            ("const f = (a) =>\n    a;", "f sig 1-1 body 2-2"),
            ("const f = (a) => b(\n    a,\n);", "f sig 1-1 body 2-3"),
            ("const f = (a) => ({\n    a,\n});", "f sig 1-1 body 2-3"),
            ("const f = (\n    a,\n) =>\n    a;", "f sig 1-3 body 4-4"),
            (
                "const f = (a)\n    // why\n    : B => a(\n);",
                "f sig 1-3 body 4-4",
            ),
            ("const f = (a) =>\n{\n    a();\n};", "f sig 1-2 body 3-4"),
            ("const f = (a) => // why =>\n    a;", "f sig 1-1 body 2-2"),
        ]);
    }

    #[test]
    fn a_brace_or_an_arrow_on_the_last_line_leaves_no_body() {
        check_one(&[
            ("function f(\n    a: B,\n) {}", "f sig 1-3"),
            ("const f = (\n    a: B,\n) => a.b;", "f sig 1-3"),
            ("function f(\n    a: B,\n) {\n}", "f sig 1-3 body 4-4"),
        ]);
    }

    #[test]
    fn a_function_on_one_line_is_all_body_with_the_decorators_above_it() {
        let source = "\
function bare() { a(); }
/** Doc. */
export const doc = () => a();
class A {
    @b
    @c()
    m() { a(); }
    @b
    p = () => a();
    /** Doc. */
    @b
    n() { a(); }
    @b
    /** Doc. */
    o() { a(); }
    @b
    /** Doc. */
    q = () => a();
    @b r() { a(); }
}
";
        let expected = [
            "bare body 1-1",
            "doc doc 2-2 body 3-3",
            "A.m body 5-7",
            "A.p body 8-9",
            "A.n doc 10-10 body 11-12",
            "A.o doc 14-14 body 15-15",
            "A.q doc 17-17 body 18-18",
            "A.r body 19-19",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn a_function_without_a_body_is_all_signature() {
        let source = "\
/** One. */
export declare function f(): void;
declare function g(
    a: B,
): void;
/** Two. */
export function h(a: B): void;
/** Three. */
export function h(a: any) {
}
abstract class A {
    /** Four. */
    abstract m(): void;
    abstract n(
        a: B,
    ): void;
}
interface I {
    /** Five. */
    m(): void;
}
";
        let expected = [
            "f doc 1-1 sig 2-2",
            "g sig 3-5",
            "h doc 6-6 sig 7-7",
            "h#2 doc 8-8 sig 9-9 body 10-10",
            "A.m doc 12-12 sig 13-13",
            "A.n sig 14-16",
            "I.m doc 19-19 sig 20-20",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn decorators_are_in_the_signature_and_the_doc_can_be_above_or_below_them() {
        for thing in ["m()", "p = () =>", "static p = () =>"] {
            let name = if thing.starts_with('m') { "A.m" } else { "A.p" };
            for (above, expected) in [
                ("/** a */\n@b\n@c({\n})\n", "doc 2-2 sig 3-6 body 7-7"),
                ("@b\n/** a */\n", "doc 3-3 sig 4-4 body 5-5"),
                ("@b\n/** a */\n@c\n", "doc 3-3 sig 4-5 body 6-6"),
                ("@b // why\n/* and */\n@c\n", "sig 2-5 body 6-6"),
                ("/** a */\n@b // why\n\n", "doc 2-2 sig 3-5 body 6-6"),
            ] {
                let source = format!("class A {{\n{above}{thing} {{\n}}\n}}");
                assert_eq!(found(&source), [format!("{name} {expected}")], "{source}");
            }
        }
    }

    #[test]
    fn only_a_block_with_two_stars_is_a_doc_and_the_nearest_one_counts() {
        for comment in ["// a", "/// a", "/* a */", "/**/"] {
            let source = format!("{comment}\nfunction f() {{\n}}");
            assert_eq!(found(&source), ["f sig 2-2 body 3-3"], "{comment}");
        }
        check_one(&[
            (
                "/** a */\n/** b */\nfunction f() {\n}",
                "f doc 2-2 sig 3-3 body 4-4",
            ),
            (
                "// a\n/** b */\nfunction f() {\n}",
                "f doc 2-2 sig 3-3 body 4-4",
            ),
            ("/*** a */\nfunction f() {\n}", "f doc 1-1 sig 2-2 body 3-3"),
            ("/** a */\nvar f = () => {\n}", "f doc 1-1 sig 2-2 body 3-3"),
            ("/***/\nfunction f() {\n}", "f doc 1-1 sig 2-2 body 3-3"),
        ]);
    }

    #[test]
    fn a_doc_that_is_not_directly_above_stays_with_the_file() {
        for between in ["\n", "// why\n", "/* why */\n"] {
            let source = format!("/** a */\n{between}function f() {{\n}}");
            assert_eq!(found(&source), ["f sig 3-3 body 4-4"], "{source}");
        }
        let source = "/** apart */\n\n/** a */\nfunction f() {\n}";
        assert_eq!(found(source), ["f doc 3-3 sig 4-4 body 5-5"]);
        let source = "class A {\n/** a */\n\n@b\nm() {\n}\n}";
        assert_eq!(found(source), ["A.m sig 4-5 body 6-6"]);
    }

    #[test]
    fn a_doc_on_a_line_of_its_function_loses_that_line() {
        check_one(&[
            ("/** a */ export function f() {\n}", "f sig 1-1 body 2-2"),
            (
                "/** a\n * b */ export function f() {\n}",
                "f doc 1-1 sig 2-2 body 3-3",
            ),
            ("export /** a */ function f() {\n}", "f sig 1-1 body 2-2"),
        ]);
    }

    #[test]
    fn a_doc_behind_something_else_on_its_line_belongs_to_that() {
        for source in [
            "const o = { a: 1, /** a */\nm() {\n} };",
            "class A { a = 1; /** a */\nm() {\n} }",
            "class A { a() { b(); } /** a\n */ m() {\n} }",
            "class A { a = {\n}; /** a */\nm() {\n} }",
        ] {
            let last = found(source).pop().unwrap();
            assert!(!last.contains("doc"), "{source}: {last}");
        }
        let source = "a(); /** a */\nfunction f() {\n}";
        assert_eq!(found(source), ["f sig 2-2 body 3-3"]);
        let source = "const o = { /** a */\nm() {\n} };";
        assert_eq!(found(source), ["o.m doc 1-1 sig 2-2 body 3-3"]);
        let source = "class A {\n@b /** a */\nm() {\n} }";
        assert_eq!(found(source), ["A.m sig 2-3 body 4-4"]);
    }

    #[test]
    fn each_of_several_consts_in_one_statement_has_its_own_lines() {
        let source = "\
/** One. */
export const a = () => {
}, /** Two. */ b = () => {
},
/** Three. */
c = () => {
};
/** Four. */
const d = 1, e = () => {
};
";
        let expected = [
            "a doc 1-1 sig 2-2 body 3-3",
            "b sig 3-3 body 4-4",
            "c doc 5-5 sig 6-6 body 7-7",
            "e sig 9-9 body 10-10",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn a_function_that_is_bound_to_nothing_starts_at_its_own_word() {
        let source = "\
/** Of the call. */
run(
    function a() {
    },
    /** Its own. */
    async function b() {
    },
);
/** Of the statement. */
x.y =
    function c() {
    };
function d() {
    /** Of the return. */
    return function e() {
    };
}
/** Of the export. */
export =
    function g() {
    };
/** Of the other. */
export =
    function* h() {
    };
";
        let expected = [
            "a sig 3-3 body 4-4",
            "b doc 5-5 sig 6-6 body 7-7",
            "c sig 11-11 body 12-12",
            "d sig 13-13 body 14-17",
            "d.e sig 15-15 body 16-16",
            "g sig 20-20 body 21-21",
            "h sig 24-24 body 25-25",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn what_stands_above_one_thing_does_not_reach_the_next() {
        let source = "\
/** Of a type. */
type A = B;
function f() {
}
/** Of a class. */
@a
export class C {
    m() {
    }
    /** Of a field. */
    @b
    n = 1;
    o() {
    }
}
/** Of a const. */
const p = {
    q() {
    },
    /** Of a value. */
    r: 1,
    s: () => {
    },
};
/** Of a call. */
t(() => {
    function u() {
    }
});
/** Of a namespace. */
namespace N {
    function v() {
    }
}
";
        let expected = [
            "f sig 3-3 body 4-4",
            "C.m sig 8-8 body 9-9",
            "C.o sig 13-13 body 14-14",
            "p.q sig 18-18 body 19-19",
            "p.s sig 22-22 body 23-23",
            "u sig 27-27 body 28-28",
            "N.v sig 32-32 body 33-33",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn a_function_inside_another_has_its_own_lines_and_two_can_share_one() {
        let source = "\
/** Outer. */
const outer = () => {
    /** Inner. */
    const inner = () => {
        a();
    };
    b();
};
";
        let expected = [
            "outer doc 1-1 sig 2-2 body 3-8",
            "outer.inner doc 3-3 sig 4-4 body 5-6",
        ];
        assert_eq!(found(source), expected);
        let source = "function f() {\n} function g() {\n}";
        assert_eq!(found(source), ["f sig 1-1 body 2-2", "g sig 2-2 body 3-3"]);
    }

    #[test]
    fn windows_line_ends_a_byte_order_mark_and_an_unended_last_line_change_nothing() {
        let expected = ["f doc 1-3 sig 4-4 body 5-6"];
        let source = "/**\n * a\n */\nexport const f = () => {\n    a();\n};";
        assert_eq!(found(source), expected);
        assert_eq!(found(&source.replace('\n', "\r\n")), expected);
        assert_eq!(found(&format!("\u{feff}{source}")), expected);
    }
}

mod duplicates {
    use super::*;

    #[test]
    fn functions_of_one_name_are_numbered_in_the_order_of_the_source() {
        let source = "
            function f(a: string): void;
            function f(a: number): void;
            function f(a: any) { function inner() {} }
            class A {
                get x() { return 1; }
                set x(y) {}
            }
            namespace N { function g() {} }
            namespace N { function g() { function inner() {} } }
        ";
        let expected = [
            "f",
            "f#2",
            "f#3",
            "f.inner",
            "A.x",
            "A.x#2",
            "N.g",
            "N.g#2",
            "N.g.inner",
        ];
        assert_eq!(names(source), expected);
    }

    #[test]
    fn a_number_that_a_name_has_already_is_passed_over() {
        check(&[
            (
                "const o = {\n'f#2'() {},\nf() {},\nf() {},\nf() {} };",
                "o.f#2 o.f o.f#3 o.f#4",
            ),
            (
                "const o = {\nf() {},\nf() {},\n'f#2'() {} };",
                "o.f o.f#2 o.f#2#2",
            ),
        ]);
    }
}

mod tags {
    use super::*;

    #[test]
    fn typescript_has_a_tag_and_tsx_one_of_its_own() {
        for (at, name) in [
            ("a.ts", "typescript"),
            ("src/a.test.ts", "typescript"),
            ("a.d.ts", "typescript"),
            ("a.mts", "typescript"),
            ("a.cts", "typescript"),
            ("a.tsx", "tsx"),
        ] {
            let tag = TypeScriptIndexer.tag(&path(at)).unwrap();
            assert_eq!((tag.name(), tag.version()), (name, 1), "{at}");
        }
        for at in [
            "a.rs", "a.js", "a.jsx", "a.TS", "a.ts.txt", "ts", "ats", "a.ts/b",
        ] {
            assert_eq!(TypeScriptIndexer.tag(&path(at)), None, "{at}");
        }
    }

    #[test]
    fn markup_is_read_in_tsx_and_a_type_before_a_value_in_the_others() {
        let markup = "
            export const A = () => (
                <B c={() => { const inner = () => 1; }} d={{ m() {} }}>{list.map((e) => <C />)}</B>
            );
        ";
        assert_eq!(names_at("a.tsx", markup), ["A", "A.inner", "A.m"]);
        assert!(parse_at("a.ts", markup).parse_errors().get() > 0);

        let assertion = "const f = <A>(() => 1);";
        for at in ["a.ts", "a.mts", "a.cts"] {
            assert_eq!(names_at(at, assertion), ["f"], "{at}");
        }
        assert!(parse_at("a.tsx", assertion).parse_errors().get() > 0);
    }

    #[test]
    fn a_file_without_a_tag_has_its_lines_and_no_functions() {
        let source = b"function f() {\n}\n";
        let file = parse_at("a.js", source);
        assert_eq!(file, ParsedFile::plain(source));
        assert_eq!(file.lines().get(), 2);
    }

    #[test]
    fn a_file_keeps_its_line_count_and_an_empty_one_has_no_functions() {
        let file = parse_at("a.ts", "function f() {\n}\n\n// end");
        assert_eq!((file.content(), file.lines().get()), (Content::Text, 4));
        assert_eq!(parse_at("a.ts", ""), ParsedFile::plain(b""));
    }
}
