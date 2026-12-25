//! Functions in TypeScript Files.
//!
//! What the Indexer finds is its names, in the order of the source.
#![cfg(test)]

use core_rules::model::{Content, Indexer, ParsedFile, RepoPath};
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
