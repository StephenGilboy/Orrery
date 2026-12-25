//! Names come from the text of a Repository and can hold any character (D-85).

/// The name with a sign for each character that can't be seen or that steers text, so that it
/// stays on its line and reads in its own order.
pub(super) fn as_signs(name: &str) -> String {
    let sign = |c| if is_mark(c) { '\u{FFFD}' } else { c };
    name.chars().map(sign).collect()
}

/// Whether it is a control character, one of the two separators of lines, or one that Unicode
/// calls default ignorable, which the ones that turn text around are too.
fn is_mark(c: char) -> bool {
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
