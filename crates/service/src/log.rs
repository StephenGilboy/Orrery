//! The log lines of a program, the app or the server for Claude (FU-0033, D-106).

use std::io::Write;
use std::sync::{Mutex, PoisonError};

use log::kv::{Error, Key, Value, VisitSource};
use log::{LevelFilter, Log, Metadata, Record};

/// The crates of the workspace. Others write to the log too, and what they say isn't known.
const OURS: [&str; 8] = [
    "app",
    "core_rules",
    "git",
    "index",
    "mcp",
    "orrery",
    "service",
    "store",
];

/// Writes every line of ours to this from now on, one each. Only the first call counts.
///
/// There is no subscriber for `tracing` and must not be one: `rmcp` writes whole messages to it.
pub fn to(out: impl Write + Send + 'static) {
    let lines = Box::new(Lines(Mutex::new(Box::new(out))));
    // The log lives as long as the program.
    if log::set_logger(Box::leak(lines)).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
}

struct Lines(Mutex<Box<dyn Write + Send>>);

impl Log for Lines {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        let of = metadata.target().split("::").next();
        of.is_some_and(|name| OURS.contains(&name))
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            let mut out = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            // If nobody reads it any more, the program still runs.
            let _ = out.write_all(line(record).as_bytes());
        }
    }

    fn flush(&self) {}
}

/// Ends in a newline and holds no other, whatever is in the record.
fn line(record: &Record<'_>) -> String {
    let level = record.level().as_str().to_lowercase();
    let mut fields = Fields(format!("{level} {}: {}", record.target(), record.args()));
    // The visitor below never refuses a field.
    let _ = record.key_values().visit(&mut fields);
    let mut line = String::new();
    for c in fields.0.chars() {
        if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
            line.extend(c.escape_unicode());
        } else {
            line.push(c);
        }
    }
    line.push('\n');
    line
}

struct Fields(String);

impl<'a> VisitSource<'a> for Fields {
    fn visit_pair(&mut self, key: Key<'a>, value: Value<'a>) -> Result<(), Error> {
        self.0.push_str(&format!(" {key}={value}"));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_the_lines_of_each_program_and_crate_of_ours_and_of_no_other() {
        let lines = Lines(Mutex::new(Box::new(std::io::sink())));
        let is_shown = |target: &str| lines.enabled(&Metadata::builder().target(target).build());
        for ours in OURS {
            assert!(is_shown(ours) && is_shown(&format!("{ours}::inner")));
        }
        assert!(is_shown("app::wire::running") && is_shown("orrery"));
        for other in [
            "eframe",
            "egui_wgpu::renderer",
            "wgpu_core",
            "winit",
            "apple",
            "",
        ] {
            assert!(!is_shown(other), "{other}");
        }
    }
}
