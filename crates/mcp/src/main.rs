//! What the Claude app starts. It serves until its standard input is closed. With `check` it
//! says whether the app's settings start it, for whoever adds it to them.

use std::ffi::OsString;
use std::io::{Write, stderr, stdout};
use std::path::PathBuf;
use std::{env, fmt};

use mcp::app::App;
use mcp::server::Server;
use mcp::settings::{Report, SETTINGS, check};
use tokio::runtime::Runtime;

/// One plain sentence. Rust writes the error of `main` in its debug form, into the app's log.
struct Failed(String);

impl fmt::Debug for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// So that `?` takes the errors of the system, and a sentence of ours.
impl<E: ToString> From<E> for Failed {
    fn from(why: E) -> Self {
        Self(why.to_string())
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Asked {
    Serve,
    Check,
}

fn main() -> Result<(), Failed> {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    match asked(&arguments)? {
        Asked::Serve => serve(),
        Asked::Check => check_settings(),
    }
}

fn asked(arguments: &[OsString]) -> Result<Asked, Failed> {
    match arguments {
        [] => Ok(Asked::Serve),
        [one] if one == "check" => Ok(Asked::Check),
        _ => Err("usage: orrery-mcp, which the Claude app starts, or orrery-mcp check".into()),
    }
}

fn serve() -> Result<(), Failed> {
    // Standard output is the Claude app's.
    mcp::log::to(stderr());
    let runtime = Runtime::new()?;
    let served = runtime.block_on(Server::new(App::usual()).serve_stdio());
    // A read of standard input can't be called off, and the runtime would wait for it.
    runtime.shutdown_background();
    Ok(served?)
}

fn check_settings() -> Result<(), Failed> {
    let settings = settings(env::home_dir())?;
    let program = full_path(env::current_exe()?.canonicalize()?)?;
    let report = check(&settings, &program);
    stdout().write_all(report.to_string().as_bytes())?;
    ended(&report)
}

/// An error makes the program end with 1.
fn ended(report: &Report) -> Result<(), Failed> {
    if report.is_ready() {
        Ok(())
    } else {
        Err("the Claude app's settings are not ready for Orrery".into())
    }
}

fn settings(home: Option<PathBuf>) -> Result<PathBuf, Failed> {
    let home = home.filter(|home| home.is_absolute());
    let home =
        home.ok_or("there is no home folder with a full path, so no settings to look for")?;
    Ok(home.join(SETTINGS))
}

fn full_path(program: PathBuf) -> Result<String, Failed> {
    let program = program.into_os_string().into_string();
    program.map_err(|_| "the path of this program is not UTF-8, so no settings can name it".into())
}

#[cfg(test)]
mod tests {
    use std::io::Error;
    use std::os::unix::ffi::OsStringExt;

    use super::*;

    fn words(failed: &Failed) -> String {
        format!("{failed:?}")
    }

    #[test]
    fn without_an_argument_it_serves_and_an_unknown_one_is_not_repeated() {
        let asked = |all: &[&str]| {
            let all: Vec<_> = all.iter().map(OsString::from).collect();
            super::asked(&all).map_err(|failed| words(&failed))
        };
        assert_eq!(asked(&[]), Ok(Asked::Serve));
        assert_eq!(asked(&["check"]), Ok(Asked::Check));
        let usage = "usage: orrery-mcp, which the Claude app starts, or orrery-mcp check";
        for unknown in [&["KEY"][..], &["check", "KEY"], &["KEY", "check"], &[""]] {
            assert_eq!(asked(unknown), Err(usage.to_owned()));
        }
    }

    #[test]
    fn an_error_is_a_plain_sentence() {
        let error = Failed::from(Error::other("the client did not start as MCP does"));
        assert_eq!(words(&error), "the client did not start as MCP does");
    }

    #[test]
    fn it_ends_well_only_if_the_settings_are_ready() {
        let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos();
        let settings = env::temp_dir().join(format!("orrery-m{now}.json"));
        let missing = ended(&check(&settings, "/bin/sh")).unwrap_err();
        let entry = r#"{"mcpServers": {"orrery": {"command": "/bin/sh"}}}"#;
        std::fs::write(&settings, entry).unwrap();
        let ready = ended(&check(&settings, "/bin/sh"));
        std::fs::remove_file(&settings).unwrap();
        assert!(ready.is_ok());
        let sentence = "the Claude app's settings are not ready for Orrery";
        assert_eq!(words(&missing), sentence);
    }

    #[test]
    fn the_settings_are_in_the_home_folder_or_nowhere() {
        let found = settings(Some("/home/a".into())).unwrap();
        assert_eq!(found, PathBuf::from(format!("/home/a/{SETTINGS}")));
        let none = "there is no home folder with a full path, so no settings to look for";
        for home in [None, Some(""), Some("a")] {
            let failed = settings(home.map(PathBuf::from)).unwrap_err();
            assert_eq!(words(&failed), none);
        }
    }

    #[test]
    fn a_path_that_json_can_not_hold_is_told() {
        assert_eq!(full_path("/a/é".into()).unwrap(), "/a/é");
        let failed = full_path(OsString::from_vec(b"/a/\xff".to_vec()).into()).unwrap_err();
        let sentence = "the path of this program is not UTF-8, so no settings can name it";
        assert_eq!(words(&failed), sentence);
    }
}
