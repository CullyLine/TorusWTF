//! Files and capture devices feed the same analysis window. Only the output
//! callback owns the playback clock. Microphone and loopback are never monitored.
use crate::audio::{Command, Source, Status};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use std::io::{Cursor, ErrorKind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use symphonia::core::{
    audio::SampleBuffer, errors::Error, formats::FormatOptions, io::MediaSourceStream, probe::Hint,
};

type Stereo = [f32; 2];
const WINDOW: usize = 2048;
// Bound the first version's in-memory decoder to 512 MiB (~23 min at 48 kHz).
const MAX_FRAMES: usize = 1 << 26;

pub struct Audio {
    status: Status,
    session: Option<Session>,
    loading: Option<DecodeJob>,
    volume: f32,
}

impl Audio {
    pub fn new() -> Self {
        Self {
            status: Status::default(),
            session: None,
            loading: None,
            volume: 0.65,
        }
    }

    pub fn act(&mut self, cmd: Command) {
        if let Err(message) = self.command(cmd) {
            self.stop();
            self.status.error = Some(message);
        }
    }

    fn stop(&mut self) {
        self.loading = None;
        self.session = None;
        self.status = Status::default();
    }

    fn command(&mut self, cmd: Command) -> Result<(), String> {
        match cmd {
            Command::Stop => self.stop(),
            Command::Open | Command::Demo => {
                let path = if matches!(cmd, Command::Open) {
                    let Some(path) = rfd::FileDialog::new()
                        .add_filter(
                            "Audio",
                            &["wav", "mp3", "flac", "ogg", "m4a", "aac", "aiff"],
                        )
                        .pick_file()
                    else {
                        return Ok(());
                    };
                    Some(path)
                } else {
                    None
                };
                self.stop();
                self.status.source = if path.is_some() {
                    Source::File
                } else {
                    Source::Demo
                };
                self.status.name = "Opening audio…".into();
                self.loading = Some(DecodeJob::start(path)?);
            }
            Command::Mic | Command::System => {
                self.stop();
                if matches!(cmd, Command::Mic) {
                    self.status.source = Source::Mic;
                    self.status.name = "Microphone".into();
                } else {
                    if !cfg!(target_os = "windows") {
                        return Err("System capture currently requires Windows.".into());
                    }
                    self.status.source = Source::System;
                    self.status.name = "System audio".into();
                }
                self.session = Some(Session::open(&mut self.status, None, self.volume)?);
            }
            Command::Toggle => {
                if let Some(session) = &self.session {
                    if self.status.playing {
                        session.stream.pause().map_err(|e| e.to_string())?;
                    } else {
                        if let Feed::File(player) = &session.feed {
                            if player.position.load(Ordering::Relaxed) >= player.end {
                                player.position.store(0, Ordering::Relaxed);
                            }
                        }
                        session.stream.play().map_err(|e| e.to_string())?;
                    }
                    self.status.playing = !self.status.playing;
                }
            }
            Command::Seek(seconds) => {
                if let Some(Session {
                    feed: Feed::File(player),
                    ..
                }) = &self.session
                {
                    let target =
                        (seconds.max(0.0) as f64 * player.output_rate as f64).round() as u64;
                    player
                        .position
                        .store(target.min(player.end), Ordering::Relaxed);
                }
            }
            Command::Volume(value) => {
                self.volume = value.clamp(0.0, 1.0);
                if let Some(Session {
                    feed: Feed::File(player),
                    ..
                }) = &self.session
                {
                    player.gain.store(self.volume.to_bits(), Ordering::Relaxed);
                }
            }
        }
        Ok(())
    }

    pub fn poll(&mut self, samples: &mut [f32; WINDOW]) -> Status {
        samples.fill(0.0);
        if let Err(error) = self.update(samples) {
            self.stop();
            self.status.error = Some(error);
        }
        self.status.clone()
    }

    fn update(&mut self, samples: &mut [f32; WINDOW]) -> Result<(), String> {
        if let Some(job) = &self.loading {
            let track = match job.result.try_recv() {
                Ok(result) => result?,
                Err(mpsc::TryRecvError::Empty) => return Ok(()),
                Err(_) => return Err("The audio decoder stopped unexpectedly.".into()),
            };
            self.loading = None;
            self.session = Some(Session::open(&mut self.status, Some(track), self.volume)?);
        }
        let Some(session) = &self.session else {
            return Ok(());
        };
        if let Ok(error) = session.errors.try_recv() {
            return Err(format!("Audio device stopped. {error}"));
        }
        match &session.feed {
            Feed::File(player) => {
                let frame = player.position.load(Ordering::Relaxed);
                self.status.position =
                    (frame as f32 / player.output_rate as f32).min(self.status.duration);
                if frame >= player.end && self.status.playing {
                    session.stream.pause().map_err(|e| e.to_string())?;
                    self.status.playing = false;
                }
                if self.status.playing {
                    let end = player.source_index(frame).min(player.track.frames.len());
                    let window = &player.track.frames[end.saturating_sub(WINDOW)..end];
                    mono(window.iter(), &mut samples[WINDOW - window.len()..]);
                }
            }
            Feed::Capture(buffer) if self.status.playing => {
                if let Ok(input) = buffer.lock() {
                    // WASAPI may stop delivering callbacks when the system goes quiet.
                    if input.updated.elapsed() < Duration::from_millis(150) {
                        let (tail, head) = input.frames.split_at(input.next);
                        mono(head.iter().chain(tail), samples);
                    }
                }
            }
            Feed::Capture(_) => {}
        }
        Ok(())
    }
}

// Fall back to the side signal if the center mix would cancel the music.
fn mono<'a>(frames: impl Iterator<Item = &'a Stereo> + Clone, dest: &mut [f32]) {
    let (mut mid, mut side) = (0.0, 0.0);
    for &[l, r] in frames.clone() {
        mid += (l + r) * (l + r);
        side += (l - r) * (l - r);
    }
    let sign = if side > 9.0 * mid { -1.0 } else { 1.0 };
    for (&[l, r], sample) in frames.zip(dest) {
        *sample = 0.5 * (l + sign * r);
    }
}

struct Session {
    stream: cpal::Stream,
    feed: Feed,
    errors: mpsc::Receiver<cpal::StreamError>,
}

#[derive(Clone)]
enum Feed {
    File(Arc<Player>),
    Capture(Arc<Mutex<Capture>>),
}

struct Capture {
    frames: [Stereo; WINDOW],
    next: usize,
    updated: Instant,
}

impl Session {
    fn open(status: &mut Status, track: Option<Track>, volume: f32) -> Result<Self, String> {
        let host = cpal::default_host();
        // CPAL's WASAPI backend enables loopback when an output endpoint is
        // opened as an input. Always use its own default mix format.
        let (device, format) = if status.source == Source::Mic {
            let device = host
                .default_input_device()
                .ok_or("No default microphone was found.")?;
            let format = device.default_input_config().map_err(|e| e.to_string())?;
            (device, format)
        } else {
            let device = host
                .default_output_device()
                .ok_or("No default audio output was found.")?;
            let format = device.default_output_config().map_err(|e| e.to_string())?;
            (device, format)
        };
        let config = format.config();
        let output_rate = config.sample_rate.0;
        let feed = if let Some(track) = track {
            status.name = track.name.clone();
            status.rate = track.rate as f32;
            status.duration = track.frames.len() as f32 / status.rate;
            Feed::File(Arc::new(Player::new(track, output_rate, volume)))
        } else {
            status.rate = output_rate as f32;
            Feed::Capture(Arc::new(Mutex::new(Capture {
                frames: [[0.0; 2]; WINDOW],
                next: 0,
                updated: Instant::now(),
            })))
        };
        let (sender, errors) = mpsc::sync_channel(1);
        macro_rules! stream {
            ($ty:ty) => {
                build::<$ty>(&device, &config, feed.clone(), sender)
            };
        }
        let stream = match format.sample_format() {
            SampleFormat::F32 => stream!(f32),
            SampleFormat::F64 => stream!(f64),
            SampleFormat::I8 => stream!(i8),
            SampleFormat::I16 => stream!(i16),
            SampleFormat::I32 => stream!(i32),
            SampleFormat::I64 => stream!(i64),
            SampleFormat::U8 => stream!(u8),
            SampleFormat::U16 => stream!(u16),
            SampleFormat::U32 => stream!(u32),
            SampleFormat::U64 => stream!(u64),
            _ => return Err("Unsupported audio device sample format.".into()),
        }
        .map_err(|e| format!("Could not open {}. {e}", status.name))?;
        stream.play().map_err(|e| e.to_string())?;
        status.playing = true;
        Ok(Self {
            stream,
            feed,
            errors,
        })
    }
}

fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    feed: Feed,
    errors: mpsc::SyncSender<cpal::StreamError>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: SizedSample + FromSample<f32>,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let error = move |err| {
        let _ = errors.try_send(err);
    };
    match feed {
        Feed::File(player) => device.build_output_stream(
            config,
            move |out: &mut [T], _| player.render(out, channels),
            error,
            None,
        ),
        Feed::Capture(buffer) => device.build_input_stream(
            config,
            move |input: &[T], _| {
                // Never wait for a paint or allocate memory in the callback.
                let Ok(mut ring) = buffer.try_lock() else {
                    return;
                };
                if ring.updated.elapsed() >= Duration::from_millis(150) {
                    ring.frames.fill([0.0; 2]);
                }
                for frame in input.chunks_exact(channels) {
                    let left = f32::from_sample(frame[0]);
                    let right = if channels > 1 {
                        f32::from_sample(frame[1])
                    } else {
                        left
                    };
                    let next = ring.next;
                    ring.frames[next] = [left, right];
                    ring.next = (next + 1) % WINDOW;
                }
                ring.updated = Instant::now();
            },
            error,
            None,
        ),
    }
}

struct Player {
    track: Track,
    output_rate: u32,
    end: u64,
    position: AtomicU64,
    gain: AtomicU32,
}

impl Player {
    fn new(track: Track, output_rate: u32, volume: f32) -> Self {
        let end = (track.frames.len() as u64 * output_rate as u64).div_ceil(track.rate as u64);
        Self {
            track,
            output_rate,
            end,
            position: AtomicU64::new(0),
            gain: AtomicU32::new(volume.to_bits()),
        }
    }

    fn source_index(&self, frame: u64) -> usize {
        (frame * self.track.rate as u64 / self.output_rate as u64) as usize
    }

    fn render<T: SizedSample + FromSample<f32>>(&self, out: &mut [T], channels: usize) {
        let start = self.position.load(Ordering::Relaxed);
        let mut pos = start;
        let gain = f32::from_bits(self.gain.load(Ordering::Relaxed));
        out.fill(T::EQUILIBRIUM);
        for dst in out.chunks_exact_mut(channels) {
            if pos >= self.end {
                break;
            }
            let i = self.source_index(pos);
            let frac = (pos * self.track.rate as u64 % self.output_rate as u64) as f32
                / self.output_rate as f32;
            let a = self.track.frames[i];
            let b = self.track.frames.get(i + 1).copied().unwrap_or(a);
            let l = (a[0] + (b[0] - a[0]) * frac) * gain;
            let r = (a[1] + (b[1] - a[1]) * frac) * gain;
            if channels == 1 {
                dst[0] = T::from_sample((l + r) * 0.5);
            } else {
                dst[0] = T::from_sample(l);
                dst[1] = T::from_sample(r);
            }
            pos += 1;
        }
        // A seek issued during this callback takes precedence.
        let _ = self
            .position
            .compare_exchange(start, pos, Ordering::Relaxed, Ordering::Relaxed);
    }
}

struct Track {
    name: String,
    rate: u32,
    frames: Vec<Stereo>,
}

struct DecodeJob {
    result: mpsc::Receiver<Result<Track, String>>,
    cancelled: Arc<AtomicBool>,
}

impl DecodeJob {
    fn start(path: Option<PathBuf>) -> Result<Self, String> {
        let (sender, result) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancelled);
        std::thread::Builder::new()
            .name("torus-decode".into())
            .spawn(move || {
                let _ = sender.send(decode(path, &flag));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { result, cancelled })
    }
}

impl Drop for DecodeJob {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

fn decode(path: Option<PathBuf>, cancelled: &AtomicBool) -> Result<Track, String> {
    let mut hint = Hint::new();
    let (name, source): (String, Box<dyn symphonia::core::io::MediaSource>) = match path {
        Some(path) => {
            if let Some(extension) = path.extension().and_then(|ext| ext.to_str()) {
                hint.with_extension(extension);
            }
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let file =
                std::fs::File::open(&path).map_err(|e| format!("Could not open {name}. {e}"))?;
            (name, Box::new(file))
        }
        None => {
            hint.with_extension("mp3");
            let bytes = include_bytes!("../assets/demo.mp3");
            ("Demo audio".into(), Box::new(Cursor::new(&bytes[..])))
        }
    };
    let stream = MediaSourceStream::new(source, Default::default());
    let options = FormatOptions {
        enable_gapless: true,
        ..Default::default()
    };
    let mut format = symphonia::default::get_probe()
        .format(&hint, stream, &options, &Default::default())
        .map_err(|e| format!("Cannot read this audio format. {e}"))?
        .format;
    let track = format.default_track().ok_or("No audio track found.")?;
    let id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &Default::default())
        .map_err(|e| format!("Unsupported audio codec. {e}"))?;
    let mut frames = Vec::new();
    let mut rate = 0;
    let mut buffer = None::<SampleBuffer<f32>>;
    while !cancelled.load(Ordering::Relaxed) {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(Error::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(format!("Audio read failed. {e}")),
        };
        if packet.track_id() != id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(audio) => audio,
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(format!("Audio decode failed. {e}")),
        };
        let spec = *decoded.spec();
        let channels = spec.channels.count();
        if channels == 0 || spec.rate == 0 || (rate != 0 && rate != spec.rate) {
            return Err("Unsupported channel layout or changing sample rate.".into());
        }
        rate = spec.rate;
        if frames.len() + decoded.frames() > MAX_FRAMES {
            return Err("This track needs over 512 MiB decoded. Choose a shorter file.".into());
        }
        if frames.capacity() - frames.len() < decoded.frames() {
            frames
                .try_reserve_exact(
                    (1 << 20)
                        .max(decoded.frames())
                        .min(MAX_FRAMES - frames.len()),
                )
                .map_err(|_| "Not enough memory to decode this track.")?;
        }
        let samples =
            buffer.get_or_insert_with(|| SampleBuffer::new(decoded.capacity() as u64, spec));
        if samples.capacity() < decoded.frames() * channels {
            *samples = SampleBuffer::new(decoded.capacity() as u64, spec);
        }
        samples.copy_interleaved_ref(decoded);
        for frame in samples.samples().chunks_exact(channels) {
            let clean = |v: f32| {
                if v.is_finite() {
                    v.clamp(-1.0, 1.0)
                } else {
                    0.0
                }
            };
            frames.push([clean(frame[0]), clean(*frame.get(1).unwrap_or(&frame[0]))]);
        }
    }
    if frames.is_empty() {
        return Err("No playable audio samples found.".into());
    }
    Ok(Track { name, rate, frames })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_window_survives_phase_cancellation() {
        let mut mono_samples = [0.0; 2];
        mono([[0.75, -0.75], [-0.5, 0.5]].iter(), &mut mono_samples);
        assert_eq!(mono_samples, [0.75, -0.5]);
        mono([[0.25, 0.75], [-0.5, 0.0]].iter(), &mut mono_samples);
        assert_eq!(mono_samples, [0.5, -0.25]);
    }

    #[test]
    fn player_interpolates_applies_gain_and_pads_short_final_buffer() {
        let track = Track {
            name: "fixture".into(),
            rate: 24_000,
            frames: vec![[0.0, 0.0], [1.0, -0.5]],
        };
        let player = Player::new(track, 48_000, 0.5);
        let mut output = [1.0_f32; 10];
        player.render(&mut output, 2);
        assert_eq!(
            output,
            [0.0, 0.0, 0.25, -0.125, 0.5, -0.25, 0.5, -0.25, 0.0, 0.0]
        );
        assert_eq!(player.position.load(Ordering::Relaxed), player.end);
        player.position.store(2, Ordering::Relaxed);
        player.render(&mut output, 2);
        assert_eq!(output[..2], [0.5, -0.25]);
        assert!(output[4..].iter().all(|&v| v == 0.0));
    }

    #[test]
    fn playback_clock_does_not_accumulate_rounding_between_callbacks() {
        let track = Track {
            name: "fixture".into(),
            rate: 44_100,
            frames: vec![[0.5; 2]; 44_100],
        };
        let player = Player::new(track, 48_000, 1.0);
        let mut out = [0_i16; 127];
        for _ in 0..378 {
            player.render(&mut out, 1);
        }
        assert_eq!(player.position.load(Ordering::Relaxed), 48_000);
        assert_eq!(player.source_index(48_000), 44_100);
        assert!(out[..121].iter().all(|&v| v > 0));
        assert_eq!(out[121..], [0; 6]);
    }
}
