//! Multisampled 3D scene. The other visualizers retain their single-pass
//! pipelines and allocate no depth or multisample attachments.
use super::{wgpu, FORMAT};

pub(super) const SOURCE: &str = concat!(
    include_str!("../globals.wgsl"),
    "\n",
    include_str!("../orbit.wgsl"),
    "\n",
    include_str!("../background.wgsl"),
    "\n",
    include_str!("../mandala.wgsl"),
    "\n",
    include_str!("../petals.wgsl"),
    "\n",
    include_str!("../orrery.wgsl")
);
const SAMPLES: u32 = 4;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24Plus;

pub(super) struct Targets {
    msaa: wgpu::TextureView,
    depth: wgpu::TextureView,
}

impl Targets {
    pub(super) fn new(device: &wgpu::Device, [width, height]: [u32; 2]) -> Self {
        let attachment = |label, format| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: SAMPLES,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        Self {
            msaa: attachment("Mandala • color", FORMAT),
            depth: attachment("Mandala • depth", DEPTH),
        }
    }
}

pub(super) struct Mandala {
    sky: wgpu::RenderPipeline,
    petals: wgpu::RenderPipeline,
    rings: wgpu::RenderPipeline,
    sparks: wgpu::RenderPipeline,
    silk: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
}

impl Mandala {
    pub(super) fn new(device: &wgpu::Device, uniforms: &wgpu::Buffer) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Torus • Cosmic Mandala"),
            source: wgpu::ShaderSource::Wgsl(SOURCE.into()),
        });
        let params = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&params],
            push_constant_ranges: &[],
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &params,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let pipeline = |vs, fs, solid, additive: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: FORMAT,
                        write_mask: wgpu::ColorWrites::ALL,
                        blend: additive.then_some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::One,
                                dst_factor: wgpu::BlendFactor::One,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: wgpu::BlendComponent::OVER,
                        }),
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: solid,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: SAMPLES,
                    ..Default::default()
                },
                multiview: None,
                cache: None,
            })
        };
        Self {
            sky: pipeline("vs_main", "sky_fs", false, false),
            petals: pipeline("petal_vs", "petal_fs", true, false),
            rings: pipeline("orrery_vs", "orrery_fs", true, false),
            sparks: pipeline("spark_vs", "spark_fs", false, true),
            silk: pipeline("silk_vs", "silk_fs", false, true),
            group,
        }
    }

    pub(super) fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        dest: &wgpu::TextureView,
        targets: &Targets,
        particles: bool,
        flight: f32,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Torus • Cosmic Mandala"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &targets.msaa,
                resolve_target: Some(dest),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.sky);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..3, 0..1);
        // Keep the next scene out of the side view until we enter the
        // aperture. After the exit the original flower is behind the camera.
        let start = u32::from(flight > 0.84);
        let end = 1 + u32::from(flight > 0.24);
        pass.set_pipeline(&self.petals);
        pass.draw(0..8 * 12 * 6, start * 24..end * 24);
        pass.set_pipeline(&self.rings);
        pass.draw(0..20736, start * 3..end * 3);
        pass.set_pipeline(&self.silk);
        pass.draw(0..48 * 6, start * 48..end * 48);
        if (0.34..0.94).contains(&flight) {
            pass.draw(0..48 * 6, 96..144);
        }
        if particles {
            pass.set_pipeline(&self.sparks);
            pass.draw(0..6, start * 960..end * 960);
        }
    }
}
