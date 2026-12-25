//! Functions in Rust Files.
//!
//! What the Indexer finds is written as one line for each Function: its name, then the lines of
//! its doc comment, its signature and its body, and `test` if it is one. A part it doesn't have
//! is not there. Lines count from 1.
#![cfg(test)]

use core_rules::model::{Content, Indexer, LineRange, ParsedFile, ParsedFunction, RepoPath};
use index::functions::rust::RustIndexer;
use proptest::prelude::*;
use proptest::test_runner::TestRunner;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn parse(source: impl AsRef<[u8]>) -> ParsedFile {
    RustIndexer.parse(&path("src/lib.rs"), source.as_ref())
}

/// The Functions of a File, which has no error in it.
fn found(source: &str) -> Vec<String> {
    let file = parse(source);
    assert_eq!(file.parse_errors().get(), 0, "{source}");
    file.functions().iter().map(written).collect()
}

fn written(function: &ParsedFunction) -> String {
    let part = |name: &str, lines: Option<LineRange>| match lines {
        Some(lines) => format!(" {name} {}-{}", lines.first().get(), lines.last().get()),
        None => String::new(),
    };
    let lines = function.lines;
    let (doc, body) = (part("doc", lines.doc()), part("body", lines.body()));
    let signature = part("sig", lines.signature());
    let test = if function.is_test { " test" } else { "" };
    format!("{}{doc}{signature}{body}{test}", function.name)
}

/// Only the names.
fn names(source: &str) -> Vec<String> {
    let file = parse(source);
    assert_eq!(file.parse_errors().get(), 0, "{source}");
    let names = file.functions().iter();
    names.map(|function| function.name.to_string()).collect()
}

mod naming {
    use super::*;

    #[test]
    fn free_functions_methods_and_functions_in_modules_say_what_they_stand_in() {
        let source = "
            pub(crate) async unsafe fn f() {}
            impl Type { pub fn method(&self) {} }
            mod inner {
                fn g() {}
                pub mod deeper {
                    fn h() {}
                    impl T { fn i() {} }
                }
                fn j() {}
            }
            impl Trait for Type { fn method() {} }
            fn last() {}
        ";
        let expected = [
            "f",
            "Type::method",
            "inner::g",
            "inner::deeper::h",
            "inner::deeper::T::i",
            "inner::j",
            "<Type as Trait>::method",
            "last",
        ];
        assert_eq!(names(source), expected);
    }

    #[test]
    fn a_type_loses_its_generic_arguments_and_a_trait_keeps_them() {
        for (block, name) in [
            ("impl<T: Copy> Stack<T>", "Stack"),
            ("impl<T> Stack<T> where T: Copy", "Stack"),
            ("impl a::b::Stack<u8>", "a::b::Stack"),
            ("impl From<A> for Type", "<Type as From<A>>"),
            ("impl From<B> for Type", "<Type as From<B>>"),
            (
                "impl<K, V> From< Map <K , V> > for Stack<K>",
                "<Stack as From<Map<K,V>>>",
            ),
            ("impl fmt::Display for Type", "<Type as fmt::Display>"),
            ("unsafe impl Trait for Type", "<Type as Trait>"),
        ] {
            let source = format!("{block} {{ fn m() {{}} }}");
            assert_eq!(names(&source), [format!("{name}::m")]);
        }
    }

    #[test]
    fn a_type_that_is_no_plain_name_stays_whole_with_a_space_only_between_two_words() {
        for (written, name) in [
            ("&'a  mut Vec<T>", "&'a mut Vec<T>"),
            ("[u8; 4]", "[u8;4]"),
            ("(A, B)", "(A,B)"),
            ("dyn Error + Send", "dyn Error+Send"),
            ("*const u8", "*const u8"),
            ("A /* why */ <B>", "A"),
            ("&\n    // why\n    A", "&A"),
            ("&dyn /* why */ Error_", "&dyn Error_"),
            ("&dyn _E", "&dyn _E"),
            ("&dyn Ñame", "&dyn Ñame"),
        ] {
            let source = format!("impl T for {written} {{ fn m() {{}} }}");
            assert_eq!(names(&source), [format!("<{name} as T>::m")]);
        }
        let source = "impl From<&'a  str> for Box<dyn  Error> { fn from() {} }";
        assert_eq!(names(source), ["<Box as From<&'a str>>::from"]);
    }

    #[test]
    fn a_method_of_a_trait_is_named_after_the_trait() {
        let source = "trait Shape<T>: Copy { fn area(&self) -> u8; fn twice(&self) {} }";
        assert_eq!(names(source), ["Shape::area", "Shape::twice"]);
    }

    #[test]
    fn a_function_inside_another_is_named_after_it() {
        let source = "
            fn outer() {
                fn inner() { fn innermost() {} }
                let closure = || { fn in_closure() {} };
                if yes { struct S; impl S { fn m() {} } }
                fn after() {}
            }
            impl T { fn m() { fn inner() {} } }
            fn next() {}
        ";
        let expected = [
            "outer",
            "outer::inner",
            "outer::inner::innermost",
            "outer::in_closure",
            "outer::S::m",
            "outer::after",
            "T::m",
            "T::m::inner",
            "next",
        ];
        assert_eq!(names(source), expected);
    }

    #[test]
    fn a_const_and_an_extern_block_add_nothing_to_a_name() {
        let source = "
            const _: () = { impl T { fn m() {} } fn f() {} };
            extern \"C\" { fn puts(text: *const u8) -> i32; }
        ";
        assert_eq!(names(source), ["T::m", "f", "puts"]);
    }

    #[test]
    fn a_raw_name_and_one_in_another_script_are_kept_as_written() {
        let source = "fn r#match() {}\nmod grüße { fn 名() {} }";
        assert_eq!(names(source), ["r#match", "grüße::名"]);
    }

    #[test]
    fn code_in_a_macro_is_not_seen() {
        let source = "
            macro_rules! make { () => { fn made() {} } }
            make! { fn also_made() {} }
            fn seen() { make! { fn made() {} } }
        ";
        assert_eq!(names(source), ["seen"]);
    }

    #[test]
    fn function_types_and_a_module_in_another_file_are_no_functions() {
        let source = "type F = fn(u8) -> u8; struct S { f: fn() } mod other;";
        assert!(names(source).is_empty());
    }
}

mod ranges {
    use super::*;

    #[test]
    fn a_function_has_its_doc_its_signature_to_the_brace_and_the_rest_as_its_body() {
        let source = "\
use a;

/// One.
/// Two.
#[inline]
#[must_use]
pub fn f(
    a: u8,
) -> u8 {
    a
}

fn g()
where
    A: B,
{
    b();
    c() }
";
        let expected = ["f doc 3-4 sig 5-9 body 10-11", "g sig 13-16 body 17-18"];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn a_declared_function_has_a_signature_and_no_body() {
        let source = "\
trait T {
    /// Doc.
    fn one(&self);
    #[must_use]
    fn three(
        &self,
    ) -> u8;
    fn has_one(&self) {
    }
}
";
        let expected = [
            "T::one doc 2-2 sig 3-3",
            "T::three sig 4-7",
            "T::has_one sig 8-8 body 9-9",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn a_function_on_one_line_is_all_body_with_the_attributes_above_it() {
        let source = "\
fn bare() { a() }
#[inline]
#[must_use]
fn attribute() { a() }
/// Doc.
fn doc() { a() }
/// Doc.
#[inline]
fn doc_and_attribute() { a() }
#[inline]
/// Doc.
fn attribute_and_doc() { a() }
#[inline] fn beside() { a() }
";
        let expected = [
            "bare body 1-1",
            "attribute body 2-4",
            "doc doc 5-5 body 6-6",
            "doc_and_attribute doc 7-7 body 8-9",
            "attribute_and_doc doc 11-11 body 12-12",
            "beside body 13-13",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn a_signature_of_several_lines_that_ends_in_empty_braces_leaves_no_body() {
        assert_eq!(found("fn f(\n    a: u8,\n) {}\n"), ["f sig 1-3"]);
        assert_eq!(found("fn f(\n    a: u8,\n) {\n}\n"), ["f sig 1-3 body 4-4"]);
    }

    #[test]
    fn a_doc_under_an_attribute_is_still_the_doc() {
        let source = "#[inline]\n/// doc\nfn f() {\n}\n";
        assert_eq!(found(source), ["f doc 2-2 sig 3-3 body 4-4"]);
    }

    #[test]
    fn of_a_doc_with_an_attribute_in_it_the_lines_nearest_to_the_function_count() {
        let source = "\
/// One.
/// Two.
#[inline]
/// Three.
/// Four.
#[must_use]
fn f() {
}
";
        assert_eq!(found(source), ["f doc 4-5 sig 6-7 body 8-8"]);
    }

    #[test]
    fn attributes_of_several_lines_and_with_comments_between_are_in_the_signature() {
        let source = "\
#[derive(
    A,
)]
// why
/* and */
#[b] // too
pub fn f() {
}
";
        assert_eq!(found(source), ["f sig 1-7 body 8-8"]);
    }

    #[test]
    fn a_doc_that_is_not_directly_above_stays_with_the_file() {
        for (between, expected) in [
            ("\n", "f sig 3-3 body 4-4"),
            ("// why\n", "f sig 3-3 body 4-4"),
            ("/* why */\n", "f sig 3-3 body 4-4"),
            ("\n#[inline]\n", "f sig 3-4 body 5-5"),
        ] {
            let source = format!("/// doc\n{between}fn f() {{\n}}\n");
            assert_eq!(found(&source), [expected], "{source}");
        }
        let apart = "/// apart\n\n/// doc\nfn f() {\n}\n";
        assert_eq!(found(apart), ["f doc 3-3 sig 4-4 body 5-5"]);
        let under_an_attribute = "/// apart\n#[inline]\n/// doc\n\nfn f() {\n}\n";
        assert_eq!(found(under_an_attribute), ["f sig 2-5 body 6-6"]);
    }

    #[test]
    fn a_comment_beside_an_attribute_leaves_the_doc_above_it() {
        let source = "/// doc\n#[inline] // why\n// and\nfn f() {\n}\n";
        assert_eq!(found(source), ["f doc 1-1 sig 2-4 body 5-5"]);
        let source = "/// doc\n#[inline]\n\nfn f() {\n}\n";
        assert_eq!(found(source), ["f doc 1-1 sig 2-4 body 5-5"]);
        let source = "// no doc\n/// doc\nfn f() {\n}\n";
        assert_eq!(found(source), ["f doc 2-2 sig 3-3 body 4-4"]);
    }

    #[test]
    fn other_comments_are_no_doc() {
        for comment in ["// c", "//// c", "/** c */", "/* c */", "//! c"] {
            let source = format!("{comment}\nfn f() {{\n}}\n");
            assert_eq!(found(&source), ["f sig 2-2 body 3-3"], "{comment}");
        }
    }

    #[test]
    fn what_stands_above_one_item_does_not_reach_the_next() {
        let source = "\
/// A struct.
#[derive(A)]
struct S;
fn f() {
}
/// A module.
#[a]
mod m {
    fn g() {
    }
}
/// Before a macro.
#[a]
make!();
fn h() {
    /// Of nothing.
    #[a]
    let a = 1;
    fn inner() {
    }
}
";
        let expected = [
            "f sig 4-4 body 5-5",
            "m::g sig 9-9 body 10-10",
            "h sig 15-15 body 16-21",
            "h::inner sig 19-19 body 20-20",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn a_function_inside_another_has_its_own_lines() {
        let source = "\
/// Outer.
fn outer() {
    /// Inner.
    #[inline]
    fn inner() {
        a();
    }
    b();
}
";
        let expected = [
            "outer doc 1-1 sig 2-2 body 3-9",
            "outer::inner doc 3-3 sig 4-5 body 6-7",
        ];
        assert_eq!(found(source), expected);
    }

    #[test]
    fn two_functions_can_share_a_line() {
        let source = "fn f() {\n} fn g() {\n}\n";
        assert_eq!(found(source), ["f sig 1-1 body 2-2", "g sig 2-2 body 3-3"]);
    }

    #[test]
    fn windows_line_ends_a_byte_order_mark_and_an_unended_last_line_change_nothing() {
        let expected = ["f doc 1-2 sig 3-3 body 4-5"];
        let source = "/// a\n/// b\nfn f() {\n    a()\n}";
        assert_eq!(found(source), expected);
        assert_eq!(found(&source.replace('\n', "\r\n")), expected);
        assert_eq!(found(&format!("\u{feff}{source}")), expected);
    }
}

mod tests_among_them {
    use super::*;

    /// Whether each Function is a test, in the order of the source.
    fn tests(source: &str) -> Vec<(String, bool)> {
        let file = parse(source);
        assert_eq!(file.parse_errors().get(), 0, "{source}");
        let functions = file.functions().iter();
        functions
            .map(|function| (function.name.to_string(), function.is_test))
            .collect()
    }

    fn flag(source: &str) -> bool {
        tests(source)[0].1
    }

    #[test]
    fn a_function_is_a_test_if_the_path_of_an_attribute_ends_in_test() {
        for attribute in [
            "test",
            "tokio::test",
            "tokio :: test",
            "a::b::test",
            "tokio::test(flavor = \"current_thread\")",
            "/* why */ test /* b */",
            "// why\ntest",
        ] {
            assert!(flag(&format!("#[{attribute}]\nfn f() {{}}")), "{attribute}");
        }
        for attribute in [
            "testing",
            "fastest",
            "test::other",
            "a::testing",
            "inline(test)",
            "cfg_attr(a, test)",
            "doc = \"test\"",
            "cfg(test)",
        ] {
            assert!(
                !flag(&format!("#[{attribute}]\nfn f() {{}}")),
                "{attribute}"
            );
        }
    }

    #[test]
    fn a_test_attribute_counts_wherever_it_stands_among_the_others_and_for_one_function() {
        let source = "
            #[a]
            #[test]
            /// doc
            #[should_panic]
            fn first() { fn inner() {} }
            fn second() {}
            impl T { #[test] fn m() {} fn n() {} }
        ";
        let expected = [
            ("first", true),
            ("first::inner", false),
            ("second", false),
            ("T::m", true),
            ("T::n", false),
        ];
        assert_eq!(tests(source), expected.map(|(name, is)| (name.into(), is)));
    }

    #[test]
    fn every_function_in_a_module_that_is_there_only_for_tests_is_one() {
        let source = "
            fn before() {}
            #[cfg(test)]
            #[a]
            mod tests {
                fn helper() { fn inner() {} }
                mod deeper { impl T { fn m() {} } }
                fn last() {}
            }
            fn after() {}
            mod others { fn f() {} }
        ";
        let expected = [
            ("before", false),
            ("tests::helper", true),
            ("tests::helper::inner", true),
            ("tests::deeper::T::m", true),
            ("tests::last", true),
            ("after", false),
            ("others::f", false),
        ];
        assert_eq!(tests(source), expected.map(|(name, is)| (name.into(), is)));
    }

    #[test]
    fn only_a_condition_that_needs_test_makes_a_module_one() {
        for condition in [
            "test",
            " test ",
            "test,",
            "all(test, unix)",
            "all(unix, test)",
            "all(unix, all(test))",
            "all(any(a, b), test)",
            "/* why */ test",
            "test /* why */",
            "all(unix, test // why\n)",
            "all /* why */ (test)",
        ] {
            assert!(
                flag(&format!("#[cfg({condition})] mod m {{ fn f() {{}} }}")),
                "{condition}"
            );
        }
        for condition in [
            "any(test, unix)",
            "not(test)",
            "all(unix, not(test))",
            "all(unix, any(test, a))",
            "tests",
            "feature = \"test\"",
            "test = \"a\"",
            "unix",
        ] {
            assert!(
                !flag(&format!("#[cfg({condition})] mod m {{ fn f() {{}} }}")),
                "{condition}"
            );
        }
        assert!(!flag("#[cfg_attr(test, a)] mod m { fn f() {} }"));
        assert!(!flag("#[a(test)] mod m { fn f() {} }"));
        assert!(flag("#[/* why */ cfg(test)] mod m { fn f() {} }"));
    }

    #[test]
    fn a_module_or_a_file_can_say_so_inside() {
        let source = "
            mod m {
                #![cfg(test)]
                #![a]
                fn f() {}
            }
            fn after() {}
        ";
        let expected = [("m::f", true), ("after", false)];
        assert_eq!(tests(source), expected.map(|(name, is)| (name.into(), is)));
        assert!(flag("#[cfg(test)] mod m { #![a] fn f() {} }"));
        assert!(flag("//! Doc.\n#![cfg(test)]\nmod m { fn f() {} }"));
        assert!(!flag("#![cfg(unix)]\nfn f() {}"));
    }

    #[test]
    fn cfg_test_on_anything_but_a_module_flags_nothing() {
        for source in [
            "#[cfg(test)] impl T { fn f() {} }",
            "#[cfg(test)] trait T { fn f(); }",
            "impl T { #![cfg(test)] fn f() {} }",
            "extern \"C\" { #![cfg(test)] fn f(); }",
            "#[cfg(test)] use a; mod m { fn f() {} }",
        ] {
            assert!(!flag(source), "{source}");
        }
        let source = "fn f() { #![cfg(test)] fn g() {} }\nfn h() {}";
        assert!(tests(source).iter().all(|(_, is_test)| !is_test));
    }
}

mod duplicates {
    use super::*;

    #[test]
    fn functions_of_one_name_are_numbered_in_the_order_of_the_source() {
        let source = "
            impl T { fn f() {} }
            #[cfg(unix)]
            impl T { fn f() { fn inner() {} } fn g() {} }
            fn f() {}
            impl T { fn f() { fn inner() {} } }
            impl A for T<u8> { fn f() {} }
            impl A for T<u16> { fn f() {} }
        ";
        let expected = [
            "T::f",
            "T::f#2",
            "T::f::inner",
            "T::g",
            "f",
            "T::f#3",
            "T::f::inner#2",
            "<T as A>::f",
            "<T as A>::f#2",
        ];
        assert_eq!(names(source), expected);
    }

    #[test]
    fn each_of_two_functions_of_one_name_keeps_its_own_lines() {
        let source = "fn f() {\n}\n/// Two.\nfn f() {\n    a();\n}\n";
        let expected = ["f sig 1-1 body 2-2", "f#2 doc 3-3 sig 4-4 body 5-6"];
        assert_eq!(found(source), expected);
    }
}

mod broken {
    use super::*;

    /// The Functions of a File, and how many errors it has.
    fn both(source: impl AsRef<[u8]>) -> (Vec<String>, u32) {
        let file = parse(source);
        let functions = file.functions().iter().map(written).collect();
        (functions, file.parse_errors().get())
    }

    #[test]
    fn the_functions_around_an_error_are_found_and_the_error_is_counted() {
        let source = "\
/// One.
fn one() {
}
) ) garbage )
/// Two.
fn two() {
    a();
}
fn three() {
    let a = 1 2;
}
";
        let (functions, errors) = both(source);
        let expected = [
            "one doc 1-1 sig 2-2 body 3-3",
            "two doc 5-5 sig 6-6 body 7-8",
            "three sig 9-9 body 10-11",
        ];
        assert_eq!(functions, expected);
        assert!(errors >= 2, "{errors}");
    }

    #[test]
    fn an_error_that_is_only_something_missing_is_counted() {
        let (functions, errors) = both("fn f() {\n    let a = 1\n}\n");
        assert_eq!((functions, errors), (vec!["f sig 1-1 body 2-3".into()], 1));
    }

    #[test]
    fn a_file_that_is_no_rust_at_all_has_errors_and_no_functions() {
        let (functions, errors) = both("Once upon a time, there was a File.\n");
        assert!(functions.is_empty());
        assert!(errors > 0);
    }

    #[test]
    fn a_byte_that_is_no_text_becomes_a_replacement_character_in_a_name() {
        let source = b"impl A<\"\xff\"> for T { fn f() {} }";
        assert_eq!(both(source).0, ["<T as A<\"\u{fffd}\">>::f body 1-1"]);
    }
}

mod security {
    use super::*;

    /// Pieces of Rust, sound and not.
    const PIECES: [&str; 40] = [
        "fn f() {",
        "fn g();",
        "}",
        "{",
        "(",
        ")",
        "[",
        "]",
        "<",
        ">",
        "impl T {",
        "impl A<B> for",
        " T ",
        "mod m {",
        "trait Q {",
        "/// doc\n",
        "// c\n",
        "/*",
        "*/",
        "\n",
        "#[test]\n",
        "#[cfg(all(test))]\n",
        "#![cfg(test)]",
        "#[",
        "\"",
        "r#\"",
        "'a",
        "'",
        "let a = 1;",
        "=",
        ";",
        ",",
        "::",
        "->",
        "fn",
        "impl",
        "é",
        "\0",
        "macro_rules! m {",
        "\r\n",
    ];

    fn for_any(bytes: impl Strategy<Value = Vec<u8>>) {
        let config = ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::with_cases(10_000)
        };
        let check = |bytes: Vec<u8>| {
            let file = parse(&bytes);
            let mut names = std::collections::BTreeSet::new();
            for function in file.functions() {
                prop_assert!(u64::from(function.lines.last().get()) <= file.lines().get());
                prop_assert!(names.insert(function.name.clone()));
            }
            Ok(())
        };
        TestRunner::new(config).run(&bytes, check).unwrap();
    }

    #[test]
    fn given_a_file_of_any_bytes_when_it_is_parsed_then_nothing_panics() {
        for_any(prop::collection::vec(any::<u8>(), 0..100));
    }

    #[test]
    fn given_pieces_of_rust_in_any_order_when_they_are_parsed_then_nothing_panics() {
        let pieces = prop::collection::vec(prop::sample::select(PIECES.as_slice()), 0..40);
        for_any(pieces.prop_map(|pieces| pieces.concat().into_bytes()));
    }

    #[test]
    fn given_a_file_that_nests_without_end_when_it_is_parsed_then_the_process_lives() {
        // The first overflows the stack of a usual thread inside the parser if nothing stops
        // it, which would end this test and all others with it.
        for piece in ["{[<", "fn f(){", "mod a{", "impl A for ", "((", "/*"] {
            let file = parse(piece.repeat(100_000 / piece.len()));
            assert!(file.parse_errors().get() > 0, "{piece}");
        }
    }

    #[test]
    fn given_scopes_nested_deep_when_they_are_parsed_then_no_name_is_over_1000_bytes() {
        let depth = 5_000;
        let source = format!(
            "{}{}",
            "mod abc { fn f() {} ".repeat(depth),
            "}".repeat(depth)
        );
        let file = parse(source);
        // Each module adds five bytes, and the name of the Function three.
        let kept = file.functions();
        assert_eq!(kept.len(), 199);
        assert!(kept.iter().all(|kept| kept.name.as_str().len() <= 1_000));
        assert_eq!(file.parse_errors().get() as usize, depth - kept.len());
    }

    #[test]
    fn given_a_name_of_1001_bytes_when_it_is_parsed_then_it_is_left_out_and_counts_as_an_error() {
        let long = "a".repeat(1_000);
        let source = format!("fn {long}() {{ fn inner() {{}} }} fn b{long}() {{}} fn c() {{}}");
        let file = parse(source);
        let names: Vec<_> = file.functions().iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, [long.as_str(), "c"]);
        assert_eq!(file.parse_errors().get(), 2);

        // The number of the second would come on top.
        let file = parse(format!("fn {long}() {{}} fn {long}() {{}}"));
        assert_eq!((file.functions().len(), file.parse_errors().get()), (1, 1));

        let many = "Type, ".repeat(100_000);
        let file = parse(format!(
            "impl A<{many}> for T {{ fn f() {{}} }}\nfn g() {{}}"
        ));
        let names: Vec<_> = file.functions().iter().map(|f| f.name.as_str()).collect();
        assert_eq!((names, file.parse_errors().get()), (vec!["g"], 1));
    }

    #[test]
    fn given_a_file_too_large_or_binary_when_it_is_parsed_then_it_has_no_functions_or_errors() {
        let function = "fn f() {}\n";
        let fill = |size: usize| format!("{function}//{}", " ".repeat(size - function.len() - 2));
        for (source, content, functions) in [
            (fill(2_000_000), Content::Text, 1),
            (fill(2_000_001), Content::TooLarge, 0),
            (format!("{function}\0("), Content::Binary, 0),
        ] {
            let file = parse(source);
            assert_eq!(
                (file.content(), file.functions().len()),
                (content, functions)
            );
            assert_eq!(file.parse_errors().get(), 0);
        }
        let file = parse(format!("{}\n\0", fill(8_000)));
        assert_eq!((file.content(), file.functions().len()), (Content::Text, 1));
    }

    #[test]
    fn given_text_that_would_take_gigabytes_when_it_is_parsed_then_it_is_given_up() {
        // Without the limit the sound Function is found, and each takes about a gigabyte.
        let costly = ";-".repeat(10_000);
        let spaced = ";-                    ".repeat(10_000);
        let with_comments = ";-/*x x x x x /* x */ x x*/".repeat(10_000);
        let with_line_comments = ";-//x x x x x x x x x x\n".repeat(10_000);
        let below_a_comment = format!("/*{}*/{costly}", "x ".repeat(100_000));
        let below_sound_rust = format!("{}{costly}", "fn g() { a(1, 2); }\n".repeat(10_000));
        for text in [
            costly,
            spaced,
            with_comments,
            with_line_comments,
            below_a_comment,
            below_sound_rust,
            "(;".repeat(10_000),
            "[;r#\"x \" y \"#".repeat(10_000),
            // This one takes minutes and not gigabytes.
            "r#\"".repeat(100_000),
        ] {
            let file = parse(format!("fn f() {{}}\n{text}"));
            let start: String = text.chars().take(30).collect();
            assert_eq!(file.functions(), [], "{start}");
            assert_eq!(file.parse_errors().get(), 1, "{start}");
        }
    }

    #[test]
    fn given_many_errors_when_they_are_parsed_then_the_file_is_given_up_from_a_known_cost() {
        // An error costs as many as the tokens before it, and in the second text each looks at
        // all that is left of the text.
        for (error, passes, too_many) in [("a?", 5_500, 5_900), ("r#\"", 4_300, 4_700)] {
            let left = |errors| {
                let file = parse(format!("fn f() {{}}\n{}", error.repeat(errors)));
                file.functions().len()
            };
            assert_eq!((left(passes), left(too_many)), (1, 0), "{error}");
        }
    }

    #[test]
    fn given_errors_with_many_ways_on_when_they_are_parsed_then_the_file_is_given_up_early() {
        // 38 KB of this take 3 GB, and what the errors cost is just below the limit for that.
        let left = |times| {
            let source = format!("fn f() {{}}\n{}", "extends (=>".repeat(times));
            parse(source).functions().len()
        };
        assert_eq!((left(1_600), left(1_900)), (1, 0));
    }

    #[test]
    fn given_long_sound_calls_of_macros_when_they_are_parsed_then_they_are_not_given_up() {
        // The parser takes many steps for each token of these.
        for (start, line, end) in [
            (
                "fn a() { json!({",
                r#""a": { "b": [1, 2.5, -3, null], "c": true },"#,
                "}); }",
            ),
            ("static M: T = phf_map! {", r#""aa" => A::B(1, "x"),"#, "};"),
            ("", r#"test_case!(name_a, "input", Ok(vec![1, 2]));"#, ""),
            ("const A: &[i32] = &[", "-1, -2, -3,", "];"),
        ] {
            let lines = line.repeat(300_000 / line.len());
            let file = parse(format!("{start}{lines}{end}\nfn f() {{}}"));
            let last = file.functions().last().unwrap();
            assert_eq!((last.name.as_str(), file.parse_errors().get()), ("f", 0));
        }
    }

    #[test]
    fn given_a_long_sound_file_when_it_is_parsed_then_it_is_not_given_up() {
        let table = "    (1, 2, 'a', \"b\"), // c\n".repeat(70_000);
        let source = format!("const A: &[T] = &[\n{table}];\nfn f() {{}}\n");
        assert_eq!(found(&source), ["f body 70003-70003"]);
        assert_eq!(
            names(&"fn g() { a(&b[1..], c?); }\n".repeat(20_000)).len(),
            20_000
        );
    }

    #[test]
    fn given_macros_and_attributes_that_name_programs_when_parsed_then_only_functions_come_back() {
        let source = "
            #![doc = run!(\"/bin/false\")]
            #[runner = \"/bin/false\"] mod other;
            env!(\"PATH\");
            run! { \"/bin/false\" }
            #[derive(Run)] #[run(\"/bin/false\")] struct S;
            fn f() {}
        ";
        assert_eq!(names(source), ["f"]);
    }
}

mod tags {
    use super::*;

    #[test]
    fn only_a_path_that_ends_in_rs_has_a_tag() {
        for rust in ["a.rs", "src/a.rs", "a.test.rs"] {
            let tag = RustIndexer.tag(&path(rust)).unwrap();
            assert_eq!((tag.name(), tag.version()), ("rust", 1), "{rust}");
        }
        for other in ["a.ts", "a.RS", "a.rs.txt", "rs", "ars", "src.rs/a"] {
            assert_eq!(RustIndexer.tag(&path(other)), None, "{other}");
        }
    }

    #[test]
    fn a_file_without_a_tag_has_its_lines_and_no_functions() {
        let source = b"fn f() {\n}\n";
        let file = RustIndexer.parse(&path("a.txt"), source);
        assert_eq!(file, ParsedFile::plain(source));
        assert_eq!(file.lines().get(), 2);
    }

    #[test]
    fn a_file_keeps_its_line_count_and_an_empty_one_has_no_functions() {
        let file = parse("fn f() {\n}\n\n// end");
        assert_eq!((file.content(), file.lines().get()), (Content::Text, 4));
        assert_eq!(parse(""), ParsedFile::plain(b""));
    }
}
