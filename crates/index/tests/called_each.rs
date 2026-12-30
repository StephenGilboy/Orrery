//! Where each call of a Function leads, also with others in one step (D-213, C).
#![cfg(test)]

mod called;

use called::{answers, open, said};
use core_rules::inside::{Call, Opener, Symbol};
use index::inside::rust::RustOpener;
use index::inside::typescript::TypeScriptOpener;

/// What a call says, with its name.
fn call(call: &Call) -> String {
    format!("{}: {}", call.name, said(&call.called))
}

/// Of each step that calls something what the step says and what its calls say, and then what those
/// say that belong to no step. The Function is `f`.
fn each(opener: &dyn Opener, path: &str, file: &str) -> Vec<String> {
    let inside = open(opener, path, file, "f");
    let steps = answers(&inside).into_iter().zip(inside.in_order());
    let steps = steps.filter(|(_, step)| !step.calls.is_empty());
    let steps = steps.map(|(answer, step)| {
        let calls: Vec<_> = step.calls.iter().map(call).collect();
        format!("{answer} <- {}", calls.join(", "))
    });
    let left_out = inside.left_out().iter().map(call);
    steps
        .chain(left_out.map(|call| format!("no step <- {call}")))
        .collect()
}

#[test]
fn in_rust_each_says_it_in_any_step_and_in_none() {
    for (body, expected) in [
        (
            "get();",
            &["get: in this File, get <- get: in this File, get"][..],
        ),
        ("v.get();", &["get: not known <- get: not known"]),
        (
            "put(1).get()?;",
            &["put: not known <- put: imported, get: not known"],
        ),
        (
            "get().put().own();",
            &["get: not known <- get: in this File, get, put: not known, own: not known"],
        ),
        (
            "let x = get() + put(1);",
            &["get() + put(1): not known <- get: in this File, get, put: imported"],
        ),
        (
            "x = put(1) + 1;",
            &["put(1) + 1: not known <- put: imported"],
        ),
        (
            "if put(1) && get() {}",
            &["Diamond put(1) && get() <- put: imported, get: in this File, get"],
        ),
        (
            "match own() { _ => {} }",
            &["Diamond own() <- own: in this Function"],
        ),
        (
            "while put(1) {}",
            &["Hexagon(Loop) while put(1) <- put: imported"],
        ),
        (
            "for a in own() {}",
            &["own: in this Function <- own: in this Function"],
        ),
        (
            "get().iter().map(put).sum();",
            &[
                "get: not known <- get: in this File, get, iter: not known",
                "Hexagon(ListCall) map <- map: not known",
                "Wedge sum <- sum: not known",
            ],
        ),
        (
            "v.go(|x| put(x));",
            &[
                "go: not known <- go: not known",
                "put: imported <- put: imported",
            ],
        ),
        ("Some(1);", &["no step <- Some: not known"]),
        (
            "const A: u8 = get();",
            &["no step <- get: in this File, get"],
        ),
        (
            "v.x(crate::a::b(1));",
            &[
                "crate::a::b: imported <- crate::a::b: imported",
                "x: not known <- x: not known",
            ],
        ),
    ] {
        let file = format!(
            "use other::{{b as put, Kind}};\nuse some::*;\nfn get() {{}}\nfn f() {{ fn own() {{}} {body} }}"
        );
        assert_eq!(
            each(&RustOpener, "src/lib.rs", &file),
            expected,
            "in\n{file}"
        );
    }
}

/// What is in the Function or in the File isn't seen from there. In the first three something else
/// runs: what Rust always has, and what the macro makes.
#[test]
fn in_a_module_in_the_function_only_what_starts_at_the_package_is_known() {
    for (around, body, name) in [
        (
            "fn size_of() {}",
            "const X: usize = size_of::<u8>();",
            "size_of::<u8>",
        ),
        ("", "const X: usize = align_of::<u8>();", "align_of::<u8>"),
        ("fn get() {}", "make!(); const X: u8 = get();", "get"),
        ("use other::get;", "static X: u8 = get();", "get"),
        ("fn get() {}", "enum E { A = get() }", "get"),
        (
            "fn get() {}",
            "mod n { fn a() {} } const X: u8 = get();",
            "get",
        ),
        ("fn get() {}", "fn get() {} const X: u8 = get();", "get"),
    ] {
        let file = format!(
            "{around}\nfn f() {{ fn align_of() {{}} mod l {{}} mod m {{ {body} }} mod o {{}} }}"
        );
        let name = name.trim_end_matches("::<u8>");
        let expected = [format!("no step <- {name}: not known")];
        assert_eq!(
            each(&RustOpener, "src/lib.rs", &file),
            expected,
            "in\n{file}"
        );
    }
    let file = "fn get() {}\nfn f() { mod m { const X: u8 = crate::get(); } get(); }";
    assert_eq!(
        each(&RustOpener, "src/lib.rs", file),
        [
            "get: in this File, get <- get: in this File, get",
            "no step <- crate::get: imported"
        ]
    );
}

#[test]
fn in_typescript_each_says_it_in_any_step_and_in_none() {
    for (body, expected) in [
        (
            "get();",
            &["get: in this File, get <- get: in this File, get"][..],
        ),
        (
            "put(1).get();",
            &["put: not known <- put: imported, get: not known"],
        ),
        (
            "const x = get() + put(1);",
            &["get() + put(1): not known <- get: in this File, get, put: imported"],
        ),
        (
            "if (put(1) && own()) {}",
            &["Diamond put(1) && own() <- put: imported, own: in this Function"],
        ),
        (
            "while (put(1)) {}",
            &["Hexagon(Loop) while (put(1)) <- put: imported"],
        ),
        (
            "return new Kind(1).go();",
            &["new Kind: not known <- new Kind: imported, go: not known"],
        ),
        ("throw new Kind(1);", &["no step <- new Kind: imported"]),
    ] {
        let file = format!(
            "import {{ b as put, Kind }} from \"a\";\nfunction get() {{}}\nfunction f() {{ const own = () => 1; {body} }}"
        );
        assert_eq!(
            each(&TypeScriptOpener, "src/a.ts", &file),
            expected,
            "in\n{file}"
        );
    }
}

/// All of this program's own code: nobody wrote it for these tests.
#[test]
fn a_step_with_one_call_says_what_that_says_or_that_nobody_knows() {
    use core_rules::inside::Called::NotKnown;
    use core_rules::model::{Indexer, RepoPath};
    use index::functions::rust::RustIndexer;

    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/inside");
    let (mut one, mut more) = (0, 0);
    for entry in std::fs::read_dir(folder).unwrap() {
        let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let path = RepoPath::new("src/lib.rs").unwrap();
        let indexed = RustIndexer.parse(&path, source.as_bytes()).unwrap();
        for function in indexed.functions() {
            let name = function.name.as_str();
            let Ok(inside) = called::try_open(&RustOpener, "src/lib.rs", &source, name) else {
                continue;
            };
            for step in inside.in_order().filter(|it| it.symbol == Symbol::Cube) {
                match &step.calls[..] {
                    [call] if step.called != Some(NotKnown) => {
                        assert_eq!(step.called.as_ref(), Some(&call.called), "{name}");
                        one += 1;
                    }
                    [_, _, ..] => {
                        assert_eq!(step.called, Some(NotKnown), "{name}");
                        more += step.calls.iter().filter(|it| it.called != NotKnown).count();
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(one > 50 && more > 20, "{one} {more}");
}
