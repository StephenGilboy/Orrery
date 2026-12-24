//! Functions in Rust Files.
//!
//! What the Indexer finds is written as one line for each Function: its name, then the lines of
//! its doc comment, its signature and its body, and `test` if it is one. A part it doesn't have
//! is not there. Lines count from 1.
#![cfg(test)]

use core_rules::model::{Content, Indexer, LineRange, ParsedFile, ParsedFunction, RepoPath};
use index::functions::rust::RustIndexer;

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
