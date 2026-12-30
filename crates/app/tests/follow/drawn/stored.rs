//! What it looks like, compared with stored images as the map is (FU-0020).

use std::path::Path;

use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};

use super::*;

/// Compares every pixel. What was drawn is left in the folder for that. Another driver than the
/// gate's smooths edges its own way, so there nothing is compared.
pub fn assert_matches_stored<S: 'static>(
    shown: S,
    show: fn(&mut egui::Ui, &mut S),
    size: Vec2,
    clicks: &[&str],
    name: &str,
) {
    let state = create_render_state(
        default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let is_the_gates = state.adapter.get_info().name.starts_with("llvmpipe");
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.0)
        .renderer(WgpuTestRenderer::from_render_state(state))
        .with_context_setup(|context| context.set_fonts(look::fonts()))
        .build_ui_state(show, shown);
    harness.run();
    for name in clicks {
        harness.get_by_role_and_label(Role::Button, name).click();
        harness.run();
    }
    let drawn = harness.render().unwrap();
    let left = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("follow-{name}.png"));
    drawn.save(&left).unwrap();
    if !is_the_gates {
        let in_gate = std::env::var_os("ORRERY_IN_GATE").is_some();
        assert!(!in_gate, "the gate has another driver than for {name}");
        println!("{name}: not compared, since this is not the gate's driver");
        return;
    }
    let stored = Path::new("tests/snapshots/follow").join(format!("{name}.png"));
    let stored = image::open(stored).expect("there is a stored image");
    let stored = stored.to_rgba8();
    assert_eq!(drawn.dimensions(), stored.dimensions(), "{name}");
    let off = drawn.pixels().zip(stored.pixels()).filter(|(a, b)| a != b);
    let off = off.count();
    assert_eq!(off, 0, "{name}: pixels differ. Drawn: {}", left.display());
}

#[test]
fn a_decision_on_the_way_of_a_value() {
    let opened = publishing();
    let mut walk = opened.walk("slug", Side::Head);
    for _ in 0..3 {
        walk.goes_on();
    }
    let mut shown = Shown::new(&opened, Some(walk));
    shown.picked = opened.value("slug").map(Pick::Value);
    assert_matches_stored(shown, show, vec2(SIZE.x, 320.0), &[], "decision");
}

/// A line, what a name holds and what the end means, on their ground.
#[test]
fn a_decision_with_claudes_words() {
    let (opened, said) = super::super::said::publishing_said();
    let mut walk = opened.walk("slug", Side::Head);
    for _ in 0..3 {
        walk.goes_on();
    }
    let mut shown = Shown::new(&opened, Some(walk));
    shown.high = 230.0;
    shown.said = Some(said);
    assert_matches_stored(shown, show, vec2(SIZE.x, 320.0), &[], "said");
}

#[test]
fn the_list_of_the_others_in_a_narrow_pane() {
    let opened = takes(25);
    let mut shown = Shown::new(&opened, Some(opened.walk("*", Side::Head)));
    shown.picked = opened.value("in25").map(Pick::Value);
    let more = ["22 more"];
    assert_matches_stored(shown, show, vec2(300.0, 420.0), &more, "others");
}
