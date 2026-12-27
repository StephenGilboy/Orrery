use std::path::{Path, PathBuf};

use core_rules::map::SlotTable;
use store::state::{Opened, State, StateError};

/// How often the map is laid out if other Orrerys keep giving slots in the meantime (D-89).
const TRIES: usize = 5;

/// Something that went wrong beside an answer that is complete without it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenWarning {
    /// A state file was damaged and is now here. The marks and the slots in it don't count. This
    /// is told at each opening until the file is moved away, and one file can have two names
    /// (D-84).
    StateSetAside(PathBuf),
    /// The state file can't be used. The Packages and their groups may stand elsewhere than
    /// before, or may do so the next time.
    StateUnusable(StateError),
    /// Some of what is stored of this Pull request can't be read, at this opening and each one
    /// after it. The marks are what the rest gives (D-92).
    EventsUnreadable {
        /// How many Openeds. A mark can then be shown that shouldn't be, or be gone.
        opened: usize,
        /// How many marks, Narrations and Marker moves. They are gone.
        others: usize,
    },
}

/// Lays out the map with the slots of the state file in this folder, and stores those that are
/// new. If the slots can't be read, it is laid out as if none was given yet. Whatever is laid out
/// in one go has its slots stored in one go.
///
/// If another Orrery gives a slot in the meantime, or sets the file aside, that is done again.
pub(super) fn with_slots<Map, Refused>(
    data: &Path,
    checkout: &Path,
    lay_out: impl Fn(&SlotTable) -> Result<(Map, SlotTable), Refused>,
) -> Result<(Map, Vec<OpenWarning>), Refused> {
    let (mut tries, mut opened_again) = (1, false);
    loop {
        let (mut state, slots, set_aside) = match read(data, checkout) {
            Ok(read) => read,
            Err(error) => {
                let (map, _) = lay_out(&SlotTable::default())?;
                return Ok((map, vec![OpenWarning::StateUnusable(error)]));
            }
        };
        let (map, slots) = lay_out(&slots)?;
        let mut warnings: Vec<_> = set_aside
            .into_iter()
            .map(OpenWarning::StateSetAside)
            .collect();
        match state.keep_slots(&slots) {
            Ok(()) => return Ok((map, warnings)),
            Err(StateError::SlotsChanged) if tries < TRIES => tries += 1,
            // Not more than once, because each time can take seconds.
            Err(StateError::Unavailable { .. }) if !opened_again => opened_again = true,
            Err(error) => {
                warnings.push(OpenWarning::StateUnusable(error));
                return Ok((map, warnings));
            }
        }
    }
}

fn read(data: &Path, checkout: &Path) -> Result<(State, SlotTable, Vec<PathBuf>), StateError> {
    let Opened { state, set_aside } = State::open(data, checkout)?;
    let slots = state.slots()?;
    Ok((state, slots, set_aside))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::sync::atomic::{AtomicU32, Ordering};

    use core_rules::map::{BlockId, MapError, Plate, PlateName, Scene, Sheet};

    use super::*;

    /// A folder of the test's own, removed with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            loop {
                let name = format!("orrery-slots{}", NEXT.fetch_add(1, Ordering::Relaxed));
                let path = std::env::temp_dir().join(name);
                match fs::create_dir(&path) {
                    // An earlier run that was stopped may have left this one.
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    // On macOS a temporary folder is behind a link.
                    made => {
                        made.unwrap();
                        return Self(path.canonicalize().unwrap());
                    }
                }
            }
        }

        fn open(&self) -> Opened {
            State::open(&self.0, Path::new("the checkout")).unwrap()
        }

        /// What another Orrery does that opens a Pull request with this Package.
        fn give(&self, name: &str) {
            let mut state = self.open().state;
            let slots = state.slots().unwrap().with(None, [package(name)]);
            state.keep_slots(&slots).unwrap();
        }

        /// The names of the Packages, by slot.
        fn slots(&self) -> Vec<String> {
            names(&self.open().state.slots().unwrap())
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn package(name: &str) -> BlockId {
        BlockId::parse(&format!("package:{name}")).unwrap()
    }

    fn names(slots: &SlotTable) -> Vec<String> {
        let mut entries: Vec<_> = slots.entries().collect();
        entries.sort_by_key(|entry| entry.slot);
        let names = entries.iter().map(|entry| entry.child.to_string());
        names.collect()
    }

    /// Lays out a Scene of the Package `own`, after something else has happened. Gives the
    /// warnings and each table that it was laid out with.
    fn run(folder: &Folder, meanwhile: impl Fn(usize)) -> (Vec<OpenWarning>, Vec<Vec<String>>) {
        let sheet = Sheet {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            depth: 0.0,
            elevation: 0.0,
        };
        let plate = Plate {
            name: PlateName::Packages,
            sheet,
        };
        let tables = RefCell::new(Vec::new());
        let given = with_slots(&folder.0, Path::new("the checkout"), |slots| {
            tables.borrow_mut().push(names(slots));
            meanwhile(tables.borrow().len());
            let scene = Scene {
                plates: vec![plate.clone(); tables.borrow().len()],
                blocks: vec![],
            };
            Ok::<_, MapError>((scene, slots.with(None, [package("own")])))
        });
        let ((scene, warnings), tables) = (given.unwrap(), tables.into_inner());
        // The Scene that comes back is the last one, which has a Plate for each time.
        assert_eq!(scene.plates.len(), tables.len());
        (warnings, tables)
    }

    #[test]
    fn given_a_slot_from_another_orrery_then_the_scene_is_laid_out_again_with_it() {
        let folder = Folder::new();
        let (warnings, tables) = run(&folder, |time| {
            if time == 1 {
                folder.give("other");
            }
        });
        assert_eq!(warnings, []);
        assert_eq!(tables, [vec![], vec!["package:other".to_owned()]]);
        assert_eq!(folder.slots(), ["package:other", "package:own"]);
    }

    #[test]
    fn given_a_new_slot_each_time_then_after_five_times_it_stays_unsaved_with_a_warning() {
        let folder = Folder::new();
        let (warnings, tables) = run(&folder, |time| folder.give(&time.to_string()));
        assert_eq!(
            warnings,
            [OpenWarning::StateUnusable(StateError::SlotsChanged)]
        );
        assert_eq!(tables.len(), 5);
        assert_eq!(folder.slots().len(), 5);
        assert!(!folder.slots().contains(&"package:own".to_owned()));
    }

    #[test]
    fn given_a_file_that_is_set_aside_meanwhile_then_the_new_one_is_used_and_the_warning_is_there()
    {
        let folder = Folder::new();
        folder.give("lost");
        let file = folder.0.join("state.sqlite");
        let (warnings, tables) = run(&folder, |time| {
            if time == 1 {
                fs::remove_file(&file).unwrap();
                fs::write(&file, "no database").unwrap();
                folder.give("new");
            }
        });
        let aside = folder.0.join("state.damaged-1.sqlite");
        assert_eq!(warnings, [OpenWarning::StateSetAside(aside)]);
        let tables: Vec<_> = tables.iter().flatten().collect();
        assert_eq!(tables, ["package:lost", "package:new"]);
        assert_eq!(folder.slots(), ["package:new", "package:own"]);
    }

    #[test]
    fn given_a_file_that_goes_away_each_time_then_it_is_opened_once_more_and_no_more() {
        let folder = Folder::new();
        fs::write(folder.0.join("state.sqlite"), "no database").unwrap();
        let (warnings, tables) = run(&folder, |_| {
            fs::remove_file(folder.0.join("state.sqlite")).unwrap();
        });
        assert_eq!(tables.len(), 2);
        let [
            OpenWarning::StateSetAside(_),
            OpenWarning::StateUnusable(error),
        ] = warnings.as_slice()
        else {
            unreachable!("{warnings:?}");
        };
        assert!(matches!(error, StateError::Unavailable { .. }), "{error}");
    }

    #[test]
    fn a_map_that_is_refused_is_an_error_and_gives_no_slot() {
        let folder = Folder::new();
        let refused = || MapError::ChildTwice(package("own"));
        let given = with_slots(&folder.0, Path::new("the checkout"), |_| {
            Err::<(Scene, _), _>(refused())
        });
        assert_eq!(given.unwrap_err(), refused());
        assert_eq!(folder.slots(), [""; 0]);
    }
}
