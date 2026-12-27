use service::api::Message;

use super::*;

fn cut_of(body: &str) -> (Vec<(Option<Heading>, String)>, usize) {
    cut(&Message::read(format!("Title\n\n{body}").as_bytes()).sections)
}

#[test]
fn the_limit_is_for_all_sections_together_and_every_letter_counts_as_one() {
    for (more, shown, missing) in [
        (MOST - 1, MOST - 1, 0),
        (MOST, MOST, 0),
        (MOST + 1, MOST, 1),
        (MOST + 500, MOST, 500),
    ] {
        let (parts, beyond) = cut_of(&"é".repeat(more));
        assert_eq!((parts.len(), beyond), (1, missing));
        assert_eq!(parts[0].1, "é".repeat(shown));
    }
    let (parts, missing) = cut_of(&format!("{}\nWhy\n{}", "é".repeat(MOST - 2), "ab€d"));
    let why = (Some(Heading::Why), "ab".to_owned());
    assert_eq!((&parts[1], missing), (&why, 2));
}

#[test]
fn a_section_beyond_the_limit_is_not_there_with_its_heading_and_all_of_it_counts() {
    let first = "a".repeat(MOST);
    let (parts, missing) = cut_of(&format!("{first}\nWhy\nbcd\nTests\ne"));
    assert_eq!((parts.len(), missing), (1, 4));
}

#[test]
fn blank_lines_at_the_end_of_a_section_do_not_count_and_a_heading_alone_is_there() {
    let first = "a".repeat(MOST);
    let (parts, missing) = cut_of(&format!("{first}\n \t\r\n\nWhy\n\n\n"));
    let why = (Some(Heading::Why), String::new());
    assert_eq!((parts, missing), (vec![(None, first), why], 0));
    assert_eq!(cut_of("Why").0.len(), 1);
    assert_eq!(cut_of("").0.len(), 0);
}

#[test]
fn a_blank_that_stands_as_its_number_is_no_end() {
    assert_eq!(cut_of("a\u{a0}\n").0, [(None, "a\u{a0}".to_owned())]);
}
