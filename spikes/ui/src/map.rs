//! Draws the sheets and Blocks with wgpu into a picture of its own, with depth and four samples a
//! pixel, and puts that in the pane. egui's own pass has neither, in a test nor in a window.
use eframe::egui::{Color32, Rect};
use eframe::egui_wgpu::{self, CallbackResources, CallbackTrait, ScreenDescriptor, wgpu};

use crate::scene::{Camera, Look, Scene};
use crate::window::look;

const SAMPLES: u32 = 4;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Box3 {
    corner: [f32; 3],
    size: [f32; 3],
    fill: [f32; 4],
    line: [f32; 4],
    style: [f32; 4],
}

fn rgba(colour: Color32) -> [f32; 4] {
    colour.to_array().map(|part| f32::from(part) / 255.0)
}

/// Every sheet and Block as a box, with line widths in pixels.
pub fn boxes(scene: &Scene, selected: Option<usize>, pixels_per_point: f32) -> Vec<Box3> {
    let sheets = scene.sheets.iter().map(|s| Box3 {
        corner: [s.x, s.y, s.elevation].map(|v| v as f32),
        size: [s.width as f32, s.depth as f32, 0.0],
        fill: rgba(look::SHEET),
        line: rgba(look::SHEET_EDGE),
        style: [pixels_per_point, 0.0, 0.0, 0.0],
    });
    let blocks = scene.blocks.iter().enumerate().map(|(i, b)| {
        let (fill, line, [wide, dash, gap], hollow) = match b.look {
            Look::Untouched => (
                look::UNTOUCHED,
                look::SHEET,
                [if scene.edged { 1.0 } else { 0.0 }, 0.0, 0.0],
                0.0,
            ),
            Look::Changed => (look::CHANGED, look::CHANGED_LINE, [3.0, 0.0, 0.0], 0.0),
            Look::Tests => (look::UNTOUCHED, look::TESTS_LINE, [1.5, 4.0, 3.0], 0.0),
            Look::PaperTrail => (look::UNTOUCHED, look::TESTS_LINE, [1.5, 1.5, 3.0], 0.0),
            Look::Removed => (look::SHEET, look::TESTS_LINE, [1.5, 4.0, 3.0], 1.0),
        };
        let (line, wide, dash) = if selected == Some(i) {
            (Color32::WHITE, 3.0, 0.0)
        } else {
            (line, wide, dash)
        };
        let gap = if dash == 0.0 { 0.0 } else { gap };
        Box3 {
            corner: [b.x, b.y, b.elevation].map(|v| v as f32),
            size: [b.width, b.depth, b.height].map(|v| v as f32),
            fill: rgba(fill),
            line: rgba(line),
            style: [
                wide * pixels_per_point,
                dash * pixels_per_point,
                gap * pixels_per_point,
                hollow,
            ],
        }
    });
    sheets.chain(blocks).collect()
}

/// What stays on the GPU from one frame to the next.
struct Kept {
    boxes: wgpu::RenderPipeline,
    pane: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    matrix: wgpu::Buffer,
    corner: wgpu::Buffer,
    view: wgpu::BindGroup,
    drawn: Option<Drawn>,
}

struct Drawn {
    size: [u32; 2],
    many: wgpu::TextureView,
    depth: wgpu::TextureView,
    one: wgpu::TextureView,
    picture: wgpu::BindGroup,
}

pub fn set_up(state: &egui_wgpu::RenderState) {
    let device = &state.device;
    let shader = device.create_shader_module(wgpu::include_wgsl!("map.wgsl"));
    let format = state.target_format;
    let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
    let instances = wgpu::VertexBufferLayout {
        array_stride: size_of::<Box3>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &attributes,
    };
    let pipeline =
        |vertex, fragment, buffers: &[Option<wgpu::VertexBufferLayout<'_>>], depth, samples| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vertex),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: Default::default(),
                depth_stencil: depth,
                multisample: wgpu::MultisampleState {
                    count: samples,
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
        };
    let depth = wgpu::DepthStencilState {
        format: DEPTH,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::Less),
        stencil: Default::default(),
        bias: Default::default(),
    };
    let boxes = pipeline(
        "box_corner",
        "box_colour",
        &[Some(instances)],
        Some(depth),
        SAMPLES,
    );
    let pane = pipeline("pane_corner", "pane_colour", &[], None, 1);
    let uniform = |size| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    };
    let (matrix, corner) = (uniform(64), uniform(8));
    let view = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &boxes.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: matrix.as_entire_binding(),
        }],
    });
    let kept = Kept {
        boxes,
        pane,
        format,
        matrix,
        corner,
        view,
        drawn: None,
    };
    state.renderer.write().callback_resources.insert(kept);
}

impl Kept {
    fn textures(&self, device: &wgpu::Device, size: [u32; 2]) -> Drawn {
        let texture = |format, samples, usage| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
                view_formats: &[],
            });
            texture.create_view(&Default::default())
        };
        let one = texture(self.format, 1, wgpu::TextureUsages::TEXTURE_BINDING);
        let picture = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.pane.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&one),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.corner.as_entire_binding(),
                },
            ],
        });
        let nothing = wgpu::TextureUsages::empty();
        Drawn {
            size,
            many: texture(self.format, SAMPLES, nothing),
            depth: texture(DEPTH, SAMPLES, nothing),
            one,
            picture,
        }
    }
}

/// One frame's picture of the map.
pub struct Picture {
    pub pane: Rect,
    pub camera: Camera,
    pub boxes: Vec<Box3>,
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
        let size =
            [pixels(self.pane.width()), pixels(self.pane.height())].map(|v| (v as u32).max(1));
        if kept.drawn.as_ref().is_none_or(|drawn| drawn.size != size) {
            kept.drawn = Some(kept.textures(device, size));
        }
        queue.write_buffer(
            &kept.matrix,
            0,
            bytemuck::cast_slice(&self.camera.matrix(self.pane)),
        );
        queue.write_buffer(
            &kept.corner,
            0,
            bytemuck::cast_slice(&[pixels(self.pane.min.x), pixels(self.pane.min.y)]),
        );
        let bytes: &[u8] = bytemuck::cast_slice(&self.boxes);
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes.len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&instances, 0, bytes);
        let Some(drawn) = &kept.drawn else {
            return Vec::new();
        };
        let [r, g, b, a] = rgba(look::MAP).map(f64::from);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("map"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &drawn.many,
                resolve_target: Some(&drawn.one),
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
        pass.set_pipeline(&kept.boxes);
        pass.set_bind_group(0, &kept.view, &[]);
        pass.set_vertex_buffer(0, instances.slice(..));
        pass.draw(0..18, 0..self.boxes.len() as u32);
        Vec::new()
    }

    fn paint(
        &self,
        _: eframe::egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(kept) = resources.get::<Kept>()
            && let Some(drawn) = &kept.drawn
        {
            pass.set_pipeline(&kept.pane);
            pass.set_bind_group(0, &drawn.picture, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
