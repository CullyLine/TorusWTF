//! Exercise the shared single-pass shader on a real adapter, including the
//! silent preview path. Normal unit tests remain runnable on headless CI.
use super::{make_pipeline, wgpu::*, Frame, FORMAT, SCENE};
use crate::{
    analysis,
    catalog::PRESETS,
    engine::Engine,
    layers,
    look::{Look, BACKGROUNDS, ECHOES, SKY_NAMES},
};
use util::DeviceExt;

const W: u32 = 256;
const H: u32 = 168;

pub(super) fn readback<'a>(
    device: &'a Device,
    queue: &'a Queue,
    [width, height]: [u32; 2],
) -> impl Fn(&RenderPipeline, &BindGroup) -> Vec<u8> + 'a {
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let readback = device.create_buffer(&BufferDescriptor {
        label: None,
        size: u64::from(width * height * 4),
        mapped_at_creation: false,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
    });
    move |pipeline: &RenderPipeline, bindings: &BindGroup| {
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bindings, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &readback,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: None,
                },
            },
            size,
        );
        queue.submit([encoder.finish()]);
        let slice = readback.slice(..);
        slice.map_async(MapMode::Read, |result| result.unwrap());
        device.poll(Maintain::Wait);
        let pixels = slice.get_mapped_range().to_vec();
        readback.unmap();
        pixels
    }
}

#[test]
#[ignore = "requires a GPU adapter"]
fn layer_pixels() {
    let instance = Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
    let pipeline = make_pipeline(&device, "Layer tests", SCENE, FORMAT);
    let uniforms = device.create_buffer_init(&util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::bytes_of(&Frame::default()),
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
    });
    let bindings = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[BindGroupEntry {
            binding: 0,
            resource: uniforms.as_entire_binding(),
        }],
    });
    let pixels = readback(&device, &queue, [W, H]);
    let render = |frame: &Frame| {
        queue.write_buffer(&uniforms, 0, bytemuck::bytes_of(frame));
        pixels(&pipeline, &bindings)
    };
    let mut failures = Vec::new();
    let mut rows = Vec::new();
    for preset in &PRESETS {
        let mut look = Look::from_hash(preset.hash).unwrap();
        if look.spatial() {
            continue;
        }
        look.background = 0;
        look.camera = 0;
        let mut engine = Engine::default();
        let advance = |engine: &mut Engine, look: &mut Look| {
            let mut frame = engine.frame(
                look,
                1. / 60.,
                [0.; analysis::COUNT],
                &[0.; analysis::N],
                &[0.; 36],
            );
            frame.screen[..2].copy_from_slice(&[W as f32, H as f32]);
            frame
        };
        let mut ensemble = advance(&mut engine, &mut look);
        let mut row = Vec::new();
        for (i, layer) in preset.defaults.iter().enumerate() {
            engine.solo = Some(i);
            engine.preview = Some(i);
            let mut solo = advance(&mut engine, &mut look);
            let peak = layer.attack + layer.release.min(1.) * 0.18;
            for _ in 0..(peak * 60.) as usize {
                solo = advance(&mut engine, &mut look);
            }
            ensemble.layers[i] = solo.layers[i];
            let pixels = render(&solo);
            let lit = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[..3].iter().any(|&c| c > 20))
                .count();
            if lit < 12 {
                failures.push((preset.hash, preset.names[i], lit));
            }
            row.push(pixels);
        }
        row.push(render(&ensemble));
        rows.push(row);
        ensemble.layers = [[0.; 4]; layers::COUNT];
        ensemble.audio = [1.; 4];
        ensemble.beat = [1.; 4];
        ensemble.mood = [1.; 4];
        ensemble.accents[2] = 1.;
        let muted = render(&ensemble);
        assert!(
            muted.as_chunks::<4>().0.iter().all(|p| p[..3] == [0; 3]),
            "leak in {}",
            preset.hash
        );
    }
    let skies = background_pixels(render);
    if std::env::var_os("TORUS_LAYER_SHEET").is_some() {
        std::fs::create_dir_all("target").unwrap();
        sheet("target/layer-sheet.png", [W, H], rows);
        sheet("target/background-sheet.png", [W, H], skies);
    }
    assert!(failures.is_empty(), "dim or missing previews: {failures:?}");
}

// Compare pairs on the same adapter. Only require a handful of changed RGB
// pixels so low-light details and tiny sparks survive different rounding.
pub(super) fn differs(a: &[u8], b: &[u8]) -> bool {
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0.iter())
        .filter(|(x, y)| (0..3).any(|i| x[i].abs_diff(y[i]) >= 2))
        .take(8)
        .count()
        == 8
}

fn background_pixels(render: impl Fn(&Frame) -> Vec<u8>) -> Vec<Vec<Vec<u8>>> {
    // Frozen Helix camera, no foreground. Vary only the background uniforms.
    let mut ensemble = Frame {
        screen: [W as f32, H as f32, 8., 4.],
        tuning: [1., 0., 0., 0.],
        eye: [0.31, -0.18, 0., 0.],
        colors: [
            [0.29, 0.96, 0.89, 1.],
            [0.27, 0.52, 1., 1.],
            [0.79, 0.47, 1., 1.],
        ],
        lens: [1., 0.72, 0., 0.],
        layers: [[0.; 4]; layers::COUNT],
        sky: [1., 1., 1., 0.08],
        sky_mix: [1., 1., 1., 0.65],
        sky_drive: [0.8, 0.85, 0.9, 0.52],
        sky_time: [4.8, 5.3, 6.1, 0.],
        ..Frame::default()
    };
    let blank = render(&ensemble);
    assert!(blank.as_chunks::<4>().0.iter().all(|p| p[..3] == [0; 3]));
    let mut rows = Vec::new();
    for (mode, name) in BACKGROUNDS.iter().enumerate().skip(1) {
        ensemble.lens[2] = mode as f32;
        let full = render(&ensemble);
        assert!(differs(&full, &blank), "{name} invisible");
        let mut muted = ensemble;
        muted.sky_mix[..3].fill(0.);
        assert!(render(&muted) == blank, "{name} leaks when muted");

        let mut row = Vec::new();
        for (i, layer) in SKY_NAMES[mode].iter().enumerate() {
            let mut solo = muted;
            solo.sky_mix[i] = 1.;
            let pixels = render(&solo);
            // Near and far copies sample history only in the post pass.
            if mode == ECHOES && i < 2 {
                assert!(pixels == blank, "{layer} leaked into the scene pass");
            } else {
                assert!(differs(&pixels, &blank), "{name} / {layer} invisible");
                let mut without = ensemble;
                without.sky_mix[i] = 0.;
                assert!(differs(&render(&without), &full), "{name} / {layer} mute");
                solo.sky_drive[i] = 0.;
                assert!(differs(&render(&solo), &pixels), "{name} / {layer} drive");
            }
            row.push(pixels);
        }
        row.push(full);
        rows.push(row);
    }
    rows
}

pub(super) fn sheet(path: &str, [w, h]: [u32; 2], rows: Vec<Vec<Vec<u8>>>) {
    let file = std::fs::File::create(path).unwrap();
    let mut encoder = png::Encoder::new(file, w * rows[0].len() as u32, h * rows.len() as u32);
    encoder.set_color(png::ColorType::Rgba);
    let mut data = Vec::new();
    for row in rows {
        for line in 0..h as usize {
            for tile in &row {
                data.extend_from_slice(&tile[line * w as usize * 4..(line + 1) * w as usize * 4]);
            }
        }
    }
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&data)
        .unwrap();
}
