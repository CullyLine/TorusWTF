use eframe::{egui, egui_wgpu, wgpu};
use wgpu::util::DeviceExt;
mod echo;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod layer_tests;
mod mandala;
mod paint;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod paint_tests;
const BLIT: &str = concat!(
    include_str!("globals.wgsl"),
    "\n",
    include_str!("present.wgsl")
);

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
    include_str!("post.wgsl"),
    "\n",
    include_str!("paint.wgsl")
);
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
#[cfg(test)]
#[test]
fn validates_shaders_and_uniform_layout() {
    for source in [SCENE, CHOIR, POST, BLIT, mandala::SOURCE, paint::SOURCE] {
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
    pub layers: [[f32; 4]; crate::layers::COUNT],
    pub distortion: [f32; 4],
    pub trace: [f32; 4],
    pub transition: [f32; 4],
    pub sky: [f32; 4],
    pub sky_mix: [f32; 4],
    pub sky_drive: [f32; 4],
    pub sky_time: [f32; 4],
    pub paint: [f32; 4],
}

struct Surface {
    targets: Option<mandala::Targets>,
    size: [u32; 2],
    view: wgpu::TextureView,
    bindings: wgpu::BindGroup,
    history: Option<History>,
    echo: echo::Echo,
    paint: Option<paint::Paint>,
}
// Previous and next are separate textures: no sampling the render attachment.
// Only allocate them for a look that uses time-based compositing.
struct History {
    views: [wgpu::TextureView; 2],
    inputs: [wgpu::BindGroup; 2],
    outputs: [wgpu::BindGroup; 2],
    read: usize,
    shown: usize,
}
struct Resources {
    mandala: mandala::Mandala,
    post: wgpu::RenderPipeline,
    composite: wgpu::RenderPipeline,
    present: wgpu::RenderPipeline,
    downsample: wgpu::RenderPipeline,
    spill: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    surface: Option<Surface>,
    scene: ScenePass,
    choir: ScenePass,
    uniforms: wgpu::Buffer,
}
struct ScenePass {
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
}

fn make_pipeline(
    device: &wgpu::Device,
    label: &'static str,
    source: &'static str,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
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
}

fn target(device: &wgpu::Device, size: [u32; 2]) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("Torus • visual buffer"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn blit_bindings(
    device: &wgpu::Device,
    pipe: &wgpu::RenderPipeline,
    sampler: &wgpu::Sampler,
    view: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Torus • blit"),
        layout: &pipe.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

fn inputs(
    device: &wgpu::Device,
    gpu: &Resources,
    stage: &wgpu::TextureView,
    atlas: &wgpu::TextureView,
    wet: &wgpu::TextureView,
    previous: Option<&wgpu::TextureView>,
) -> wgpu::BindGroup {
    let pipeline = if previous.is_some() {
        &gpu.composite
    } else {
        &gpu.post
    };
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Torus • compositor inputs"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: gpu.uniforms.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(stage),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&gpu.sampler),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(atlas),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(previous.unwrap_or(stage)),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(wet),
            },
        ],
    })
}

impl History {
    fn new(
        device: &wgpu::Device,
        gpu: &Resources,
        stage: &wgpu::TextureView,
        atlas: &wgpu::TextureView,
        wet: &wgpu::TextureView,
        size: [u32; 2],
    ) -> Self {
        let views = std::array::from_fn(|_| target(device, size));
        let inputs = views
            .each_ref()
            .map(|view| inputs(device, gpu, stage, atlas, wet, Some(view)));
        let outputs = views
            .each_ref()
            .map(|view| blit_bindings(device, &gpu.present, &gpu.sampler, view));
        Self {
            views,
            inputs,
            outputs,
            read: 0,
            shown: 0,
        }
    }

    fn draw(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        pipe: &wgpu::RenderPipeline,
        transitioning: bool,
    ) {
        self.shown = 1 - self.read;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Torus • temporal composite"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.views[self.shown],
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, &self.inputs[self.read], &[]);
        pass.draw(0..3, 0..1);
        // During a portal/dissolve, keep the outgoing scene frozen.
        if !transitioning {
            self.read = self.shown;
        }
    }
}

pub fn setup(state: &egui_wgpu::RenderState) {
    let device = &state.device;
    let post = make_pipeline(device, "Torus • screen style", POST, state.target_format);
    let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Torus • scene parameters"),
        contents: bytemuck::bytes_of(&Frame::default()),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let scene_pass = |label, source| {
        let pipeline = make_pipeline(device, label, source, FORMAT);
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
        composite: make_pipeline(device, "Torus • feedback", POST, FORMAT),
        present: make_pipeline(device, "Torus • present", BLIT, state.target_format),
        downsample: make_pipeline(device, "Torus • delay", BLIT, FORMAT),
        spill: make_pipeline(device, "Torus • wet paint", paint::SOURCE, FORMAT),
        sampler: device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        }),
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
        let want_echo = self.lens[2] == crate::look::ECHOES as f32;
        let resize = gpu
            .surface
            .as_ref()
            .is_none_or(|s| s.size != size || s.echo.active() != want_echo);
        if resize {
            let view = target(device, size);
            let echo = echo::Echo::new(device, gpu, &view, size, want_echo);
            let bindings = inputs(device, gpu, &view, &echo.atlas, &view, None);
            gpu.surface = Some(Surface {
                targets: None,
                size,
                view,
                bindings,
                history: None,
                echo,
                paint: None,
            });
        }
        let mut frame = *self;
        let temporal = self.trace[3] > 0.;
        let wet = self.lens[3] == crate::look::PAINT as f32 && self.fx[0] > 0.0001;
        let surface = gpu.surface.as_ref().unwrap();
        // Allocate on the first wet frame. Keep the bindings across dry beats
        // so modulating from zero never reallocates or discards a transition.
        if wet && surface.paint.is_none() {
            let paint = paint::Paint::new(device, gpu, &surface.view, size);
            let bind = |old| {
                inputs(
                    device,
                    gpu,
                    &surface.view,
                    &surface.echo.atlas,
                    &paint.view,
                    old,
                )
            };
            let bindings = bind(None);
            let history_inputs = surface
                .history
                .as_ref()
                .map(|h| h.views.each_ref().map(|v| bind(Some(v))));
            let surface = gpu.surface.as_mut().unwrap();
            surface.paint = Some(paint);
            surface.bindings = bindings;
            if let (Some(history), Some(updated)) = (&mut surface.history, history_inputs) {
                history.inputs = updated;
            }
        }
        let surface = gpu.surface.as_ref().unwrap();
        if temporal && surface.history.is_none() {
            let field = surface.paint.as_ref().map_or(&surface.view, |p| &p.view);
            let history =
                History::new(device, gpu, &surface.view, &surface.echo.atlas, field, size);
            gpu.surface.as_mut().unwrap().history = Some(history);
            frame.transition[2] = 0.;
        }
        let surface = gpu.surface.as_mut().unwrap();
        if !temporal {
            surface.history = None;
        }
        let capture = surface.echo.advance(&mut frame);
        if let Some(paint) = &mut surface.paint {
            paint.advance(&mut frame, wet);
        }
        queue.write_buffer(&gpu.uniforms, 0, bytemuck::bytes_of(&frame));
        let spatial = self.observer[3] > 0.;
        if spatial && self.tuning[3] == crate::look::MANDALA as f32 {
            let targets = surface
                .targets
                .get_or_insert_with(|| mandala::Targets::new(device, size));
            gpu.mandala.draw(encoder, &surface.view, targets, self);
        } else {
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
        }
        if capture {
            surface.echo.record(encoder, &gpu.downsample);
        }
        if wet {
            surface.paint.as_ref().unwrap().draw(encoder, &gpu.spill);
        }
        if let Some(history) = surface.history.as_mut() {
            history.draw(
                encoder,
                &gpu.composite,
                frame.transition[1] < 1. && frame.transition[2] > 0.,
            );
        }
        Vec::new()
    }
    fn paint(
        &self,
        _: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let gpu = resources.get::<Resources>().unwrap();
        let surface = gpu.surface.as_ref().unwrap();
        if let Some(history) = &surface.history {
            pass.set_pipeline(&gpu.present);
            pass.set_bind_group(0, &history.outputs[history.shown], &[]);
        } else {
            pass.set_pipeline(&gpu.post);
            pass.set_bind_group(0, &surface.bindings, &[]);
        }
        pass.draw(0..3, 0..1);
    }
}
