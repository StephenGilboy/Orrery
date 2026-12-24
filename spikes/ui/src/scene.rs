//! Where each Block sits, in the one unit of D-51, and the camera that looks at it.
use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

use crate::data::{self, Kind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arrangement {
    /// D-51, D-34 and D-68 to the letter.
    AsDecided,
    /// The same Blocks in the same order, arranged so that every name can be read.
    Better,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlateName {
    Packages,
    Files,
    Functions,
}

pub const PLATES: [PlateName; 3] = [PlateName::Packages, PlateName::Files, PlateName::Functions];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Untouched,
    Changed,
    Tests,
    PaperTrail,
    Removed,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub plate: PlateName,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub elevation: f64,
    pub label: String,
    pub labelled: bool,
    /// The full name and the state, for the accessibility tree.
    pub spoken: String,
    pub look: Look,
}

#[derive(Clone, Debug)]
pub struct Sheet {
    pub plate: PlateName,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub depth: f64,
    pub elevation: f64,
}

pub struct Scene {
    pub sheets: Vec<Sheet>,
    pub blocks: Vec<Block>,
    pub yaw: f64,
    pub pitch: f64,
    /// Whether an untouched Block has a thin dark edge, to part it from the one behind.
    pub edged: bool,
}

/// How one Plate is laid out.
struct Grid {
    columns: usize,
    column: f64,
    row: f64,
    width: f64,
    depth: f64,
    /// Heights are multiplied by this.
    tall: f64,
}

struct Item {
    label: String,
    spoken: String,
    look: Look,
    height: f64,
}

const MARGIN: f64 = 10.0;

fn weight(lines: u32, per_unit: f64) -> f64 {
    (f64::from(lines) / per_unit).clamp(3.0, 120.0)
}

/// D-51: over 24 characters, the first 23 and an ellipsis.
fn cut_end(name: &str) -> String {
    if name.chars().count() <= 24 {
        return name.to_owned();
    }
    name.chars().take(23).chain(['…']).collect()
}

/// The better rule: two lines, broken where the name has a joint. What is still too long loses its
/// middle, since names that begin alike end apart.
fn in_two_lines(name: &str, longest: usize) -> String {
    let count = name.chars().count();
    if count <= longest {
        return name.to_owned();
    }
    let joint = |c: char| "-_./".contains(c);
    let head: String = name.chars().take(longest).collect();
    let head = head.rfind(joint).map_or(head.as_str(), |at| &head[..=at]);
    let rest = &name[head.len()..];
    let left = rest.chars().count();
    if left <= longest {
        return format!("{head}\n{rest}");
    }
    let tail: String = rest.chars().skip(left + 1 - longest).collect();
    let tail = tail.find(joint).map_or(tail.as_str(), |at| &tail[at + 1..]);
    format!("{head}\n…{tail}")
}

/// Without the scope that 21 of the 33 share, unless two would then have one name.
fn without_scope(name: &str) -> String {
    let short = name.trim_start_matches("@polyphony/");
    let alike = data::PACKAGES
        .iter()
        .any(|(other, _)| *other != name && other.trim_start_matches("@polyphony/") == short);
    if alike && short != name {
        format!("@polyphony/\n{short}")
    } else {
        in_two_lines(short, 14)
    }
}

/// The most telling Kind of a Package's Files.
fn look_of(slot: usize, better: bool) -> Look {
    match slot {
        6 | 15 if better => Look::Tests,
        0 if better => Look::PaperTrail,
        _ if data::CHANGED.contains(&slot) => Look::Changed,
        _ => Look::Untouched,
    }
}

impl Scene {
    pub fn of_565(arrangement: Arrangement) -> Self {
        let better = arrangement == Arrangement::Better;
        let cut = |name: &str| {
            if better {
                in_two_lines(name, 20)
            } else {
                cut_end(name)
            }
        };
        let packages = data::PACKAGES
            .iter()
            .enumerate()
            .map(|(slot, (name, lines))| {
                let changed = data::CHANGED.contains(&slot);
                Item {
                    label: if better {
                        without_scope(name)
                    } else {
                        cut_end(name)
                    },
                    spoken: format!("{name}, {}", if changed { "changed" } else { "untouched" }),
                    look: look_of(slot, better),
                    height: weight(*lines, 250.0),
                }
            });
        let files = data::FILES.iter().map(|(path, kind, lines)| Item {
            label: cut(path.rsplit('/').next().unwrap_or(path)),
            spoken: format!("{path}, changed"),
            look: match kind {
                Kind::Code => Look::Changed,
                Kind::Tests => Look::Tests,
                Kind::PaperTrail => Look::PaperTrail,
            },
            height: weight(*lines, 10.0),
        });
        let functions = data::FUNCTIONS
            .iter()
            .map(|(name, state, test, lines)| Item {
                label: match *state {
                    "removed" if better => format!("removed\n{}", cut(name)),
                    "removed" => format!("removed {}", cut(name)),
                    _ => cut(name),
                },
                spoken: format!("{name}, {state}"),
                look: match (*state, test) {
                    ("removed", _) => Look::Removed,
                    (_, true) => Look::Tests,
                    _ => Look::Changed,
                },
                height: weight(*lines, 1.0),
            });
        let plates = [packages.collect(), files.collect(), functions.collect()];
        if better {
            let packages = Grid {
                columns: 5,
                column: 160.0,
                row: 90.0,
                width: 150.0,
                depth: 74.0,
                tall: 0.25,
            };
            let wide = |row| Grid {
                columns: 3,
                column: 800.0 / 3.0,
                row,
                width: 800.0 / 3.0 - 12.0,
                depth: row - 16.0,
                tall: 0.25,
            };
            Self {
                yaw: 5.0,
                edged: true,
                ..Self::stacked([packages, wide(90.0), wide(122.0)], plates, 50.0)
            }
        } else {
            let grid = || Grid {
                columns: 8,
                column: 160.0,
                row: 100.0,
                width: 140.0,
                depth: 80.0,
                tall: 1.0,
            };
            let elevations = [400.0, 200.0, 0.0];
            // Every sheet is as deep as the Packages'. A steeper look hides more of the lower
            // Plates, and a flatter one leaves less of each Block's top.
            Self::laid(
                [grid(), grid(), grid()],
                plates,
                elevations,
                Some(500.0),
                21.0,
            )
        }
    }

    /// Three Plates of made-up Blocks, for the frame times. Every `nth` has a label.
    pub fn crowd(per_plate: usize, columns: usize, nth: usize) -> Self {
        let grid = || Grid {
            columns,
            column: 160.0,
            row: 100.0,
            width: 140.0,
            depth: 80.0,
            tall: 0.5,
        };
        let items = |plate: usize| {
            let item = |i: usize| {
                let name = format!("block_{plate}_{i:04}_with_a_name");
                let look = if i.is_multiple_of(7) {
                    Look::Changed
                } else {
                    Look::Untouched
                };
                Item {
                    label: cut_end(&name),
                    spoken: name,
                    look,
                    height: (i * 37 % 117 + 3) as f64,
                }
            };
            (0..per_plate).map(item).collect()
        };
        let mut scene = Self::stacked(
            [grid(), grid(), grid()],
            [items(0), items(1), items(2)],
            50.0,
        );
        for (i, block) in scene.blocks.iter_mut().enumerate() {
            block.labelled = (i % per_plate).is_multiple_of(nth);
        }
        scene
    }

    /// Sheets no deeper than their rows, and just far enough apart that none hides the next.
    fn stacked(grids: [Grid; 3], plates: [Vec<Item>; 3], pitch: f64) -> Self {
        let depth = |i: usize| plates[i].len().div_ceil(grids[i].columns) as f64 * grids[i].row;
        let step = |i: usize| depth(i) * pitch.to_radians().tan() + 70.0;
        let elevations = [step(0) + step(1), step(1), 0.0];
        Self::laid(grids, plates, elevations, None, pitch)
    }

    fn laid(
        grids: [Grid; 3],
        plates: [Vec<Item>; 3],
        elevations: [f64; 3],
        sheet_depth: Option<f64>,
        pitch: f64,
    ) -> Self {
        let (mut sheets, mut blocks) = (Vec::new(), Vec::new());
        for (((plate, grid), items), elevation) in
            PLATES.into_iter().zip(grids).zip(plates).zip(elevations)
        {
            let rows = items.len().div_ceil(grid.columns) as f64;
            sheets.push(Sheet {
                plate,
                x: -MARGIN,
                y: -MARGIN,
                width: grid.columns as f64 * grid.column,
                depth: sheet_depth.unwrap_or(rows * grid.row),
                elevation,
            });
            blocks.extend(items.into_iter().enumerate().map(|(i, item)| Block {
                plate,
                x: (i % grid.columns) as f64 * grid.column,
                y: (i / grid.columns) as f64 * grid.row,
                width: grid.width,
                depth: grid.depth,
                height: item.height * grid.tall,
                elevation,
                label: item.label,
                labelled: true,
                spoken: item.spoken,
                look: item.look,
            }));
        }
        Self {
            sheets,
            blocks,
            yaw: 7.0,
            pitch,
            edged: false,
        }
    }

    /// A camera that has all of it in the pane.
    pub fn fitted(&self, pane: Rect) -> Camera {
        let first = &self.sheets[0];
        let middle = self.sheets.iter().map(|s| s.elevation).sum::<f64>() / 3.0;
        let mut camera = Camera {
            target: [
                first.x + first.width / 2.0,
                first.y + first.depth / 2.0,
                middle,
            ],
            yaw: self.yaw.to_radians(),
            pitch: self.pitch.to_radians(),
            distance: 6.0 * first.width,
            scale: 1.0,
            middle: Pos2::ZERO,
        };
        let sheets = self
            .sheets
            .iter()
            .flat_map(|s| corners(s.x, s.y, s.width, s.depth, s.elevation));
        let tops = self
            .blocks
            .iter()
            .flat_map(|b| corners(b.x, b.y, b.width, b.depth, b.elevation + b.height));
        let mut bounds = Rect::NOTHING;
        for corner in sheets.chain(tops) {
            bounds.extend_with(camera.project(corner));
        }
        let scale = (pane.width() / bounds.width()).min(pane.height() / bounds.height());
        camera.scale = f64::from(scale);
        camera.middle = pane.center() - bounds.center().to_vec2() * scale;
        camera
    }

    /// How many labels a camera has in the pane.
    pub fn labels_in_view(&self, camera: &Camera, pane: Rect) -> usize {
        self.blocks
            .iter()
            .filter(|b| b.labelled && pane.contains(camera.project(b.top())))
            .count()
    }

    /// Whether the middle of a Block's top lies behind another Block or a sheet.
    pub fn is_hidden(&self, block: &Block, camera: &Camera) -> bool {
        let from = block.top();
        let eye = camera.eye();
        let sheets = self
            .sheets
            .iter()
            .map(|s| ([s.x, s.y, s.elevation], [s.width, s.depth, 0.0]));
        let blocks = self
            .blocks
            .iter()
            .map(|b| ([b.x, b.y, b.elevation], [b.width, b.depth, b.height]));
        sheets
            .chain(blocks)
            .any(|(corner, size)| crosses(from, eye, corner, size))
    }
}

impl Block {
    /// The middle of its top.
    pub fn top(&self) -> [f64; 3] {
        [
            self.x + self.width / 2.0,
            self.y + self.depth / 2.0,
            self.elevation + self.height,
        ]
    }
}

pub fn corners(x: f64, y: f64, width: f64, depth: f64, z: f64) -> [[f64; 3]; 4] {
    [
        [x, y, z],
        [x + width, y, z],
        [x + width, y + depth, z],
        [x, y + depth, z],
    ]
}

/// Whether the way from a point to the eye goes through a box, the first thousandth left out,
/// so that a point is not hidden by the surface it is on.
fn crosses(from: [f64; 3], eye: [f64; 3], corner: [f64; 3], size: [f64; 3]) -> bool {
    let (mut near, mut far) = (0.001, 1.0);
    for axis in 0..3 {
        let way = eye[axis] - from[axis];
        let a = (corner[axis] - from[axis]) / way;
        let b = (corner[axis] + size[axis] - from[axis]) / way;
        near = f64::max(near, a.min(b));
        far = f64::min(far, a.max(b));
    }
    near <= far
}

/// Looks at a point from above, turned a little to the side. In the Scene x runs right, y towards
/// the viewer and z up.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub target: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
    /// Points on screen for one unit at the target.
    pub scale: f64,
    /// Where the target is on screen.
    pub middle: Pos2,
}

impl Camera {
    /// Right and down on screen, before perspective, and the divisor that makes the perspective.
    fn seen(&self, p: [f64; 3]) -> [f64; 3] {
        let [x, y, z] = [0, 1, 2].map(|i| p[i] - self.target[i]);
        let right = x * self.yaw.cos() - y * self.yaw.sin();
        let towards = x * self.yaw.sin() + y * self.yaw.cos();
        let down = towards * self.pitch.sin() - z * self.pitch.cos();
        let nearer = towards * self.pitch.cos() + z * self.pitch.sin();
        [right, down, 1.0 - nearer / self.distance]
    }

    pub fn project(&self, p: [f64; 3]) -> Pos2 {
        let [right, down, w] = self.seen(p);
        self.middle
            + vec2(
                (right * self.scale / w) as f32,
                (down * self.scale / w) as f32,
            )
    }

    fn eye(&self) -> [f64; 3] {
        let flat = self.distance * self.pitch.cos();
        [
            self.target[0] + flat * self.yaw.sin(),
            self.target[1] + flat * self.yaw.cos(),
            self.target[2] + self.distance * self.pitch.sin(),
        ]
    }

    /// The same view as a matrix for the shader, its columns one after another.
    pub fn matrix(&self, pane: Rect) -> [[f32; 4]; 4] {
        const NEAR: f64 = 0.3;
        let offset = self.middle - pane.center();
        let half: Vec2 = pane.size() / 2.0;
        let clip = |p| {
            let [right, down, w] = self.seen(p);
            let x = (right * self.scale + f64::from(offset.x) * w) / f64::from(half.x);
            let y = (down * self.scale + f64::from(offset.y) * w) / f64::from(half.y);
            [x, -y, w - NEAR, w]
        };
        let origin = clip([0.0; 3]);
        let column = |p| {
            let at = clip(p);
            [0, 1, 2, 3].map(|i| (at[i] - origin[i]) as f32)
        };
        [
            column([1.0, 0.0, 0.0]),
            column([0.0, 1.0, 0.0]),
            column([0.0, 0.0, 1.0]),
            origin.map(|v| v as f32),
        ]
    }

    /// The same camera, nearer by a factor, with one point of the Scene in the middle of the pane.
    pub fn zoomed(&self, factor: f64, onto: [f64; 3], pane: Rect) -> Self {
        let mut camera = Self {
            scale: self.scale * factor,
            middle: pos2(0.0, 0.0),
            ..*self
        };
        camera.middle = pane.center() - camera.project(onto).to_vec2();
        camera
    }
}
