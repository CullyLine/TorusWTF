use eframe::{egui, egui_wgpu, wgpu};
use wgpu::util::DeviceExt;
mod mandala;

const SCENE: &str = concat!(
    include_str!("globals.wgsl"),
    "\n",
    include_str!("orbit.wgsl"),
    "\n",
    include_str!("geometry.wgsl"),
    "\n",
    include_str!("plasma.wgsl"),
    "\n",
    include_str!("background.wgsl"),
    "\n",
    include_str!("scene.wgsl")
);
const CHOIR: &str = concat!(
    include_str!("globals.wgsl"),
    "\n",
    include_str!("orbit.wgsl"),
    "\n",
    include_str!("background.wgsl"),
    "\n",
    include_str!("embers.wgsl"),
    "\n",
    include_str!("liquid.wgsl"),
    "\n",
    include_str!("choir.wgsl")
);
const POST: &str = concat!(
    include_str!("globals.wgsl"),
    "\n",
    include_str!("post.wgsl")
);
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
#[cfg(test)]
#[test]
fn validates_shaders_and_uniform_layout() {
    for source in [SCENE, CHOIR, POST, mandala::SOURCE] {
        let shader = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
        let layout = shader
            .types
            .iter()
            .find(|(_, ty)| ty.name.as_deref() == Some("Globals"))
            .unwrap()
            .1;
        if let naga::TypeInner::Struct { span, .. } = layout.inner {
            assert_eq!(span as usize, std::mem::size_of::<Frame>());
        }
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&shader)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
    }
}

#[derive(Clone, Copy, Default, bytemuck::Zeroable, bytemuck::Pod)]
#[repr(C)]
pub struct Frame {
    pub screen: [f32; 4],
    pub audio: [f32; 4],
    pub tuning: [f32; 4],
    pub colors: [[f32; 4]; 3],
    pub beat: [f32; 4],
    pub mood: [f32; 4],
    pub detail: [f32; 4],
    pub travel: [f32; 4],
    pub eye: [f32; 4],
    pub lens: [f32; 4],
    pub fx: [f32; 4],
    pub accents: [f32; 4],
    pub bodies: [[f32; 4]; 16],
    pub wave: [[f32; 4]; 32],
    pub bars: [[f32; 4]; 9],
    pub observer: [f32; 4],
    pub forward: [f32; 4],
    pub right: [f32; 4],
    pub up: [f32; 4],
    pub bloom: [f32; 4],
    pub framing: [f32; 4],
    pub petals: [[f32; 4]; 24],
    pub liquid: [f32; 4],
}

struct Surface {
    targets: Option<mandala::Targets>,
    size: [u32; 2],
    view: wgpu::TextureView,
    bindings: wgpu::BindGroup,
}
struct Resources {
    mandala: mandala::Mandala,
    post: wgpu::RenderPipeline,
    surface: Option<Surface>,
    scene: ScenePass,
    choir: ScenePass,
    uniforms: wgpu::Buffer,
}
struct ScenePass {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
}

pub fn setup(state: &egui_wgpu::RenderState) {
    let device = &state.device;
    let make_pipeline = |label: &'static str, source: &'static str, format: wgpu::TextureFormat| {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            multisample: Default::default(),
            depth_stencil: None,
            multiview: None,
            cache: None,
        })
    };
    let post = make_pipeline("Torus • screen style", POST, state.target_format);
    let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Torus • scene parameters"),
        contents: bytemuck::bytes_of(&Frame::default()),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let scene_pass = |label, source| {
        let pipeline = make_pipeline(label, source, FORMAT);
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        ScenePass { pipeline, bindings }
    };
    state.renderer.write().callback_resources.insert(Resources {
        mandala: mandala::Mandala::new(device, &uniforms),
        post,
        surface: None,
        scene: scene_pass("Torus • world", SCENE),
        choir: scene_pass("Torus • Lava Choir", CHOIR),
        uniforms,
    });
}

impl egui_wgpu::CallbackTrait for Frame {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let gpu = resources.get_mut::<Resources>().unwrap();
        let [w, h, _, _] = self.screen;
        let scale = (device.limits().max_texture_dimension_2d as f32 / w.max(h)).min(1.);
        let size = [w, h].map(|v| (v * scale).round().max(1.) as u32);
        if gpu.surface.as_ref().is_none_or(|s| s.size != size) {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Torus • stage"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            });
            let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &gpu.post.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: gpu.uniforms.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            });
            gpu.surface = Some(Surface {
                targets: None,
                size,
                view,
                bindings,
            });
        }
        let surface = gpu.surface.as_mut().unwrap();
        queue.write_buffer(&gpu.uniforms, 0, bytemuck::bytes_of(self));
        let spatial = self.observer[3] > 0.;
        if spatial && self.tuning[3] == crate::look::MANDALA as f32 {
            let targets = surface
                .targets
                .get_or_insert_with(|| mandala::Targets::new(device, size));
            gpu.mandala.draw(
                encoder,
                &surface.view,
                targets,
                self.detail[0] + self.accents[2] > 0.,
                self.bloom[1],
            );
            return Vec::new();
        }
        surface.targets = None;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Torus • world pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &surface.view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        let stage = if spatial { &gpu.choir } else { &gpu.scene };
        pass.set_pipeline(&stage.pipeline);
        pass.set_bind_group(0, &stage.bindings, &[]);
        pass.draw(0..3, 0..1);
        Vec::new()
    }
    fn paint(
        &self,
        _: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let gpu = resources.get::<Resources>().unwrap();
        pass.set_pipeline(&gpu.post);
        pass.set_bind_group(0, &gpu.surface.as_ref().unwrap().bindings, &[]);
        pass.draw(0..3, 0..1);
    }
}
