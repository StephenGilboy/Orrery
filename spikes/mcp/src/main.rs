//! `orrery-ping serve LOG` is what the app starts. `setup`, `check` and `remove` are for a person.

use std::fmt;
use std::path::PathBuf;

use orrery_ping::log::{Event, Log};
use orrery_ping::server::serve;
use orrery_ping::steps::{Places, check, remove, setup};
use tokio::signal::unix::{SignalKind, signal};

/// Rust prints an error of main with Debug, which would put a report on one line.
struct Failed(String);

impl fmt::Debug for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for Failed {
    fn from(why: String) -> Self {
        Self(why)
    }
}

fn main() -> Result<(), Failed> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    let step = match arguments[..] {
        ["serve", log] => return Ok(run(PathBuf::from(log))?),
        ["setup"] => setup,
        ["check"] => check,
        ["remove"] => remove,
        _ => {
            return Err(Failed(
                "usage: orrery-ping setup | check | remove | serve LOG".to_owned(),
            ));
        }
    };
    println!("{}", step(&places()?)?);
    Ok(())
}

fn places() -> Result<Places, String> {
    let home = std::env::home_dir().ok_or("there is no home folder")?;
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(Places {
        settings: home.join("Library/Application Support/Claude/claude_desktop_config.json"),
        log: program.with_file_name("ping-log.txt"),
        program,
    })
}

fn run(log: PathBuf) -> Result<(), String> {
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let served = runtime.block_on(async {
        let mut terminated = signal(SignalKind::terminate()).map_err(|e| e.to_string())?;
        let end = Log::new(log)?;
        let log = end.clone();
        tokio::select! {
            served = serve(tokio::io::stdin(), tokio::io::stdout(), log) => served,
            _ = terminated.recv() => {
                end.write(Event::Terminated);
                Ok(())
            }
        }
    });
    // A read of stdin can't be cancelled, and the runtime would wait for it.
    runtime.shutdown_background();
    served
}
