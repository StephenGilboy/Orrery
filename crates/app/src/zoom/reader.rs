//! The map for someone who can't see it: one list, with a text that says where you are and what is on
//! that floor (D-149).

use std::iter;

use egui::accesskit::{self, Action, Live, NodeId, Role};
use egui::{Id, Rect, Response, Ui, UiBuilder, WidgetInfo};
use service::api::queries::Side;
use service::world::{BlockId, FLOOR_DEPTH, FLOOR_WIDTH, Place, World};

use super::camera::{Camera, Lie, Pane, rounded};
use super::here::Way;
use super::names::Names;
use super::parts::{Band, Insides, Spot};
use super::pins::Pins;
use super::things::{Map, On};
use super::{outline, words};

/// What a reader is told of.
pub(super) struct Told<'a> {
    pub(super) world: &'a World,
    /// The System's name.
    pub(super) system: &'a str,
    pub(super) names: &'a Names,
    pub(super) insides: &'a Insides,
    /// The Function that the map is of, if it isn't of the System.
    pub(super) only: Option<&'a BlockId>,
    /// The Commit that is shown.
    pub(super) side: Side,
    pub(super) selected: Option<&'a Spot>,
    pub(super) pins: Pins<'a>,
}

/// Says what the map shows, whether or not the pane has room to show it. Gives what a reader can
/// press.
pub(super) fn tell(
    ui: &mut Ui,
    map: &Response,
    told: &Told<'_>,
    camera: &Camera,
    pane: Option<Pane>,
) -> Vec<(NodeId, Spot)> {
    map.widget_info(|| WidgetInfo::labeled(Role::ListBox, true, "Map"));
    let is_asked_for = ui.ctx().accesskit_node_builder(map.id, |_| ());
    if is_asked_for.is_none() {
        return vec![];
    }
    let in_pane = pane.unwrap_or_else(|| Pane::without_room(map.rect));
    let seen = Map {
        world: told.world,
        insides: told.insides,
        side: told.side,
        only: told.only,
    };
    let Some(way) = Way::to(seen, camera, &in_pane) else {
        return vec![];
    };
    let here = way.here(&in_pane);
    // Each is known by what it is of and not by its place in the list, or a thing on one floor
    // would be another one on the next.
    let mut part = |name: Id, role, place: Option<Rect>| {
        let part = UiBuilder::new()
            .scope_id(name)
            .max_rect(map.rect)
            .accessibility_parent(map.id)
            .accessibility_role(role);
        let id = ui.new_child(part).unique_id();
        map.ctx.accesskit_node_builder(id, |node| {
            node.set_bounds(bounds(place.unwrap_or(map.rect)));
        });
        id
    };
    // A reader says the value of a text, and not its label.
    let say = |id: Id, words: String| {
        map.ctx
            .accesskit_node_builder(id, |node| node.set_value(words));
    };
    let mut active = part(map.id.with("way"), Role::Label, None);
    let way = here.on_the_map().iter();
    let mut names = way.map(|it| told.names.on_the_way(*it, told.side));
    let first = told.only.and_then(|_| names.next());
    let is_lacking = here.last().is_some_and(|it| it.is_lacking(told.side));
    let inside = here.thing().and_then(|it| told.insides.get(&it.thing().id));
    let floor = here.floor();
    let is_in_step = here.on().step.is_some();
    let where_you_are = words::way(
        first.as_deref().unwrap_or(told.system),
        names,
        is_lacking,
        inside,
        is_in_step,
        told.side,
    );
    say(active, where_you_are);
    // It is said when it changes, wherever the reader is.
    map.ctx.accesskit_node_builder(active, |node| {
        node.set_live(Live::Polite);
    });
    let on = here.things();
    if on.is_empty() && floor.is_none_or(|it| it.is_empty()) {
        let place = pane.and_then(|pane| in_view(&pane, here.lie));
        let line = part(map.id.with("empty"), Role::Label, place);
        let steps = here
            .thing()
            .and_then(|it| told.insides.steps(&it.thing().id));
        say(line, words::on_empty(here.thing(), steps, told.side));
        // For a Function it changes while you wait.
        map.ctx.accesskit_node_builder(line, |node| {
            node.set_live(Live::Polite);
        });
    }
    let things = on.into_iter().map(|thing| {
        let id = &thing.thing().id;
        Item {
            name: map.id.with(("thing", id)),
            spot: Some(Spot::Thing(id.clone())),
            words: words::thing(thing, told.side, &told.pins),
            place: thing.thing().place,
            outline: outline::of_top(thing),
        }
    });
    let parts = floor.into_iter().flat_map(|floor| {
        let On { thing, step } = &floor.on;
        let of_part = move |number: usize| {
            let part = floor.parts.get(number)?;
            let line = words::part(floor, number, told.side)?;
            Some(Item {
                name: map.id.with(("part", thing, step, number)),
                spot: Some(Spot::Part(floor.on.clone(), number)),
                words: line.kind + &line.rest,
                place: part.place,
                outline: outline::of_symbol(part.kind.shape()),
            })
        };
        let of_band = move |(number, band): (usize, &Band)| Item {
            name: map.id.with(("band", thing, step, number)),
            spot: None,
            words: words::told_band(band, told.side),
            place: Place {
                x: band.rectangle.x,
                y: band.rectangle.y,
                width: band.rectangle.width,
                depth: band.rectangle.depth,
                height: 0.0,
            },
            outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        };
        let on_bands = floor.bands.iter().enumerate().flat_map(move |it| {
            let parts = it.1.parts.clone();
            iter::once(of_band(it)).chain(parts.filter_map(of_part))
        });
        let on_no_band = if floor.bands.is_empty() {
            0..floor.parts.len()
        } else {
            0..0
        };
        on_bands.chain(on_no_band.filter_map(of_part))
    });
    let mut items = vec![];
    for it in things.chain(parts) {
        let place = pane.map(|pane| around(&pane, here.lie, &it));
        let Some(spot) = it.spot else {
            let band = part(it.name, Role::Label, place);
            say(band, it.words);
            continue;
        };
        let item = part(it.name, Role::ListBoxOption, place);
        let is_selected = told.selected == Some(&spot);
        items.push((item.accesskit_id(), spot));
        if is_selected {
            active = item;
        }
        map.ctx.accesskit_node_builder(item, |node| {
            node.set_label(it.words);
            node.set_selected(is_selected);
            node.add_action(Action::Click);
        });
    }
    map.ctx.accesskit_node_builder(map.id, |node| {
        node.set_active_descendant(active.accesskit_id());
    });
    items
}

/// What a reader is told of by itself: a thing or a part of a Function, which can be pressed, or a band
/// of a diamond, which can't.
struct Item {
    name: Id,
    spot: Option<Spot>,
    words: String,
    place: Place,
    /// Of its top, in parts of its sides.
    outline: Vec<[f64; 2]>,
}

/// Around the solid of what stands on a floor that lies so.
fn around(pane: &Pane, lie: Lie, it: &Item) -> Rect {
    let place = it.place;
    let corners = it.outline.iter().flat_map(|part| {
        [0.0, place.height].map(|up| rounded(lie.on_thing(pane, place, *part, up)))
    });
    Rect::from_points(&corners.collect::<Vec<_>>())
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
