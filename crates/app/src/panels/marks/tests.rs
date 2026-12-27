use std::time::{Duration, Instant};

use proptest::prelude::*;

use super::*;

/// Pieces by their marks: `^` for bold and `` ` `` for code before the text, or nothing.
fn line(pieces: &[&str]) -> Vec<Piece> {
    let piece = |piece: &&str| {
        let (look, text) = match piece.chars().next() {
            Some('^') => (Look::Bold, &piece[1..]),
            Some('`') => (Look::Code, &piece[1..]),
            _ => (Look::Plain, *piece),
        };
        let text = text.to_owned();
        Piece { look, text }
    };
    pieces.iter().map(piece).collect()
}

fn headline(pieces: &[&str]) -> Block {
    Block::Headline(line(pieces))
}

fn label(pieces: &[&str]) -> Block {
    Block::Label(line(pieces))
}

fn text(pieces: &[&str]) -> Block {
    Block::Text(line(pieces))
}

/// A line of text without marks, whatever it starts with.
fn as_typed(typed: &str) -> Block {
    let text = typed.to_owned();
    let look = Look::Plain;
    Block::Text(vec![Piece { look, text }])
}

fn item(mark: &str, pieces: &[&str]) -> Block {
    Block::Item(mark.to_owned(), line(pieces))
}

fn code(lines: &str) -> Block {
    Block::Code(lines.to_owned())
}

/// What the text is as the second line, below one of text.
fn below(line: &str) -> Vec<Block> {
    let mut all = blocks(&format!("First\n{line}"));
    assert_eq!(all.remove(0), as_typed("First"));
    all
}

#[test]
fn a_line_of_one_pair_of_stars_or_with_hashes_is_the_headline_or_a_label() {
    let titled = [
        ("**Title**", vec!["^Title"]),
        ("**Title**  \t", vec!["^Title"]),
        ("# Title", vec!["Title"]),
        ("###### Title", vec!["Title"]),
        ("#\t  Title", vec!["Title"]),
        ("## A **b** `c`", vec!["A ", "^b", " ", "`c"]),
        ("**The `a**b` call**", vec!["^The ", "`a**b", "^ call"]),
        ("**`call`**", vec!["`call"]),
    ];
    for (typed, pieces) in titled {
        assert_eq!(blocks(typed), [headline(&pieces)], "{typed}");
        assert_eq!(below(typed), [label(&pieces)], "{typed}");
    }
}

#[test]
fn a_line_that_is_only_nearly_so_is_text() {
    for (typed, pieces) in [
        ("**a** and **b**", vec!["^a", " and ", "^b"]),
        ("**Before** it", vec!["^Before", " it"]),
        ("It is **now**", vec!["It is ", "^now"]),
        // Two bold pieces side by side are one.
        ("**a****b**", vec!["^ab"]),
        (" **Before**", vec![" ", "^Before"]),
        (" # Before", vec![" # Before"]),
        ("***a***", vec!["^*a", "*"]),
        ("####### Seven", vec!["####### Seven"]),
        ("#Tag", vec!["#Tag"]),
        ("#", vec!["#"]),
        ("## ", vec!["##"]),
    ] {
        assert_eq!(blocks(typed), [text(&pieces)], "{typed}");
        assert_eq!(below(typed), [text(&pieces)], "{typed}");
    }
}

#[test]
fn the_first_line_is_the_first_that_is_not_blank() {
    assert_eq!(blocks("\n \t\n**Title**"), [headline(&["^Title"])]);
    assert_eq!(
        blocks("Text\n\n# Label"),
        [text(&["Text"]), Block::Free, label(&["Label"])]
    );
}

#[test]
fn a_mark_goes_with_the_next_one_like_it_on_its_line_and_stays_as_typed_without() {
    for (typed, pieces) in [
        ("a `b` c", vec!["a ", "`b", " c"]),
        ("a `b c", vec!["a `b c"]),
        ("a `b` c` d", vec!["a ", "`b", " c` d"]),
        ("a **b c", vec!["a **b c"]),
        ("a **b** c** d", vec!["a ", "^b", " c** d"]),
        ("a **b\nc** d", vec!["a **b"]),
        ("a `b\nc` d", vec!["a `b"]),
        ("a **** b", vec!["a **** b"]),
        ("a `` b", vec!["a `` b"]),
        ("a ****b** c", vec!["a ****b** c"]),
        ("a ``b` c", vec!["a ``b` c"]),
        ("a ``b`c`", vec!["a ``b", "`c"]),
        ("a `**` b", vec!["a ", "`**", " b"]),
        ("a **b `c** d` e", vec!["a **b ", "`c** d", " e"]),
        ("a **b `c**` d** e", vec!["a ", "^b ", "`c**", "^ d", " e"]),
        ("a ** b ** c", vec!["a ", "^ b ", " c"]),
        ("a *b* _c_ c", vec!["a *b* _c_ c"]),
        ("a\t`b\tc`", vec!["a    ", "`b    c"]),
    ] {
        assert_eq!(blocks(typed)[0], text(&pieces), "{typed}");
    }
    assert_eq!(blocks("****"), [as_typed("****")]);
    assert_eq!(blocks("``"), [as_typed("``")]);
    assert_eq!(blocks("**"), [as_typed("**")]);
}

#[test]
fn a_line_with_a_dash_a_star_a_dot_or_a_number_before_a_blank_is_an_item() {
    for (typed, mark, pieces) in [
        ("- One", "•", vec!["One"]),
        ("* One", "•", vec!["One"]),
        ("• One", "•", vec!["One"]),
        ("  \t-  \tOne", "•", vec!["One"]),
        ("1. One", "1.", vec!["One"]),
        (" 012. One", "012.", vec!["One"]),
        ("123456789. One", "123456789.", vec!["One"]),
        ("- **a** `b`", "•", vec!["^a", " ", "`b"]),
        ("* **Before**", "•", vec!["^Before"]),
        ("- # One", "•", vec!["# One"]),
        ("- - One", "•", vec!["- One"]),
        ("- One\ttwo", "•", vec!["One    two"]),
    ] {
        assert_eq!(blocks(typed), [item(mark, &pieces)], "{typed}");
        assert_eq!(below(typed), [item(mark, &pieces)], "{typed}");
    }
}

#[test]
fn what_is_only_nearly_an_item_is_text() {
    for typed in [
        "-One",
        "-",
        "1.",
        "1.5 times",
        "1) One",
        "1 One",
        ". One",
        "1234567890. One",
        "– One",
        "+ One",
        "١. One",
        "-\u{a0}One",
    ] {
        assert_eq!(blocks(typed), [as_typed(typed)], "{typed}");
    }
    assert_eq!(blocks("- \t"), [as_typed("-")]);
}

#[test]
fn a_block_has_its_lines_as_typed_without_the_two_around_them() {
    for (typed, lines) in [
        ("```\nlet a = 1;\n```", "let a = 1;"),
        ("```rust\r\nlet a = 1;\r\n```\r\n", "let a = 1;"),
        ("``` rust `x` **y**\nlet a = 1;\n```  ", "let a = 1;"),
        (
            "```\n\ta **b** `c` \n\n\n# d\n- e\n ```\n```",
            "    a **b** `c` \n\n\n# d\n- e\n ```",
        ),
        ("```\n```rust\n```", "```rust"),
        ("```\n\n```", ""),
    ] {
        assert_eq!(blocks(typed), [code(lines)], "{typed}");
        assert_eq!(below(typed), [code(lines)], "{typed}");
    }
    let two = "```\na\n```\nText\n```\nb\n```\n**Label**";
    assert_eq!(
        blocks(two),
        [code("a"), text(&["Text"]), code("b"), label(&["^Label"])]
    );
}

#[test]
fn a_block_without_an_end_or_a_line_is_shown_as_typed_and_what_follows_is_read() {
    let open = "```rust `a`\tb \n- `One`\n\n**Label**\n```sh";
    let expected = [
        as_typed("```rust `a`    b"),
        item("•", &["`One"]),
        Block::Free,
        label(&["^Label"]),
        as_typed("```sh"),
    ];
    assert_eq!(blocks(open), expected);
    assert_eq!(blocks("```"), [as_typed("```")]);
    assert_eq!(
        blocks("```rust\n``` \n**a**"),
        [as_typed("```rust"), as_typed("```"), label(&["^a"])]
    );
    assert_eq!(
        blocks("```\na\n```\n```\nb"),
        [code("a"), as_typed("```"), as_typed("b")]
    );
    // One that starts further in is none.
    assert_eq!(
        blocks(" ```\na\n```"),
        [as_typed(" ```"), as_typed("a"), as_typed("```")]
    );
}

#[test]
fn links_pictures_tables_and_html_are_as_typed() {
    for typed in [
        "[Next step](https://example.com)",
        "![A picture](https://example.com/a.png)",
        "| a | b |",
        "| --- | --- |",
        "<b>bold</b> <img src=x>",
        "https://example.com",
        "> quoted",
        "---",
        "~~~",
        "- [ ] todo",
    ] {
        let expected = match typed.strip_prefix("- ") {
            Some(todo) => item("•", &[todo]),
            None => as_typed(typed),
        };
        assert_eq!(blocks(typed), [expected], "{typed}");
    }
}

#[test]
fn a_run_of_blank_lines_is_free_room_between_two_lines_and_nowhere_else() {
    assert_eq!(
        blocks("\n\nOne\n\n \t\n\nTwo\nThree\n \n"),
        [
            text(&["One"]),
            Block::Free,
            text(&["Two"]),
            text(&["Three"])
        ]
    );
    // A no-break space is no blank, and stands as its number.
    assert_eq!(blocks("\u{a0}"), [as_typed("\u{a0}")]);
    assert_eq!(blocks(""), []);
}

#[test]
fn a_carriage_return_counts_only_away_from_a_line_break() {
    assert_eq!(
        blocks("**a**\r\n\r\n- b\r"),
        [headline(&["^a"]), Block::Free, item("•", &["b"])]
    );
    assert_eq!(blocks("a\rb"), [as_typed("a\rb")]);
    // One belongs to the break.
    assert_eq!(blocks("a\r\r\nb")[0], as_typed("a\r"));
}

/// In a block they do count.
#[test]
fn in_a_block_blanks_at_the_end_of_a_line_and_blank_lines_stay() {
    assert_eq!(blocks("```\na  \nb\n```"), [code("a  \nb")]);
    assert_eq!(blocks("```\na\n\n\nb\n```"), [code("a\n\n\nb")]);
}

#[test]
fn a_screen_reader_is_told_the_words_without_the_marks_that_were_read() {
    let all = "**The `a` **is** new.**\n\n\n# Before\nIt was **old**, `b` and **c.\n  - One\n\
        2. `Two`\n\n```rust\n\tlet a;\u{202e}\n\n**d**\n```\n[x](y)\u{202e}\n";
    let expected = "The a is new.\n\nBefore\nIt was old, b and **c.\n• One\n\
        2. Two\n\n    let a;[U+202E]\n\n**d**\n[x](y)[U+202E]";
    assert_eq!(told_of(&blocks(all)), expected);
}

/// Texts of marks, letters, blanks and breaks.
fn marked() -> impl Strategy<Value = String> {
    let part = prop::sample::select(vec![
        "**", "*", "`", "``", "```", "#", "##", "-", "•", "1.", " ", " ", "\t", "\n", "\n", "\n\n",
        "a", "b", "é",
    ]);
    prop::collection::vec(part, 0..40).prop_map(|parts| parts.concat())
}

/// Whether a line could start a block.
fn has_fence(text: &str) -> bool {
    text.split('\n').any(|line| line.starts_with(FENCE))
}

fn letters(text: &str) -> String {
    text.chars().filter(|c| c.is_alphabetic()).collect()
}

proptest! {
    #[test]
    fn every_letter_is_there_in_its_order(text in marked()) {
        // What stands after the first three backticks of a block isn't shown.
        let bare = |line: &str| {
            let is_fence = line.starts_with(FENCE);
            if is_fence { FENCE.to_owned() } else { line.to_owned() }
        };
        let text = text.split('\n').map(bare).collect::<Vec<_>>().join("\n");
        let told = told_of(&blocks(&text));
        prop_assert_eq!(letters(&told), letters(&text));
        // Nothing but marks and blanks is left out, and only `•` is new.
        let mut typed = text.chars();
        for c in told.chars().filter(|c| !matches!(c, '•' | ' ' | '\n')) {
            prop_assert!(typed.any(|typed| typed == c), "{:?} of {:?}", c, text);
        }
    }

    #[test]
    fn carriage_returns_before_the_breaks_change_nothing(text in marked()) {
        prop_assert_eq!(blocks(&text.replace('\n', "\r\n")), blocks(&text));
    }

    #[test]
    fn without_a_block_blanks_at_the_ends_and_more_blank_lines_change_nothing(text in marked()) {
        prop_assume!(!has_fence(&text));
        let expected = blocks(&text);
        prop_assert_eq!(blocks(&text.replace('\n', " \t\n")), expected.clone());
        prop_assert_eq!(blocks(&text.replace("\n\n", "\n\n \n\n")), expected.clone());
        prop_assert_eq!(blocks(&format!("\n \n{text}\n\n")), expected);
    }
}

/// The time goes with the length. Were each start of a block or pair looked up to the end of the
/// text, this would take minutes.
#[test]
fn a_long_text_of_nothing_but_marks_is_read_at_once() {
    let start = Instant::now();
    for part in ["```a\n", "`", "**", "`**", "** `", "- ", "\n", "#", "1"] {
        let text = part.repeat(1_000_000 / part.len());
        assert!(blocks(&text).len() <= text.len());
    }
    assert!(start.elapsed() < Duration::from_secs(20));
}

/// Each with the text of a message and what it is.
fn assert_message(all: &[(&str, Vec<Block>)]) {
    for (text, expected) in all {
        assert_eq!(message(text), *expected, "{text:?}");
    }
}

#[test]
fn lines_of_a_paragraph_and_of_an_item_go_on_after_one_blank() {
    assert_message(&[
        ("One\ntwo\nthree", vec![as_typed("One two three")]),
        // The blanks around the break go, and those at the start stay.
        (
            "  One \t\n \t two  \r\n   three ",
            vec![as_typed("  One two three")],
        ),
        ("- One\n  two\nthree", vec![item("•", &["One two three"])]),
        (
            "10. One\n    two",
            vec![item("10.", &["One"]), as_typed("    two")],
        ),
        // Marks are read after the lines are joined.
        ("a `long\nname` b", vec![text(&["a ", "`long name", " b"])]),
        ("- **One\n  two** b", vec![item("•", &["^One two", " b"])]),
        ("a **b\nc", vec![as_typed("a **b c")]),
        // What a line is, is known before: neither of these is a label or an item.
        ("**One\ntwo**", vec![text(&["^One two"])]),
        ("-\nOne", vec![as_typed("- One")]),
        ("One\n#\ntwo", vec![as_typed("One # two")]),
        ("1.\nOne", vec![as_typed("1. One")]),
    ]);
}

#[test]
fn a_break_stays_before_whatever_is_no_text() {
    assert_message(&[
        (
            "One\n\ntwo",
            vec![as_typed("One"), Block::Free, as_typed("two")],
        ),
        (
            "One\n- two\n* three",
            vec![as_typed("One"), item("•", &["two"]), item("•", &["three"])],
        ),
        ("One\n  2. two", vec![as_typed("One"), item("2.", &["two"])]),
        (
            "One\n**Two**\nthree",
            vec![as_typed("One"), label(&["^Two"]), as_typed("three")],
        ),
        (
            "- One\n## Two\nthree",
            vec![item("•", &["One"]), label(&["Two"]), as_typed("three")],
        ),
        (
            "One\n```\ntwo\n  three\n```\nfour",
            vec![as_typed("One"), code("two\n  three"), as_typed("four")],
        ),
        // A block without an end or a line.
        (
            "One\n```rust\ntwo\nthree",
            vec![as_typed("One"), as_typed("```rust"), as_typed("two three")],
        ),
        (
            "One\n```\n```\ntwo",
            vec![
                as_typed("One"),
                as_typed("```"),
                as_typed("```"),
                as_typed("two"),
            ],
        ),
    ]);
}

#[test]
fn a_line_that_starts_with_four_blanks_or_a_tab_stands_by_itself_unless_it_is_an_item() {
    assert_message(&[
        (
            "One\n    two\nthree\nfour",
            vec![as_typed("One"), as_typed("    two"), as_typed("three four")],
        ),
        (
            "One\n\ttwo\n\tthree",
            vec![as_typed("One"), as_typed("    two"), as_typed("    three")],
        ),
        (
            "- One\n    two `b`",
            vec![item("•", &["One"]), text(&["    two ", "`b"])],
        ),
        (
            "One\n    - two\n  three",
            vec![as_typed("One"), item("•", &["two three"])],
        ),
        ("One\n   two", vec![as_typed("One two")]),
    ]);
}

#[test]
fn a_paragraph_keeps_its_breaks_if_each_line_starts_with_one_word_and_a_colon() {
    let refs = [as_typed("Refs: one"), as_typed("Co-Authored-By: two <a@b>")];
    assert_message(&[
        ("Refs: one\nCo-Authored-By: two <a@b>", refs.to_vec()),
        ("- a\n\nRefs: one\nCo-Authored-By: two <a@b>\n- b", {
            let [one, two] = refs.clone();
            vec![item("•", &["a"]), Block::Free, one, two, item("•", &["b"])]
        }),
        (
            "One:\nTwo:\tthree",
            vec![as_typed("One:"), as_typed("Two:    three")],
        ),
        // One line is not enough, wherever it is.
        (
            "Note: one\ntwo\nthree",
            vec![as_typed("Note: one two three")],
        ),
        (
            "One\nNote: two\nthree",
            vec![as_typed("One Note: two three")],
        ),
        (
            "One\ntwo\nNote: three",
            vec![as_typed("One two Note: three")],
        ),
        // These start with no such word.
        ("a: one\n: two", vec![as_typed("a: one : two")]),
        ("a: one\nb:two", vec![as_typed("a: one b:two")]),
        ("a: one\nb c: two", vec![as_typed("a: one b c: two")]),
        // Never in an item.
        ("- a: one\n  b: two", vec![item("•", &["a: one b: two"])]),
        ("- a: one\nb: two", vec![item("•", &["a: one b: two"])]),
    ]);
}

#[test]
fn the_first_line_of_a_message_is_no_headline() {
    assert_message(&[
        ("**One**\ntwo", vec![label(&["^One"]), as_typed("two")]),
        ("\n# One", vec![label(&["One"])]),
        ("", vec![]),
        (" \n\n", vec![]),
    ]);
}

proptest! {
    /// But for the marks that were read.
    #[test]
    fn no_letter_of_a_message_is_lost_and_no_two_lines_run_together(
        // Each line has a letter at both its ends, so that they are told apart.
        lines in prop::collection::vec("[a-c]([a-c *`:]{0,9}[a-c])?|- [a-c]{1,3}|    [a-c]|", 0..12)
    ) {
        let text = lines.join("\n");
        let told = told_of(&message(&text));
        prop_assert_eq!(letters(&told), letters(&text));
        let words = |text: &str| {
            let text = text.replace(['*', '`', '•', '-'], "");
            text.split_whitespace().map(str::to_owned).collect::<Vec<_>>()
        };
        prop_assert_eq!(words(&told), words(&text));
    }

    #[test]
    fn whatever_marks_a_message_has_every_letter_is_there(text in marked()) {
        prop_assume!(!has_fence(&text));
        prop_assert_eq!(letters(&told_of(&message(&text))), letters(&text));
        prop_assert_eq!(message(&text.replace('\n', " \t\r\n")), message(&text));
    }
}

#[test]
fn a_long_message_is_read_at_once() {
    let start = Instant::now();
    for part in [
        "```a\n", "a: \n", "a\n", "a: ", "- \n", "- a\n", "`\n", "**\n", "    a\n", "\n",
    ] {
        let text = part.repeat(1_000_000 / part.len());
        assert!(message(&text).len() <= text.len());
    }
    assert!(start.elapsed() < Duration::from_secs(20));
}
