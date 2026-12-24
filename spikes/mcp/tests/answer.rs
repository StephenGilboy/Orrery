//! How long an answer is, and what it looks like.
#![cfg(test)]

use orrery_ping::answer::answer;

#[test]
fn given_no_more_bytes_than_the_text_has_when_answered_then_it_is_the_text() {
    for bytes in [0, 1, 4, 5] {
        assert_eq!(answer("hello", bytes), "hello");
    }
}

#[test]
fn given_any_number_above_that_when_answered_then_it_has_exactly_that_many_bytes() {
    for bytes in 7..400 {
        let text = answer("né 🪐", bytes);
        assert_eq!(text.len(), bytes.max("né 🪐".len()));
        assert!(text.starts_with("né 🪐"));
    }
}

#[test]
fn given_room_for_an_end_when_answered_then_it_ends_with_it() {
    assert_eq!(answer("ab", 6), "ab\nEND");
    assert_eq!(answer("ab", 5), "ab\nEN");
    assert_eq!(answer("ab", 3), "ab\n");
}

#[test]
fn given_a_long_answer_when_read_then_its_lines_are_numbered_from_one() {
    let text = answer("two", 100_000);
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "two");
    for (number, line) in lines[1..lines.len() - 2].iter().enumerate() {
        assert_eq!(
            *line,
            format!("line {:07} of the filler, here to be counted", number + 1)
        );
    }
    assert_eq!(lines.last(), Some(&"END"));
}
