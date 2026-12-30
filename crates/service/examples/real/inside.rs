//! Opens Functions: every one that a Pull request changed or added, and one that is asked for.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use core_rules::inside::{ComparedInside, NotOpened, Sides};
use core_rules::map::BlockId;
use core_rules::model::{CommitId, FunctionEdit, QualifiedName, RepoPath, Side};
use service::api::Service;
use service::api::inside::{ComparedWith, OpenFunctionError, OpenedFunction};
use service::folder::DataFolder;

use crate::ask::Asked;
use crate::missing::{ADVICE, missing};
use crate::opened::compare;
use crate::rows::{floor, rows, shown};
use crate::written::{Shown, WrittenInside};

/// A Function that was opened, or wasn't.
pub struct Opened {
    /// Its path and its name.
    pub id: String,
    may_hide: bool,
    /// How long a first opening took.
    pub took: Duration,
    answer: Result<Arc<OpenedFunction>, OpenFunctionError>,
}

/// What came of opening them all.
#[derive(Default)]
pub struct Report {
    /// How many opened whole, in part and not.
    pub counts: [usize; 3],
    /// A line for each that didn't open whole, with the reason.
    pub told: Vec<String>,
    /// Those of them that should have: only one that has no body has nothing to show.
    pub wrong: Vec<String>,
    /// How long the slowest took, and which one it is.
    pub slowest: Option<String>,
}

/// What is printed of one Function, and how long it took to open.
pub struct Answer {
    /// What is printed.
    pub lines: Vec<String>,
    /// A first opening.
    pub took: Duration,
}

/// Opens each Function that the open Pull request changed or added.
pub fn every(service: &Service) -> Result<Vec<Opened>, String> {
    let state = service.pull_request().ok_or("no Pull request is open")?;
    let steps = state.opened.steps.as_slice().iter();
    let changes = steps
        .flat_map(|step| step.files())
        .flat_map(|file| file.functions().changes())
        .filter(|change| change.edit() != FunctionEdit::Removed);
    let opened = changes.map(|change| {
        let id = change.id();
        let since = Instant::now();
        let answer = service.inside(&BlockId::function(&id.path, &id.name));
        Opened {
            id: named(&id.path, &id.name),
            took: since.elapsed(),
            may_hide: may_hide(
                answer
                    .as_ref()
                    .ok()
                    .and_then(|it| it.compared_with.as_deref()),
                Some(change.edit()),
            ),
            answer: answer.map(|answer| answer.function),
        }
    });
    Ok(opened.collect())
}

/// Counts them, and says which didn't open whole.
pub fn report(opened: &[Opened]) -> Report {
    let mut report = Report::default();
    for one in opened {
        let (at, how, reasons, is_wrong) = match one.answer.as_deref() {
            Ok(OpenedFunction::Whole(_)) => {
                report.counts[0] += 1;
                continue;
            }
            Ok(OpenedFunction::InPart {
                missing, reason, ..
            }) => {
                let is_wrong = *reason != NotOpened::NoBody;
                (1, "opened in part", why(*missing, *reason), is_wrong)
            }
            Ok(OpenedFunction::Refused(reasons)) => {
                let mut all = reasons.base().into_iter().chain(reasons.head());
                let is_wrong = all.any(|it| *it != NotOpened::NoBody);
                (2, "not opened", why_not(reasons), is_wrong)
            }
            Err(error) => (2, "not opened", error.to_string(), true),
        };
        report.counts[at] += 1;
        let line = format!("{}: {how}. {reasons}", one.id);
        if is_wrong {
            report.wrong.push(line.clone());
        }
        report.told.push(line);
    }
    let slowest = opened.iter().max_by_key(|one| one.took);
    report.slowest = slowest.map(|one| format!("{} ms {}", one.took.as_millis(), one.id));
    report
}

/// What is written of a Function and isn't so, or is so and isn't written.
pub fn unlike(written: &WrittenInside, opened: &[Opened]) -> Vec<String> {
    let id = written.id();
    let Some((list, may_hide)) = opened.iter().find(|one| one.id == id).and_then(whole) else {
        return vec![format!("{id}: it isn't among the Functions that opened")];
    };
    let found = match written.shown {
        Shown::All => rows(list, may_hide),
        Shown::Floor => floor(list),
    };
    let found: Vec<String> = found.into_iter().map(|row| row.text).collect();
    let is_in_order = found == written.rows;
    let mut unlike = compare(&id, written.rows, found);
    if unlike.is_empty() && !is_in_order {
        unlike.push(format!("{id}: the rows have another order than is written"));
    }
    unlike
}

fn whole(opened: &Opened) -> Option<(&ComparedInside, bool)> {
    match opened.answer.as_deref() {
        Ok(OpenedFunction::Whole(inside)) => Some((&inside.list, opened.may_hide)),
        _ => None,
    }
}

/// The Function that is asked for: in the Commit that is given, or else in the first of these
/// Pull requests that changed or added it, or else in the first that has it.
pub fn one(
    clone: &Path,
    data: &Path,
    all: &[(u64, CommitId)],
    asked: &Asked,
) -> Result<Answer, String> {
    let path = RepoPath::new(&asked.path).map_err(|error| error.to_string())?;
    let name = QualifiedName::new(&asked.name).map_err(|error| error.to_string())?;
    let all: Vec<_> = all
        .iter()
        .filter(|_| asked.commit.is_none())
        .map(|(number, commit)| (format!("#{number}"), commit.clone()))
        .collect();
    let refuse = |gaps: Vec<String>| match &*gaps {
        [] => Ok(()),
        gaps => Err(gaps.join("\n")),
    };
    refuse(missing(clone, &all))?;

    let service = at(clone, data)?;
    let all = match &asked.commit {
        None => all,
        Some(given) => {
            // Its errors have what was given in quotes and escaped.
            let commit = service.find_commit(given);
            let commit = commit.map_err(|error| format!("{error}. {ADVICE}"))?;
            let given = vec![(shown(given), commit)];
            refuse(missing(clone, &given))?;
            given
        }
    };
    let mut first_that_has_it = None;
    for (label, commit) in &all {
        open_pull_request(&service, label, commit)?;
        if edit_of(&service, &path, &name).is_some() {
            first_that_has_it = Some((label, commit));
            break;
        }
        if first_that_has_it.is_none() && open(&service, &path, &name, label)?.is_some() {
            first_that_has_it = Some((label, commit));
        }
    }
    let labels: Vec<&str> = all.iter().map(|(label, _)| label.as_str()).collect();
    let nowhere = || {
        let (path, name) = (shown(&asked.path), shown(&asked.name));
        let labels = labels.join(" or ");
        format!("there is no Function \"{name}\" in \"{path}\", in {labels}")
    };
    let (label, commit) = first_that_has_it.ok_or_else(nowhere)?;
    // Opened anew, it has forgotten the Function, so the time is that of a first opening.
    open_pull_request(&service, label, commit)?;
    open(&service, &path, &name, label)?.ok_or_else(nowhere)
}

/// A service with the clone open, that keeps all in this folder.
pub fn at(clone: &Path, data: &Path) -> Result<Service, String> {
    let data = DataFolder::at(data).map_err(|error| error.to_string())?;
    let service = Service::new(data, || ());
    let opened = service.open_repository(clone);
    opened.map_err(|error| error.to_string())?;
    Ok(service)
}

/// Opens this one in the service.
pub fn open_pull_request(service: &Service, label: &str, commit: &CommitId) -> Result<(), String> {
    let opened = service.open_pull_request(commit);
    opened.map_err(|error| format!("{label} can't be opened: {error}"))?;
    Ok(())
}

/// The Function in the open Pull request. None if neither of its Commits has it.
pub fn open(
    service: &Service,
    path: &RepoPath,
    name: &QualifiedName,
    label: &str,
) -> Result<Option<Answer>, String> {
    let since = Instant::now();
    let answer = match service.inside(&BlockId::function(path, name)) {
        Err(OpenFunctionError::UnknownFunction(_)) => return Ok(None),
        answer => answer.map_err(|error| error.to_string())?,
    };
    let took = since.elapsed();
    let id = named(path, name);
    let mut lines = vec![format!("{id} in {label}, {}", answer.pull_request.head)];
    let compared = answer.compared_with.as_deref();
    if let Some(ComparedWith { function, .. }) = compared {
        let old = named(&function.path, &function.name);
        lines.push(format!("New, and compared with {old}, which it came from"));
    }
    match &*answer.function {
        OpenedFunction::Whole(inside) => {
            let may_hide = may_hide(compared, edit_of(service, path, name));
            lines.extend(printed(&inside.list, may_hide));
        }
        OpenedFunction::InPart {
            inside,
            missing,
            reason,
        } => {
            let other = match missing {
                Side::Base => "head alone, which doesn't mean that they are new",
                Side::Head => "base alone, which doesn't mean that they are gone",
            };
            lines.push(format!("Opened in part. {}", why(*missing, *reason)));
            lines.push(format!("The rows are those of the {other}."));
            lines.extend(printed(&inside.list, false));
        }
        OpenedFunction::Refused(reasons) => {
            lines.push(format!("Not opened. {}", why_not(reasons)));
        }
    }
    Ok(Some(Answer { lines, took }))
}

fn printed(list: &ComparedInside, may_hide: bool) -> Vec<String> {
    let on_floor = |side| {
        let steps = list.steps.iter();
        steps
            .filter(|step| step.step.sides().on(side).is_some())
            .count()
    };
    let (before, after) = (on_floor(Side::Base), on_floor(Side::Head));
    let mut lines = vec![
        format!("Steps on its floor: {before} before, {after} after"),
        "The lines before and after, then what it is, with its calls in brackets. Marks that"
            .to_owned(),
        "can't be seen are escaped, and a backslash is two.".to_owned(),
    ];
    let rows = rows(list, may_hide);
    if rows.is_empty() {
        lines.push("No steps to show here".to_owned());
        return lines;
    }
    lines.extend(rows.iter().flat_map(|row| row.printed()));
    if list.steps.is_empty() {
        lines.push("It has no steps".to_owned());
    }
    if list.left_out.is_empty() {
        lines.push("No calls were left out".to_owned());
    }
    lines
}

/// Whether something that isn't drawn may differ in a Function that opened whole. Of a new one that
/// was compared with another the service knows it, and else the edit says that the code changed.
fn may_hide(compared: Option<&ComparedWith>, edit: Option<FunctionEdit>) -> bool {
    match compared {
        Some(compared) => compared.hides_a_change,
        None => matches!(edit, Some(FunctionEdit::Signature | FunctionEdit::Body)),
    }
}

/// What the open Pull request did to the Function. None if nothing, or if it removed it.
fn edit_of(service: &Service, path: &RepoPath, name: &QualifiedName) -> Option<FunctionEdit> {
    let state = service.pull_request()?;
    let steps = state.opened.steps.as_slice().iter();
    let mut changes = steps
        .flat_map(|step| step.files())
        .flat_map(|file| file.functions().changes());
    let change = changes.find(|change| change.id().path == *path && change.id().name == *name)?;
    (change.edit() != FunctionEdit::Removed).then_some(change.edit())
}

fn named(path: &RepoPath, name: &QualifiedName) -> String {
    format!("{}//{}", shown(path.as_str()), shown(name.as_str()))
}

fn why(side: Side, reason: NotOpened) -> String {
    let side = match side {
        Side::Base => "base",
        Side::Head => "head",
    };
    format!("In the {side} {reason}")
}

fn why_not(reasons: &Sides<NotOpened>) -> String {
    let base = reasons.base().map(|reason| why(Side::Base, *reason));
    let head = reasons.head().map(|reason| why(Side::Head, *reason));
    base.into_iter().chain(head).collect::<Vec<_>>().join(". ")
}
