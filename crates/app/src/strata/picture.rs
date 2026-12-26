//! Draws the sheets and Blocks with wgpu into a picture of its own, with depth and smooth edges,
//! and puts it in the pane. egui's own drawing has neither (D-71).

use std::collections::BTreeSet;

use egui::{Color32, Rect, Shape};
use egui_wgpu::{CallbackResources, CallbackTrait, RenderState, ScreenDescriptor};
use service::map::{BlockId, Scene};

use super::camera::{Camera, elevation};
use super::looks::Look;
use crate::look;

const SAMPLES: u32 = 4;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// How wide the white line around the selected Block is, in points.
pub(super) const RING: f32 = 3.0;
/// Three faces of two triangles each.
const CORNERS: u32 = 18;

/// One sheet or Block, as the shader reads it.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Solid {
    corner: [f32; 3],
    size: [f32; 3],
    fill: [f32; 4],
    line: [f32; 4],
    style: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct View {
    matrix: [[f32; 4]; 4],
    eye: [f32; 4],
}

fn parts(colour: Color32) -> [f32; 4] {
    colour.to_array().map(|part| f32::from(part) / 255.0)
}

fn solids(
    scene: &Scene,
    selected: Option<&BlockId>,
    hidden: &BTreeSet<BlockId>,
    outlines: &[f32],
    pixels_per_point: f32,
) -> Vec<Solid> {
    let sheets = scene.plates.iter().map(|plate| Solid {
        corner: [plate.sheet.x, plate.sheet.y, plate.sheet.elevation].map(|at| at as f32),
        size: [plate.sheet.width as f32, plate.sheet.depth as f32, 0.0],
        fill: parts(look::SHEET),
        line: parts(look::SHEET_EDGE),
        style: [pixels_per_point, 0.0, 0.0, 0.0],
    });
    let blocks = scene.blocks.iter().zip(outlines).map(|(block, width)| {
        let look = Look::of(block, hidden);
        let outline = look.outline();
        let [dash, gap] = outline.dashes.unwrap_or_default();
        let ring = if selected == Some(&block.id) {
            RING
        } else {
            0.0
        };
        Solid {
            corner: [block.x, block.y, elevation(scene, block)].map(|at| at as f32),
            size: [block.width, block.depth, block.height].map(|size| size as f32),
            fill: look.fill().map_or([0.0; 4], parts),
            line: parts(outline.colour),
            style: [*width, dash, gap, ring].map(|points| points * pixels_per_point),
        }
    });
    sheets.chain(blocks).collect()
}

/// What stays on the GPU from one frame to the next.
struct Kept {
    solids: wgpu::RenderPipeline,
    pane: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    view: wgpu::Buffer,
    corner: wgpu::Buffer,
    view_group: wgpu::BindGroup,
    drawn: Option<Drawn>,
}

struct Drawn {
    size: [u32; 2],
    smooth: wgpu::TextureView,
    depth: wgpu::TextureView,
    picture: wgpu::TextureView,
    group: wgpu::BindGroup,
}

/// Makes the map ready to be drawn. Called once for each window, before the first frame.
pub fn set_up(state: &RenderState) {
    let kept = Kept::new(&state.device, state.target_format);
    state.renderer.write().callback_resources.insert(kept);
}

fn pipeline(
    device: &wgpu::Device,
    [vertex, fragment]: [&str; 2],
    format: wgpu::TextureFormat,
    solids: Option<(wgpu::VertexBufferLayout<'_>, wgpu::DepthStencilState)>,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::include_wgsl!("map.wgsl"));
    let count = if solids.is_some() { SAMPLES } else { 1 };
    let (buffers, depth_stencil) = solids.unzip();
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(vertex),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some(vertex),
            compilation_options: Default::default(),
            buffers: buffers.map(Some).as_slice(),
        },
        primitive: Default::default(),
        depth_stencil,
        multisample: wgpu::MultisampleState {
            count,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl Kept {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let attributes = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4
        ];
        let layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<Solid>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attributes,
        };
        let depth = wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        };
        let solids = pipeline(
            device,
            ["box_corner", "box_colour"],
            format,
            Some((layout, depth)),
        );
        let pane = pipeline(device, ["pane_corner", "pane_colour"], format, None);
        let uniform = |size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let view = uniform(size_of::<View>() as u64);
        let view_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &solids.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: view.as_entire_binding(),
            }],
        });
        Self {
            solids,
            pane,
            format,
            view,
            corner: uniform(size_of::<[f32; 2]>() as u64),
            view_group,
            drawn: None,
        }
    }

    fn textures(&self, device: &wgpu::Device, size: [u32; 2]) -> Drawn {
        let texture = |format, sample_count, usage| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
                view_formats: &[],
            });
            texture.create_view(&Default::default())
        };
        let picture = texture(self.format, 1, wgpu::TextureUsages::TEXTURE_BINDING);
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.pane.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&picture),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.corner.as_entire_binding(),
                },
            ],
        });
        Drawn {
            size,
            smooth: texture(self.format, SAMPLES, wgpu::TextureUsages::empty()),
            depth: texture(DEPTH, SAMPLES, wgpu::TextureUsages::empty()),
            picture,
            group,
        }
    }
}

/// One frame's picture of the map.
struct Picture {
    pane: Rect,
    view: View,
    solids: Vec<Solid>,
}

/// The picture of a Scene, to be put in a pane. The outline of each Block is as wide as this says.
pub(super) fn of(
    scene: &Scene,
    selected: Option<&BlockId>,
    hidden: &BTreeSet<BlockId>,
    outlines: &[f32],
    camera: &Camera,
    pane: Rect,
    pixels_per_point: f32,
) -> Shape {
    let [eye_x, eye_y, _] = camera.eye();
    let picture = Picture {
        pane,
        view: View {
            matrix: camera.matrix(scene, pane),
            eye: [eye_x as f32, eye_y as f32, 0.0, 0.0],
        },
        solids: solids(scene, selected, hidden, outlines, pixels_per_point),
    };
    egui_wgpu::Callback::new_paint_callback(pane, picture).into()
}

impl CallbackTrait for Picture {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(kept) = resources.get_mut::<Kept>() else {
            return Vec::new();
        };
        let pixels = |points: f32| (points * screen.pixels_per_point).round();
        let size = [self.pane.width(), self.pane.height()];
        let size = size.map(|points| pixels(points) as u32);
        let drawn = match kept.drawn.take() {
            Some(drawn) if drawn.size == size => drawn,
            _ => kept.textures(device, size),
        };
        let corner = [pixels(self.pane.min.x), pixels(self.pane.min.y)];
        queue.write_buffer(&kept.view, 0, bytemuck::bytes_of(&self.view));
        queue.write_buffer(&kept.corner, 0, bytemuck::bytes_of(&corner));
        let bytes: &[u8] = bytemuck::cast_slice(&self.solids);
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes.len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&instances, 0, bytes);

        let [r, g, b, a] = parts(look::MAP).map(f64::from);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("map"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &drawn.smooth,
                resolve_target: Some(&drawn.picture),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }),
                    store: wgpu::StoreOp::Discard,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &drawn.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        if !self.solids.is_empty() {
            pass.set_pipeline(&kept.solids);
            pass.set_bind_group(0, &kept.view_group, &[]);
            pass.set_vertex_buffer(0, instances.slice(..));
            pass.draw(0..CORNERS, 0..self.solids.len() as u32);
        }
        drop(pass);
        kept.drawn = Some(drawn);
        Vec::new()
    }

    fn paint(
        &self,
        _: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some(kept) = resources.get::<Kept>() else {
            return;
        };
        if let Some(drawn) = &kept.drawn {
            pass.set_pipeline(&kept.pane);
            pass.set_bind_group(0, &drawn.group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
