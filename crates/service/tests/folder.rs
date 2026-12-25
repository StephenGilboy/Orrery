//! Where the data is kept, and who can enter it.
#![cfg(test)]

use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::{MetadataExt, PermissionsExt, chown, symlink};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use service::folder::{DataFolder, FolderError, VARIABLE};

/// A folder of the test's own, removed with it. Its path has no link in it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-f{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return Self(path.canonicalize().unwrap());
                }
            }
        }
    }

    /// A folder in it, with this mode.
    fn with(&self, name: &str, mode: u32) -> PathBuf {
        let folder = self.0.join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::set_permissions(&folder, Permissions::from_mode(mode)).unwrap();
        folder
    }

    /// All that is in it, however deep, with its mode.
    fn listing(&self) -> Vec<(String, u32)> {
        fn list(folder: &Path, start: &Path, all: &mut Vec<(String, u32)>) {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.strip_prefix(start).unwrap().display().to_string();
                all.push((name, mode(&path)));
                if path.symlink_metadata().unwrap().is_dir() {
                    list(&path, start, all);
                }
            }
        }
        let mut all = Vec::new();
        list(&self.0, &self.0, &mut all);
        all.sort();
        all
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Of the thing itself, if it is a link.
fn mode(path: &Path) -> u32 {
    path.symlink_metadata().unwrap().permissions().mode() & 0o7777
}

/// Another user than the one this runs as.
const SOMEBODY: u32 = 4321;

/// Gives a folder to somebody else. Only the superuser can. To anybody else the system's own
/// folders are somebody else's, and the rest is tried beside the code.
fn given_away(folder: &Path) -> bool {
    chown(folder, Some(SOMEBODY), None).is_ok()
}

/// The first 32 digits of the SHA-256 of `/`, worked out with another program.
const KEY_OF_ROOT: &str = "8a5edab282632443219e051e4ade2d1d";

mod security {
    use super::*;

    /// With the right mode it would pass, and with another one it would be changed.
    #[test]
    fn given_a_data_folder_of_somebody_else_then_it_is_refused_and_not_changed() {
        for found in [0o700, 0o755] {
            let folder = Folder::new();
            let mut data = folder.with("data", found);
            if !given_away(&data) {
                data = PathBuf::from("/usr");
            }
            let before = data.metadata().unwrap();
            let error = DataFolder::at(&data).unwrap_err();
            assert_eq!(error, FolderError::NotYours(data.clone()));
            let words = format!("the folder {} belongs to somebody else", data.display());
            assert_eq!(error.to_string(), words);
            let after = data.metadata().unwrap();
            assert_eq!(after.mode(), before.mode());
            assert_eq!(after.uid(), before.uid());
        }
    }

    #[test]
    fn given_a_folder_of_somebody_else_in_the_data_folder_then_it_is_refused_and_not_changed() {
        for theirs in ["repositories", &format!("repositories/{KEY_OF_ROOT}")] {
            for found in [0o700, 0o755] {
                let folder = Folder::new();
                let data = DataFolder::at(&folder.0).unwrap();
                let theirs = folder.with(theirs, found);
                if !given_away(&theirs) {
                    // An ordinary user can't bring it about.
                    return;
                }
                let error = data.of_repository(Path::new("/")).unwrap_err();
                assert_eq!(error, FolderError::NotYours(theirs.clone()));
                assert_eq!(mode(&theirs), found);
                assert_eq!(fs::read_dir(&theirs).unwrap().count(), 0);
            }
        }
    }

    #[test]
    fn given_a_data_folder_that_was_opened_up_since_then_a_look_refuses_it_and_changes_nothing() {
        for found in [0o755, 0o710, 0o701, 0o1700] {
            let folder = Folder::new();
            let data = DataFolder::at(&folder.0).unwrap();
            assert_eq!(data.refuse_unless_closed(), Ok(()));
            fs::set_permissions(&folder.0, Permissions::from_mode(found)).unwrap();
            let error = data.refuse_unless_closed().unwrap_err();
            assert_eq!(error, FolderError::OpenToOthers(folder.0.clone()));
            let words = format!("the folder {} is open to others", folder.0.display());
            assert_eq!(error.to_string(), words);
            assert_eq!(mode(&folder.0), found);
        }
    }

    #[test]
    fn given_a_data_folder_that_was_opened_up_since_when_a_repository_is_opened_then_it_is_closed()
    {
        for found in [0o777, 0o755, 0o701] {
            let folder = Folder::new();
            let data = DataFolder::at(&folder.0).unwrap();
            fs::set_permissions(&folder.0, Permissions::from_mode(found)).unwrap();
            data.of_repository(Path::new("/")).unwrap();
            assert_eq!(mode(&folder.0), 0o700);
        }
    }

    #[test]
    fn given_a_link_in_place_of_the_data_folder_since_then_nothing_is_made_behind_it() {
        let folder = Folder::new();
        let path = folder.with("data", 0o700);
        let data = DataFolder::at(&path).unwrap();
        fs::remove_dir(&path).unwrap();
        let behind = folder.with("behind", 0o755);
        symlink(&behind, &path).unwrap();
        let error = data.of_repository(Path::new("/")).unwrap_err();
        assert_eq!(error, FolderError::NotAFolder(path));
        assert_eq!(mode(&behind), 0o755);
        assert_eq!(fs::read_dir(&behind).unwrap().count(), 0);
    }

    #[test]
    fn given_something_else_in_place_of_the_data_folder_since_then_a_look_refuses_it() {
        let folder = Folder::new();
        let path = folder.with("data", 0o700);
        let data = DataFolder::at(&path).unwrap();
        let moved = folder.0.join("moved");
        fs::rename(&path, &moved).unwrap();
        let error = data.refuse_unless_closed().unwrap_err();
        assert!(matches!(&error, FolderError::Unavailable { folder, .. } if *folder == path));
        symlink(&moved, &path).unwrap();
        let refused = Err(FolderError::NotAFolder(path.clone()));
        assert_eq!(data.refuse_unless_closed(), refused);
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, Permissions::from_mode(0o700)).unwrap();
        if given_away(&path) {
            let refused = Err(FolderError::NotYours(path.clone()));
            assert_eq!(data.refuse_unless_closed(), refused);
        }
    }

    #[test]
    fn given_a_link_in_place_of_a_folder_of_ours_then_it_is_refused_and_nothing_is_behind_it() {
        for link in ["repositories", &format!("repositories/{KEY_OF_ROOT}")] {
            let folder = Folder::new();
            let behind = folder.with("behind", 0o755);
            let data = DataFolder::at(&folder.with("data", 0o700)).unwrap();
            let link = data.path().join(link);
            fs::create_dir_all(link.parent().unwrap()).unwrap();
            symlink(&behind, &link).unwrap();
            let error = data.of_repository(Path::new("/")).unwrap_err();
            assert_eq!(error, FolderError::NotAFolder(link.clone()));
            assert_eq!(
                error.to_string(),
                format!("{} is not a folder", link.display())
            );
            assert_eq!(mode(&behind), 0o755);
            assert_eq!(fs::read_dir(&behind).unwrap().count(), 0);
        }
    }
}

mod checkouts {
    use super::*;

    #[test]
    fn two_checkouts_have_two_folders_and_one_has_the_same_by_another_path() {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0.join("data")).unwrap();
        let (one, other) = (folder.with("one", 0o755), folder.with("other", 0o755));
        let link = folder.0.join("link");
        symlink(&one, &link).unwrap();
        let of = |checkout: &Path| data.of_repository(checkout).unwrap();
        assert_ne!(of(&one), of(&other));
        assert_eq!(of(&link), of(&one));
        assert_eq!(of(&folder.0.join("other/../one")), of(&one));
        assert_eq!(
            fs::read_dir(data.path().join("repositories"))
                .unwrap()
                .count(),
            2
        );
    }

    #[test]
    fn the_folder_is_named_by_the_first_half_of_the_sha_256_of_the_path() {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        let given = data.of_repository(Path::new("/")).unwrap();
        assert_eq!(given, folder.0.join("repositories").join(KEY_OF_ROOT));
    }

    #[test]
    fn a_checkout_that_isnt_there_has_no_folder_and_none_is_made() {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        let nowhere = folder.0.join("nowhere");
        let error = data.of_repository(&nowhere).unwrap_err();
        let expected = FolderError::Unavailable {
            folder: nowhere,
            reason: "No such file or directory (os error 2)".to_owned(),
        };
        assert_eq!(error, expected);
        assert_eq!(folder.listing(), []);
    }
}

mod modes {
    use super::*;

    /// Those above the data folder too, if they were missing.
    #[test]
    fn every_folder_that_is_made_is_open_to_its_owner_only() {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0.join("above/data")).unwrap();
        data.of_repository(Path::new("/")).unwrap();
        let expected = [
            "above".to_owned(),
            "above/data".to_owned(),
            "above/data/repositories".to_owned(),
            format!("above/data/repositories/{KEY_OF_ROOT}"),
        ];
        assert_eq!(folder.listing(), expected.map(|name| (name, 0o700)));
    }

    #[test]
    fn a_folder_of_ours_with_another_mode_is_set_to_it_and_one_above_is_not() {
        for found in [0o755, 0o710, 0o701, 0o1700, 0o500] {
            let folder = Folder::new();
            let above = folder.with("above", 0o755);
            let data = folder.with("above/data", 0o700);
            let all = folder.with("above/data/repositories", 0o700);
            let one = folder.with(&format!("above/data/repositories/{KEY_OF_ROOT}"), 0o700);
            // From the inside out, since not everybody can enter all of these.
            for folder in [&one, &all, &data] {
                fs::set_permissions(folder, Permissions::from_mode(found)).unwrap();
            }
            let given = DataFolder::at(&data).unwrap();
            assert_eq!([&above, &data].map(|f| mode(f)), [0o755, 0o700]);
            assert_eq!(given.of_repository(Path::new("/")).unwrap(), one);
            assert_eq!(
                [&above, &data, &all, &one].map(|f| mode(f)),
                [0o755, 0o700, 0o700, 0o700]
            );
        }
    }

    #[test]
    fn a_data_folder_that_is_a_link_is_followed_and_the_folder_behind_it_is_closed() {
        let folder = Folder::new();
        let behind = folder.with("behind", 0o755);
        let link = folder.0.join("link");
        symlink(&behind, &link).unwrap();
        let data = DataFolder::at(&link).unwrap();
        assert_eq!(data.path(), behind);
        assert_eq!(mode(&behind), 0o700);
    }

    #[test]
    fn a_file_in_place_of_a_folder_is_refused_and_stays() {
        let folder = Folder::new();
        let file = folder.0.join("repositories");
        fs::write(&file, "mine").unwrap();
        let data = DataFolder::at(&folder.0).unwrap();
        let error = data.of_repository(Path::new("/")).unwrap_err();
        assert_eq!(error, FolderError::NotAFolder(file.clone()));
        let error = DataFolder::at(&file).unwrap_err();
        assert!(
            matches!(&error, FolderError::Unavailable { folder, .. } if *folder == file),
            "{error}"
        );
        assert_eq!(fs::read(&file).unwrap(), b"mine");
    }
}

mod place {
    use super::*;

    fn choose(variable: Option<&Path>, home: Option<&Path>) -> Result<DataFolder, FolderError> {
        DataFolder::choose(variable.map(OsString::from), home.map(PathBuf::from))
    }

    #[test]
    fn given_the_variable_then_everything_is_made_under_the_folder_it_names_and_nothing_elsewhere()
    {
        let folder = Folder::new();
        let (named, home) = (folder.0.join("named"), folder.with("home", 0o755));
        let data = choose(Some(&named), Some(&home)).unwrap();
        assert_eq!(data.path(), named);
        data.of_repository(Path::new("/")).unwrap();
        let expected = [
            ("home".to_owned(), 0o755),
            ("named".to_owned(), 0o700),
            ("named/repositories".to_owned(), 0o700),
            (format!("named/repositories/{KEY_OF_ROOT}"), 0o700),
        ];
        assert_eq!(folder.listing(), expected);
        // It needs no home folder.
        assert_eq!(choose(Some(&named), None).unwrap(), data);
    }

    #[test]
    fn without_the_variable_it_is_in_the_home_folder() {
        let folder = Folder::new();
        let data = choose(None, Some(&folder.0)).unwrap();
        let expected = folder.0.join("Library/Application Support/Orrery");
        assert_eq!(data.path(), expected);
        assert!(expected.is_dir());
    }

    /// An empty one is not taken for none: a rehearsal would then write into the real data.
    #[test]
    fn a_variable_that_is_no_absolute_path_is_refused_and_nothing_is_made() {
        let folder = Folder::new();
        for named in ["", "orrery-relative", "~/orrery", "./orrery"] {
            let error = choose(Some(Path::new(named)), Some(&folder.0)).unwrap_err();
            assert_eq!(error, FolderError::NotAbsolute(named.into()));
            let words = "the data folder has to be an absolute path";
            assert_eq!(
                error.to_string(),
                format!("{words}, and {named:?} is not one")
            );
            assert!(!Path::new("orrery-relative").exists());
        }
        assert_eq!(folder.listing(), []);
    }

    /// A test can't set it, so `find` itself is not tried.
    #[test]
    fn the_variable_has_the_name_that_a_rehearsal_sets() {
        assert_eq!(VARIABLE, "ORRERY_DATA_FOLDER");
    }

    #[test]
    fn with_neither_there_is_no_data_folder() {
        assert_eq!(choose(None, None).unwrap_err(), FolderError::NoHome);
    }
}
