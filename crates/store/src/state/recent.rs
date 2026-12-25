use std::error::Error;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use core_rules::model::PullRequestId;
use serde::{Deserialize, Serialize};

use super::{StateError, unavailable};
use crate::file::{self, Locked};

const FILE: &str = "recent.json";
/// It is written here first, so that the file itself is never half written.
const NEW: &str = "recent.json.new";

/// What was opened last. It belongs to no Repository, so it is in the app's data folder (D-52).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recent {
    /// The checkout.
    pub repository: PathBuf,
    /// The Pull request that was open in it, if one was.
    // Named, so that serde refuses one that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub pull_request: Option<PullRequestId>,
}

impl Recent {
    /// None if nothing was written in this folder yet, or if it can't be read any more.
    pub fn read(data_folder: &Path) -> Option<Self> {
        let path = data_folder.join(FILE);
        let there = file::is_there(&path).unwrap_or(false);
        let json = there.then(|| fs::read(&path))?.ok()?;
        serde_json::from_slice(&json).ok()
    }

    /// Takes the place of what was written before. The folder has to be there.
    pub fn write(&self, data_folder: &Path) -> Result<(), StateError> {
        self.replace(data_folder)
            .map_err(|error| unavailable(data_folder, error))
    }

    fn replace(&self, data_folder: &Path) -> Result<(), Box<dyn Error>> {
        let json = serde_json::to_vec(self)?;
        let locked = Locked::enter(data_folder)?;
        let new = locked.at(NEW);
        // A write that was cut off can have left one.
        match fs::remove_file(&new) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
        let mut file: File = file::create(&new)?;
        file.write_all(&json)?;
        file.sync_all()?;
        Ok(fs::rename(&new, locked.at(FILE))?)
    }
}
