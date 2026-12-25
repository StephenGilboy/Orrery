//! What `orrery-mcp check` says of the Claude app's settings (D-100). It only reads them.
//!
//! They can hold the keys of other servers. So a report holds fixed sentences, a line and a
//! column, a count, and the paths of the file and of this program, and nothing else.

use std::collections::HashSet;
use std::fmt;
use std::fs::{File, metadata};
use std::io::{self, ErrorKind, Read};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

/// Where the Claude app keeps its settings, below the home folder (D-72).
pub const SETTINGS: &str = "Library/Application Support/Claude/claude_desktop_config.json";

const SERVERS: &str = "mcpServers";
const ORRERY: &str = "orrery";
/// Bytes. Settings have a few thousand.
const LIMIT: u64 = 10_000_000;

/// What there is to say. Its text is for a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    settings: PathBuf,
    program: String,
    /// How many servers there are besides Orrery, if that can be told.
    others: Option<usize>,
    gaps: Vec<Gap>,
    /// None if there is no one place, or no need.
    place: Option<Place>,
}

/// One thing that keeps the Claude app from starting this program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gap {
    NoFile,
    NotAFile,
    Unreadable(ErrorKind),
    TooLarge,
    Empty,
    ByteOrderMark,
    NotJson { line: usize, column: usize },
    NotAnObject,
    NoServers,
    ServersTwice,
    ServersNotAnObject,
    BesideServers,
    NoEntry,
    EntryTwice,
    AnotherTwice,
    EntryNotAnObject,
    NoCommand,
    NotAFullPath,
    NotThere,
    AnotherProgram,
    Arguments,
    Environment,
    MoreFields,
}

/// Where the lines to paste go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// They are all that the file will hold.
    WholeFile,
    /// The file has no `mcpServers` yet.
    TopLevel { more_follows: bool },
    /// It has, without Orrery.
    AmongServers { more_follows: bool },
    /// The entry that is there is wrong.
    OfTheOld,
}

/// Compares these settings with what starts this program, given by its full path.
pub fn check(settings: &Path, program: &str) -> Report {
    let mut report = Report {
        settings: settings.to_owned(),
        program: program.to_owned(),
        others: None,
        gaps: Vec::new(),
        place: None,
    };
    match read(settings) {
        Err(gap) => {
            if gap == Gap::Empty {
                report.others = Some(0);
                report.place = Some(Place::WholeFile);
            }
            report.gaps.push(gap);
        }
        Ok(top) => report.look_at(&top),
    }
    report
}

impl Report {
    /// Whether the Claude app will start this program when it is next opened.
    pub fn is_ready(&self) -> bool {
        self.gaps.is_empty()
    }

    fn look_at(&mut self, top: &Pairs) {
        let blocks: Vec<_> = named(top, SERVERS).collect();
        let objects: Vec<_> = blocks.iter().filter_map(|block| block.pairs()).collect();
        let entries: Vec<_> = objects
            .iter()
            .flat_map(|servers| named(servers, ORRERY))
            .collect();
        let beside = named(top, ORRERY).next().is_some();
        let mut others: Vec<_> = objects.iter().flat_map(|servers| *servers).collect();
        others.retain(|(name, _)| name != ORRERY);
        let names: HashSet<_> = others.iter().map(|(name, _)| name).collect();
        let another_twice = names.len() < others.len();
        for (is, gap) in [
            (blocks.is_empty(), Gap::NoServers),
            (blocks.len() > 1, Gap::ServersTwice),
            (objects.len() < blocks.len(), Gap::ServersNotAnObject),
            (beside, Gap::BesideServers),
            (!objects.is_empty() && entries.is_empty(), Gap::NoEntry),
            (entries.len() > 1, Gap::EntryTwice),
            (another_twice, Gap::AnotherTwice),
        ] {
            if is {
                self.gaps.push(gap);
            }
        }
        if let Some(entry) = entries.last() {
            self.gaps.extend(gaps_of(entry, Path::new(&self.program)));
        }
        if blocks.is_empty() || objects.len() == 1 {
            self.others = Some(others.len());
        }
        self.place = match (&blocks[..], &objects[..], &entries[..]) {
            _ if beside || another_twice || self.gaps.is_empty() => None,
            ([], ..) => Some(Place::TopLevel {
                more_follows: !top.is_empty(),
            }),
            ([_], [servers], []) => Some(Place::AmongServers {
                more_follows: !servers.is_empty(),
            }),
            ([_], [_], [_]) => Some(Place::OfTheOld),
            _ => None,
        };
    }
}

fn read(settings: &Path) -> Result<Pairs, Gap> {
    let unreadable = |error: io::Error| match error.kind() {
        ErrorKind::NotFound => Gap::NoFile,
        kind => Gap::Unreadable(kind),
    };
    // To open a pipe would wait until somebody writes to it.
    if !metadata(settings).map_err(unreadable)?.is_file() {
        return Err(Gap::NotAFile);
    }
    let mut text = Vec::new();
    let file = File::open(settings).map_err(unreadable)?;
    let read = file.take(LIMIT + 1).read_to_end(&mut text);
    if read.map_err(unreadable)? as u64 > LIMIT {
        return Err(Gap::TooLarge);
    }
    if text.iter().all(u8::is_ascii_whitespace) {
        return Err(Gap::Empty);
    }
    if text.starts_with("\u{feff}".as_bytes()) {
        return Err(Gap::ByteOrderMark);
    }
    // It refuses some texts that the app's parser takes, such as one with 1e999, and none the
    // other way round. Its words can hold a piece of the text, so only the place is taken.
    match serde_json::from_slice(&text) {
        Ok(Json::Object(top)) => Ok(top),
        Ok(_) => Err(Gap::NotAnObject),
        Err(error) => Err(Gap::NotJson {
            line: error.line(),
            column: in_characters(&text, error.line(), error.column()),
        }),
    }
}

/// The column of an error, which is given in bytes, as an editor counts it.
fn in_characters(text: &[u8], line: usize, column: usize) -> usize {
    let lines = text.split(|byte| *byte == b'\n');
    let line = lines.skip(line.saturating_sub(1)).map(|line| {
        let before = &line[..column.min(line.len())];
        String::from_utf8_lossy(before).chars().count()
    });
    line.take(1).sum::<usize>().max(1)
}

fn gaps_of(entry: &Json, program: &Path) -> Vec<Gap> {
    let Some(fields) = entry.pairs() else {
        return vec![Gap::EntryNotAnObject];
    };
    let last = |name| named(fields, name).last();
    let command = match last("command") {
        Some(Json::Text(command)) => gap_of_command(Path::new(command), program),
        _ => Some(Gap::NoCommand),
    };
    let arguments = !matches!(last("args"), None | Some(Json::List { empty: true }));
    let environment = last("env").is_some_and(|env| env.pairs().is_none_or(|all| !all.is_empty()));
    let known = ["command", "args", "env"].map(|name| usize::from(last(name).is_some()));
    let more = fields.len() > known.iter().sum();
    let rest = [
        arguments.then_some(Gap::Arguments),
        environment.then_some(Gap::Environment),
        more.then_some(Gap::MoreFields),
    ];
    command
        .into_iter()
        .chain(rest.into_iter().flatten())
        .collect()
}

/// Two paths of one file are the same program, so a link to it is right too.
fn gap_of_command(command: &Path, program: &Path) -> Option<Gap> {
    if !command.is_absolute() {
        return Some(Gap::NotAFullPath);
    }
    let file = |path| metadata(path).map(|file| (file.dev(), file.ino())).ok();
    match file(command) {
        None => Some(Gap::NotThere),
        found => (found != file(program)).then_some(Gap::AnotherProgram),
    }
}

type Pairs = Vec<(String, Json)>;

/// JSON as far as it matters here, with each pair of an object, also those with the same name:
/// the app's parser keeps the last of them, and the others are lost without a word.
///
/// It can hold keys, so it has no `Debug`.
enum Json {
    Object(Pairs),
    List { empty: bool },
    Text(String),
    Other,
}

impl Json {
    fn pairs(&self) -> Option<&Pairs> {
        match self {
            Self::Object(pairs) => Some(pairs),
            _ => None,
        }
    }
}

fn named<'a>(pairs: &'a Pairs, name: &'static str) -> impl Iterator<Item = &'a Json> {
    let named = pairs.iter().filter(move |(found, _)| found == name);
    named.map(|(_, value)| value)
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_any(Any)
    }
}

struct Any;

impl<'de> Visitor<'de> for Any {
    type Value = Json;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JSON")
    }

    fn visit_unit<E>(self) -> Result<Json, E> {
        Ok(Json::Other)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Json, E> {
        Ok(Json::Other)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Json, E> {
        Ok(Json::Other)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Json, E> {
        Ok(Json::Other)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Json, E> {
        Ok(Json::Other)
    }

    fn visit_str<E>(self, text: &str) -> Result<Json, E> {
        Ok(Json::Text(text.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut all: A) -> Result<Json, A::Error> {
        let mut empty = true;
        while all.next_element::<Json>()?.is_some() {
            empty = false;
        }
        Ok(Json::List { empty })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut all: A) -> Result<Json, A::Error> {
        let mut pairs = Vec::new();
        while let Some(pair) = all.next_entry()? {
            pairs.push(pair);
        }
        Ok(Json::Object(pairs))
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ready = if self.is_ready() {
            "Ready"
        } else {
            "Not ready"
        };
        let settings = self.settings.to_string_lossy();
        writeln!(
            f,
            "{ready}. The Claude app's settings: {}",
            plain(&settings)
        )?;
        if let Some(others) = self.others {
            writeln!(f, "Other servers in them: {others}")?;
        }
        if self.is_ready() {
            return writeln!(f, "They start this program: {}", plain(&self.program));
        }
        writeln!(f)?;
        for (number, gap) in (1..).zip(&self.gaps) {
            writeln!(f, "{number}. {gap}")?;
        }
        match self.place {
            Some(place) => {
                let command = serde_json::Value::from(self.program.as_str());
                writeln!(f, "\n{}\n\n{}\n", place.words(), place.lines(&command))
            }
            None => writeln!(f, "\nPut that right first, then run this again."),
        }
    }
}

/// A path can hold what a terminal takes for an order.
fn plain(path: &str) -> String {
    let shown = path
        .chars()
        .map(|c| if c.is_control() { '\u{fffd}' } else { c });
    shown.collect()
}

impl fmt::Display for Gap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoFile => {
                "There is no settings file. The Claude app makes one: in the app, open Settings, \
                 then Developer, then Edit Config. Quit the app after that."
            }
            Self::NotAFile => {
                "What is there is no ordinary file, so it was not opened. Find out what it is \
                 before you change it."
            }
            Self::Unreadable(why) => {
                return write!(
                    f,
                    "The file can't be read: {why}. See who may read it with ls -l."
                );
            }
            Self::TooLarge => {
                "The file is over 10 MB, which no settings are. Look at what it is before you \
                 change it."
            }
            Self::Empty => "The file is empty.",
            Self::ByteOrderMark => {
                "The file starts with a byte order mark, which JSON doesn't allow. Save it as \
                 UTF-8 without one."
            }
            Self::NotJson { line, column } => {
                return write!(
                    f,
                    "The file is not valid JSON, at or just before line {line}, column {column}. \
                     Often a comma is missing there, or there is one too many. Nothing else can \
                     be checked until that is put right."
                );
            }
            Self::NotAnObject => {
                "The file holds no JSON object. It has to start with { and end with }."
            }
            Self::NoServers => "There is no \"mcpServers\", and so no entry for Orrery.",
            Self::ServersTwice => {
                "\"mcpServers\" stands there more than once, and only the last one counts. Move \
                 all servers into one."
            }
            Self::ServersNotAnObject => {
                "\"mcpServers\" is no JSON object. After its colon there have to be { and }, with \
                 the servers between them."
            }
            Self::BesideServers => {
                "An \"orrery\" stands beside \"mcpServers\", where the app doesn't look. Take it \
                 out."
            }
            Self::NoEntry => "There is no entry for Orrery in \"mcpServers\".",
            Self::EntryTwice => "There is more than one entry for Orrery. Keep one.",
            Self::AnotherTwice => {
                "The name of another server stands there more than once, and only the last one \
                 counts. Rename one of them, or take out the one you don't need."
            }
            Self::EntryNotAnObject => "The entry for Orrery is no JSON object.",
            Self::NoCommand => "The entry for Orrery has no \"command\" that is a text.",
            Self::NotAFullPath => {
                "The \"command\" of Orrery is not a full path, which starts with /."
            }
            Self::NotThere => "The \"command\" of Orrery names a program that can't be found.",
            Self::AnotherProgram => {
                "The \"command\" of Orrery names another program than this one."
            }
            Self::Arguments => {
                "The entry for Orrery has \"args\" that are not an empty list. The server takes \
                 none."
            }
            Self::Environment => {
                "The entry for Orrery has an \"env\" that is not empty. The server needs none."
            }
            Self::MoreFields => {
                "The entry for Orrery has a field that it doesn't need, or one more than once."
            }
        })
    }
}

impl Place {
    fn words(self) -> &'static str {
        match self {
            Self::WholeFile => "Paste this into the file:",
            Self::TopLevel { .. } => "Paste this right after the first {, as it is:",
            Self::AmongServers { .. } => {
                "Paste this right after the { that follows the outermost \"mcpServers\":, as it is:"
            }
            Self::OfTheOld => {
                "Put this in place of the whole entry for Orrery, and leave the comma after it if \
                 there is one:"
            }
        }
    }

    /// They fit there as they are, so that nobody has to think of a comma.
    fn lines(self, command: &serde_json::Value) -> String {
        let entry = format!("    \"{ORRERY}\": {{\n      \"command\": {command}\n    }}");
        let servers = format!("  \"{SERVERS}\": {{\n{entry}\n  }}");
        let comma = |more_follows| if more_follows { "," } else { "" };
        match self {
            Self::WholeFile => format!("{{\n{servers}\n}}"),
            Self::TopLevel { more_follows } => servers + comma(more_follows),
            Self::AmongServers { more_follows } => entry + comma(more_follows),
            Self::OfTheOld => entry,
        }
    }
}
