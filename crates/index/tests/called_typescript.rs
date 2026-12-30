//! Where the calls in TypeScript Functions lead, as far as their File says it (D-198).
#![cfg(test)]

mod called;
#[path = "called/generated.rs"]
mod generated;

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
        check_body(
            "return () => get();",
            &["closure", "get: in this File, get"],
        );
        check_body("if (get()) {}", &["Diamond get()"]);
        check_body("while (get()) {}", &["Hexagon(Loop) while (get())"]);
        check_body("v.map(get);", &["Hexagon(ListCall) map"]);
        check_body(
            "v.filter(get).reduce(put);",
            &["Funnel filter", "Wedge reduce"],
        );
    }
}

fn last(file: &str, name: &str) -> String {
    let inside = open(&TypeScriptOpener, "src/a.ts", file, name);
    let said = inside.in_order().filter_map(|step| step.called.as_ref());
    said.map(called::said).last().expect("a cube with a call")
}

/// The File has a sure answer for the last call of the Function once the marked part is out, which
/// is all from `/*` to `*/`, and none with it.
fn check_doubt_in(file: &str, sure: &str, name: &str) {
    let (before, rest) = file.split_once("/*").expect("a mark");
    let (doubt, after) = rest.split_once("*/").expect("its end");
    assert_eq!(
        last(&format!("{before}{after}"), name),
        sure,
        "without it in\n{file}"
    );
    assert_eq!(
        last(&format!("{before}{doubt}{after}"), name),
        "not known",
        "in\n{file}"
    );
}

fn check_doubt(file: &str, sure: &str) {
    check_doubt_in(file, sure, "f");
}

const GET: &str = "in this File, get";

/// Two Functions of Polyphony, with names of our own: `publishing` of #710 and
/// `grantsPage.lockdown` of #538.
mod as_polyphony_has_it {
    use super::*;

    #[test]
    fn publishing_calls_the_file_an_import_what_it_is_given_and_a_store() {
        let file = r#"
import { publishPageIndex } from "./page-index";

const ready = (slug: string, draft: Draft): Draft => check(slug, draft);
function bytesFor(page: Page): Uint8Array { return encode(page); }
const signAndSwap = async (ctx: Ctx, bytes: Uint8Array) => { await ctx.sign(bytes); };

export async function f(ctx: Ctx, slug: string, gate: (slug: string) => Promise<boolean>) {
  const { draft, recordDraft } = ctx;
  const page = ready(slug, draft);
  if (!(await gate(slug))) return null;
  await gate(slug);
  const bytes = bytesFor(page);
  await signAndSwap(ctx, bytes);
  await publishPageIndex(ctx);
  recordDraft(slug);
  await ctx.store.recordListed(slug);
}
"#;
        check(
            file,
            &[
                "ready: in this File, ready",
                "Diamond !(await gate(slug))",
                "gate: not known",
                "bytesFor: in this File, bytesFor",
                "signAndSwap: in this File, signAndSwap",
                "publishPageIndex: imported",
                "recordDraft: not known",
                "recordListed: not known",
            ],
        );
    }

    #[test]
    fn lockdown_calls_a_closure_of_its_own() {
        let file = r#"
export const grantsPage = {
  lockdown: async (c: Context) => {
    const again = (notice: string) => page(c, notice);
    if (c.a) return again("a");
    return again("b");
  },
};
"#;
        let inside = open(&TypeScriptOpener, "src/a.ts", file, "grantsPage.lockdown");
        let own: Vec<_> = answers(&inside)
            .into_iter()
            .filter(|it| it.starts_with("again"))
            .collect();
        assert_eq!(own, ["again: in this Function", "again: in this Function"]);
    }
}

mod in_this_file {
    use super::*;

    #[test]
    fn a_function_of_the_same_module_has_its_name() {
        for has in [
            "function get() {}",
            "async function get() {}",
            "function* get() {}",
            "export function get() {}",
            "export default function get() {}",
            "const get = () => 1;",
            "export const get = async (a: A): Promise<B> => 1;",
            "const get = function () {};",
            "const get = function* () {};",
            "const get: Get = (() => 1) as Get;",
            "const get = (() => 1) satisfies Get;",
            "const a = 1, get = () => 1;",
        ] {
            for file in [
                format!("{has}\nfunction f() {{ get(); }}"),
                format!("function f() {{ get(); }}\n{has}"),
            ] {
                assert_eq!(last(&file, "f"), GET, "in\n{file}");
            }
        }
        check_body("get<T>(1);", &["get: in this File, get"]);
        check_body("get?.(1);", &["get: in this File, get"]);
        check_body("await get();", &["get: in this File, get"]);
        check_body(
            "v.map((x) => get(x));",
            &["Hexagon(ListCall) map", "get: in this File, get"],
        );
        check("function f() { f(); }", &["f: in this File, f"]);
    }

    #[test]
    fn a_function_in_a_namespace_has_the_name_with_it_and_knows_no_other() {
        let file =
            "function get() {}\nnamespace A { function get() {} export function f() { get(); } }";
        assert_eq!(last(file, "A.f"), "in this File, A.get");
        let file = "module A { function get() {} export function f() { get(); } }";
        assert_eq!(last(file, "A.f"), "in this File, A.get");
        for file in [
            "function get() {}\nnamespace A { export function f() { get(); } }",
            "import { get } from \"./b\";\nnamespace A { export function f() { get(); } }",
        ] {
            assert_eq!(last(file, "A.f"), "not known", "in\n{file}");
        }
        let file = "namespace A { export function get() {} }\nfunction f() { get(); }";
        assert_eq!(last(file, "f"), "not known");
    }

    #[test]
    fn what_can_be_something_else_or_has_no_body_is_not_known() {
        for has in [
            "let get = () => 1;",
            "var get = () => 1;",
            "const get = wrap(() => 1);",
            "const get = a;",
            "const get = a ? () => 1 : () => 2;",
            "const { get } = a;",
            "const [get] = a;",
            "declare function get(): void;",
            "declare const get: Get;",
            "function get(): void; function get(a?: A) {}",
            "class get {}",
            "abstract class get {}",
            "enum get {}",
            "class Store { get() {} }",
            "const store = { get() {}, a: { get: () => 1 } };",
            "function a() { function get() {} }",
            "{ function get() {} }",
            "export { get } from \"./b\";",
            "export * from \"./b\";",
            "type get = A;",
            "",
        ] {
            let file = format!("{has}\nfunction f() {{ get(); }}");
            assert_eq!(last(&file, "f"), "not known", "in\n{file}");
        }
    }

    #[test]
    fn a_name_that_the_module_has_twice_is_not_known() {
        for doubt in [
            "function get() {}",
            "import { get } from \"./b\";",
            "import get from \"./b\";",
            "import * as get from \"./b\";",
            "import get = require(\"b\");",
            "import get = A.b;",
            "var get;",
            "class get {}",
            "enum get {}",
            "namespace get { export const a = 1; }",
            "export namespace get { export const a = 1; }",
            "declare function get(): void;",
        ] {
            check_doubt(
                &format!("/*{doubt}*/\nfunction get() {{}}\nfunction f() {{ get(); }}"),
                GET,
            );
            check_doubt(
                &format!("function get() {{}}\nfunction f() {{ get(); }}\n/*{doubt}*/"),
                GET,
            );
        }
    }
}

/// What binds `get` in the Function, wherever that is.
#[test]
fn a_name_that_the_function_binds_is_never_the_files() {
    for doubt in [
        "const get = v;",
        "let get;",
        "let get = () => 1;",
        "var get = v;",
        "using get = v;",
        "await using get = v;",
        "const { get } = v;",
        "const { a: get } = v;",
        "const { get = 1 } = v;",
        "const { a: { b: [get] } } = v;",
        "const { ...get } = v;",
        "const [, ...get] = v;",
        "for (const get of v) {}",
        "for (const [a, get] of v) {}",
        "for (const get in v) {}",
        "for (let get = 0; ; ) {}",
        "for (var get of v) {}",
        "try {} catch (get) {}",
        "try {} catch ({ get }) {}",
        "switch (v) { case 1: const get = 1; }",
        "v.a((get) => 1);",
        "v.a(get => 1);",
        "v.a(({ get }) => 1);",
        "v.a((a, get = 1) => 1);",
        "v.a((...get) => 1);",
        "v.a(() => { const get = 1; });",
        "function get(a) {}",
        "function get(): void; function get(a?) {}",
        "class get {}",
        "abstract class get {}",
        "const a = class get {};",
        "get = v;",
        "[a, get] = v;",
        "enum get {}",
        "if (v) { const get = 1; }",
        "a: { const get = 1; }",
        "const g\\u0065t2 = 1;",
    ] {
        let body = format!("{{ /*{doubt}*/ }} get();");
        check_doubt(
            &format!("function get() {{}}\nfunction f() {{ {body} }}"),
            GET,
        );
        check_doubt(
            &format!("import {{ get }} from \"b\";\nfunction f() {{ {body} }}"),
            "imported",
        );
        check_doubt(
            &format!(
                "import get from \"b\";\nfunction f() {{ {} }}",
                body.replace(" get();", " new get();")
            ),
            "imported",
        );
    }
    for doubt in [
        "get",
        "get?: G",
        "{ get }: S",
        "[a, get]: S",
        "get = 1",
        "...get: G[]",
    ] {
        check_doubt(
            &format!("function get() {{}}\nfunction f(/*{doubt}*/) {{ get(); }}"),
            GET,
        );
        check_doubt(
            &format!("function get() {{}}\nconst f = (/*{doubt}*/) => {{ get(); }}"),
            GET,
        );
        check_doubt_in(
            &format!("function get() {{}}\nclass S {{ f(/*{doubt}*/) {{ get(); }} }}"),
            GET,
            "S.f",
        );
    }
    // The name that an expression has in itself.
    check_doubt(
        "function get() {}\nconst f = function /*get*/() { get(); };",
        GET,
    );
}

#[test]
fn what_binds_no_name_changes_nothing() {
    for body in [
        "v.get;",
        "const { get: a } = v;",
        "({ get: 1 });",
        "({ get() {} });",
        "v = { get };",
        "const a: get = v;",
        "const a = v as get;",
        "let a: { get: A };",
        "type get = A;",
        "interface get {}",
        "get: for (;;) {}",
        "function* a() { const get = 1; }",
        "v.get = 1;",
        "v[get] = 1;",
        "const a = v as { get(get: A): B };",
        "interface A { a(get: A): B }",
        "declare function a(get: A): B;",
        "let a: (get: A) => B;",
        "const a = get;",
        "function a(get) { const get2 = 1; { let get = 1; } }",
        "class A { get() {} }",
        "class A { get = 1; }",
        "class A { a(get) {} }",
        "const a = { b(get) { const c = get; } };",
        "const a = b<get>(1);",
        // Its name is only seen in itself.
        "v.a(function get() {});",
        "const a = function get() {};",
        "`${get}`;",
    ] {
        let file = format!("function get() {{}}\nfunction f() {{ {body} get(); }}");
        assert_eq!(last(&file, "f"), GET, "in\n{file}");
    }
}

mod in_this_function {
    use super::*;

    const SURE: &str = "in this Function";

    #[test]
    fn a_closure_or_a_function_that_is_bound_once_is_known() {
        for body in [
            "const own = () => 1; own();",
            "const own = async (a: A) => 1; await own(1);",
            "const own = function () {}; own();",
            "const own: Own = (() => 1) as Own; own();",
            "const own = function own() {}; own();",
            "function own() {} own();",
            "own(); function own() {}",
            "async function own() {} own();",
            "const own = () => 1; { own(); }",
            "const own = () => 1; v.a((x) => own());",
            "{ const own = () => 1; own(); }",
            "switch (v) { case 1: const own = () => 1; own(); }",
        ] {
            check_doubt(
                &format!("function f() {{ /*{{ let own = 1; }}*/ {body} }}"),
                SURE,
            );
            check_doubt(
                &format!("function own() {{}} function f() {{ /*{{ let own = 1; }}*/ {body} }}"),
                SURE,
            );
        }
    }

    #[test]
    fn what_can_be_something_else_is_not_known() {
        for body in [
            "let own = () => 1; own();",
            "var own = () => 1; own();",
            "const own = wrap(() => 1); own();",
            "const own = a; own();",
            "const { own } = a; own();",
            "function own(): void; function own(a?) {} own();",
            "const a = function own() {}; own();",
            "class own {} own();",
        ] {
            assert_eq!(
                last(&format!("function f() {{ {body} }}"), "f"),
                "not known",
                "{body}"
            );
        }
        let file = "function own() {} function f() { const { own } = (() => 1) as any; own(); }";
        assert_eq!(last(file, "f"), "not known");
    }

    #[test]
    fn a_call_that_the_binding_does_not_reach_is_not_known() {
        for body in [
            "{ const own = () => 1; } own();",
            "own(); { const own = () => 1; }",
            "for (const own = () => 1; ; ) {} own();",
            "if (a) { const own = () => 1; } else { own(); }",
            "{ function own() {} } own();",
            "v.a(() => { const own = () => 1; }); own();",
            "function a() { function own() {} } own();",
            "switch (v) { case 1: const own = () => 1; } own();",
            "const own = () => 1; new own();",
        ] {
            assert_eq!(
                last(&format!("function f() {{ {body} }}"), "f"),
                "not known",
                "{body}"
            );
        }
    }

    /// A Function that has a name from what it is given to is no closure (D-83), but its name is
    /// one of this Function's.
    #[test]
    fn a_function_that_the_file_has_by_a_name_of_its_own_is_known_by_that_name() {
        let file = "function f() { const own = useCallback(() => 1); own(); }";
        assert_eq!(last(file, "f"), "not known");
    }
}

#[test]
fn a_name_that_is_bound_around_the_function_is_not_known() {
    for around in [
        "function a(/*get*/) { function f() { get(); } }",
        "function a() { /*const get = 1;*/ function f() { get(); } }",
        "function a() { function f() { get(); } /*{ function get() {} }*/ }",
        "function a() { function f() { get(); } /*let get = () => 1;*/ }",
        "function a() { /*{ let get = 1; } const get = () => 1;*/ function f() { get(); } }",
        "function a() { /*{ const get = () => 1; }*/ function f() { get(); } }",
        "function a() { function f() { get(); } /*const get = wrap(() => 1);*/ }",
        "function a() { function f() { get(); } /*const get: G = () => 1, b = 1; { const get = 1; }*/ }",
        "function a(b = { f() { get(); } }) { /*function get() {}*/ }",
        "function a() { { /*let get = 1;*/ } function f() { get(); } }",
        "function a() { { /*var get = 1;*/ } function f() { get(); } }",
        "function a() { for (const b of c) { /*var get = 1;*/ } function f() { get(); } }",
        "function a() { for (const [b/*, get*/] of c) { function f() { get(); } } }",
        "function a() { try {} catch ({ b/*, get*/ }) { function f() { get(); } } }",
        "function a() { switch (b) { case 1: /*const get = 1;*/ case 2: function f() { get(); } } }",
        "function a() { b((c/*, get*/) => { function f() { get(); } }); }",
        "const a = function /*get*/() { function f() { get(); } };",
    ] {
        check_doubt_in(&format!("function get() {{}}\n{around}"), GET, "a.f");
        check_doubt_in(
            &format!("import {{ get }} from \"b\";\n{around}"),
            "imported",
            "a.f",
        );
    }
    check_doubt_in(
        "import { A } from \"b\";\nconst B = class /*A*/ { f() { return new A(); } };",
        "imported",
        "B.f",
    );
    // What a Function beside it binds means nothing here.
    for around in [
        "function a() { function b(get) { const get2 = get; } function f() { get(); } }",
        "function a() { b((get) => 1); function f() { get(); } }",
        "class a { get() {} f() { get(); } }",
        "class a { get = 1; static b(get) {} f() { get(); } }",
        "const a = { get() {}, f() { get(); } };",
    ] {
        assert_eq!(
            last(&format!("function get() {{}}\n{around}"), "a.f"),
            GET,
            "in\n{around}"
        );
    }
}

/// What a Function around binds, by its name in the File (D-213, B).
#[test]
fn a_function_that_is_bound_once_around_it_is_in_this_file() {
    for (around, name, expected) in [
        (
            "function a() { function get() {} function f() { get(); } }",
            "a.f",
            "a.get",
        ),
        (
            "function a() { function f() { get(); } function get() {} }",
            "a.f",
            "a.get",
        ),
        (
            "function a() { const get = () => 1; const f = () => { get(); }; }",
            "a.f",
            "a.get",
        ),
        (
            "function a() { const f = () => { get(); }; const get = async () => 1; }",
            "a.f",
            "a.get",
        ),
        ("function a() { const f = () => { f(); }; }", "a.f", "a.f"),
        ("function a() { function f() { a(); } }", "a.f", "a"),
        (
            "function a() { function get() {} return { f() { get(); } }; }",
            "a.f",
            "a.get",
        ),
        (
            "function a() { function get() {} b(() => { function f() { get(); } }); }",
            "a.f",
            "a.get",
        ),
        (
            "function a() { const get = () => 1; function b() { function f() { get(); } } }",
            "a.b.f",
            "a.get",
        ),
        (
            "class S { a() { const get = () => 1; const f = () => { get(); }; } }",
            "S.a.f",
            "S.a.get",
        ),
        (
            "function a() { if (b) { const get = () => 1; const f = () => { get(); }; } }",
            "a.f",
            "a.get",
        ),
        (
            "namespace N { function a() { function get() {} function f() { get(); } } }",
            "N.a.f",
            "N.a.get",
        ),
    ] {
        for file in [around.to_owned(), format!("function get() {{}}\n{around}")] {
            assert_eq!(
                last(&file, name),
                format!("in this File, {expected}"),
                "in\n{file}"
            );
        }
    }
    for (file, name, expected) in [
        (
            "function a() { function get() {} function f() { get.b(); } }",
            "a.f",
            "not known",
        ),
        (
            "function a() { function get() {} function f() { new get(); } }",
            "a.f",
            "not known",
        ),
        (
            "function a() { function get() {} function f() { const get = () => 1; get(); } }",
            "a.f",
            "in this Function",
        ),
        (
            "function a() { function get() {} function b(get) {} function f() { get(); } }",
            "a.f",
            "in this File, a.get",
        ),
        // Another Function of the File gives it another value.
        (
            "function a() { function get() {} function b() { (get as any) = 1; } function f() { get(); } }",
            "a.f",
            "not known",
        ),
    ] {
        assert_eq!(last(file, name), expected, "in\n{file}");
    }
}

/// The window opens a Function by its name, so that is what decides.
#[test]
fn a_function_around_it_has_the_name_that_the_file_gives_it_or_is_not_known() {
    let file = "function get() {}\nb(() => { const get = () => 1; function f() { get(); } });";
    assert_eq!(last(file, "f"), "in this File, get#2");
    let long = "b".repeat(999);
    let file = |name: &str| {
        format!("function a() {{ const {name} = () => 1; function f() {{ {name}(); }} }}")
    };
    assert_eq!(last(&file(&long), "a.f"), "not known");
    let short = "b".repeat(998);
    let expected = format!("in this File, a.{short}");
    assert_eq!(last(&file(&short), "a.f"), expected);
}

/// A cast lets the compiler do it, also in another Function of the File.
#[test]
fn a_function_whose_name_gets_another_value_is_not_known() {
    for doubt in [
        "(get as any) = a;",
        "(<any>get) = a;",
        "get = a;",
        "[get] = a;",
        "({ b: get } = a);",
        "(get as any) &&= a;",
        "(get as any) ||= a;",
        "(get as any) ??= a;",
        "(get as any)++;",
        "--(get as any);",
        "(g\\u0065t2 as any) = a;",
        "for ((get as any) of a) {}",
        "for ((get as any) in a) {}",
    ] {
        let doubt = format!("/*{doubt}*/");
        for file in [
            format!("function get() {{}}\nfunction f() {{ {doubt} get(); }}"),
            format!("function get() {{}}\nfunction g() {{ {doubt} }}\nfunction f() {{ get(); }}"),
            format!("function get() {{}}\nfunction f() {{ get(); }}\n{doubt}"),
        ] {
            check_doubt(&file, "in this File, get");
        }
        for body in [
            format!("function get() {{}} {doubt} get();"),
            format!("const get = () => 1; function g() {{ {doubt} }} get();"),
        ] {
            check_doubt(&format!("function f() {{ {body} }}"), "in this Function");
        }
    }
    let file = "function f() { const get = () => 1; /*(get as any) = a;*/ get(); }\nfunction (";
    check_doubt(file, "in this Function");
}

/// `get` itself keeps its value in each.
#[test]
fn what_gives_another_name_a_value_changes_nothing() {
    for body in [
        "a = get;",
        "v.get = a;",
        "v[get] = a;",
        "({ get: a } = v);",
        "a += get;",
        "for (a of get) {}",
        "v.get++;",
    ] {
        check(
            &format!("function get() {{}}\nfunction g() {{ {body} }}\nfunction f() {{ get(); }}"),
            &["get: in this File, get"],
        );
    }
}

mod imported {
    use super::*;

    #[test]
    fn a_name_that_an_import_brings_in_is_imported() {
        for brings in [
            "import { get } from \"b\";",
            "import { a, b as get } from \"b\";",
            "import { default as get } from \"b\";",
            "import get from \"b\";",
            "import get, { a } from \"b\";",
            "import a, { get } from \"b\";",
            "import * as get from \"b\";",
            "import a, * as get from \"b\";",
            "import { type as get } from \"b\";",
            "import { type a, get } from \"b\";",
        ] {
            check(
                &format!("{brings}\nfunction f() {{ get(); new get(); new get<T>(1); }}"),
                &["get: imported", "new get: imported", "new get: imported"],
            );
        }
        check(
            "import type from \"b\";\nfunction f() { type(); }",
            &["type: imported"],
        );
        check(
            "import { type } from \"b\";\nfunction f() { type(); }",
            &["type: imported"],
        );
    }

    /// A global of the same name is called then, such as `Response`.
    #[test]
    fn what_is_only_imported_as_a_type_is_not_known() {
        for brings in [
            "import type { get } from \"b\";",
            "import type { a as get } from \"b\";",
            "import /* c */ type { get } from \"b\";",
            "import type get from \"b\";",
            "import type * as get from \"b\";",
            "import type get = require(\"b\");",
            "import { type get } from \"b\";",
            "import { a, type b as get } from \"b\";",
        ] {
            check(
                &format!("{brings}\nfunction f() {{ get(); new get(); }}"),
                &["get: not known", "new get: not known"],
            );
        }
    }

    /// It can lead back into this File.
    #[test]
    fn another_name_for_a_member_is_not_known() {
        check(
            "import get = B.get;\nnamespace B { export function get() {} }\nfunction f() { get(); }",
            &["get: not known"],
        );
    }

    #[test]
    fn what_an_import_does_not_name_is_not_known() {
        for brings in [
            "import \"get\";",
            "import { get as b } from \"get\";",
            "import { b } from \"get\";",
            "export { get } from \"b\";",
            "function a() { get = 1; }",
            "",
        ] {
            check(
                &format!("{brings}\nfunction f() {{ get(); new get(); }}"),
                &["get: not known", "new get: not known"],
            );
        }
    }

    #[test]
    fn a_member_and_what_is_made_by_one_are_not_known() {
        for body in [
            "put.a();",
            "v.put();",
            "v?.put();",
            "this.put();",
            "this.get();",
            "new put.A();",
            "new v.put();",
            "new get();",
            "v[put]();",
            "put()();",
            "v.a.get();",
        ] {
            let file = format!(
                "import {{ put }} from \"b\";\nfunction get() {{}}\nfunction f() {{ {body} }}"
            );
            let inside = open(&TypeScriptOpener, "src/a.ts", &file, "f");
            let said = answers(&inside).pop().unwrap();
            assert!(said.ends_with(": not known"), "{said} in\n{file}");
        }
        let file = "class get {}\nclass A extends B { constructor() { super(); } }";
        assert_eq!(last(file, "A.constructor"), "not known");
    }
}

#[test]
fn a_name_with_an_escape_in_it_is_not_known() {
    check(
        "function g\\u0065t() {}\nfunction f() { g\\u0065t(); }",
        &["g\\u0065t: not known"],
    );
    check(
        "function gét() {}\nfunction f() { gét(); }",
        &["gét: in this File, gét"],
    );
}

#[test]
fn with_an_error_in_the_file_only_what_is_in_the_function_is_known() {
    let file = "import { put } from \"b\";\nfunction get() {}\nfunction f() { const own = () => 1; own(); get(); put(); }\n";
    check(
        file,
        &[
            "own: in this Function",
            "get: in this File, get",
            "put: imported",
        ],
    );
    let broken = format!("{file}function a( {{ }}\n");
    check(
        &broken,
        &["own: in this Function", "get: not known", "put: not known"],
    );
}

/// The grammar takes `await f<T>(a)` for a call of `await f`, so such a Function is read again from
/// a text that is mended (D-151). What stands around it is as before.
#[test]
fn a_mended_function_says_the_same_as_any_other() {
    let file = r#"
import { put } from "b";
function get() {}
function a(own) {
  async function f(a: A) {
    const again = () => 1;
    await again<T>(1);
    await get<T>(1);
    await put<T>(1);
    await own<T>(1);
    if (a) { const put2 = 1; get!(1); }
  }
}
"#;
    let said = answers(&open(&TypeScriptOpener, "src/a.ts", file, "a.f"));
    assert_eq!(
        said,
        [
            "again: in this Function",
            "get: in this File, get",
            "put: imported",
            "own: not known",
            "Diamond a",
            "get: in this File, get",
        ]
    );
}

mod at_random {
    use proptest::prelude::*;

    use super::generated::{Item, NAMES, Stmt, any_body, any_items, found, write};
    use super::*;

    fn written(stmt: &Stmt, name: &str) -> (String, &'static str) {
        match stmt {
            Stmt::Call(_) => (format!("{name}();"), ""),
            Stmt::Value(_) => (format!("const [{name}] = v;"), ""),
            Stmt::Closure(_) => (format!("const {name} = (x) => 1;"), ""),
            Stmt::Function(..) => (format!("function {name}() {{"), "}"),
            Stmt::Block(_) => ("{".to_owned(), "}"),
            Stmt::Loop(..) => (format!("for (const {name} of v) {{"), "}"),
            Stmt::Pattern(..) => (format!("try {{}} catch ({{ {name} }}) {{"), "}"),
            Stmt::Callback(..) => (format!("v.go(({name}) => {{"), "});"),
        }
    }

    fn item(item: &Item) -> String {
        match *item {
            Item::Function(name) => format!("const {} = () => 1;\n", NAMES[name]),
            Item::Import(name) => format!("import {{ b, x as {} }} from \"y\";\n", NAMES[name]),
            Item::Other(name) => format!("let {} = g;\n", NAMES[name]),
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { failure_persistence: None, cases: 1_000, ..ProptestConfig::default() })]

        #[test]
        fn each_call_says_what_its_names_are_bound_to(body in any_body(), items in any_items()) {
            let (function, expected) = write(("function f() {", "}"), &body, &items, true, written);
            let items: String = items.iter().map(item).collect();
            let file = format!("{function}\n{items}");
            prop_assert_eq!(found(&open(&TypeScriptOpener, "src/a.ts", &file, "f")), expected, "in\n{}", file);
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
        let inside = called::try_open(&TypeScriptOpener, "src/a.ts", file, "f");
        assert!(start.elapsed() < LIMIT, "{:?}", start.elapsed());
        inside.map(|inside| answers(&inside))
    }

    fn many(so_many: u32, one: impl Fn(u32) -> String) -> String {
        (0..so_many).map(one).collect()
    }

    #[test]
    fn given_50000_names_and_50000_calls_when_opened_then_an_answer_comes_back() {
        let names = many(50_000, |at| format!("const n{at} = 1;"));
        let calls = |so_many| many(so_many, |at| format!("n{at}();"));
        let refused = opened(&format!("function f() {{ {names} {} }}", calls(50_000)));
        assert_eq!(refused, Err(NotOpened::TooManySteps));
        let known = opened(&format!("function f() {{ {names} {} }}", calls(2_000))).unwrap();
        assert_eq!(known.len(), 2_000);
        assert_eq!(known[1_999], "n1999: not known");
    }

    /// `f` stands beside them, in the same Function (D-213, B).
    #[test]
    fn given_50000_functions_around_it_when_opened_then_an_answer_comes_back() {
        let calls = many(2_000, |at| format!("n{at}();"));
        let each = many(50_000, |at| format!("function n{at}() {{}}\n"));
        let file = format!("b(() => {{ function f() {{ {calls} }}\n{each} }});");
        let known = opened(&file).unwrap();
        assert_eq!(known[1_999], "n1999: in this File, n1999");
    }

    #[test]
    fn given_50000_functions_in_the_file_when_opened_then_an_answer_comes_back() {
        let calls = many(2_000, |at| format!("n{at}();"));
        let each = many(50_000, |at| format!("function n{at}() {{}}\n"));
        let known = opened(&format!("function f() {{ {calls} }}\n{each}")).unwrap();
        assert_eq!(known[1_999], "n1999: in this File, n1999");
        let same = many(50_000, |_| "function n1() {}\n".to_owned());
        assert_eq!(
            opened(&format!("function f() {{ n1(); }}\n{same}")).unwrap(),
            ["n1: not known"]
        );
        let used = many(50_000, |at| format!("n{at},"));
        let known = opened(&format!(
            "function f() {{ {calls} }}\nimport {{{used}}} from \"b\";"
        ))
        .unwrap();
        assert_eq!(known[1_999], "n1999: imported");
        let one = many(50_000, |at| format!("n{at} = () => 1,"));
        let known = opened(&format!("function f() {{ {calls} }}\nconst {one} a = 1;")).unwrap();
        assert_eq!(known[1_999], "n1999: in this File, n1999");
    }

    /// Nothing here calls itself, so no depth ends the program.
    #[test]
    fn given_what_binds_names_very_deep_when_opened_then_an_answer_comes_back() {
        let nest = |open: &str, middle: &str, close: &str| {
            format!("{}{middle}{}", open.repeat(10_000), close.repeat(10_000))
        };
        for (file, expected) in [
            (
                format!(
                    "function get() {{}} function f() {{ {} get(); }}",
                    nest("{", "let get = 1;", "}")
                ),
                "not known",
            ),
            (
                format!(
                    "function get() {{}} function f() {{ const {} = v; get(); }}",
                    nest("[", "get", "]")
                ),
                "not known",
            ),
            (
                format!(
                    "function get() {{}} const get2 = {}; function f() {{ get(); }}",
                    nest("(", "() => 1", ")")
                ),
                GET,
            ),
        ] {
            let said = opened(&file).map(|it| it.last().unwrap().clone());
            // The parser may give a File up that is so deep, but nothing else.
            if said != Err(NotOpened::NotUnderstood) {
                assert_eq!(said.unwrap(), format!("get: {expected}"));
            }
        }
    }
}
