use crate::model::QualifiedName;

/// Whether this Function's name stands in the text of another one, as a word (D-201).
///
/// Time is that of one pass over the text, whatever is in it: a name is short.
pub(super) fn is_named_in(text: &str, function: &QualifiedName) -> bool {
    called_name(function).is_some_and(|name| stands_in(text, name))
}

/// What a call of the Function says: the last part of its name, without the number of a second one
/// of that name and without `r#`. None if nothing in it can be a word.
fn called_name(function: &QualifiedName) -> Option<&str> {
    let name = function.as_str();
    let ends = ["::", "."].map(|sign| name.rfind(sign).map_or(0, |at| at + sign.len()));
    let last = &name[ends[0].max(ends[1])..];
    let last = match last.rsplit_once('#') {
        Some((name, number)) if !name.is_empty() && is_number(number) => name,
        _ => last,
    };
    let last = last.strip_prefix("r#").unwrap_or(last);
    last.contains(is_of_word).then_some(last)
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether the name is there with nothing of a word right before or behind it.
fn stands_in(text: &str, name: &str) -> bool {
    let is_free = |next: Option<char>| !next.is_some_and(is_of_word);
    let mut before = None;
    text.char_indices().any(|(at, letter)| {
        let starts = is_free(before);
        before = Some(letter);
        let behind = text[at..].strip_prefix(name).filter(|_| starts);
        behind.is_some_and(|behind| is_free(behind.chars().next()))
    })
}

fn is_of_word(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '_' | '$')
}
