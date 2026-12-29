mod analysis;
mod audio;
mod catalog;
mod engine;
mod flight;
mod folds;
#[cfg(not(target_arch = "wasm32"))]
#[path = "native_audio.rs"]
mod host;
#[cfg(target_arch = "wasm32")]
#[path = "web_audio.rs"]
mod host;
mod layers;
mod liquid;
mod look;
mod render;
mod snapshot;
mod softbody;
mod ui;
use audio::{Command, Source, Status};
use eframe::egui::{self, *};
use look::Look;

pub struct Studio {
    audio: host::Audio,
    state: Status,
    analyser: analysis::Analysis,
    look: Look,
    presets: ui::presets::Presets,
    volume: f32,
    unmuted_volume: f32,
    clock: f32,
    engine: engine::Engine,
    tab: usize,
    style_page: usize,
    sky_edit: Option<usize>,
    editing_route: usize,
    editing_layer: Option<(usize, usize)>,
    focus: bool,
    panel: bool,
    last_compact: Option<bool>,
    capture: Option<f32>,
    notice: Option<(String, f32)>,
    fullscreen: bool,
}

impl Studio {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        render::setup(
            cc.wgpu_render_state
                .as_ref()
                .expect("GPU renderer is required"),
        );
        let presets = ui::presets::Presets::load();
        let look = presets.current().unwrap_or_default();
        // Open a shareable performance without modifying a saved look.
        #[cfg(target_arch = "wasm32")]
        let look = Look::from_hash(&cc.integration_info.web_info.location.hash).unwrap_or(look);
        Self {
            audio: host::Audio::new(),
            state: Status::default(),
            analyser: analysis::Analysis::new(),
            look,
            presets,
            volume: 0.65,
            unmuted_volume: 0.65,
            clock: 0.,
            engine: Default::default(),
            tab: 0,
            style_page: 0,
            sky_edit: None,
            editing_route: 0,
            editing_layer: None,
            focus: false,
            panel: false,
            last_compact: None,
            capture: None,
            notice: None,
            fullscreen: false,
        }
    }

    fn act(&mut self, cmd: Command) {
        if !matches!(cmd, Command::Volume(_) | Command::Toggle) {
            self.analyser.reset();
            self.engine.clear_audio();
        }
        self.audio.act(cmd);
    }

    fn play(&mut self) {
        self.act(match self.state.source {
            Source::None => Command::Demo,
            Source::File | Source::Demo => Command::Toggle,
            _ => Command::Stop,
        });
    }

    fn notify(&mut self, msg: impl Into<String>) {
        self.notice = Some((msg.into(), self.clock + 3.5));
    }
    fn capture(&mut self, ctx: &Context) {
        if self.capture.is_none() {
            self.capture = Some(self.clock);
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
        }
    }

    fn toggle_fullscreen(&mut self, ctx: &Context) {
        self.fullscreen = !self.fullscreen;
        self.focus = self.fullscreen;
        #[cfg(not(target_arch = "wasm32"))]
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ctx;
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if self.fullscreen {
                    if let Some(el) = doc.document_element() {
                        let _ = el.request_fullscreen();
                    }
                } else if doc.fullscreen_element().is_some() {
                    doc.exit_fullscreen();
                }
            }
        }
    }
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.1);
        self.clock += dt;
        if !self.presets.is_open() && self.capture.is_none() && !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(Key::Space)) {
                self.play();
            }
            if ctx.input(|i| i.key_pressed(Key::H)) {
                self.focus = !self.focus;
            }
            if self.look.layer_target().is_some()
                && ctx.input(|i| i.key_pressed(Key::L) && !i.modifiers.any())
            {
                self.open_layers(self.tab != 3 || !self.panel);
                self.panel = true;
                self.focus = false;
            }
            if self.look.mandala_3d() && ctx.input(|i| i.key_pressed(Key::D) && !i.modifiers.any())
            {
                self.engine.flight.launch();
            }
            if self.look.lava_3d() && ctx.input(|i| i.key_pressed(Key::B) && !i.modifiers.any()) {
                self.engine.liquid.split(0);
            }
            if ctx.input(|i| i.key_pressed(Key::F)) {
                self.toggle_fullscreen(ctx);
            }
            if ctx.input(|i| i.key_pressed(Key::S)) {
                self.capture(ctx);
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                if self.fullscreen {
                    self.toggle_fullscreen(ctx);
                }
                self.focus = false;
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                self.look.scene = (self.look.scene + 1) % look::SCENES.len();
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
                self.look.scene = (self.look.scene + look::SCENES.len() - 1) % look::SCENES.len();
            }
        }
        if self.presets.needs_capture() && self.capture.is_none() {
            // Request only when this frame will be rendered without any controls.
            self.capture(ctx);
        }
        if let Some(t) = self.capture {
            if let Some(img) = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            }) {
                self.capture = None;
                if self.presets.needs_capture() {
                    self.finish_save(Some(&img));
                } else if let Err(msg) = snapshot::save(&img) {
                    self.notify(msg);
                }
            } else if self.clock - t > 5. {
                self.capture = None;
                if self.presets.needs_capture() {
                    self.finish_save(None);
                } else {
                    self.notify("Snapshot unavailable on this device");
                }
            }
        }
        let mut samples = [0.; analysis::N];
        let status = self.audio.poll(&mut samples);
        if status.playing != self.state.playing
            || status.source != self.state.source
            || (status.position - self.state.position).abs() > 0.5
        {
            self.analyser.reset();
            self.engine.clear_audio();
        }
        if !status.playing {
            samples.fill(0.);
        }
        self.state = status;
        let signals = if self.state.playing {
            self.analyser.process(&samples, self.state.rate, dt)
        } else {
            [0.; analysis::COUNT]
        };
        let params = self
            .engine
            .frame(&mut self.look, dt, signals, &samples, &self.analyser.bars);
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(ui::BG))
            .show(ctx, |ui| {
                self.draw(ui, params);
            });
        ctx.request_repaint();
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<(), wasm_bindgen::JsValue> {
    console_error_panic_hook::set_once();
    let runner = eframe::WebRunner::new();
    runner
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|cc| Ok(Box::new(Studio::new(cc)))),
        )
        .await?;
    // The page owns this single runner for its entire lifetime.
    std::mem::forget(runner);
    Ok(())
}
