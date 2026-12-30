//! Transport pigment separately from the final image. This way feedback,
//! outlines and glitches never become new sources of wet paint.
use super::*;

pub(super) const SOURCE: &str = concat!(
    include_str!("../globals.wgsl"),
    "\n",
    include_str!("../pigment.wgsl")
);

#[derive(Default)]
struct Flow {
    source: Option<(usize, bool, usize)>,
    time: f32,
    impact: f32,
    age: f32,
    strength: f32,
}

impl Flow {
    fn step(&mut self, frame: &mut Frame, active: bool) {
        if !active {
            *self = Self::default();
            return;
        }
        let source = (
            frame.tuning[3] as usize,
            frame.observer[3] > 0.,
            frame.lens[2] as usize,
        );
        let elapsed = frame.screen[2] - self.time;
        let warm = self.source == Some(source) && (0.0..=0.25).contains(&elapsed);
        if !warm {
            *self = Self::default();
        }
        self.source = Some(source);
        self.time = frame.screen[2];
        let dt = if warm { elapsed.min(0.1) } else { 0. };
        self.age += dt;
        // A single hit launches the drops. Let them fall after the transient.
        let hit = frame.beat[2].max(frame.beat[0] * 0.8);
        if hit > 0.42 && hit > self.impact + 0.08 && (self.strength == 0. || self.age > 0.22) {
            self.age = 0.;
            self.strength = hit.min(1.25);
        }
        self.impact = hit;
        frame.paint = [dt, f32::from(warm), self.age, self.strength];
    }
}

pub(super) struct Paint {
    pub view: wgpu::TextureView,
    field: wgpu::Texture,
    last: wgpu::Texture,
    inputs: wgpu::BindGroup,
    flow: Flow,
}

impl Paint {
    pub fn new(
        device: &wgpu::Device,
        gpu: &Resources,
        stage: &wgpu::TextureView,
        size: [u32; 2],
    ) -> Self {
        // A fixed physical scale keeps drips equally wide on phone and desktop.
        let scale = (270. / size[0].min(size[1]) as f32).min(1.);
        let [width, height] = size.map(|d| (d as f32 * scale).round().max(1.) as u32);
        let texture = |usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Torus • pigment"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | usage,
                view_formats: &[],
            })
        };
        let field = texture(wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let last = texture(wgpu::TextureUsages::COPY_DST);
        let view = field.create_view(&Default::default());
        let inputs = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Torus • pigment inputs"),
            layout: &gpu.spill.get_bind_group_layout(0),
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
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(
                        &last.create_view(&Default::default()),
                    ),
                },
            ],
        });
        Self {
            view,
            field,
            last,
            inputs,
            flow: Flow::default(),
        }
    }

    pub fn advance(&mut self, frame: &mut Frame, active: bool) {
        self.flow.step(frame, active);
    }

    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, pipe: &wgpu::RenderPipeline) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Torus • paint flow"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, &self.inputs, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        // Keep a stable output binding for both direct and temporal rendering.
        encoder.copy_texture_to_texture(
            self.field.as_image_copy(),
            self.last.as_image_copy(),
            self.field.size(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paint_releases_after_a_hit_and_resets_after_a_cut_or_dry_frame() {
        let mut flow = Flow::default();
        let mut f = Frame::default();
        f.beat[2] = 1.;
        flow.step(&mut f, true);
        assert_eq!(f.paint, [0., 0., 0., 1.]);
        f.beat[2] = 0.;
        f.screen[2] += 0.07;
        flow.step(&mut f, true);
        assert_eq!(f.paint, [0.07, 1., 0.07, 1.]);
        flow.step(&mut f, true);
        assert_eq!(f.paint[0], 0.);
        f.tuning[3] += 1.;
        flow.step(&mut f, true);
        assert_eq!(f.paint, [0.; 4]);
        flow.step(&mut f, true);
        assert_eq!(f.paint[1], 1.);
        flow.step(&mut f, false);
        flow.step(&mut f, true);
        assert_eq!(f.paint, [0.; 4]);
    }
}
