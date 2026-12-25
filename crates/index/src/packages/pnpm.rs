//! What a `pnpm-workspace.yaml` and a `package.json` say about Packages.

use saphyr_parser::{Event, Parser, ScalarStyle};

use super::folders::Listed;
use super::problems::Reason;
use super::text_of;

/// The key of the members in a workspace file.
const MEMBERS: &str = "packages";

/// The name in a `package.json`, or none if it has none that is a text.
pub(super) fn name(bytes: Option<&[u8]>) -> Result<Option<String>, Reason> {
    let text = text_of(bytes)?;
    // Some editors put a byte order mark in front, which npm and pnpm drop too.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let manifest: serde_json::Value = serde_json::from_str(text).map_err(|_| Reason::NotParsed)?;
    let name = manifest.get("name").and_then(serde_json::Value::as_str);
    Ok(name.map(str::to_owned))
}

/// The members that a workspace file lists, or none if they are no list. A file that names no
/// members has an empty list.
pub(super) fn members(bytes: Option<&[u8]>) -> Result<Option<Listed>, Reason> {
    let mut events = Events(Parser::new_from_str(text_of(bytes)?));
    let mut members = None;
    // What comes first is the start of the file.
    events.next()?;
    if matches!(events.next()?, Event::DocumentStart(_)) {
        match events.next()? {
            Event::MappingStart(..) => loop {
                match events.next()? {
                    Event::MappingEnd => break,
                    Event::Scalar(key, ..) if key == MEMBERS => {
                        // A key that is there twice is a mistake to YAML.
                        if members.replace(events.list()?).is_some() {
                            return Err(Reason::NotParsed);
                        }
                    }
                    key => {
                        events.pass_over(&key)?;
                        let value = events.next()?;
                        events.pass_over(&value)?;
                    }
                }
            },
            nothing if is_null(&nothing) => {}
            other => {
                events.pass_over(&other)?;
                members = Some(None);
            }
        }
        // The end of the document, and then of the file: pnpm takes one document.
        events.next()?;
        if events.next()? != Event::StreamEnd {
            return Err(Reason::NotParsed);
        }
    }
    Ok(members.unwrap_or_else(|| Some(Listed::default())))
}

/// The events of a YAML file, one at a time. The parser has no limit on lists inside lists, and its
/// `load` calls itself for each, so nothing here does either (D-87).
struct Events<'a>(Parser<'a, saphyr_parser::StrInput<'a>>);

impl<'a> Events<'a> {
    fn next(&mut self) -> Result<Event<'a>, Reason> {
        match self.0.next_event() {
            Some(Ok((event, _))) => Ok(event),
            Some(Err(_)) | None => Err(Reason::NotParsed),
        }
    }

    /// Goes to the end of the value that started with this event.
    fn pass_over(&mut self, start: &Event<'a>) -> Result<(), Reason> {
        let mut open = change_in_depth(start);
        while open > 0 {
            open += change_in_depth(&self.next()?);
        }
        Ok(())
    }

    /// The texts of the list that comes next. None if it is no list.
    fn list(&mut self) -> Result<Option<Listed>, Reason> {
        let mut listed = Listed::default();
        match self.next()? {
            Event::SequenceStart(..) => {}
            nothing if is_null(&nothing) => return Ok(Some(listed)),
            other => {
                self.pass_over(&other)?;
                return Ok(None);
            }
        }
        loop {
            match self.next()? {
                Event::SequenceEnd => return Ok(Some(listed)),
                Event::Scalar(text, ..) => listed.patterns.push(text.into_owned()),
                other => {
                    self.pass_over(&other)?;
                    listed.not_text += 1;
                }
            }
        }
    }
}

/// How many lists and mappings an event opens, or closes if it is less than 0.
fn change_in_depth(event: &Event<'_>) -> isize {
    match event {
        Event::SequenceStart(..) | Event::MappingStart(..) => 1,
        Event::SequenceEnd | Event::MappingEnd => -1,
        _ => 0,
    }
}

/// Whether it is a value that is not there, as YAML writes it. In quotes it is a text.
fn is_null(event: &Event<'_>) -> bool {
    matches!(event, Event::Scalar(text, ScalarStyle::Plain, ..)
        if matches!(&**text, "" | "~" | "null" | "Null" | "NULL"))
}
