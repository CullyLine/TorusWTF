//! Hold each raw stage still so movement in the scene can't pass for
//! movement in the paint. Exercise all three render paths on one adapter.
use super::{
    egui::mutex::RwLock,
    egui_wgpu::{CallbackTrait, RenderState, Renderer, ScreenDescriptor},
    layer_tests::{differs, readback, sheet},
    setup, wgpu, Frame, Resources, FORMAT,
};
use crate::{
    analysis::{COUNT, N},
    catalog::PRESETS,
    engine::Engine,
    look::{Look, PAINT},
};

#[test]
#[ignore = "requires a GPU adapter"]
fn paint_pixels() {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
    let renderer = Renderer::new(&device, FORMAT, None, 1, false);
    let state = RenderState {
        adapter,
        available_adapters: vec![],
        device,
        queue,
        target_format: FORMAT,
        renderer: RwLock::new(renderer).into(),
    };
    setup(&state);
    let (device, queue) = (&state.device, &state.queue);
    let screen = ScreenDescriptor {
        size_in_pixels: [384, 216],
        pixels_per_point: 1.,
    };
    let pixels = readback(device, queue, screen.size_in_pixels);
    let prepare = |frame: &Frame| {
        let mut encoder = device.create_command_encoder(&Default::default());
        let mut renderer = state.renderer.write();
        let commands = frame.prepare(
            device,
            queue,
            &screen,
            &mut encoder,
            &mut renderer.callback_resources,
        );
        queue.submit(commands.into_iter().chain([encoder.finish()]));
    };
    let capture = |override_frame: Option<&Frame>| {
        let renderer = state.renderer.read();
        let gpu = renderer.callback_resources.get::<Resources>().unwrap();
        if let Some(frame) = override_frame {
            queue.write_buffer(&gpu.uniforms, 0, bytemuck::bytes_of(frame));
        }
        pixels(&gpu.post, &gpu.surface.as_ref().unwrap().bindings)
    };
    let post = |frame: &Frame| capture(Some(frame));
    let mut rows = Vec::new();
    let dump = std::env::var_os("TORUS_PAINT_SHEET").is_some();
    for preset in &PRESETS {
        let name = preset.hash;
        let mut look = Look::from_hash(name).unwrap();
        look.style = PAINT;
        let mut engine = Engine::default();
        let wave: [f32; N] = std::array::from_fn(|i| (i as f32 * 0.026).sin() * 0.34);
        let mut advance = |tick: u32| {
            let mut signals = [0.44; COUNT];
            signals[1] = 0.76;
            signals[3] = f32::from(tick % 30 < 4);
            signals[4] = 0.;
            signals[6] = signals[3];
            let mut frame = engine.frame(&mut look, 1. / 60., signals, &wave, &[0.4; 36]);
            frame.screen[..2].copy_from_slice(&screen.size_in_pixels.map(|x| x as f32));
            frame.fx[0] = 1.;
            frame
        };
        let mut frame = Frame::default();
        for tick in 0..90 {
            frame = advance(tick);
        }
        prepare(&frame);
        let frozen = capture(None);
        prepare(&frame);
        assert!(
            !differs(&frozen, &capture(None)),
            "{name} drifts while frozen"
        );

        frame.audio = [0.; 4];
        frame.beat = [0.; 4];
        frame.mood = [0.; 4];
        frame.fx[0] = 0.;
        let dry = post(&frame);
        frame.lens[3] = 0.;
        assert!(dry == post(&frame), "{name} changed at zero amount");
        frame.lens[3] = PAINT as f32;
        frame.fx[0] = 1.;
        let wet = post(&frame);
        assert!(differs(&dry, &wet), "{name} missing paint");
        let mut previous = frame;
        previous.lens[3] -= 1.;
        assert!(differs(&wet, &post(&previous)), "{name} fell through");
        let mut later = frame;
        later.screen[2] += 0.6;
        let moved = post(&later);
        assert!(differs(&wet, &moved), "{name} static paint");
        frame.audio = [1., 0.6, 0.8, 1.];
        frame.beat = [0.5, 0.8, 1., 0.4];
        let hit = post(&frame);
        assert!(differs(&wet, &hit), "{name} ignores audio");
        if dump {
            // The last column shows the effect in motion with a live stage.
            for tick in 90..114 {
                frame = advance(tick);
                prepare(&frame);
            }
            rows.push(vec![dry, wet, hit, capture(None)]);
        }

        // A full-strength frame must carry through the feedback compositor
        // when the next frame's style amount drops.
        frame = advance(114);
        frame.trace[3] = 1.;
        frame.trace[0] = 0.9;
        prepare(&frame);
        frame.transition[2] = 1.;
        frame.fx[0] = 0.15;
        prepare(&frame);
        frame.trace[0] = 0.;
        let direct = post(&frame);
        let renderer = state.renderer.read();
        let gpu = renderer.callback_resources.get::<Resources>().unwrap();
        let history = gpu.surface.as_ref().unwrap().history.as_ref().unwrap();
        let shown = &history.outputs[history.shown];
        let feedback = pixels(&gpu.present, shown);
        assert!(differs(&direct, &feedback), "{name} missing feedback");
    }
    if dump {
        std::fs::create_dir_all("target").unwrap();
        sheet("target/paint-sheet.png", screen.size_in_pixels, rows);
    }
}
