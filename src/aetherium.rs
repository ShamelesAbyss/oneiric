//! Native GPU observatory. Habitat samples are measured state; shader grain is atmosphere.
use crate::{gui_worker::Snapshot, world::World};
use eframe::{
    egui::{self, Color32, Pos2, Rect, Stroke, Vec2},
    egui_wgpu, wgpu,
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quality {
    Low,
    Balanced,
    High,
}
impl Quality {
    fn side(self) -> usize {
        match self {
            Self::Low => 48,
            Self::Balanced => 96,
            Self::High => 192,
        }
    }
    fn marker_limit(self) -> usize {
        match self {
            Self::Low => 96,
            Self::Balanced => 256,
            Self::High => 512,
        }
    }
}

pub(crate) struct Field {
    pub revision: u64,
    width: u32,
    height: u32,
    bytes: Vec<u8>,
}

impl Field {
    pub fn upload_bytes(&self) -> usize {
        self.bytes.len()
    }

    pub fn new(world: &World, revision: u64, quality: Quality) -> Self {
        let w = usize::from(world.width);
        let h = usize::from(world.height);
        let width = w.min(quality.side());
        let height = h.min(quality.side());
        let mut bytes = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                let (a, b) = (x * w / width, ((x + 1) * w / width).max(x * w / width + 1));
                let (c, d) = (
                    y * h / height,
                    ((y + 1) * h / height).max(y * h / height + 1),
                );
                let mut food = 0.0;
                let mut hazard = 0.0;
                for sy in c..d {
                    for sx in a..b {
                        food += world.food[sy * w + sx];
                        hazard += world.hazard[sy * w + sx];
                    }
                }
                let n = ((b - a) * (d - c)) as f32;
                bytes.extend_from_slice(&[
                    (food / n * 255.0).round() as u8,
                    (hazard / n * 1275.0).round() as u8,
                    0,
                    255,
                ]);
            }
        }
        Self {
            revision,
            width: width as u32,
            height: height as u32,
            bytes,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Camera {
    center: Vec2,
    target_center: Vec2,
    zoom: f32,
    target_zoom: f32,
}
#[derive(Clone, Copy)]
pub(crate) struct Mapping {
    origin: Vec2,
    span: Vec2,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            center: Vec2::splat(0.5),
            target_center: Vec2::splat(0.5),
            zoom: 1.0,
            target_zoom: 1.0,
        }
    }
}
impl Mapping {
    fn new(rect: Rect, world: &World, center: Vec2, zoom: f32) -> Self {
        let w = f32::from(world.width);
        let h = f32::from(world.height);
        let fit = (rect.width() / w).min(rect.height() / h).max(0.001) * 0.88 * zoom;
        let span = Vec2::new(rect.width() / (fit * w), rect.height() / (fit * h));
        Self {
            origin: center - span * 0.5,
            span,
        }
    }
    fn point(self, rect: Rect, w: Vec2) -> Pos2 {
        let uv = (w - self.origin) / self.span;
        rect.min + uv * rect.size()
    }
    fn world(self, rect: Rect, p: Pos2) -> Vec2 {
        self.origin + ((p - rect.min) / rect.size()) * self.span
    }
}
impl Camera {
    pub fn mapping(self, rect: Rect, world: &World) -> Mapping {
        Mapping::new(rect, world, self.center, self.zoom)
    }
    pub fn pan(&mut self, rect: Rect, world: &World, delta: Vec2) {
        let span = Mapping::new(rect, world, self.target_center, self.target_zoom).span;
        self.target_center = (self.target_center - span * delta / rect.size())
            .clamp(Vec2::splat(-0.22), Vec2::splat(1.22));
    }
    pub fn zoom_at(&mut self, rect: Rect, world: &World, pointer: Pos2, wheel: f32) {
        let before =
            Mapping::new(rect, world, self.target_center, self.target_zoom).world(rect, pointer);
        self.target_zoom =
            (self.target_zoom * (wheel.clamp(-300., 300.) * 0.0028).exp()).clamp(0.55, 7.0);
        let after =
            Mapping::new(rect, world, self.target_center, self.target_zoom).world(rect, pointer);
        self.target_center =
            (self.target_center + before - after).clamp(Vec2::splat(-0.22), Vec2::splat(1.22));
    }
    pub fn advance(&mut self, dt: f32, motion: bool) {
        let ease = if motion {
            1.0 - (-dt * 17.0).exp()
        } else {
            1.0
        };
        self.center += (self.target_center - self.center) * ease;
        self.zoom += (self.target_zoom - self.zoom) * ease;
    }
}

struct Surface {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    texture: wgpu::Texture,
    sampler: wgpu::Sampler,
    bind: wgpu::BindGroup,
    extent: wgpu::Extent3d,
    revision: Option<u64>,
    srgb: bool,
}

fn texture(device: &wgpu::Device, extent: wgpu::Extent3d) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Aetherium measured field"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    field: &wgpu::Texture,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    let view = field.create_view(&Default::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Aetherium binding"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

pub(crate) fn install(wgpu: &egui_wgpu::RenderState) {
    use wgpu::{BindingType as B, ShaderStages as S};
    let d = &wgpu.device;
    let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Aetherium GPU parameters"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: S::FRAGMENT,
                ty: B::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(48),
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: S::FRAGMENT,
                ty: B::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: S::FRAGMENT,
                ty: B::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Aetherium field shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("aetherium.wgsl").into()),
    });
    let pipeline_layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("Aetherium layout"),
        bind_group_layouts: &[&layout],
        push_constant_ranges: &[],
    });
    let pipeline = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Aetherium terrain"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("fullscreen"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("shade"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu.target_format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    let uniform = d.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Aetherium uniforms"),
        size: 48,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("Aetherium field sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let extent = wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
    };
    let texture = texture(d, extent);
    let bind = bind(d, &layout, &uniform, &texture, &sampler);
    wgpu.renderer.write().callback_resources.insert(Surface {
        pipeline,
        layout,
        uniform,
        texture,
        sampler,
        bind,
        extent,
        revision: None,
        srgb: wgpu.target_format.is_srgb(),
    });
}

pub(crate) struct Pass {
    pub field: Arc<Field>,
    pub mapping: Mapping,
    pub time: f32,
    pub quality: Quality,
    pub aspect: f32,
}
impl egui_wgpu::CallbackTrait for Pass {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(gpu) = resources.get_mut::<Surface>() {
            let size = wgpu::Extent3d {
                width: self.field.width,
                height: self.field.height,
                depth_or_array_layers: 1,
            };
            if size != gpu.extent {
                gpu.texture = texture(device, size);
                gpu.bind = bind(
                    device,
                    &gpu.layout,
                    &gpu.uniform,
                    &gpu.texture,
                    &gpu.sampler,
                );
                gpu.extent = size;
                gpu.revision = None;
            }
            if gpu.revision != Some(self.field.revision) {
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &gpu.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    &self.field.bytes,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(4 * size.width),
                        rows_per_image: Some(size.height),
                    },
                    size,
                );
                gpu.revision = Some(self.field.revision);
            }
            let values = [
                self.mapping.origin.x,
                self.mapping.origin.y,
                self.mapping.span.x,
                self.mapping.span.y,
                self.time,
                if self.quality == Quality::Low {
                    0.0
                } else {
                    1.0
                },
                self.aspect,
                if gpu.srgb { 1.0 } else { 0.0 },
                size.width as f32,
                size.height as f32,
                0.0,
                0.0,
            ];
            let mut bytes = [0; 48];
            for (chunk, number) in bytes.chunks_exact_mut(4).zip(values) {
                chunk.copy_from_slice(&number.to_le_bytes());
            }
            queue.write_buffer(&gpu.uniform, 0, &bytes);
        }
        Vec::new()
    }
    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        if let Some(gpu) = resources.get::<Surface>() {
            pass.set_pipeline(&gpu.pipeline);
            pass.set_bind_group(0, &gpu.bind, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

fn organism_point(
    sim: &Snapshot,
    rect: Rect,
    mapping: Mapping,
    org: &crate::model::Organism,
) -> Pos2 {
    mapping.point(
        rect,
        Vec2::new(
            (f32::from(org.x) + 0.5) / f32::from(sim.world.width),
            (f32::from(org.y) + 0.5) / f32::from(sim.world.height),
        ),
    )
}

pub(crate) struct Marks {
    pub mapping: Mapping,
    pub time: f32,
    pub quality: Quality,
}

pub(crate) fn markers(
    sim: &Snapshot,
    painter: &egui::Painter,
    rect: Rect,
    frame: &Marks,
    selected: Option<u64>,
    pointer: Option<Pos2>,
) -> (Option<u64>, usize) {
    let count = frame.quality.marker_limit().min(sim.population.len());
    let forced = selected
        .and_then(|id| sim.population.iter().position(|o| o.id == id))
        .filter(|&i| i >= count);
    let mut found = None;
    let mut closest = 19.0;
    let mut shown = 0;
    for i in 0..count {
        let org = &sim.population[if i + 1 == count {
            forced.unwrap_or(i)
        } else {
            i
        }];
        let point = organism_point(sim, rect, frame.mapping, org);
        if !rect.expand(20.0).contains(point) {
            continue;
        }
        shown += 1;
        if let Some(p) = pointer
            && p.distance(point) < closest
        {
            closest = p.distance(point);
            found = Some(org.id);
        }
        let dream = sim.recent_dreamers.binary_search(&org.id).is_ok();
        let color = if dream {
            Color32::from_rgb(206, 139, 255)
        } else {
            Color32::from_rgb(121, 238, 218)
        };
        let active = selected == Some(org.id);
        let size = 2.9 + org.energy.max(0.0).sqrt() * 0.9;
        let phase = frame.time * 2.0 + (org.id % 19) as f32 * 0.48;
        let bleed = size * (2.7 + 0.35 * phase.sin());
        for (scale, alpha) in [(1.0, 12), (0.70, 21), (0.47, 40)] {
            painter.circle_filled(
                point,
                bleed * scale,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
            );
        }
        if dream {
            painter.circle_stroke(point, size * 1.68, Stroke::new(0.8_f32, color));
        }
        painter.circle_filled(point, size * 0.60, color);
        painter.circle_filled(
            point + Vec2::new(-0.7, -0.7),
            size * 0.29,
            Color32::from_rgb(241, 240, 255),
        );
        if active {
            painter.circle_stroke(
                point,
                size * 2.35,
                Stroke::new(1.1_f32, Color32::from_rgb(230, 214, 252)),
            );
            painter.text(
                point + Vec2::new(14., -12.),
                egui::Align2::LEFT_BOTTOM,
                format!("SPECIMEN {}", org.id),
                egui::FontId::monospace(10.0),
                Color32::WHITE,
            );
        }
    }
    (found, shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_quality_and_uses_measured_tiles() {
        let world = World::new(191, 193, 42).unwrap();
        let low = Field::new(&world, 3, Quality::Low);
        assert_eq!(
            (low.width, low.height, low.bytes.len()),
            (48, 48, 48 * 48 * 4)
        );
        assert_eq!(low.revision, 3);
        let high = Field::new(&world, 4, Quality::High);
        assert_eq!(high.bytes.len(), 191 * 192 * 4);
        let world = World::new(4, 4, 99).unwrap();
        let field = Field::new(&world, 5, Quality::High);
        assert_eq!(field.bytes[0], (world.food[0] * 255.0).round() as u8);
        assert_eq!(field.bytes[1], (world.hazard[0] * 1275.0).round() as u8);
    }
    #[test]
    fn cursor_anchored_zoom_is_invertible_for_non_square_world() {
        let world = World::new(96, 32, 3).unwrap();
        let rect = Rect::from_min_size(Pos2::new(12.0, 40.0), Vec2::new(944.0, 625.0));
        let target = Pos2::new(715.0, 322.0);
        let mut cam = Camera::default();
        let old = cam.mapping(rect, &world).world(rect, target);
        cam.zoom_at(rect, &world, target, 160.0);
        cam.advance(0.02, false);
        let m = cam.mapping(rect, &world);
        assert!((m.world(rect, target) - old).length() < 1e-5);
        assert!(m.point(rect, old).distance(target) < 1e-3);
        cam.pan(rect, &world, Vec2::new(100., -40.));
        cam.advance(0.02, false);
        assert!(
            cam.mapping(rect, &world)
                .point(rect, old)
                .distance(target + Vec2::new(100., -40.))
                < 1e-3
        );
    }
}
