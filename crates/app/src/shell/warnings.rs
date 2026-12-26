//! What went wrong beside the open Pull request, told one sentence at a time (D-103).

use std::path::{Path, PathBuf};

use egui::{Id, Rect, Ui, UiBuilder, vec2};
use service::api::PullRequestId;
use service::open::OpenWarning;

use super::{Asked, STATUS_ROWS, write_aloud_as};
use crate::look;
use crate::panels::draw::{self, Look, fit, plain, write};
use crate::panels::letters::{Letters, told};

/// What stays free at the ends of the strip, and above and below what is in it.
const SIDE: f32 = 20.0;
const ABOVE: f32 = 10.0;
/// What stays free between two things in it.
const GAP: f32 = 14.0;
/// The height of the button.
const BUTTON: f32 = 37.0;
/// With less room than this beside the button, the sentence has a row of its own.
const BESIDE: f32 = 260.0;

const DISMISS: &str = "Dismiss until the next start";

/// In which order they are told: first what is about the marks that you set now.
pub(super) fn sorted(warnings: &[OpenWarning]) -> Vec<OpenWarning> {
    let mut warnings = warnings.to_vec();
    warnings.sort_by_key(|warning| match warning {
        OpenWarning::StateUnusable(_) => 0,
        OpenWarning::EventsUnreadable { .. } => 1,
        OpenWarning::StateSetAside(_) => 2,
    });
    warnings
}

/// What you dismissed since Orrery started.
#[derive(Default)]
pub(super) struct Dismissed(Vec<Once>);

/// One warning, as it was dismissed or got better since.
struct Once {
    /// Of the Repository. Two checkouts can hold the same Commits, each with its own state file.
    checkout: PathBuf,
    /// The opening it came with.
    asked: Asked,
    of: PullRequestId,
    warning: OpenWarning,
}

impl Dismissed {
    pub(super) fn add(
        &mut self,
        checkout: &Path,
        asked: Asked,
        of: &PullRequestId,
        warning: OpenWarning,
    ) {
        self.0.push(Once {
            checkout: checkout.to_owned(),
            asked,
            of: of.clone(),
            warning,
        });
    }

    /// Puts what came with this opening down to this Repository, whose answer came after it.
    pub(super) fn move_to(&mut self, checkout: &Path, asked: Asked) {
        for once in self.0.iter_mut().filter(|once| once.asked == asked) {
            checkout.clone_into(&mut once.checkout);
        }
    }

    /// Whether this was dismissed and is no worse now.
    pub(super) fn has(&self, checkout: &Path, of: &PullRequestId, now: &OpenWarning) -> bool {
        self.0.iter().any(|once| {
            let is_covered = match (&once.warning, now) {
                (
                    OpenWarning::EventsUnreadable { opened, others },
                    OpenWarning::EventsUnreadable {
                        opened: opened_now,
                        others: others_now,
                    },
                ) => once.of == *of && opened_now <= opened && others_now <= others,
                (before, now) => before == now,
            };
            once.checkout == checkout && is_covered
        })
    }

    /// Brings what was dismissed of this Repository up to date when a Pull request of it has
    /// opened with these warnings: what is gone can come back as something new.
    pub(super) fn update(&mut self, checkout: &Path, of: &PullRequestId, now: &[OpenWarning]) {
        // The others can be missing then (FU-0056).
        if now
            .iter()
            .any(|warning| matches!(warning, OpenWarning::StateUnusable(_)))
        {
            return;
        }
        let unreadable = now.iter().find_map(|warning| match warning {
            OpenWarning::EventsUnreadable { opened, others } => Some((*opened, *others)),
            _ => None,
        });
        self.0.retain_mut(|once| {
            if once.checkout != checkout {
                return true;
            }
            let OpenWarning::EventsUnreadable { opened, others } = &mut once.warning else {
                return now.contains(&once.warning);
            };
            if once.of != *of {
                return true;
            }
            let Some((opened_now, others_now)) = unreadable else {
                return false;
            };
            *opened = opened_now.min(*opened);
            *others = others_now.min(*others);
            true
        });
    }
}

/// Draws the sentence at the top of this room, with how many more there are and the button that
/// dismisses it. Gives where it ends, and whether the button was pressed.
pub(super) fn show(
    ui: &mut Ui,
    room: Rect,
    letters: &mut Letters,
    sentence: &str,
    more: usize,
) -> (f32, bool) {
    let its = UiBuilder::new().scope_id(Id::unique("warning"));
    let mut ui = ui.new_child(its.max_rect(room));
    let inside = room.shrink2(vec2(SIDE.min(room.width() / 2.0), 0.0));
    let width_of = |text: &str, size| {
        let job = plain(text, look::text(size), look::TEXT);
        ui.painter().layout_job(job).size().x
    };
    let more = (more > 0).then(|| format!("and {more} more"));
    let button = width_of(DISMISS, 14.0) + 28.0;
    // The button is whole if the window has room for it.
    let more = more.filter(|more| width_of(more, 13.0) + GAP + button <= inside.width());
    let of_more = more.as_ref().map_or(0.0, |more| width_of(more, 13.0) + GAP);
    let right = button + of_more;
    let left = inside.width() - right - GAP;
    let is_beside = left >= BESIDE;

    let job = letters.drawn(&ui, sentence, look::TEXT);
    let width = if is_beside { left } else { inside.width() };
    let job = fit(job, width, STATUS_ROWS);
    let text = ui.painter().layout_job(job.clone()).size().y;
    let row = if is_beside { text.max(BUTTON) } else { text };
    let top = room.min.y + ABOVE;
    let below = if is_beside { top } else { top + row + ABOVE };
    let end = if is_beside { top + row } else { below + BUTTON } + ABOVE;
    let end = end.min(room.max.y);
    ui.painter()
        .rect_filled(room.with_max_y(end), 0, look::TILE);

    let at = inside.with_min_y(top + (row - text) / 2.0);
    let mut place = ui.new_child(UiBuilder::new().max_rect(at));
    write_aloud_as(&mut place, job, &told(sentence));

    let from = if is_beside {
        inside.max.x - right
    } else {
        inside.min.x
    };
    let middle = if is_beside { (row - BUTTON) / 2.0 } else { 0.0 };
    let at = Rect::from_min_size(egui::pos2(from, below + middle), vec2(right, BUTTON));
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let mut place = ui.new_child(UiBuilder::new().max_rect(at).layout(layout));
    place.spacing_mut().item_spacing.x = GAP;
    if let Some(more) = &more {
        let job = plain(more, look::text(13.0), look::SECONDARY_TEXT);
        write(&mut place, job, more);
    }
    // It keeps its id, and so the focus, when it is the last one.
    let its = UiBuilder::new().scope_id(Id::unique("dismiss"));
    let button = place.scope_builder(its, |ui| draw::button(ui, DISMISS, DISMISS, Look::Other));
    (end, draw::is_pressed(&place, &button.inner))
}
