//! The parse of a File with tree-sitter, and its guards against text that would hurt it (D-77).

use std::cell::Cell;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use core_rules::model::{Content, ErrorCount, ParsedFile};
use tree_sitter::{Language, LogType, ParseOptions, ParseState, Parser, Tree};

use super::found::Found;
use crate::deep_stack::on_a_stack_of;

/// The stack for a File of any size, and for each byte of it. tree-sitter frees its own stack
/// by calling itself, about once for every token, so a small File can end a program that parses
/// it on a usual stack (D-77). So this grows with the File. The deep texts in the tests come back
/// with it, which proves nothing for others. What is not used takes no memory.
const STACK: usize = 1 << 20;
const STACK_PER_BYTE: usize = 256;

/// Parses a File and hands its tree to the walk, unless it isn't text: the Core drops what is found
/// there, and a large one would only take time.
///
/// A File whose errors cost more than the limit is given up. The limit doesn't see every costly
/// text: some still take gigabytes, and a short File made for it can end the app (D-83).
///
/// None if there is no thread to parse on, which says nothing about the File (D-88).
pub(super) fn read(
    bytes: &[u8],
    language: &Language,
    highest_cost: usize,
    walk: impl FnOnce(&Tree, &[u8]) -> Found + Send,
) -> Option<ParsedFile> {
    read_on(stack_for(bytes.len()), bytes, language, highest_cost, walk)
}

/// The same on a stack of so many bytes.
fn read_on(
    stack: usize,
    bytes: &[u8],
    language: &Language,
    highest_cost: usize,
    walk: impl FnOnce(&Tree, &[u8]) -> Found + Send,
) -> Option<ParsedFile> {
    if Content::of(bytes) != Content::Text {
        return Some(ParsedFile::plain(bytes));
    }
    let found = on_a_stack_of(stack, || {
        let tree = parse(bytes, language, highest_cost)?;
        Some(walk(&tree, bytes))
    })?;
    Some(match found {
        Some(found) => ParsedFile::read(bytes, found.functions, ErrorCount::new(found.errors)),
        None => ParsedFile::read(bytes, [], ErrorCount::new(1)),
    })
}

/// Hands the tree of a File that is text to the work, on the same stack and with the same limit.
/// None if there is no thread to parse on, and then none if the File was given up.
pub(super) fn with_tree<T: Send>(
    bytes: &[u8],
    language: &Language,
    highest_cost: usize,
    work: impl FnOnce(&Tree) -> T + Send,
) -> Option<Option<T>> {
    on_a_stack_of(stack_for(bytes.len()), || {
        parse(bytes, language, highest_cost).map(|tree| work(&tree))
    })
}

/// The stack for a File of so many bytes.
fn stack_for(bytes: usize) -> usize {
    STACK + STACK_PER_BYTE * bytes
}

/// How far the parse without the log may go. A File that needs more is parsed with it.
#[derive(Clone, Copy)]
struct Limits {
    steps: usize,
    pieces: usize,
    time: Duration,
}

/// With these, what it settles would never have been given up: the parser looks at a character
/// only in a piece that it asked for, and at most five times a step over the one it has. So it
/// looks at `PIECE * (pieces + 5 * steps)` characters at most, 19.2 million at any call back, and each
/// costs one.
/// The five hold for the versions of the parser and the grammars that D-115 names.
///
/// A costly text gets less far than the limit on its errors would let it.
const FIRST: Limits = Limits {
    steps: 50_000,
    pieces: 50_000,
    time: Duration::from_millis(200),
};

/// How many bytes the parser is given at a time, so that it has to ask for more.
const PIECE: usize = 64;

/// After how many steps tree-sitter calls back.
const STEPS_A_CALL: usize = 100;

/// Without the log first, because writing it takes longer than the parse, and far longer where
/// threads hold each other up in it (D-115). The parse with the log decides all that this one
/// doesn't settle.
///
/// It has to be called on the stack of a File, which [`with_tree`] gives its work.
pub(super) fn parse(bytes: &[u8], language: &Language, highest_cost: usize) -> Option<Tree> {
    sound(bytes, language, FIRST).or_else(|| parse_with_log(bytes, language, highest_cost))
}

/// The tree of a File without an error. None if it has one, or if it takes more than the limits.
/// So the clock never decides an answer, only which of the two parses gives it.
fn sound(bytes: &[u8], language: &Language, limits: Limits) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(language).ok()?;
    let tree = parse_within(&mut parser, bytes, limits, &Work::default())?;
    (!tree.root_node().has_error()).then_some(tree)
}

/// What a parse has taken so far.
#[derive(Default)]
struct Work {
    steps: Cell<usize>,
    pieces: Cell<usize>,
}

/// Parses until the end, a limit, or a place where every reading of the text is inside an error.
fn parse_within(parser: &mut Parser, bytes: &[u8], limits: Limits, work: &Work) -> Option<Tree> {
    let start = Instant::now();
    let mut watch = |state: &ParseState| {
        work.steps.set(work.steps.get() + STEPS_A_CALL);
        let is_over = state.has_error()
            || work.steps.get() > limits.steps
            || work.pieces.get() > limits.pieces
            || start.elapsed() > limits.time;
        if is_over {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = ParseOptions::new().progress_callback(&mut watch);
    let mut piece = |at: usize, _| {
        work.pieces.set(work.pieces.get() + 1);
        let rest = bytes.get(at..).unwrap_or_default();
        rest.get(..PIECE).unwrap_or(rest)
    };
    parser.parse_with_options(&mut piece, None, Some(options))
}

/// None if the File was given up. That takes many errors in all that was found, but for one case:
/// in TypeScript, thousands of lines of comment inside a statement cost as much without one (D-83).
fn parse_with_log(bytes: &[u8], language: &Language, highest_cost: usize) -> Option<Tree> {
    let cost = Arc::new(AtomicUsize::new(0));
    let mut parser = Parser::new();
    parser.set_language(language).ok()?;
    parser.set_logger(Some(Box::new(add_up(Arc::clone(&cost)))));
    let mut watch = |_: &ParseState| {
        if cost.load(Ordering::Relaxed) > highest_cost {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = ParseOptions::new().progress_callback(&mut watch);
    let mut rest = |at: usize, _| bytes.get(at..).unwrap_or_default();
    parser.parse_with_options(&mut rest, None, Some(options))
}

/// Reads the parser's log, the only place where it says that it met an error. To get past one
/// it may copy all that it has read, so an error costs as many as the tokens before it. Each
/// character that it looks at costs one.
fn add_up(cost: Arc<AtomicUsize>) -> impl FnMut(LogType, &str) {
    let mut tokens = 0;
    move |kind, message| {
        let price = match kind {
            LogType::Lex => 1,
            LogType::Parse if message.starts_with("resume version") => tokens,
            LogType::Parse => {
                tokens += usize::from(message.starts_with("shift"));
                return;
            }
        };
        cost.fetch_add(price, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use core_rules::model::{ErrorCount, ParsedFile};
    use proptest::prelude::*;
    use tree_sitter::{Language, LogType, Node, Parser, Tree};

    use super::{
        FIRST, Found, Limits, PIECE, STEPS_A_CALL, Work, parse, parse_with_log, parse_within, read,
        read_on, sound, stack_for,
    };

    #[test]
    fn the_stack_grows_with_the_file() {
        // A usual thread has 2 MB.
        assert_eq!(stack_for(0), 1 << 20);
        assert_eq!(stack_for(100_000), (1 << 20) + 25_600_000);
    }

    /// Takes at least 256 bytes of stack for each call.
    fn deep(calls: usize) -> usize {
        let kept = std::hint::black_box([calls; 32]);
        if calls == 0 {
            0
        } else {
            deep(calls - 1) + kept.len()
        }
    }

    /// A stack that is too small for this walk ends the test run.
    #[test]
    fn a_file_is_read_on_the_stack_for_its_own_size() {
        let language = tree_sitter_rust::LANGUAGE.into();
        let file = read(&[b' '; 100_000], &language, usize::MAX, |_, _| {
            assert_eq!(deep(25_000), 800_000);
            Found::default()
        });
        assert_eq!(file.unwrap().parse_errors().get(), 0);
    }

    /// More than a program can have, so the system has no thread with it.
    const NO_STACK: usize = 1 << 47;

    fn on(stack: usize, bytes: &[u8]) -> Option<ParsedFile> {
        let rust = tree_sitter_rust::LANGUAGE.into();
        read_on(stack, bytes, &rust, 1_000, |_, _| Found::default())
    }

    #[test]
    fn given_no_thread_to_parse_on_then_there_is_no_answer() {
        let source = b"fn f() {}\n";
        assert_eq!(on(1 << 20, source), Some(ParsedFile::plain(source)));
        assert_eq!(on(NO_STACK, source), None);
    }

    #[test]
    fn a_file_that_is_not_text_needs_no_thread() {
        assert_eq!(on(NO_STACK, b"\0"), Some(ParsedFile::plain(b"\0")));
    }

    /// It would be given up the next time too, so that is an answer (D-77).
    #[test]
    fn a_file_that_is_given_up_has_its_lines_and_one_error() {
        let costly = b";-\n".repeat(1_000);
        let given_up = ParsedFile::read(&costly, [], ErrorCount::new(1));
        assert_eq!(on(1 << 22, &costly), Some(given_up));
    }

    /// None of them is reached, so that a test meets only the one it sets.
    const NONE: Limits = Limits {
        steps: usize::MAX,
        pieces: usize::MAX,
        time: Duration::MAX,
    };

    fn rust() -> Language {
        tree_sitter_rust::LANGUAGE.into()
    }

    fn typescript() -> Language {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
    }

    fn tsx() -> Language {
        tree_sitter_typescript::LANGUAGE_TSX.into()
    }

    fn nodes(tree: &Tree) -> Vec<(u16, Range<usize>, bool)> {
        fn add(node: Node, all: &mut Vec<(u16, Range<usize>, bool)>) {
            all.push((node.kind_id(), node.byte_range(), node.is_missing()));
            for child in node.children(&mut node.walk()) {
                add(child, all);
            }
        }
        let mut all = Vec::new();
        add(tree.root_node(), &mut all);
        all
    }

    /// Thousands of lines of comment inside a statement, at each of which the parser looks at all
    /// that follow (D-83).
    fn comments(lines: usize) -> String {
        format!("const a = b\n{}.c();\n", "//\n".repeat(lines))
    }

    #[test]
    fn given_a_sound_file_when_it_is_parsed_without_the_log_then_its_tree_is_the_same() {
        for (language, source) in [
            (rust(), "fn f() { g(\"é\", '€') }\n".repeat(500)),
            (typescript(), "const f = (a: B) => `é${a}€`;\n".repeat(500)),
            (tsx(), "const f = () => <a b=\"é\">€ 😀</a>;\n".repeat(500)),
            (rust(), String::new()),
        ] {
            let tree = sound(source.as_bytes(), &language, NONE).unwrap();
            let with_log = parse_with_log(source.as_bytes(), &language, usize::MAX).unwrap();
            assert_eq!(nodes(&tree), nodes(&with_log));
        }
    }

    /// With no cost allowed, the parse with the log gives up any text that is longer than a line.
    #[test]
    fn given_a_sound_file_when_it_is_parsed_then_the_log_is_not_needed() {
        let source = "fn f() { g(1); }\n".repeat(100);
        assert!(parse(source.as_bytes(), &rust(), 0).is_some());
        assert!(parse_with_log(source.as_bytes(), &rust(), 0).is_none());
    }

    #[test]
    fn given_a_file_with_an_error_when_it_is_parsed_without_the_log_then_it_is_not_settled() {
        for (language, source) in [
            (rust(), "fn f() {} ? fn g() {}"),
            (rust(), "fn f() { g("),
            (typescript(), "function f() {} } function g() {}"),
            (tsx(), "const a = <b>;"),
        ] {
            assert!(
                sound(source.as_bytes(), &language, NONE).is_none(),
                "{source}"
            );
            let tree = parse(source.as_bytes(), &language, usize::MAX).unwrap();
            assert!(tree.root_node().has_error(), "{source}");
        }
    }

    /// Each limit is tried with none of the others, from both sides.
    #[test]
    fn given_too_much_work_when_a_file_is_parsed_without_the_log_then_that_is_stopped() {
        let long = |lines| "fn f() { g(1); }\n".repeat(lines);
        let steps = Limits {
            steps: FIRST.steps,
            ..NONE
        };
        let pieces = Limits {
            pieces: FIRST.pieces,
            ..NONE
        };
        let time = Limits {
            time: Duration::ZERO,
            ..NONE
        };
        let given = |source: &str, language: &Language, limits| {
            sound(source.as_bytes(), language, limits).is_some()
        };
        assert!(given(&long(1_000), &rust(), steps));
        assert!(!given(&long(3_000), &rust(), steps));
        assert!(given(&long(3_000), &rust(), pieces));
        assert!(given(&comments(1_300), &typescript(), pieces));
        assert!(!given(&comments(1_600), &typescript(), pieces));
        assert!(given(&comments(1_600), &typescript(), steps));
        assert!(!given(&long(1_000), &rust(), time));
    }

    #[test]
    fn given_a_file_that_is_stopped_when_it_is_read_then_the_parse_with_the_log_decides() {
        let long = "fn f() { g(1); }\n".repeat(3_000);
        let tree = parse(long.as_bytes(), &rust(), usize::MAX).unwrap();
        assert_eq!(tree.root_node().child_count(), 3_000);
        assert!(parse(long.as_bytes(), &rust(), 1_000).is_none());
        // Just below and just above the limit on pieces.
        for lines in [1_300, 1_600] {
            let source = comments(lines);
            let tree = parse(source.as_bytes(), &typescript(), usize::MAX).unwrap();
            let with_log = parse_with_log(source.as_bytes(), &typescript(), usize::MAX).unwrap();
            assert_eq!(nodes(&tree), nodes(&with_log));
        }
    }

    /// Every reading of this text is soon inside an error, long before a limit.
    #[test]
    fn given_text_that_only_has_errors_when_it_is_parsed_without_the_log_then_that_is_stopped() {
        let mut parser = Parser::new();
        parser.set_language(&rust()).unwrap();
        let work = Work::default();
        let tree = parse_within(&mut parser, "-}".repeat(2_000).as_bytes(), NONE, &work);
        assert!(tree.is_none());
        assert!(work.steps.get() < 1_000, "{}", work.steps.get());
    }

    /// These have many errors, but some reading is always outside one.
    #[test]
    fn given_costly_text_when_it_is_parsed_without_the_log_then_it_stops_at_the_limit() {
        for (language, piece) in [
            (rust(), ";-"),
            (rust(), "[;r#\"x \" y \"#"),
            (typescript(), ";-"),
            (typescript(), "@a <"),
        ] {
            let mut parser = Parser::new();
            parser.set_language(&language).unwrap();
            let work = Work::default();
            let source = piece.repeat(20_000);
            let limits = Limits {
                time: Duration::MAX,
                ..FIRST
            };
            let tree = parse_within(&mut parser, source.as_bytes(), limits, &work);
            assert!(tree.is_none(), "{piece}");
            assert_eq!(work.steps.get(), FIRST.steps + STEPS_A_CALL, "{piece}");
        }
    }

    /// The dearest known text that the guard stops takes 971 MB at most with the guard alone. With
    /// 78,000 steps for the first parse it took 1,343 MB (SVC-0007), and this test fails there. It
    /// holds the usual limits, and the clock's only by its value.
    #[test]
    fn given_the_dearest_text_when_it_is_parsed_without_the_log_then_it_stops_before_its_end() {
        let limits = Limits {
            time: Duration::MAX,
            ..FIRST
        };
        let mut parser = Parser::new();
        parser.set_language(&rust()).unwrap();
        let source = "[;r#\"x \" y \"#".repeat(2_950);
        let tree = parse_within(&mut parser, source.as_bytes(), limits, &Work::default());
        assert!(tree.is_none());
        assert!(FIRST.time <= Duration::from_millis(200));
    }

    /// The characters that the parser looked at, and how many D-115 says there can be.
    fn looked_at(bytes: &[u8], language: &Language) -> (usize, usize) {
        let characters = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&characters);
        let mut parser = Parser::new();
        parser.set_language(language).unwrap();
        parser.set_logger(Some(Box::new(move |kind, _| {
            if matches!(kind, LogType::Lex) {
                count.fetch_add(1, Ordering::Relaxed);
            }
        })));
        let work = Work::default();
        parse_within(&mut parser, bytes, NONE, &work);
        // It may have taken almost as many more since it last called back.
        let steps = work.steps.get() + STEPS_A_CALL;
        let most = PIECE * (work.pieces.get() + 5 * steps);
        (characters.load(Ordering::Relaxed), most)
    }

    #[test]
    fn given_many_looks_at_one_text_when_it_is_parsed_then_they_stay_under_the_bound() {
        for (language, source) in [
            (rust(), "fn f() { g(1); } // c\n".repeat(500)),
            (rust(), "r#\"".repeat(1_000)),
            (rust(), "/*".repeat(5_000)),
            (rust(), "\u{1}".repeat(50_000)),
            (typescript(), comments(1_000)),
            (typescript(), "\u{1}".repeat(50_000)),
            (typescript(), "`${".repeat(2_000)),
            (
                tsx(),
                format!("const a = <a>{}</a>;", "\u{1}".repeat(50_000)),
            ),
        ] {
            let (characters, most) = looked_at(source.as_bytes(), &language);
            let start: String = source.chars().take(20).collect();
            assert!(characters <= most, "{start:?}: {characters} of {most}");
        }
    }

    /// Whole statements, so that a good part of the texts is sound, and what breaks them.
    fn texts() -> impl Strategy<Value = Vec<u8>> {
        let whole = [
            "fn f() { a(b, \"é€\"); }\n",
            "struct S { a: u8 }\n",
            "// 😀 é\n",
            "/* a\n b */ ",
            ";",
            "function g() { return `a${b}é`; }\n",
            "const h = (a) => a < b;\n",
            "class C { m() {} }\n",
            "const i = <a>€ é</a>;\n",
            "                                                                 ",
        ];
        let broken: [&[u8]; 9] = [
            b"{",
            b"}",
            b"r#\"",
            b"`",
            b"/*",
            b"\xff",
            b"\xe2\x82",
            b"\x01",
            b"<",
        ];
        let whole = prop::sample::select(whole.map(|text| text.as_bytes().to_vec()).to_vec());
        let broken = prop::sample::select(broken.map(<[u8]>::to_vec).to_vec());
        let sound = prop::collection::vec(whole.clone(), 0..60);
        let mixed = prop::collection::vec(prop_oneof![12 => whole, 1 => broken], 0..60);
        prop_oneof![sound, mixed].prop_map(|parts| parts.concat())
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(400))]

        #[test]
        fn given_any_text_when_it_is_parsed_then_the_tree_is_that_of_the_parse_with_the_log(
            text in texts(),
        ) {
            for language in [rust(), typescript(), tsx()] {
                let tree = parse(&text, &language, usize::MAX).unwrap();
                let with_log = parse_with_log(&text, &language, usize::MAX).unwrap();
                prop_assert_eq!(nodes(&tree), nodes(&with_log));
                let (characters, most) = looked_at(&text, &language);
                prop_assert!(characters <= most, "{} of {}", characters, most);
            }
        }
    }
}
