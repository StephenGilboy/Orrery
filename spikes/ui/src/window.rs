//! The three panes of `development/design/pull-request-view.md`, near enough to judge them.
use eframe::egui::{
    self, Align2, Color32, FontId, Rect, RichText, Role, Sense, Stroke, Ui, WidgetInfo, vec2,
};
use eframe::egui_wgpu;

use crate::data::{self, DiffLine, Line};
use crate::map::{self, Picture};
use crate::measure::Measuring;
use crate::scene::{Camera, Look, Scene};

/// The colours of the design page.
pub mod look {
    use eframe::egui::Color32;
    pub const TEXT: Color32 = Color32::from_rgb(0x0E, 0x1A, 0x2B);
    pub const SECOND: Color32 = Color32::from_rgb(0x4A, 0x55, 0x65);
    pub const TILE: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF7);
    pub const BUTTON: Color32 = Color32::from_rgb(0xB9, 0x3F, 0x0B);
    pub const TINT: Color32 = Color32::from_rgb(0xFD, 0xEB, 0xDD);
    pub const DONE: Color32 = Color32::from_rgb(0xD9, 0x48, 0x0F);
    pub const MAP: Color32 = Color32::from_rgb(0x0E, 0x1A, 0x2B);
    pub const SHEET: Color32 = Color32::from_rgb(0x16, 0x26, 0x3B);
    pub const SHEET_EDGE: Color32 = Color32::from_rgb(0x3A, 0x53, 0x75);
    pub const CHANGED: Color32 = Color32::from_rgb(0xFF, 0xB9, 0x8A);
    pub const CHANGED_LINE: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x3D);
    pub const UNTOUCHED: Color32 = Color32::from_rgb(0x4C, 0x62, 0x7F);
    pub const ON_UNTOUCHED: Color32 = Color32::from_rgb(0xE8, 0xEE, 0xF6);
    pub const TESTS_LINE: Color32 = Color32::from_rgb(0xDC, 0xE5, 0xF0);
    pub const ADDED: (Color32, Color32) = (
        Color32::from_rgb(0xDD, 0xF0, 0xE4),
        Color32::from_rgb(0x0C, 0x5A, 0x2A),
    );
    pub const REMOVED: (Color32, Color32) = (
        Color32::from_rgb(0xFB, 0xE3, 0xDF),
        Color32::from_rgb(0x8A, 0x1C, 0x0E),
    );
}

const MAP_LABEL: f32 = 11.0;

/// How the labels of one frame came out.
#[derive(Clone, Copy, Default, Debug)]
pub struct Lost {
    pub drawn: usize,
    /// Wider than its Block's top.
    pub wider: usize,
    /// Taller than its Block's top.
    pub taller: usize,
    /// On top of another label.
    pub touching: usize,
    /// Its Block's top is behind another Block or a sheet, and the label floats over that.
    pub floating: usize,
}

pub struct Window {
    pub scene: Scene,
    step: usize,
    selected: Option<usize>,
    diff: Vec<DiffLine>,
    pub lost: Lost,
    pub measuring: Option<Measuring>,
}

impl Window {
    pub fn new(cc: &eframe::CreationContext<'_>, scene: Scene) -> Self {
        if let Some(state) = &cc.wgpu_render_state {
            map::set_up(state);
        }
        let mut window = Self {
            scene,
            step: 0,
            selected: None,
            diff: data::diff(),
            lost: Lost::default(),
            measuring: None,
        };
        window.go_to(0);
        window
    }

    fn go_to(&mut self, step: usize) {
        self.step = step;
        self.selected = Some(data::PACKAGES.len() + data::STEPS[step].4);
    }

    fn top_bar(&self, ui: &mut Ui) {
        ui.add_space(17.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Polyphony").size(18.0).strong());
            tag(ui, "PR #565");
            ui.label(
                RichText::new("ca7b004 → bafd109")
                    .monospace()
                    .color(look::SECOND),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.button("Pick another pull request")
            });
        });
    }

    fn steps(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 10.0;
        ui.add(
            egui::Label::new(
                RichText::new("Signed claims are for one call")
                    .size(23.0)
                    .strong(),
            )
            .wrap(),
        );
        ui.columns(3, |tiles| {
            for (ui, (_, holds, files, lines, _)) in tiles.iter_mut().zip(data::STEPS) {
                egui::Frame::new()
                    .fill(look::TILE)
                    .inner_margin(10)
                    .corner_radius(4)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(RichText::new(holds).strong());
                        ui.label(RichText::new(files).color(look::SECOND));
                        ui.label(RichText::new(lines).monospace());
                    });
            }
        });
        ui.label("10 files, +184 −35");
        ui.horizontal(|ui| {
            ui.label(format!("Step {} of 3", self.step + 1));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label("Understood 0 of 3")
            });
        });
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
        for i in 0..3 {
            let part = Rect::from_min_size(
                bar.min + vec2(i as f32 * bar.width() / 3.0, 0.0),
                vec2(bar.width() / 3.0 - 4.0, 6.0),
            );
            ui.painter().rect_filled(
                part,
                3,
                if i == self.step {
                    look::DONE
                } else {
                    Color32::from_gray(0xD8)
                },
            );
        }
        for (i, (title, _, files, lines, _)) in data::STEPS.into_iter().enumerate() {
            let fill = if i == self.step {
                look::TINT
            } else {
                Color32::WHITE
            };
            egui::Frame::new()
                .fill(fill)
                .inner_margin(10)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new((i + 1).to_string())
                                .monospace()
                                .color(look::SECOND),
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(RichText::new(title).strong());
                            ui.label(
                                RichText::new(format!("{files}, {lines}"))
                                    .size(12.0)
                                    .color(look::SECOND),
                            );
                        });
                    });
                });
        }
        tag(ui, "generated");
        ui.add(egui::Label::new("Before, the claims Cadence signed carried every scope the token held for that motif. Now they carry only the one the called tool needs.").wrap());
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.horizontal(|ui| {
                if ui.button("Back").clicked() {
                    self.go_to(self.step.saturating_sub(1));
                }
                let next =
                    egui::Button::new(RichText::new("Next step").color(Color32::WHITE).strong())
                        .fill(look::BUTTON);
                if ui.add(next).clicked() {
                    self.go_to((self.step + 1).min(2));
                }
                _ = ui.button("Understood");
            });
        });
    }

    fn map(&mut self, ui: &mut Ui, camera: Option<Camera>) {
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0, look::MAP);
        let pane = Rect::from_min_max(all.min + vec2(0.0, 44.0), all.max - vec2(0.0, 44.0));
        let camera = camera.unwrap_or_else(|| self.scene.fitted(pane.shrink2(vec2(12.0, 8.0))));
        let picture = Picture {
            pane,
            camera,
            boxes: map::boxes(&self.scene, self.selected, ui.pixels_per_point()),
        };
        ui.painter()
            .add(egui_wgpu::Callback::new_paint_callback(pane, picture));
        self.legend(ui, all);
        let painter = ui.painter().with_clip_rect(pane);
        for sheet in &self.scene.sheets {
            let at = camera.project([sheet.x, sheet.y + sheet.depth, sheet.elevation]);
            let name = format!("{:?}", sheet.plate).to_uppercase();
            painter.text(
                at + vec2(2.0, 3.0),
                Align2::LEFT_TOP,
                name,
                FontId::proportional(10.0),
                look::TESTS_LINE,
            );
        }
        self.labels(ui, &painter, pane, &camera);
        if let Some(block) = self.selected.and_then(|i| self.scene.blocks.get(i)) {
            let at = all.left_bottom() + vec2(16.0, -22.0);
            ui.painter().text(
                at,
                Align2::LEFT_CENTER,
                &block.spoken,
                FontId::monospace(12.0),
                look::ON_UNTOUCHED,
            );
        }
    }

    fn legend(&self, ui: &Ui, all: Rect) {
        let mut at = all.min + vec2(16.0, 22.0);
        let looks = [
            (Look::Changed, "code changed"),
            (Look::Tests, "tests changed"),
            (Look::PaperTrail, "paper trail"),
            (Look::Removed, "removed"),
        ];
        for (kind, words) in looks {
            let chip = Rect::from_center_size(at + vec2(6.0, 0.0), vec2(12.0, 12.0));
            let corners = [
                chip.left_top(),
                chip.right_top(),
                chip.right_bottom(),
                chip.left_bottom(),
                chip.left_top(),
            ];
            let painter = ui.painter();
            let dashed = |dash, gap| {
                egui::Shape::dashed_line(&corners, Stroke::new(1.5, look::TESTS_LINE), dash, gap)
            };
            match kind {
                Look::Changed => {
                    _ = painter.rect(
                        chip,
                        0,
                        look::CHANGED,
                        Stroke::new(2.0, look::CHANGED_LINE),
                        egui::StrokeKind::Inside,
                    )
                }
                Look::Removed => _ = painter.add(dashed(4.0, 3.0)),
                _ => {
                    painter.rect_filled(chip, 0, look::UNTOUCHED);
                    painter.add(if kind == Look::Tests {
                        dashed(4.0, 3.0)
                    } else {
                        dashed(1.5, 3.0)
                    });
                }
            }
            let text = painter.text(
                at + vec2(18.0, 0.0),
                Align2::LEFT_CENTER,
                words,
                FontId::proportional(12.0),
                look::ON_UNTOUCHED,
            );
            at.x = text.right() + 16.0;
        }
    }

    /// Every label at the middle of its Block's top, and every Block in the accessibility tree.
    fn labels(&mut self, ui: &Ui, painter: &egui::Painter, pane: Rect, camera: &Camera) {
        let zooming = self.measuring.as_ref().is_some_and(Measuring::zooms);
        // In the zoom, 24 characters are nine tenths as wide as a Block at the target. One size for
        // all labels of a frame: one for each Block costs over a second a frame.
        let size = if zooming {
            (camera.scale * 140.0 * 0.9 / (24.0 * 0.6)) as f32
        } else {
            MAP_LABEL
        };
        let mut placed: Vec<Rect> = Vec::new();
        let mut lost = Lost::default();
        let mut chosen = None;
        for (i, block) in self.scene.blocks.iter().enumerate() {
            let middle = camera.project(block.top());
            let z = block.elevation + block.height;
            let left = camera.project([block.x, block.y + block.depth / 2.0, z]);
            let right = camera.project([block.x + block.width, block.y + block.depth / 2.0, z]);
            let back = camera.project([block.x + block.width / 2.0, block.y, z]);
            if !pane.contains(middle) {
                continue;
            }
            let on_top =
                Rect::from_center_size(middle, vec2(right.x - left.x, 2.0 * (middle.y - back.y)));
            let response = ui.interact(on_top, ui.scope_id().with(("block", i)), Sense::click());
            response.widget_info(|| {
                WidgetInfo::selected(Role::Button, true, self.selected == Some(i), &block.spoken)
            });
            if response.clicked() {
                chosen = Some(i);
            }
            if !block.labelled {
                continue;
            }
            let colour = if block.look == Look::Changed {
                look::TEXT
            } else {
                look::ON_UNTOUCHED
            };
            let mut job = egui::text::LayoutJob::simple(
                block.label.clone(),
                FontId::monospace(size),
                colour,
                f32::INFINITY,
            );
            job.halign = egui::Align::Center;
            let galley = painter.layout_job(job);
            let at = middle - vec2(0.0, galley.size().y / 2.0);
            let text = galley.rect.translate(at.to_vec2());
            painter.galley(at, galley, colour);
            lost.drawn += 1;
            if self.measuring.is_none() {
                lost.wider += usize::from(text.width() > on_top.width());
                lost.taller += usize::from(text.height() > on_top.height());
                lost.floating += usize::from(self.scene.is_hidden(block, camera));
                placed.push(text);
            }
        }
        let touches = |(i, a): (usize, &Rect)| {
            placed
                .iter()
                .enumerate()
                .any(|(j, b)| i != j && a.intersects(*b))
        };
        lost.touching = placed
            .iter()
            .enumerate()
            .filter(|label| touches(*label))
            .count();
        self.lost = lost;
        self.selected = chosen.or(self.selected);
    }

    fn diff(&self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                for line in &self.diff {
                    let (fill, colour, sign) = match line.kind {
                        Line::File => {
                            ui.add_space(12.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(line.text)
                                        .monospace()
                                        .size(12.0)
                                        .strong()
                                        .color(look::TEXT),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);
                            continue;
                        }
                        Line::Gap => {
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                            continue;
                        }
                        Line::Added => (look::ADDED.0, look::ADDED.1, "+"),
                        Line::Removed => (look::REMOVED.0, look::REMOVED.1, "-"),
                        Line::Context => (Color32::WHITE, look::TEXT, ""),
                    };
                    let font = FontId::monospace(11.5);
                    let mut job = egui::text::LayoutJob::simple(
                        line.text.to_owned(),
                        font.clone(),
                        colour,
                        ui.available_width() - 22.0,
                    );
                    for section in &mut job.sections {
                        section.format.line_height = Some(18.0);
                    }
                    let text = ui.painter().layout_job(job);
                    let rows = text.rows.len().max(1) as f32;
                    let (row, response) = ui.allocate_exact_size(
                        vec2(ui.available_width(), 18.0 * rows),
                        Sense::hover(),
                    );
                    response.widget_info(|| {
                        WidgetInfo::labeled(Role::Label, true, format!("{sign} {}", line.text))
                    });
                    ui.painter().rect_filled(row, 0, fill);
                    ui.painter().text(
                        row.min + vec2(6.0, 2.0),
                        Align2::LEFT_TOP,
                        sign,
                        font,
                        colour,
                    );
                    ui.painter().galley(row.min + vec2(20.0, 0.0), text, colour);
                }
            });
    }
}

fn tag(ui: &mut Ui, text: &str) {
    egui::Frame::new()
        .fill(look::TINT)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .corner_radius(3)
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .monospace()
                    .size(12.0)
                    .color(look::BUTTON),
            );
        });
}

impl eframe::App for Window {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // eframe leaves `ui` out while the window can't be seen, so this is where that shows.
        if let Some(measuring) = &mut self.measuring {
            measuring.watch(ctx);
        }
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let white = |margin| egui::Frame::new().fill(Color32::WHITE).inner_margin(margin);
        *ui.visuals_mut() = egui::Visuals::light();
        ui.visuals_mut().override_text_color = Some(look::TEXT);
        egui::Panel::top("bar")
            .exact_size(60.0)
            .frame(white(egui::Margin::symmetric(20, 0)))
            .show(ui, |ui| self.top_bar(ui));
        egui::Panel::left("steps")
            .exact_size(420.0)
            .resizable(false)
            .frame(white(egui::Margin::same(24)))
            .show(ui, |ui| self.steps(ui));
        egui::Panel::right("diff")
            .exact_size(440.0)
            .resizable(false)
            .frame(white(egui::Margin::symmetric(12, 0)))
            .show(ui, |ui| self.diff(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| {
                let camera = self
                    .measuring
                    .as_mut()
                    .and_then(|m| m.camera(&self.scene, ui.max_rect()));
                self.map(ui, camera);
            });
        if let Some(measuring) = &mut self.measuring
            && let Some(scene) = measuring.frame(ui.ctx(), frame, self.lost.drawn)
        {
            self.scene = scene;
            self.selected = None;
        }
    }
}
