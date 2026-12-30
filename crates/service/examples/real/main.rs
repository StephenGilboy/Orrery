//! The real check (D-22, D-90): opens four Pull requests of Polyphony and every Function that they
//! changed, compares them with what is written down, and says how long each stage took. Asked for one
//! Function, it prints what is inside that one. `check-real.sh` runs it.

mod ask;
mod inside;
mod missing;
mod opened;
mod rows;
mod written;

#[cfg(test)]
#[cfg(feature = "fixtures")]
mod tests;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fmt, fs};

use core_rules::model::CommitId;
use git::repo::Repository;
use service::api::Service;
use service::open::{OpenedPullRequest, open_pull_request};
use service::snapshot::{SnapshotRun, read_snapshot};
use store::cache::Cache;

use ask::asked;
use inside::{Opened, at, every, one, open_pull_request as open_in, report, unlike};
use missing::missing;
use opened::{differences, differences_of_second};
use written::{
    FILES_AT_565, PULL_REQUEST_64, PULL_REQUEST_538, PULL_REQUEST_565, PULL_REQUEST_710, Written,
};

const ALL: [Written; 4] = [
    PULL_REQUEST_565,
    PULL_REQUEST_538,
    PULL_REQUEST_64,
    PULL_REQUEST_710,
];

/// What went wrong, in plain lines. Rust writes the error of `main` in its debug form.
struct Failed(String);

impl fmt::Debug for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn main() -> Result<(), Failed> {
    what_was_asked().map_err(Failed)
}

fn what_was_asked() -> Result<(), String> {
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let [clone, data, words @ ..] = arguments.as_slice() else {
        return Err("give a full clone of Polyphony and an empty folder for data".to_owned());
    };
    let (clone, data) = (Path::new(clone), Path::new(data));
    let Some(asked) = asked(words)? else {
        return run(&ALL, clone, data);
    };
    let answer = one(clone, data, &commits_of(&ALL)?, &asked)?;
    for line in answer.lines {
        println!("{line}");
    }
    println!("It took {} to open.", ms(answer.took));
    Ok(())
}

/// Checks these, and then the Snapshot of the first of them alone. Fails if something is missing
/// or not as written.
fn run(all: &[Written], clone: &Path, data: &Path) -> Result<(), String> {
    let commits = commits_of(all)?;
    let labels = commits.iter();
    let labels = labels.map(|(number, commit)| (format!("#{number}"), commit.clone()));
    let gaps = missing(clone, &labels.collect::<Vec<_>>());
    if !gaps.is_empty() {
        return end(&gaps, "missing");
    }

    println!("Cold is with an empty cache, warm the same again. The system may have the clone");
    println!("in its memory either way.");
    let service = at(clone, &new_folder(data, "functions")?)?;
    let mut wrong = Vec::new();
    for (written, (number, commit)) in all.iter().zip(&commits) {
        let folder = new_folder(data, &number.to_string())?;
        let mut found = check(written, clone, commit, &folder)?;
        open_in(&service, &format!("#{number}"), commit)?;
        found.extend(check_functions(written, &service)?);
        wrong.extend(found.into_iter().map(|line| format!("#{number}: {line}")));
    }
    wrong.extend(check_snapshot(
        clone,
        &commits[0].1,
        &new_folder(data, "snapshot")?,
    )?);
    end(&wrong, "not as written")
}

fn commits_of(all: &[Written]) -> Result<Vec<(u64, CommitId)>, String> {
    let commits = all.iter().map(|one| Ok((one.number, commit_of(one)?)));
    commits.collect()
}

fn commit_of(written: &Written) -> Result<CommitId, String> {
    CommitId::new(written.commit).map_err(|error| error.to_string())
}

fn new_folder(data: &Path, name: &str) -> Result<PathBuf, String> {
    let folder = data.join(name);
    match fs::create_dir(&folder) {
        Ok(()) => Ok(folder),
        Err(error) => Err(format!("{folder:?} can't be made: {error}")),
    }
}

/// Prints each line, and fails if there is one.
fn end(lines: &[String], what: &str) -> Result<(), String> {
    println!();
    for line in lines {
        println!("{line}");
    }
    if lines.is_empty() {
        println!("All is as written.");
        return Ok(());
    }
    Err(format!("{what}: {}", lines.len()))
}

/// Opens it twice, prints what that took and gives what is not as written.
fn check(
    written: &Written,
    clone: &Path,
    commit: &CommitId,
    data: &Path,
) -> Result<Vec<String>, String> {
    let open = || {
        let opened = open_pull_request(clone, commit, data);
        opened.map_err(|error| format!("#{} can't be opened: {error}", written.number))
    };
    let (cold, warm) = (open()?, open()?);
    print(written.number, &cold, &warm);
    let mut found = differences(written.lines, &cold);
    found.extend(differences_of_second(&cold, &warm));
    Ok(found)
}

fn print(number: u64, cold: &OpenedPullRequest, warm: &OpenedPullRequest) {
    let run = &cold.run;
    println!();
    println!(
        "#{number}: {} Files, {} Hunks, {} Steps, {} Function changes, {} things on the map, {} problems",
        run.git.files.get(),
        run.git.hunks,
        run.core.steps,
        run.core.functions,
        run.core.things,
        cold.summary.problems.len(),
    );
    for (name, run) in [("cold", run), ("warm", &warm.run)] {
        let stages = [run.git.duration, run.index.duration, run.core.duration];
        let [git, index, core] = stages.map(ms);
        println!(
            "  {name}: git {git}, index {index}, core {core}, in all {}; {} contents parsed",
            ms(stages.iter().sum()),
            run.index.parsed().get(),
        );
    }
}

/// Opens every Function that the open Pull request changed or added, prints what came of it and gives
/// what is not as written.
fn check_functions(written: &Written, service: &Service) -> Result<Vec<String>, String> {
    let (lines, found) = told_of_functions(written, &every(service)?);
    for line in lines {
        println!("  {line}");
    }
    Ok(found)
}

/// How many opened, why the others didn't, and how long the slowest and those that are written down
/// took. Then what is not as written.
fn told_of_functions(written: &Written, opened: &[Opened]) -> (Vec<String>, Vec<String>) {
    let report = report(opened);
    let [whole, in_part, not] = report.counts;
    let mut lines = vec![format!(
        "Functions changed or added: {whole} open whole, {in_part} in part, {not} don't"
    )];
    lines.extend(report.told.iter().map(|line| format!("  {line}")));
    let slowest = report.slowest.iter();
    lines.extend(slowest.map(|slowest| format!("the slowest to open: {slowest}")));
    let mut found = report.wrong;
    for written in written.insides {
        let id = written.id();
        for one in opened.iter().filter(|one| one.id == id) {
            lines.push(format!("{} {id}", ms(one.took)));
        }
        found.extend(unlike(written, opened));
    }
    (lines, found)
}

/// Reads the Snapshot of one Commit alone, twice, and gives what is not as written.
fn check_snapshot(clone: &Path, commit: &CommitId, data: &Path) -> Result<Vec<String>, String> {
    let failed = |error: &dyn std::error::Error| format!("the Snapshot can't be read: {error}");
    let repository = Repository::open(clone).map_err(|error| failed(&error))?;
    let read = || {
        let mut cache = Cache::open(data);
        read_snapshot(&repository, commit, &mut cache).map_err(|error| failed(&error))
    };
    let (cold, warm) = (read()?, read()?);
    println!();
    println!(
        "The checkout of #565 alone: {} Files, {} Functions",
        cold.run.files.get(),
        cold.snapshot.functions().len()
    );
    for (name, run) in [("cold", cold.run), ("warm", warm.run)] {
        let (all, parsed) = (ms(run.duration), run.parsed.get());
        println!("  {name}: {all}; {parsed} contents parsed");
    }
    let mut found = snapshot_differences(&cold.run, &warm.run);
    if cold.snapshot != warm.snapshot {
        found.push("the second Snapshot is another than the first".to_owned());
    }
    Ok(found)
}

fn snapshot_differences(cold: &SnapshotRun, warm: &SnapshotRun) -> Vec<String> {
    let mut found = Vec::new();
    let files = cold.files.get();
    if files != FILES_AT_565 {
        found.push(format!(
            "{FILES_AT_565} Files are written, and {files} were found"
        ));
    }
    let parsed = warm.parsed.get();
    if parsed > 0 {
        found.push(format!("the second Snapshot parsed {parsed} contents"));
    }
    found
}

fn ms(duration: Duration) -> String {
    format!("{} ms", duration.as_millis())
}
