//! What `run.sh` starts: one window, until you close it.

use std::fmt;
use std::io::stderr;

use app::shell::choose_folder;
use app::wire::{self, Running};
use eframe::{App, CreationContext, Frame, NativeOptions};
use egui::{Context, IconData, Ui, ViewportBuilder};
use service::api::Service;
use service::folder::DataFolder;

/// One plain sentence. Rust writes the error of `main` in its debug form.
struct Failed(String);

impl fmt::Debug for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl<E: ToString> From<E> for Failed {
    fn from(why: E) -> Self {
        Self(why.to_string())
    }
}

fn main() -> Result<(), Failed> {
    service::log::to(stderr());
    let data = DataFolder::find()?;
    let viewport = ViewportBuilder::default()
        .with_inner_size(wire::WINDOW)
        .with_min_inner_size(wire::SMALLEST)
        // Without this one, which leaves it to the system, it would be egui's.
        .with_icon(IconData::default());
    let options = NativeOptions {
        viewport,
        ..NativeOptions::default()
    };
    let start =
        |context: &CreationContext<'_>| Ok(Box::new(start(context, &data)?) as Box<dyn App>);
    Ok(eframe::run_native("Orrery", options, Box::new(start))?)
}

fn start(context: &CreationContext<'_>, data: &DataFolder) -> Result<Window, String> {
    let graphics = context.wgpu_render_state.as_ref();
    wire::set_up(
        &context.egui_ctx,
        graphics.ok_or("there is nothing to draw with")?,
    );
    let (kept, woken) = (data.clone(), context.egui_ctx.clone());
    let running = Running::start(
        data,
        |listener| Service::new(kept, listener),
        Box::new(choose_folder),
        move || woken.request_repaint(),
    );
    running.map(Window).map_err(|error| error.to_string())
}

struct Window(Running);

impl App for Window {
    /// Also while the window is hidden, so that what opens goes on behind another one.
    fn logic(&mut self, _: &Context, _: &mut Frame) {
        self.0.deliver();
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut Frame) {
        self.0.show(ui);
    }

    /// When you close it and on Cmd-Q, after which nothing else of ours may run.
    fn on_exit(&mut self) {
        self.0.end();
    }
}
