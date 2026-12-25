//! Names come from the text of a Repository and can hold any character (D-85).

/// The name with a sign for each character that can't be seen or that steers text, so that it
/// stays on its line and reads in its own order.
pub(super) fn as_signs(name: &str) -> String {
    let sign = |c| if is_mark(c) { '\u{FFFD}' } else { c };
    name.chars().map(sign).collect()
}

/// The name with the number of each such character, such as `[U+202E]`, so that it never reads
/// like the name without it.
pub(super) fn as_numbers(name: &str) -> String {
    let number = |c| {
        if is_mark(c) { number(c) } else { c.to_string() }
    };
    name.chars().map(number).collect()
}

/// The number of a character, such as `[U+202E]`.
pub(crate) fn number(c: char) -> String {
    format!("[U+{:04X}]", u32::from(c))
}

/// Whether it is a control character, one of the two separators of lines, or one that Unicode
/// calls default ignorable, which the ones that turn text around are too.
pub(crate) fn is_mark(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{AD}'
                | '\u{34F}'
                | '\u{61C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180B}'..='\u{180F}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF0}'..='\u{FFF8}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E0FFF}'
        )
}
