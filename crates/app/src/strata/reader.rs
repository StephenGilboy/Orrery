//! The map for someone who can't see it: one list with a group for each Plate and an item for each
//! Block in it (D-85).

use std::collections::BTreeSet;

use egui::accesskit::{self, Role};
use egui::{Id, Pos2, Rect, Response, Ui, UiBuilder, WidgetInfo};
use service::map::{BlockId, Scene};

use super::camera::Camera;
use super::looks::is_hidden;
use super::{CurrentStep, words};

/// Says what the map shows. `map` is the one part of it that takes the focus.
pub(super) fn tell(
    ui: &mut Ui,
    map: &Response,
    scene: &Scene,
    camera: Option<&Camera>,
    step: &CurrentStep,
    selected: Option<&BlockId>,
    hidden: &BTreeSet<BlockId>,
) {
    map.widget_info(|| WidgetInfo::labeled(Role::ListBox, true, "Map"));
    let is_asked_for = ui.ctx().accesskit_node_builder(map.id, |_| ());
    if is_asked_for.is_none() {
        return;
    }
    let mut part = |parent: Id, name: (&str, usize), role, label: &str| {
        let part = UiBuilder::new()
            .id_salt(name)
            .max_rect(map.rect)
            .accessibility_parent(parent)
            .accessibility_role(role)
            .accessibility_label(label);
        ui.new_child(part).unique_id()
    };
    let mut item_of_selected = None;
    for (i, plate) in scene.plates.iter().enumerate() {
        let blocks = || {
            let all = scene.blocks.iter().enumerate();
            all.filter(|(_, block)| block.plate == plate.name)
        };
        let name = match blocks().next() {
            Some(_) => plate.name.to_string(),
            None => format!("{}: none", plate.name),
        };
        let group = part(map.id, ("plate", i), Role::Group, &name);
        for (i, block) in blocks() {
            let words = words::name_and_state(
                block,
                step.files.contains(&block.id),
                is_hidden(block, hidden),
            );
            let item = part(group, ("block", i), Role::ListBoxOption, &words);
            let is_selected = selected == Some(&block.id);
            if is_selected {
                item_of_selected = Some(item);
            }
            let place = camera.map(|camera| {
                let corners = camera.faces(scene, block).into_iter().flatten();
                Rect::from_points(&corners.collect::<Vec<Pos2>>())
            });
            map.ctx.accesskit_node_builder(item, |node| {
                node.set_selected(is_selected);
                if let Some(place) = place {
                    node.set_bounds(accesskit::Rect {
                        x0: place.min.x.into(),
                        y0: place.min.y.into(),
                        x1: place.max.x.into(),
                        y1: place.max.y.into(),
                    });
                }
            });
        }
    }
    if let Some(item) = item_of_selected {
        map.ctx.accesskit_node_builder(map.id, |node| {
            node.set_active_descendant(item.accesskit_id());
        });
    }
}
