use super::*;

// Six lower-resolution captures cover the last half second. Sample before
// compositing so the delayed images never contain their own reflections.
const COUNT: usize = 6;

pub(super) struct Echo {
    pub atlas: wgpu::TextureView,
    slices: [wgpu::TextureView; COUNT],
    source: Option<wgpu::BindGroup>,
    index: usize,
    elapsed: f32,
    reset: bool,
}

impl Echo {
    pub fn active(&self) -> bool {
        self.source.is_some()
    }

    pub fn new(
        device: &wgpu::Device,
        gpu: &Resources,
        stage: &wgpu::TextureView,
        size: [u32; 2],
        active: bool,
    ) -> Self {
        // A 1x1 placeholder keeps the layout identical for ordinary looks.
        let [width, height] = if active {
            size.map(|v| v.div_ceil(3))
        } else {
            [1, 1]
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Torus • short delay"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: COUNT as u32,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let slices = std::array::from_fn(|i| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: i as u32,
                array_layer_count: Some(1),
                ..Default::default()
            })
        });
        let source = active.then(|| blit_bindings(device, &gpu.downsample, &gpu.sampler, stage));
        Self {
            atlas: texture.create_view(&Default::default()),
            slices,
            source,
            index: 0,
            elapsed: 0.,
            reset: true,
        }
    }

    pub fn advance(&mut self, frame: &mut Frame) -> bool {
        if !self.active() {
            return false;
        }
        if frame.transition[2] == 0. {
            self.reset = true;
        }
        self.elapsed += frame.distortion[3];
        let capture = self.reset || self.elapsed >= 0.1;
        if capture {
            self.index = (self.index + 1) % COUNT;
            self.elapsed = if self.reset { 0. } else { self.elapsed - 0.1 };
        }
        frame.sky_time[3] = self.index as f32 + self.elapsed * 10.;
        capture
    }

    pub fn record(&mut self, encoder: &mut wgpu::CommandEncoder, pipe: &wgpu::RenderPipeline) {
        for (i, view) in self.slices.iter().enumerate() {
            if !self.reset && i != self.index {
                continue;
            }
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Torus • capture echo"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, self.source.as_ref().unwrap(), &[]);
            pass.draw(0..3, 0..1);
        }
        self.reset = false;
    }
}
