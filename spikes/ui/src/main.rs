//! `cargo run --release` opens the window; `-- better` the better arrangement; `-- measure` times it.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use eframe::egui_wgpu::wgpu::{CurrentSurfaceTexture, PresentMode};
use ui_spike::measure::Measuring;
use ui_spike::scene::{Arrangement, Scene};
use ui_spike::window::Window;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let asked = std::env::args().nth(1).unwrap_or_default();
    let measure = asked == "measure";
    let viewport = eframe::egui::ViewportBuilder::default().with_inner_size([1440.0, 900.0]);
    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let (refused, failed) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    if measure {
        options.viewport = options.viewport.with_always_on_top();
        options.wgpu_options.surface.present_mode = PresentMode::AutoNoVsync;
        let count = Arc::clone(&refused);
        let usual = Arc::clone(&options.wgpu_options.on_surface_status);
        options.wgpu_options.on_surface_status = Arc::new(move |status: &CurrentSurfaceTexture| {
            count.fetch_add(1, Ordering::Relaxed);
            usual(status)
        });
    }
    let outcome = Arc::clone(&failed);
    let create = move |cc: &eframe::CreationContext<'_>| {
        if let Some(state) = &cc.wgpu_render_state {
            println!("drawn by {:?}", state.adapter.get_info());
        }
        let scene = match asked.as_str() {
            "measure" => Measuring::first_map(),
            "better" => Scene::of_565(Arrangement::Better),
            _ => Scene::of_565(Arrangement::AsDecided),
        };
        let mut window = Window::new(cc, scene);
        window.measuring = measure.then(|| Measuring::new(refused, outcome));
        Ok(Box::new(window) as Box<dyn eframe::App>)
    };
    eframe::run_native("Orrery spike", options, Box::new(create))?;
    if failed.load(Ordering::Relaxed) > 0 {
        return Err("the run does not count".into());
    }
    Ok(())
}
