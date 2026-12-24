//! The syntax tree of a File, unless its text was made to be costly (D-77).

use std::ops::ControlFlow;

use tree_sitter::{ParseOptions, ParseState, Parser, Tree};

/// The parser calls back once in so many steps.
const STEPS_BETWEEN_CALLS: usize = 100;
/// Each step adds one to a debt, and each new token pays off so many.
const PAID_BY_A_TOKEN: usize = 3;
/// A File with a higher debt is given up. Sound ones come to 56,000 at most, and some broken
/// ones would take all the memory there is.
const HIGHEST_DEBT: usize = 100_000;

/// None if the File was given up.
pub(super) fn parse(bytes: &[u8]) -> Option<Tree> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .ok()?;
    let tokens = tokens(bytes);
    let (mut read, mut debt) = (0, 0_usize);
    let mut count = |state: &ParseState| {
        let at = state.current_byte_offset();
        let now = tokens.partition_point(|start| *start < at).max(read);
        // At the end of the text the tree is put in order, which takes steps and no tokens.
        if now < tokens.len() {
            debt = (debt + STEPS_BETWEEN_CALLS).saturating_sub(PAID_BY_A_TOKEN * (now - read));
        }
        read = now;
        if debt > HIGHEST_DEBT {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = ParseOptions::new().progress_callback(&mut count);
    let mut rest = |at: usize, _| bytes.get(at..).unwrap_or_default();
    parser.parse_with_options(&mut rest, None, Some(options))
}

/// Where each token starts, about as Rust has it. A word is one, and so is a string and any
/// other byte. Spaces and comments are none, or they could pay for what stands beside them.
fn tokens(bytes: &[u8]) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut at = 0;
    while let Some(rest) = bytes.get(at..).filter(|rest| !rest.is_empty()) {
        let (length, is_token) = match rest {
            [b'/', b'/', ..] => (until(rest, |byte| byte == b'\n'), false),
            [b'/', b'*', ..] => (block_comment(rest), false),
            [b'"', ..] => (string(rest), true),
            [byte, ..] if byte.is_ascii_whitespace() => (1, false),
            [byte, ..] if in_a_word(*byte) => (until(rest, |byte| !in_a_word(byte)), true),
            _ => (1, true),
        };
        if is_token {
            starts.push(at);
        }
        at += length;
    }
    starts
}

fn in_a_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii()
}

fn until(bytes: &[u8], ends: impl Fn(u8) -> bool) -> usize {
    let end = bytes.iter().position(|byte| ends(*byte));
    end.unwrap_or(bytes.len())
}

/// The length of a comment that can hold others.
fn block_comment(bytes: &[u8]) -> usize {
    let (mut at, mut depth) = (0, 0_usize);
    while let Some(pair) = bytes.get(at..at + 2) {
        match pair {
            b"/*" => depth += 1,
            b"*/" => depth = depth.saturating_sub(1),
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return at;
        }
    }
    bytes.len()
}

/// The length of a string, with its quotes.
fn string(bytes: &[u8]) -> usize {
    let mut at = 1;
    while let Some(byte) = bytes.get(at) {
        match byte {
            b'"' => return at + 1,
            b'\\' => at += 2,
            _ => at += 1,
        }
    }
    bytes.len()
}

#[cfg(test)]
mod tests {
    use super::tokens;

    /// The start of each token, by what stands there.
    fn starts(text: &str) -> Vec<&str> {
        let starts = tokens(text.as_bytes()).into_iter();
        starts
            .map(|at| text[at..].split(' ').next().unwrap())
            .collect()
    }

    #[test]
    fn a_word_a_string_and_any_other_byte_is_a_token_and_a_space_or_a_comment_is_none() {
        for (text, expected) in [
            ("", vec![]),
            ("fn a_b1 é_é 12", vec!["fn", "a_b1", "é_é", "12"]),
            ("; - \t\r\n ;", vec![";", "-", ";"]),
            ("-- >", vec!["--", "-", ">"]),
            ("a // b c\n d", vec!["a", "d"]),
            ("a // b c", vec!["a"]),
            ("a /* b /* c */ d */ e", vec!["a", "e"]),
            ("a /* b /* c */ d", vec!["a"]),
            ("a /*/ b */ c", vec!["a", "c"]),
            ("a / * b", vec!["a", "/", "*", "b"]),
            (r#"a "b c" d"#, vec!["a", "\"b", "d"]),
            (r#"a "b \" c \\" d"#, vec!["a", "\"b", "d"]),
            (r#"a "b c"#, vec!["a", "\"b"]),
            ("a \"b \\", vec!["a", "\"b"]),
        ] {
            assert_eq!(starts(text), expected, "{text}");
        }
    }
}
