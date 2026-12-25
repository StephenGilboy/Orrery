//! Made-up settings files, in a folder of the test's own.

use std::fs::{self, File, Permissions};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use mcp::settings::{Report, check};

static FOLDERS: AtomicU32 = AtomicU32::new(0);

/// Taken away at the end.
pub struct World {
    pub folder: PathBuf,
    /// Where the settings are, if a test puts any there.
    pub settings: PathBuf,
    /// The program that runs, as `check` is told.
    pub program: String,
}

impl World {
    pub fn new() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let number = FOLDERS.fetch_add(1, Ordering::Relaxed);
        let name = format!("orrery-s{}-{number}", now.as_nanos());
        let folder = std::env::temp_dir().canonicalize().unwrap().join(name);
        fs::create_dir(&folder).unwrap();
        let program = folder.join("orrery-mcp");
        File::create(&program).unwrap();
        File::create(folder.join("other")).unwrap();
        Self {
            settings: folder.join("settings.json"),
            program: program.to_str().unwrap().to_owned(),
            folder,
        }
    }

    pub fn path(&self, name: &str) -> String {
        self.folder.join(name).to_str().unwrap().to_owned()
    }

    /// What `check` says of these settings, which stay as they are.
    pub fn check(&self, settings: impl AsRef<[u8]>) -> Report {
        fs::write(&self.settings, settings).unwrap();
        fs::set_permissions(&self.settings, Permissions::from_mode(0o640)).unwrap();
        self.look()
    }

    /// The same of whatever is there.
    pub fn look(&self) -> Report {
        let before = self.state();
        let report = check(&self.settings, &self.program);
        assert_eq!(self.state(), before);
        report
    }

    /// Of each thing in the folder and of the folder: name, content, mode, number, both times.
    fn state(&self) -> Vec<(PathBuf, Option<Vec<u8>>, Vec<i64>)> {
        let mut all: Vec<_> = fs::read_dir(&self.folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        all.push(self.folder.clone());
        all.sort();
        all.into_iter().map(|path| of(&path)).collect()
    }

    /// The report without what comes before the first gap.
    pub fn gaps(&self, settings: impl AsRef<[u8]>) -> String {
        let said = self.check(settings).to_string();
        said.split_once("\n\n").unwrap().1.to_owned()
    }
}

fn of(path: &Path) -> (PathBuf, Option<Vec<u8>>, Vec<i64>) {
    let is = path.symlink_metadata().unwrap();
    let content = is.is_file().then(|| fs::read(path).ok()).flatten();
    let number = i64::try_from(is.ino()).unwrap();
    let times = [is.mtime(), is.mtime_nsec(), is.ctime(), is.ctime_nsec()];
    let numbers = [&[i64::from(is.mode()), number], &times[..]].concat();
    (path.to_owned(), content, numbers)
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}
