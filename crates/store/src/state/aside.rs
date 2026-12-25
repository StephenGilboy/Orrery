//! Where a damaged state file goes (D-84). It is the only copy of what is in it.

use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::file::{FILE, JOURNAL};
use crate::file::{Locked, is_there};

const START: &str = "state.damaged-";
const END: &str = ".sqlite";

fn name(number: u32) -> String {
    format!("{START}{number}{END}")
}

/// Gives the file and its journal, if there is one, names that nothing else has. They are whole
/// under one name or the other wherever this stops. Our own connection has to be closed;
/// SQLite lets nobody else's write to a file that lost its name.
pub(super) fn set_aside(locked: &Locked) -> Result<PathBuf, Box<dyn Error>> {
    let (file, journal) = (locked.at(FILE), locked.at(JOURNAL));
    let (new_file, new_journal) = free_names(locked)?;
    let has_journal = is_there(&journal)?;
    // A link takes the place of nothing, where a rename would.
    if has_journal {
        fs::hard_link(&journal, &new_journal)?;
    }
    if let Err(error) = fs::hard_link(&file, &new_file) {
        if has_journal {
            fs::remove_file(&new_journal)?;
        }
        return Err(error.into());
    }
    locked.sync()?;
    // Without its journal, a file with half a write in it would pass for a sound one. So the
    // file's old name goes first.
    fs::remove_file(&file)?;
    locked.sync()?;
    if has_journal {
        fs::remove_file(&journal)?;
    }
    Ok(new_file)
}

/// An old journal would be played into a file that gets its name, so both have to be free.
fn free_names(locked: &Locked) -> std::io::Result<(PathBuf, PathBuf)> {
    let mut number = 1;
    loop {
        let file = locked.at(&name(number));
        let journal = locked.at(&format!("{}-journal", name(number)));
        if is_free(&file)? && is_free(&journal)? {
            return Ok((file, journal));
        }
        number += 1;
    }
}

fn is_free(path: &Path) -> std::io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error),
    }
}

/// Every file that was ever set aside and is still there, by number.
pub(super) fn all(locked: &Locked) -> std::io::Result<Vec<PathBuf>> {
    let mut numbers = Vec::new();
    for entry in fs::read_dir(locked.at(""))? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let entry = entry.file_name();
        let number = entry.to_str().and_then(|entry| {
            let number = entry.strip_prefix(START)?.strip_suffix(END)?;
            number.parse::<u32>().ok()
        });
        // Only a name that this module gives.
        numbers.extend(number.filter(|number| entry == *name(*number)));
    }
    numbers.sort_unstable();
    Ok(numbers.into_iter().map(|n| locked.at(&name(n))).collect())
}
