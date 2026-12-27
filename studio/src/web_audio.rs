//! Browser transport. Audio stays in the Web Audio graph. Only the latest
//! analysis window crosses into Wasm, even for a very large local file.
use crate::audio::{Command, Source, Status};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    AnalyserNode, AudioContext, AudioContextState, AudioNode, DisplayMediaStreamConstraints, Event,
    GainNode, HtmlAudioElement, HtmlInputElement, MediaStream, MediaStreamConstraints,
    MediaStreamTrack, Url,
};

// Own a capture or URL immediately, even while a request is pending. Dropping
// a cancelled request must release the microphone or screen share as well.
enum Media {
    File(HtmlAudioElement, Option<String>),
    Live(MediaStream),
}

impl Drop for Media {
    fn drop(&mut self) {
        match self {
            Self::File(el, object_url) => {
                let _ = el.pause();
                let _ = el.remove_attribute("src");
                el.load();
                if let Some(url) = object_url {
                    let _ = Url::revoke_object_url(url);
                }
            }
            Self::Live(stream) => {
                for track in stream.get_tracks() {
                    track.unchecked_into::<MediaStreamTrack>().stop();
                }
            }
        }
    }
}

struct Input {
    media: Media,
    node: AudioNode,
    meters: [AnalyserNode; 2],
    output: Option<GainNode>,
    status: Status,
    started: f64,
    play_failed: Rc<Cell<bool>>,
}

impl Input {
    fn connect(
        ctx: &AudioContext,
        media: Media,
        source: Source,
        name: String,
        volume: f32,
    ) -> Result<Self, JsValue> {
        let node: AudioNode = match &media {
            Media::File(el, _) => ctx.create_media_element_source(el)?.into(),
            Media::Live(stream) => ctx.create_media_stream_source(stream)?.into(),
        };
        let meters = [ctx.create_analyser()?, ctx.create_analyser()?];
        let splitter = ctx.create_channel_splitter_with_number_of_outputs(2)?;
        node.connect_with_audio_node(&splitter)?;
        for (channel, meter) in meters.iter().enumerate() {
            meter.set_fft_size(2048);
            splitter.connect_with_audio_node_and_output(meter, channel as u32)?;
        }
        // Tapping before volume keeps the scene moving when output is muted.
        // Never connect the mic or captured desktop to the speakers.
        let mut output = None;
        if matches!(media, Media::File(..)) {
            let gain = ctx.create_gain()?;
            gain.gain().set_value(volume);
            node.connect_with_audio_node(&gain)?;
            gain.connect_with_audio_node(&ctx.destination())?;
            output = Some(gain);
        }
        let mut input = Self {
            media,
            node,
            meters,
            output,
            status: Status {
                name,
                source,
                rate: ctx.sample_rate(),
                ..Status::default()
            },
            started: ctx.current_time(),
            play_failed: Rc::default(),
        };
        input.toggle()?;
        Ok(input)
    }

    fn toggle(&mut self) -> Result<(), JsValue> {
        if let Media::File(el, _) = &self.media {
            // An older play() promise can reject when pause or seek interrupts it.
            self.play_failed = Rc::default();
            if el.paused() || el.ended() {
                let playing = el.play()?;
                let failed = self.play_failed.clone();
                spawn_local(async move {
                    failed.set(JsFuture::from(playing).await.is_err());
                });
            } else {
                el.pause()?;
            }
        }
        Ok(())
    }

    fn update(
        &mut self,
        ctx: &AudioContext,
        samples: &mut [f32; 2048],
    ) -> Result<(), &'static str> {
        match &self.media {
            Media::File(el, _) => {
                if el.error().is_some() {
                    return Err("Could not load this audio. Try a WAV or MP3 file.");
                }
                self.status.position = el.current_time() as f32;
                self.status.duration = if el.duration().is_finite() {
                    el.duration() as f32
                } else {
                    0.0
                };
                self.status.playing = !el.paused() && !el.ended();
            }
            Media::Live(stream) => {
                if !stream.active() {
                    return Err("Audio sharing has stopped.");
                }
                self.status.position = (ctx.current_time() - self.started) as f32;
                self.status.playing = true;
            }
        }
        self.status.playing &= ctx.state() == AudioContextState::Running;
        if self.status.playing {
            let mut right = [0.0; 2048];
            self.meters[0].get_float_time_domain_data(samples);
            self.meters[1].get_float_time_domain_data(&mut right);
            // Use the same mid/side guard as native. On a single-channel
            // capture, the splitter emits zeros on its unused output.
            let (mut mid, mut side, mut right_power) = (0.0, 0.0, 0.0);
            for (&l, &r) in samples.iter().zip(&right) {
                mid += (l + r) * (l + r);
                side += (l - r) * (l - r);
                right_power += r * r;
            }
            if right_power > 0.0 {
                let sign = if side > 9.0 * mid { -1.0 } else { 1.0 };
                for (l, r) in samples.iter_mut().zip(right) {
                    *l = (*l + sign * r) * 0.5;
                }
            }
        }
        Ok(())
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        let _ = self.node.disconnect();
        if let Some(output) = &self.output {
            let _ = output.disconnect();
        }
    }
}

struct Picker {
    input: HtmlInputElement,
    _change: Closure<dyn FnMut(Event)>,
}

impl Drop for Picker {
    fn drop(&mut self) {
        self.input.set_onchange(None);
    }
}

type Pending = Rc<RefCell<Option<Result<Input, &'static str>>>>;

pub struct Audio {
    ctx: Option<AudioContext>,
    input: Option<Input>,
    picker: Option<Picker>,
    pending: Pending,
    volume: f32,
    error: Option<String>,
}

impl Audio {
    pub fn new() -> Self {
        Self {
            ctx: None,
            input: None,
            picker: None,
            pending: Rc::default(),
            volume: 0.65,
            error: None,
        }
    }

    pub fn act(&mut self, cmd: Command) {
        if !matches!(cmd, Command::Volume(_)) {
            self.error = None;
        }
        if let Err(err) = self.run(cmd) {
            self.error = Some(
                err.as_string()
                    .unwrap_or_else(|| "Audio is unavailable. Try a different input.".into()),
            );
        }
    }

    fn run(&mut self, cmd: Command) -> Result<(), JsValue> {
        if matches!(
            cmd,
            Command::Open | Command::Demo | Command::Mic | Command::System | Command::Stop
        ) {
            // Invalidate callbacks from earlier browser permission prompts.
            self.pending = Rc::default();
            self.picker = None;
        }
        match cmd {
            Command::Stop => self.input = None,
            Command::Volume(v) => {
                self.volume = v.clamp(0.0, 1.0);
                if let Some(output) = self.input.as_ref().and_then(|i| i.output.as_ref()) {
                    output.gain().set_value(self.volume);
                }
            }
            Command::Seek(t) => {
                if let Some(Input {
                    media: Media::File(el, _),
                    ..
                }) = &self.input
                {
                    if t.is_finite() && el.duration().is_finite() {
                        el.set_current_time((t as f64).clamp(0.0, el.duration()));
                    }
                }
            }
            action => {
                // Create and resume from the user's gesture, before any awaits.
                if self.ctx.is_none() {
                    self.ctx = Some(AudioContext::new()?);
                }
                let ctx = self.ctx.as_ref().unwrap().clone();
                if ctx.state() != AudioContextState::Running {
                    let resume = ctx.resume()?;
                    spawn_local(async move {
                        let _ = JsFuture::from(resume).await;
                    });
                }
                match action {
                    Command::Open => self.open(ctx)?,
                    Command::Demo => {
                        let el = HtmlAudioElement::new_with_src("./demo.mp3")?;
                        self.input = Some(Input::connect(
                            &ctx,
                            Media::File(el, None),
                            Source::Demo,
                            "Torus demo".into(),
                            self.volume,
                        )?);
                    }
                    Command::Mic | Command::System => {
                        self.capture(ctx, matches!(action, Command::System))?
                    }
                    Command::Toggle => {
                        if let Some(input) = &mut self.input {
                            if matches!(input.media, Media::Live(_)) {
                                self.input = None;
                            } else {
                                input.toggle()?;
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
        Ok(())
    }

    fn open(&mut self, ctx: AudioContext) -> Result<(), JsValue> {
        let doc = web_sys::window()
            .and_then(|w| w.document())
            .ok_or("No browser window.")?;
        let input: HtmlInputElement = doc.create_element("input")?.dyn_into()?;
        input.set_type("file");
        input.set_accept("audio/*,.mp3,.wav,.flac,.aac,.m4a,.ogg,.opus");
        let pending = Rc::downgrade(&self.pending);
        let volume = self.volume;
        let change = Closure::new(move |event: Event| {
            let Some(pending) = pending.upgrade() else {
                return;
            };
            let Some(file) = event
                .target()
                .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
                .and_then(|t| t.files())
                .and_then(|files| files.get(0))
            else {
                return;
            };
            let read = || -> Result<Input, JsValue> {
                let el = HtmlAudioElement::new()?;
                let url = Url::create_object_url_with_blob(&file)?;
                el.set_src(&url);
                Input::connect(
                    &ctx,
                    Media::File(el, Some(url)),
                    Source::File,
                    file.name(),
                    volume,
                )
            };
            *pending.borrow_mut() = Some(read().map_err(|_| "Could not open this file."));
        });
        input.set_onchange(Some(change.as_ref().unchecked_ref()));
        input.click();
        self.picker = Some(Picker {
            input,
            _change: change,
        });
        Ok(())
    }

    fn capture(&self, ctx: AudioContext, system: bool) -> Result<(), JsValue> {
        let devices = web_sys::window()
            .ok_or("No browser window.")?
            .navigator()
            .media_devices()
            .map_err(|_| "Capture requires HTTPS or localhost.")?;
        if devices.is_undefined() {
            return Err("Capture requires HTTPS or localhost.".into());
        }
        let request = if system {
            let constraints = DisplayMediaStreamConstraints::new();
            constraints.set_audio_bool(true);
            constraints.set_video_bool(true);
            devices
                .get_display_media_with_constraints(&constraints)
                .map_err(|_| "Tab audio is unavailable. Try Chrome or Edge.")?
        } else {
            let constraints = MediaStreamConstraints::new();
            let music = js_sys::Object::new();
            for key in ["echoCancellation", "autoGainControl", "noiseSuppression"] {
                js_sys::Reflect::set(&music, &key.into(), &JsValue::FALSE)?;
            }
            constraints.set_audio(&music);
            devices.get_user_media_with_constraints(&constraints)?
        };
        let pending = Rc::downgrade(&self.pending);
        spawn_local(async move {
            let result = JsFuture::from(request).await;
            let result = result
                .and_then(|s| s.dyn_into::<MediaStream>())
                .map(Media::Live);
            let Some(pending) = pending.upgrade() else {
                return;
            };
            *pending.borrow_mut() = Some(
                result
                    .map_err(|_| "Capture cancelled, denied or unavailable.")
                    .and_then(|media| {
                        if let Media::Live(stream) = &media {
                            // Display capture requires video in the request. Discard it immediately.
                            for track in stream.get_video_tracks() {
                                track.unchecked_into::<MediaStreamTrack>().stop();
                            }
                            if stream.get_audio_tracks().length() == 0 {
                                return Err("No audio. Choose a tab and enable Share tab audio.");
                            }
                        }
                        let (source, name) = if system {
                            (Source::System, "Shared audio")
                        } else {
                            (Source::Mic, "Microphone")
                        };
                        Input::connect(&ctx, media, source, name.into(), 0.0)
                            .map_err(|_| "Could not start audio capture.")
                    }),
            );
        });
        Ok(())
    }

    pub fn poll(&mut self, samples: &mut [f32; 2048]) -> Status {
        samples.fill(0.0);
        if let Some(result) = self.pending.borrow_mut().take() {
            self.picker = None;
            match result {
                Ok(input) => {
                    self.error = None;
                    self.input = Some(input);
                }
                Err(message) => self.error = Some(message.into()),
            }
        }
        if let (Some(ctx), Some(input)) = (&self.ctx, &mut self.input) {
            if let Err(message) = input.update(ctx, samples) {
                self.error = Some(message.into());
                self.input = None;
            } else if input.play_failed.replace(false) {
                self.error = Some("Press Play to start the audio.".into());
            }
        }
        let mut status = self
            .input
            .as_ref()
            .map(|i| i.status.clone())
            .unwrap_or_default();
        status.error = self.error.clone();
        status
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        if let Some(ctx) = &self.ctx {
            let _ = ctx.close();
        }
    }
}
