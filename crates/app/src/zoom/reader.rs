//! The map for someone who can't see it: one list, with a text that says where you are and what is on
//! that floor (D-149).

use egui::accesskit::{self, Role};
use egui::{Rect, Response, Ui, UiBuilder, WidgetInfo};
use service::world::{FLOOR_DEPTH, FLOOR_WIDTH, World};

use super::camera::{Camera, Lie, Pane, rounded};
use super::here::Way;
use super::names::Names;
use super::things::on_the_system;
use super::{outline, words};

/// Says what the map shows, whether or not the pane has room to show it.
pub(super) fn tell(
    ui: &mut Ui,
    map: &Response,
    world: &World,
    system: &str,
    names: &Names,
    camera: &Camera,
    pane: Option<Pane>,
) {
    map.widget_info(|| WidgetInfo::labeled(Role::ListBox, true, "Map"));
    let is_asked_for = ui.ctx().accesskit_node_builder(map.id, |_| ());
    if is_asked_for.is_none() {
        return;
    }
    let in_pane = pane.unwrap_or_else(|| Pane::without_room(map.rect));
    let Some(way) = Way::to(world, camera, &in_pane) else {
        return;
    };
    let here = way.here(world, &in_pane);
    let mut text = |name: &str, words: String, place: Rect| {
        let part = UiBuilder::new()
            .id_salt(name)
            .max_rect(map.rect)
            .accessibility_parent(map.id)
            .accessibility_role(Role::Label);
        let id = ui.new_child(part).unique_id();
        ui.ctx().accesskit_node_builder(id, |node| {
            // A reader says the value of a text, and not its label.
            node.set_value(words);
            node.set_bounds(bounds(place));
        });
    };
    let around = here.way.iter().map(|stands| names.on_the_way(*stands));
    text("way", words::way(system, around), map.rect);
    let is_empty = match here.thing() {
        None => on_the_system(world).is_empty(),
        Some(thing) => thing.inside().is_empty(),
    };
    if is_empty {
        let place = pane.and_then(|pane| in_view(&pane, here.lie));
        text(
            "empty",
            words::on_empty(here.thing()),
            place.unwrap_or(map.rect),
        );
    }
}

/// Around what is in the pane of a floor that lies so.
fn in_view(pane: &Pane, lie: Lie) -> Option<Rect> {
    let floor = [
        [0.0, 0.0],
        [FLOOR_WIDTH, 0.0],
        [FLOOR_WIDTH, FLOOR_DEPTH],
        [0.0, FLOOR_DEPTH],
    ];
    let floor = floor.map(|[x, y]| lie.at(pane, [x, y, 0.0]));
    let seen = outline::cut(floor.into(), pane.rect);
    let seen: Vec<_> = seen.into_iter().map(rounded).collect();
    (!seen.is_empty()).then(|| Rect::from_points(&seen))
}

fn bounds(place: Rect) -> accesskit::Rect {
    accesskit::Rect {
        x0: place.min.x.into(),
        y0: place.min.y.into(),
        x1: place.max.x.into(),
        y1: place.max.y.into(),
    }
}
