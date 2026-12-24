//! `setup`, `check` and `remove`: what a person runs around the try in the app.

use std::fs;
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::log::{Event, read};
use crate::settings::{NAME, entry, has_server, holds, with_server, without_server};

/// The files that the steps read and write.
pub struct Places {
    /// The app's settings file.
    pub settings: PathBuf,
    /// Our own log.
    pub log: PathBuf,
    /// This program.
    pub program: PathBuf,
}

impl Places {
    /// Where the settings are kept as they were.
    pub fn copy(&self) -> PathBuf {
        beside(&self.settings, ".before-orrery-ping")
    }

    fn entry(&self) -> Value {
        entry(&self.program, &self.log)
    }

    /// The settings as text, None if there is no file.
    fn text(&self) -> Result<Option<String>, String> {
        match fs::read_to_string(&self.settings) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("it can't be read: {e}")),
        }
    }

    fn put_back(&self) -> String {
        format!(
            "cp \"{}\" \"{}\"",
            self.copy().display(),
            self.settings.display()
        )
    }

    /// Whether nothing would be lost with the copy: there is none, or the settings still name all it does.
    fn copy_can_go(&self, text: &str) -> bool {
        match fs::read_to_string(self.copy()) {
            Ok(copy) => holds(text, &copy).unwrap_or(false),
            Err(e) => e.kind() == ErrorKind::NotFound,
        }
    }

    /// The settings file itself, when what lies in the app's folder is a link to it.
    fn real(&self) -> PathBuf {
        fs::canonicalize(&self.settings).unwrap_or_else(|_| self.settings.clone())
    }
}

/// Adds the server to the app's settings, or lists all that stands in the way.
pub fn setup(places: &Places) -> Result<String, String> {
    let settings = places.settings.display();
    let mut gaps = Vec::new();
    if !places.settings.parent().is_some_and(Path::is_dir) {
        gaps.push(format!(
            "the Claude app has no folder for {settings}. Is it installed, and was it opened once?"
        ));
    }
    let text = places.text();
    let changed = text
        .clone()
        .and_then(|text| with_server(text.as_deref().unwrap_or_default(), &places.entry()));
    if let Err(why) = &changed {
        gaps.push(format!("{settings}: {why}"));
    }
    if fs::metadata(&places.settings).is_ok_and(|file| file.permissions().readonly()) {
        gaps.push(format!("{settings} can't be written"));
    }
    let beside = [places.copy(), new(&places.settings), new(&places.real())];
    // By their real paths, since one folder can have two spellings, as /var has on macOS.
    let real = beside.iter().filter_map(|path| fs::canonicalize(path).ok());
    let mut taken: Vec<_> = real.filter(|path| path.is_dir()).collect();
    taken.dedup();
    for path in taken {
        gaps.push(format!("{} is a folder and in the way", path.display()));
    }
    let safe = places.copy_can_go(
        text.as_ref()
            .ok()
            .and_then(Option::as_deref)
            .unwrap_or_default(),
    );
    if matches!(changed, Ok(Some(_))) && !places.copy().is_dir() && !safe {
        gaps.push(format!(
            "{} is from an earlier try and has entries that the app's settings lack. To put it back:\n  {}",
            places.copy().display(),
            places.put_back()
        ));
    }
    if !places.log.parent().is_some_and(Path::is_dir) {
        gaps.push(format!(
            "there is no folder for the log {}",
            places.log.display()
        ));
    }
    let (Ok(text), Ok(changed), true) = (text, changed, gaps.is_empty()) else {
        return Err(format!(
            "Not ready. Nothing was changed.\n- {}",
            gaps.join("\n- ")
        ));
    };

    // An earlier try must not answer for this one.
    fs::write(&places.log, "")
        .map_err(|e| format!("Nothing was changed. {}: {e}", places.log.display()))?;
    if let Some(changed) = changed {
        if text.is_some() {
            keep(places)
                .map_err(|e| format!("Nothing was changed. {}: {e}", places.copy().display()))?;
        }
        replace(&places.real(), &changed)
            .map_err(|e| format!("Nothing was changed. {settings}: {e}"))?;
    }
    let mut said = "Ready. Open the Claude app, then run check.\n".to_owned();
    if places.copy().exists() {
        said += &format!(
            "If the app won't open, this puts its settings back:\n  {}\n",
            places.put_back()
        );
    }
    Ok(said)
}

/// Whether the app has started the server and talked to it.
pub fn check(places: &Places) -> Result<String, String> {
    if !places.log.exists() {
        return Err("Run setup first.".to_owned());
    }
    let settings = places.settings.display();
    let text = places.text().map_err(|why| format!("{settings}: {why}"))?;
    if !has_server(&text.unwrap_or_default(), &places.entry())
        .map_err(|why| format!("{settings}: {why}"))?
    {
        return Err("Our server is no longer in the app's settings. Quit the app with Cmd-Q and run setup again.".to_owned());
    }
    let entries = read(&places.log)?;
    if entries
        .iter()
        .any(|entry| matches!(entry.event, Event::Connected { .. }))
    {
        return Ok("It works: the app has started the server and connected.".to_owned());
    }
    Err(if entries.is_empty() {
        "The app has not started the server.".to_owned()
    } else {
        "The app started the server and did not connect to it.".to_owned()
    })
}

/// Takes the server out of the app's settings, and prints what the log has.
pub fn remove(places: &Places) -> Result<String, String> {
    let report = report(places);
    let taken = take_out(places)
        .map_err(|why| format!("Not removed. {}: {why}\n", places.settings.display()));
    let mut said = match &taken {
        Ok(()) => format!("Removed. The app's settings no longer name {NAME}.\n"),
        Err(why) => why.clone(),
    };
    if places.copy().exists() {
        if taken.is_ok() {
            said +=
                "The settings lack entries that they had before setup, so their copy is kept.\n";
        }
        said += &format!(
            "With the app closed, this puts the settings back as they were:\n  {}\n",
            places.put_back()
        );
    }
    said += &format!("\n{report}");
    if taken.is_ok() { Ok(said) } else { Err(said) }
}

fn take_out(places: &Places) -> Result<(), String> {
    let mut text = places.text()?.unwrap_or_default();
    if let Some(changed) = without_server(&text, &places.entry())? {
        replace(&places.real(), &changed).map_err(|e| e.to_string())?;
        text = changed;
    }
    if places.copy().exists() && places.copy_can_go(&text) {
        fs::remove_file(places.copy()).map_err(|e| format!("the copy can't be deleted: {e}"))?;
    }
    Ok(())
}

fn report(places: &Places) -> String {
    match fs::read_to_string(&places.log) {
        Ok(lines) if !lines.is_empty() => format!("Please paste everything from here on:\n{lines}"),
        Err(e) if e.kind() != ErrorKind::NotFound => format!("The log can't be read: {e}"),
        _ => format!(
            "Our log is empty. If the app tried, its own is ~/Library/Logs/Claude/mcp-server-{NAME}.log"
        ),
    }
}

/// Keeps the settings as they are now. A copy that fails halfway never gets the copy's name.
fn keep(places: &Places) -> std::io::Result<()> {
    let new = new(&places.settings);
    let kept = fs::copy(&places.settings, &new).and_then(|_| fs::rename(&new, places.copy()));
    clean_up(&new, kept)
}

/// Writes a file whole or not at all, with the permissions it had.
fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    let new = new(path);
    let write = || {
        if path.exists() {
            fs::copy(path, &new)?;
        }
        let mut file = fs::File::create(&new)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&new, path)
    };
    clean_up(&new, write())
}

fn clean_up(new: &Path, result: std::io::Result<()>) -> std::io::Result<()> {
    if result.is_err() {
        let _ = fs::remove_file(new);
    }
    result
}

fn new(path: &Path) -> PathBuf {
    beside(path, ".new")
}

fn beside(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(ending);
    name.into()
}
