//! Causal analysis of the latest audio window. The host supplies elapsed seconds,
//! so neither peak decay nor beat prediction depends on a nominal display FPS.
use rustfft::{num_complex::Complex32, Fft, FftPlanner};
use std::{f32::consts::TAU, sync::Arc};

pub const N: usize = 2048;
// Keep numeric indices stable for saved routes and layers.
pub const BASS_IMPACT: usize = 23;
pub const COUNT: usize = BASS_IMPACT + 1;
pub const SIGNALS: [&str; COUNT] = [
    "Bass",
    "Mids",
    "Highs",
    "Kick",
    "Snare",
    "Hi-hat",
    "Impact",
    "Swell",
    "Tension",
    "Drop",
    "Voice",
    "Shimmer",
    "Energy",
    "Drums",
    "Bassline",
    "Lead",
    "Section",
    "Afterglow",
    "Gather",
    "Echo",
    "Convergence",
    "Silence",
    "Harmony",
    "Bass Impact",
];

pub const HINTS: [&str; COUNT] = [
    "Tracks low frequencies relative to recent bass levels.",
    "Tracks midrange sounds such as guitars, piano and vocals.",
    "Tracks bright upper frequencies such as cymbals and hiss.",
    "Estimates kick hits from sudden bursts of bass.",
    "Estimates snare hits from sharp, noisy midrange bursts.",
    "Estimates hi-hat hits from short bursts of high-frequency noise.",
    "Pulses on sudden attacks across the frequency range.",
    "Follows gradual changes in overall loudness.",
    "Rises as the music brightens and the bass recedes.",
    "Estimates a drop when strong bass returns after a build-up.",
    "Estimates vocal activity from changing patterns of harmonics.",
    "Lingers after bright sounds and treble attacks.",
    "Responds quickly to changes in the overall sound level.",
    "Estimates drum activity from recent kick, snare and hi-hat hits.",
    "Estimates sustained bass notes between percussive hits.",
    "Estimates melodic activity from sustained midrange tones.",
    "Shows how loud this passage is compared with recent music.",
    "Fades slowly after a loud passage or a detected drop.",
    "Rises just before the next predicted beat in a steady rhythm.",
    "Repeats the estimated beat during a quiet gap, then fades.",
    "Rises when bass, mids and highs move together.",
    "Rises after about a third of a second of near silence.",
    "Estimates when two or more distinct pitches sound together.",
    "Pulses when a sudden low-end hit stands out above the recent groove.",
];

fn unit(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

fn follow(value: &mut f32, target: f32, dt: f32, attack: f32, release: f32) {
    let tau = if *value < target { attack } else { release };
    *value += (target - *value) * (1.0 - (-dt / tau).exp());
}

fn pulse(value: &mut f32, hit: f32, dt: f32, decay: f32) {
    *value = hit.max(*value * (-dt / decay).exp());
    if *value < 0.0001 {
        *value = 0.0;
    }
}

#[derive(Default, Clone, Copy)]
struct Band {
    power: f32,
    peak: f32,
    change: f32,
}

impl Band {
    fn add(&mut self, magnitude: f32, previous: f32, weight: f32) {
        let power = magnitude * magnitude * weight;
        self.power += power;
        self.peak = self.peak.max(power);
        self.change += (magnitude - previous).max(0.0).powi(2) * weight;
    }

    fn spread(&self) -> f32 {
        // A Hann-windowed sinusoid puts at least 48% in one bin. Broad,
        // noisy snare/hat attacks distribute that power among many bins.
        unit((0.47 - self.peak / self.power.max(1e-12)) * 2.7)
    }
}

#[derive(Default, Clone, Copy)]
struct Follower {
    previous: f32,
    body: f32,
    peak: f32,
    noise: f32,
    cooldown: f32,
}

impl Follower {
    fn update(&mut self, band: Band, rms: f32, dt: f32, spacing: f32) -> (f32, f32) {
        let amp = band.power.sqrt();
        let floor = 0.00032_f32.max(0.012 * rms);
        let gate = unit((amp - floor) / (0.0013 + 0.055 * rms));
        // Positive spectral flux catches new notes even under a sustained bed.
        // Require a coincident rise and subtract typical motion in *this* band.
        let flux = band.change.sqrt() / amp.max(floor);
        let rise = (amp - self.previous) / amp.max(floor);
        let contrast = amp / self.body.max(floor);
        let novelty = unit((flux - self.noise * 1.35 - 0.035) * 3.4);
        let attack = unit((rise - 0.035) * 5.0) * unit((contrast - 0.74) * 2.6);
        let candidate = gate * novelty * attack;
        self.cooldown -= dt;
        let hit = if self.cooldown <= 0.0 && candidate > 0.14 {
            self.cooldown = spacing;
            candidate.sqrt()
        } else {
            0.0
        };
        // Keep the detector's reference independent of visual gain and previous
        // attacks. The slow peak makes room for a quiet verse after a loud chorus.
        if self.previous != amp {
            follow(&mut self.noise, flux.min(0.6), dt, 0.33, 0.7);
        }
        self.previous = amp;
        follow(&mut self.body, amp, dt, 0.23, 0.45);
        pulse(&mut self.peak, amp, dt, 1.65);
        let relative = (amp / self.peak.max(floor)).sqrt();
        let level = gate * (0.52 * relative + 0.46 * unit((contrast - 0.66) / 1.25));
        (level, hit)
    }
}

#[derive(Default)]
struct BassImpact {
    body: f32,
    recent: f32,
    reference: f32,
    cooldown: f32,
}

impl BassImpact {
    fn update(&mut self, bass: f32, rms: f32, dt: f32) -> f32 {
        // A kick can reach full strength several frames after its first onset.
        // Keep the pre-hit peak for 70 ms so the leading edge cannot mask it.
        self.cooldown -= dt;
        if self.cooldown <= 0.0 && bass > (self.body * 1.45).max(self.recent).max(0.002) {
            self.reference = self.recent;
            self.cooldown = 0.22;
        }
        let accent = if self.cooldown > 0.15 {
            let rise = unit((bass / self.body.max(0.001) - 1.2) * 1.4);
            let contrast = unit((bass / self.reference.max(0.002) - 1.32) * 2.7);
            let weight = unit((bass / rms.max(0.001) - 0.33) * 3.6);
            let audible = unit((bass - 0.002) / 0.006);
            rise * contrast * weight * audible
        } else {
            0.0
        };
        // Decaying peak suppresses repeated kicks of equal strength. Include
        // some of the full mix so a bass-light passage can't amplify leakage.
        pulse(&mut self.recent, bass.max(0.36 * rms), dt, 3.2);
        follow(&mut self.body, bass, dt, 0.085, 0.13);
        accent
    }
}

// A short history of strong attack intervals. Only extrapolate a groove when
// several intervals agree. A lone drum hit must never start a free-running beat.
#[derive(Default)]
struct Rhythm {
    intervals: [f32; 8],
    count: usize,
    started: bool,
    age: f32,
    period: f32,
    strength: f32,
}

impl Rhythm {
    fn tick(&mut self, hit: f32, quiet: bool, dt: f32) -> (f32, f32) {
        self.age += dt;
        if self.age > 4.0 {
            *self = Self::default();
        }
        if hit > 0.42 && (!self.started || self.age >= 0.24) {
            if self.started && self.age <= 1.25 {
                self.intervals.rotate_right(1);
                self.intervals[0] = self.age;
                self.count = (self.count + 1).min(self.intervals.len());
                if self.count >= 3 {
                    let mut times = self.intervals;
                    times[..self.count].sort_unstable_by(f32::total_cmp);
                    let median = times[self.count / 2];
                    let mut weight = 0.0;
                    let mut sum = 0.0;
                    for &interval in &times[..self.count] {
                        let w = unit(1.0 - (interval / median - 1.0).abs() * 5.0);
                        weight += w;
                        sum += interval * w;
                    }
                    self.strength = unit((weight - 1.0) / 3.0) * weight / self.count as f32;
                    self.period = sum / weight;
                }
            }
            self.started = true;
            self.age = 0.0;
        }
        if self.period == 0.0 || self.strength < 0.35 {
            return (0.0, 0.0);
        }
        let beats = self.age / self.period;
        let phase = beats.fract();
        let gather = unit((phase - 0.64) / 0.32) * self.strength * unit(2.2 - beats);
        let echo = if quiet && beats > 1.35 {
            (1.0 - phase).powi(4) * self.strength * unit((7.0 - beats) / 5.0)
        } else {
            0.0
        };
        (gather, echo)
    }
}

// Correlate changes around the three bands' own rolling means. A steady chord
// has no usable variance, even when all of its frequencies are equally loud.
#[derive(Default)]
struct Correlation {
    mean: [f32; 3],
    variance: [f32; 3],
    covariance: [f32; 3],
}

impl Correlation {
    fn update(&mut self, levels: [f32; 3], dt: f32) -> f32 {
        let alpha = 1.0 - (-dt / 0.95).exp();
        let delta: [f32; 3] = std::array::from_fn(|i| levels[i] - self.mean[i]);
        for (i, &d) in delta.iter().enumerate() {
            self.mean[i] += alpha * d;
            self.variance[i] += alpha * (d * d - self.variance[i]);
        }
        let mut sum = 0.0;
        for (i, covariance) in self.covariance.iter_mut().enumerate() {
            let j = (i + 1) % 3;
            *covariance += alpha * (delta[i] * delta[j] - *covariance);
            let scale = (self.variance[i] * self.variance[j]).sqrt();
            sum += *covariance / scale.max(0.0025);
        }
        unit(sum / 3.0)
    }
}

#[derive(Clone, Copy, Default)]
struct Pitch {
    hz: f32,
    power: f32,
    age: f32,
}

// Look for pairs of sustained spectral peaks, discounting likely overtones
// of a lower peak. The short FFT cannot resolve every close interval.
#[derive(Default)]
struct Harmony {
    previous: [Pitch; 16],
}

impl Harmony {
    fn update(&mut self, mag: &[f32; N / 2], spacing: f32, total: f32, dt: f32) -> f32 {
        let mut peaks = [Pitch::default(); 16];
        let mut count = 0;
        let mut mid = 0.;
        let mut best = 0.0_f32;
        for i in 2..mag.len() - 2 {
            let center = i as f32 * spacing;
            if center > 2600. {
                break;
            }
            if center < 115. {
                continue;
            }
            let m = mag[i];
            mid += m * m;
            let (a, b) = (mag[i - 1], mag[i + 1]);
            if m <= a || m < b || m * m < 0.006 * total.max(1e-10) || count == peaks.len() {
                continue;
            }
            // Interpolate a Hann-window peak and compare the neighboring
            // bins against its shoulders to reject broad noisy ridges.
            let hz = center + spacing * 2. * (b - a) / (a + 2. * m + b);
            let power = a * a + m * m + b * b;
            if mag[i - 2].max(mag[i + 2]) > 0.58 * m {
                continue;
            }
            let lower = &peaks[..count];
            if lower.iter().any(|p| {
                let multiple = (hz / p.hz).round();
                multiple >= 2. && (hz - multiple * p.hz).abs() < (0.023 * hz).max(0.38 * spacing)
            }) {
                continue;
            }
            let age = self
                .previous
                .iter()
                .find(|p| p.hz > 0. && (p.hz - hz).abs() < (0.025 * hz).max(0.55 * spacing))
                .map_or(0., |p| (p.age + dt).min(0.12));
            for p in lower {
                if hz - p.hz > (0.045 * hz).max(1.95 * spacing) {
                    let persistence = unit(age.min(p.age) / 0.09);
                    best = best.max(persistence * (p.power * power).sqrt());
                }
            }
            peaks[count] = Pitch { hz, power, age };
            count += 1;
        }
        self.previous = peaks;
        // Energy must be concentrated in resolvable notes and make up a
        // useful fraction of the mix, even in a bass-heavy passage.
        unit((best / mid.max(1e-10) - 0.026) * 6.8) * unit(3.8 * mid / total.max(1e-10))
    }
}

#[derive(Default)]
struct History {
    output: [f32; COUNT],
    bands: [Follower; 3],
    bass_impact: BassImpact,
    rhythm: Rhythm,
    correlation: Correlation,
    harmony: Harmony,
    gap: f32,
    voice_shape: [f32; 12],
    articulation: f32,
    quiet: f32,
    loudness: f32,
    brightness: f32,
    rise_time: f32,
    armed: f32,
    refractory: f32,
    age: f32,
}

pub struct Analysis {
    fft: Arc<dyn Fft<f32>>,
    window: [f32; N],
    buffer: Vec<Complex32>,
    scratch: Vec<Complex32>,
    magnitudes: [f32; N / 2],
    history: History,
    rate: f32,
    pub bars: [f32; 36],
}

impl Analysis {
    pub fn new() -> Self {
        let fft = FftPlanner::new().plan_fft_forward(N);
        Self {
            scratch: vec![Complex32::default(); fft.get_inplace_scratch_len()],
            fft,
            window: std::array::from_fn(|i| 0.5 - 0.5 * (i as f32 * TAU / N as f32).cos()),
            buffer: vec![Complex32::default(); N],
            bars: [0.0; 36],
            magnitudes: [0.0; N / 2],
            history: History::default(),
            rate: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.history = History::default();
        self.magnitudes.fill(0.0);
        self.bars.fill(0.0);
    }

    pub fn process(&mut self, samples: &[f32; N], sample_rate: f32, dt: f32) -> [f32; COUNT] {
        if !sample_rate.is_finite() || sample_rate < 1.0 || !dt.is_finite() || dt <= 0.0 {
            return self.history.output;
        }
        if sample_rate != self.rate {
            self.reset();
            self.rate = sample_rate;
        }
        let dt = dt.min(0.25);
        let mut mean = 0.0;
        for (bin, &sample) in self.buffer.iter_mut().zip(samples) {
            let v = if sample.is_finite() {
                sample.clamp(-1.0, 1.0)
            } else {
                0.0
            };
            mean += v;
            *bin = Complex32::new(v, 0.0);
        }
        for (bin, &weight) in self.buffer.iter_mut().zip(&self.window) {
            bin.re = (bin.re - mean / N as f32) * weight;
        }
        self.fft
            .process_with_scratch(&mut self.buffer, &mut self.scratch);
        let mut bands = [Band::default(); 3];
        let mut bars = [0.0; 36];
        let mut shape = [0.0_f32; 12];
        let mut bright = 0.0;
        let mut low_power = 0.0;
        let spacing = sample_rate / N as f32;
        let scale = (2.0_f32 / 0.375).sqrt() / N as f32;
        for i in 1..N / 2 {
            let hz = i as f32 * spacing;
            if !(20.0..=20000.0).contains(&hz) {
                continue;
            }
            let magnitude = self.buffer[i].norm() * scale;
            let previous = self.magnitudes[i];
            self.magnitudes[i] = magnitude;
            let a = unit((hz - 190.0) / 120.0);
            let b = unit((hz - 1600.0) / 800.0);
            for (band, weight) in bands.iter_mut().zip([1.0 - a, a - b, b]) {
                band.add(magnitude, previous, weight);
            }
            let power = magnitude * magnitude;
            // Narrower than the general Bass band to isolate kick and sub.
            if hz < 180.0 {
                low_power += power * unit((180.0 - hz) / 65.0);
            }
            let bar = (((hz / 40.0).log2() * 4.0) as usize).min(35);
            bars[bar] += power;
            bright += power * bar as f32;
            if (200.0..3200.0).contains(&hz) {
                shape[((hz - 200.0) / 250.0) as usize] += power;
            }
        }
        let power = bands.iter().map(|b| b.power).sum::<f32>();
        let rms = power.sqrt();
        let strength = unit((rms - 0.00045) / 0.002);
        let brightness = bright / (35.0 * power.max(1e-12));
        let h = &mut self.history;
        let v = &mut h.output;
        h.age += dt;
        let mut hits = [0.0; 3];
        let mut level = [0.0; 3];
        for i in 0..3 {
            (level[i], hits[i]) = h.bands[i].update(bands[i], rms, dt, [0.115, 0.09, 0.06][i]);
            follow(&mut v[i], level[i], dt, 0.018, [0.115, 0.09, 0.068][i]);
        }
        let mid_noise = bands[1].spread();
        let high_noise = bands[2].spread();
        let snare = hits[1] * mid_noise;
        let hat = hits[2] * high_noise * (1.0 - 0.55 * snare);
        let impact = hits[0].max(hits[1] * 0.88).max(hits[2] * 0.72);
        pulse(&mut v[3], hits[0], dt, 0.115);
        pulse(&mut v[4], snare, dt, 0.135);
        pulse(&mut v[5], hat, dt, 0.067);
        pulse(&mut v[6], impact, dt, 0.15);
        let low_hit = h.bass_impact.update(low_power.sqrt(), rms, dt);
        // Learn the opening level again after a seek or input switch.
        if h.age > 0.15 {
            pulse(&mut v[BASS_IMPACT], low_hit, dt, 0.09);
        }
        let drums = v[3].max(v[4]).max(v[5]);
        follow(&mut v[13], drums, dt, 0.035, 0.27);
        let bassline = level[0] * (1.0 - bands[0].spread()) * (1.0 - v[3]);
        follow(&mut v[14], bassline, dt, 0.17, 0.26);
        let lead = level[1] * (1.0 - mid_noise) * (1.0 - v[6]);
        follow(&mut v[15], lead, dt, 0.13, 0.25);
        let sheen = (hits[2] * 0.7 + brightness * level[2] * 0.65).min(1.0);
        pulse(&mut v[11], sheen, dt, 0.4);

        // A moving midrange envelope with multiple prominent harmonics suggests
        // voice-like articulation. Avoid assigning a sustained sine or hiss to voice.
        let vowel_power = shape.iter().sum::<f32>();
        let mut movement = 0.0;
        for (bin, old) in shape.iter().zip(&mut h.voice_shape) {
            let share = *bin / vowel_power.max(1e-12);
            movement += (share - *old).abs();
            *old = share;
        }
        follow(
            &mut h.articulation,
            unit(movement * 0.105 / dt),
            dt,
            0.08,
            0.38,
        );
        let harmonic = harmonic_evidence(&self.magnitudes, spacing, vowel_power);
        let voice = harmonic
            * h.articulation
            * unit(vowel_power / power.max(1e-12) * 3.5)
            * strength
            * (1.0 - 0.8 * v[6]);
        follow(&mut v[10], voice, dt, 0.13, 0.28);
        let harmony =
            h.harmony.update(&self.magnitudes, spacing, power, dt) * strength * (1. - 0.84 * v[6]);
        follow(&mut v[22], harmony, dt, 0.11, 0.18);

        // A short envelope drives energy, a slower one describes the swell.
        // Section compares them with a multi-second reference, where a steady
        // tone settles at the midpoint instead of masquerading as a climax.
        let amplitude = unit((rms.max(1e-8).log10() * 20.0 + 66.0) / 60.0);
        let energy = strength * (0.36 * amplitude + 0.64 * level[0].max(level[1]).max(level[2]));
        follow(&mut v[12], energy, dt, 0.025, 0.14);
        follow(&mut v[7], amplitude, dt, 0.36, 1.25);
        if h.age == dt {
            h.loudness = amplitude;
            h.brightness = brightness;
        }
        let above = amplitude - h.loudness;
        follow(&mut h.loudness, amplitude, dt, 3.0, 5.0);
        let section = strength * unit(0.5 + above * 3.0);
        follow(&mut v[16], section, dt, 0.45, 1.2);

        // Arm a drop only after a sustained spectral lift with reduced low end.
        // A normal kick on a steady groove must never continuously fire Drop.
        let bass_share = bands[0].power / power.max(1e-12);
        let lift = unit((brightness - h.brightness - 0.025) * 6.0);
        if strength > 0.0 {
            follow(&mut h.brightness, brightness, dt, 1.5, 0.9);
        }
        let rising = lift * strength * (1.0 - bass_share) * unit(h.age - 0.25);
        follow(&mut v[8], rising, dt, 0.26, 0.31);
        h.rise_time = if v[8] > 0.43 { h.rise_time + dt } else { 0.0 };
        h.armed -= dt;
        h.refractory -= dt;
        if h.rise_time >= 0.24 {
            h.armed = 2.4;
        }
        let drop = h.armed > 0.0
            && h.refractory <= 0.0
            && hits[0] > 0.52
            && bass_share > 0.32
            && above > 0.026;
        if drop {
            h.refractory = 3.0;
            h.armed = 0.0;
        }
        pulse(&mut v[9], if drop { 1.0 } else { 0.0 }, dt, 0.56);
        let glow = v[9].max(unit((v[16] - 0.7) * 3.0));
        follow(&mut v[17], glow, dt, 0.19, 3.2);
        if h.age == dt {
            h.correlation.mean = level;
        }
        let together = h.correlation.update(level, dt) * strength * unit(h.age / 1.2);
        follow(&mut v[20], together, dt, 0.15, 0.28);

        h.quiet = if rms < 0.0008 { h.quiet + dt } else { 0.0 };
        // A musical gap can still contain a quiet pad or residual room noise.
        h.gap = if above < -0.18 || rms < 0.0008 {
            h.gap + dt
        } else {
            0.0
        };
        let (gather, echo) = h.rhythm.tick(hits[0].max(snare), h.gap > 0.22, dt);
        follow(&mut v[18], gather, dt, 0.025, 0.03);
        pulse(&mut v[19], echo, dt, 0.115);
        follow(
            &mut v[21],
            if h.quiet > 0.32 { 1.0 } else { 0.0 },
            dt,
            0.16,
            0.032,
        );
        for (bar, power) in self.bars.iter_mut().zip(bars) {
            let relative = power.sqrt() / rms.max(0.002);
            follow(bar, unit(relative.sqrt() * strength * 1.2), dt, 0.022, 0.15);
        }
        *v
    }
}

// Search actual spectral peaks for at least three approximately harmonic partials.
// A single wide peak can occupy several FFT bins, so count only local maxima.
fn harmonic_evidence(mag: &[f32; N / 2], spacing: f32, power: f32) -> f32 {
    if power < 1e-7 {
        return 0.0;
    }
    let mut peaks = [(0.0, 0.0); 20];
    let mut count = 0;
    for i in 1..N / 2 - 1 {
        let hz = i as f32 * spacing;
        if hz >= 3200.0 || count == peaks.len() {
            break;
        }
        let p = mag[i] * mag[i];
        if hz > 160.0 && p > power * 0.021 && mag[i] > mag[i - 1] && mag[i] >= mag[i + 1] {
            peaks[count] = (hz, p);
            count += 1;
        }
    }
    let mut best = 0.0_f32;
    for &(hz, _) in &peaks[..count] {
        for divisor in 1..=5 {
            let pitch = hz / divisor as f32;
            if !(90.0..=440.0).contains(&pitch) {
                continue;
            }
            let mut support = 0.0;
            let mut partials = 0;
            for &(other, p) in &peaks[..count] {
                let multiple = (other / pitch).round();
                if (other - pitch * multiple).abs() < spacing.max(0.012 * other) {
                    support += p;
                    partials += 1;
                }
            }
            if partials >= 3 {
                best = best.max(unit((support / power - 0.19) * 3.5));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, rate: f32) -> [f32; N] {
        std::array::from_fn(|i| (TAU * i as f32 * hz / rate).sin() * 0.25)
    }

    #[test]
    fn harmony_distinguishes_simultaneous_pitches_from_one_note_and_its_partials() {
        for rate in [22050., 44100., 48000., 96000.] {
            let mut a = Analysis::new();
            let one = tone(440., rate);
            let overtone = tone(880., rate);
            let other = tone(660., rate);
            let pair = std::array::from_fn(|i| one[i] + other[i]);
            let same = std::array::from_fn(|i| one[i] + 0.6 * overtone[i]);
            for samples in [&one, &same, &[0.; N]] {
                for _ in 0..45 {
                    assert!(a.process(samples, rate, 1. / 60.)[22] < 0.02);
                }
            }
            // A transient alone cannot open the harmony layer.
            assert_eq!(a.process(&pair, rate, 1. / 60.)[22], 0.);
            for _ in 0..60 {
                a.process(&pair, rate, 1. / 60.);
            }
            assert!(
                a.history.output[22] > 0.8,
                "{rate}: {}",
                a.history.output[22]
            );
            for _ in 0..60 {
                a.process(&[0.; N], rate, 1. / 60.);
            }
            assert!(a.history.output[22] < 0.01);
        }
    }

    #[test]
    fn separates_bands_across_devices() {
        for rate in [22050., 44100., 48000., 96000.] {
            for (band, hz) in [110., 920., 7000.].iter().enumerate() {
                let out = Analysis::new().process(&tone(*hz, rate), rate, 0.05);
                assert!(
                    out[band] > 0.4 && out[(band + 1) % 3] < 0.05 && out[(band + 2) % 3] < 0.05,
                    "{rate} {hz} {out:?}"
                );
            }
        }
    }

    #[test]
    fn kick_only_on_attack_and_decays() {
        let mut a = Analysis::new();
        let x = tone(80., 48000.);
        assert!(a.process(&x, 48000., 0.02)[3] > 0.9);
        for _ in 0..50 {
            a.process(&x, 48000., 0.02);
        }
        let sustained = a.process(&x, 48000., 0.02);
        assert!(sustained[3] < 0.01 && sustained[14] > 0.3);
        assert_eq!(sustained[9], 0.0);
        a.reset();
        assert_eq!(a.process(&[f32::NAN; N], 48000., 0.02), [0.; COUNT]);
    }

    #[test]
    fn detects_regular_attacks_predicts_and_echoes_only_after_a_groove() {
        for fps in [30, 60, 120] {
            for gain in [0.07, 1.0, 2.8] {
                let mut a = Analysis::new();
                let mut pulses = 0;
                let mut peak = [0.0_f32; COUNT];
                for n in 0..(fps * 6) {
                    let phase = (n % (fps / 2)) as f32 / fps as f32;
                    let amp = if n < fps * 4 {
                        gain * (-phase / 0.082).exp()
                    } else {
                        0.0
                    };
                    let x = tone(78.0, 48000.).map(|x| x * amp);
                    let old_kick = a.history.output[3];
                    let v = a.process(&x, 48000., 1.0 / fps as f32);
                    if v[3] > 0.7 && old_kick < 0.5 {
                        pulses += 1;
                    }
                    for (p, val) in peak.iter_mut().zip(v) {
                        *p = p.max(val);
                    }
                }
                assert_eq!(pulses, 8);
                assert!(
                    peak[18] > 0.5 && peak[19] > 0.4 && peak[21] > 0.8,
                    "{fps} {gain} {peak:?}"
                );
                assert_eq!(peak[9], 0.0);
                assert_eq!(peak[BASS_IMPACT], 0.0);
            }
        }
    }

    #[test]
    fn bass_impact_picks_out_the_accent_across_levels_and_frame_rates() {
        for fps in [30, 60, 120] {
            for gain in [0.1, 1.0] {
                let mut a = Analysis::new();
                let kick = tone(70., 48000.);
                let mut peak = 0.0_f32;
                let mut pulses = 0;
                for n in 0..fps * 5 {
                    let beat = n / (fps / 2);
                    let phase = (n % (fps / 2)) as f32 / fps as f32;
                    // The accent starts like an ordinary kick and rises over
                    // 35 ms. Its first window alone cannot distinguish it.
                    let accent = if beat == 5 { unit(phase / 0.035) } else { 0. };
                    let amp = gain * (1.0 + accent * 1.2) * (-phase / 0.15).exp();
                    let x = kick.map(|x| x * amp);
                    let before = a.history.output[BASS_IMPACT];
                    let v = a.process(&x, 48000., 1. / fps as f32)[BASS_IMPACT];
                    if v >= 0.85 && before < 0.85 {
                        assert_eq!(beat, 5);
                        pulses += 1;
                    }
                    peak = peak.max(v);
                }
                assert_eq!(pulses, 1, "{fps} fps, gain {gain}, peak {peak}");
            }
        }
    }

    #[test]
    fn bass_impact_ignores_quiet_bass_and_loud_treble_and_resets_on_seek() {
        let mut a = Analysis::new();
        let bass = tone(80., 48000.);
        for block in [[0.; N], bass.map(|x| x * 0.005), tone(6400., 48000.)] {
            for _ in 0..30 {
                assert_eq!(a.process(&block, 48000., 0.02)[BASS_IMPACT], 0.);
            }
        }
        assert!(a.process(&bass, 48000., 0.02)[BASS_IMPACT] > 0.9);
        a.reset();
        assert_eq!(a.process(&bass, 48000., 0.02)[BASS_IMPACT], 0.);
    }

    #[test]
    fn noisy_attacks_differ_from_sustained_tones() {
        let mut a = Analysis::new();
        for (base, kick) in [(410., 4), (4600., 5)] {
            a.reset();
            let noise: [f32; N] = std::array::from_fn(|i| {
                (0..20)
                    .map(|n| {
                        let frequency = base + (n * 59) as f32;
                        (TAU * frequency * i as f32 / 48000. + (n * n) as f32).sin() * 0.035
                    })
                    .sum()
            });
            let v = a.process(&noise, 48000., 0.016);
            assert!(v[kick] > 0.75 && v[9] == 0.0, "{base} {v:?}");
            assert!(v[9 - kick] < 0.1);
        }
        a.reset();
        let x = tone(560., 48000.);
        for _ in 0..120 {
            a.process(&x, 48000., 0.016);
        }
        let out = a.history.output;
        assert!(out[15] > 0.4 && out[4] < 0.01 && out[10] < 0.01);
    }

    #[test]
    fn holding_a_note_across_moving_windows_does_not_pump() {
        for rate in [44100.0, 48000.0, 96000.0] {
            let mut a = Analysis::new();
            for frame in 0..120 {
                let x = std::array::from_fn(|i| {
                    let t = i as f32 / rate + frame as f32 / 60.0;
                    (TAU * 64.0 * t).sin() * 0.13
                });
                let v = a.process(&x, rate, 1.0 / 60.0);
                if frame > 60 {
                    assert!(v[3] < 0.03 && v[6] < 0.04, "{rate} {frame} {v:?}");
                    assert!(v[BASS_IMPACT] < 0.01, "{rate} {frame} {v:?}");
                }
            }
        }
    }

    #[test]
    fn steady_noise_does_not_turn_into_a_percussion_loop() {
        let mut a = Analysis::new();
        let mut seed = 5567_u32;
        let mut events = 0;
        for i in 0..240 {
            let input = std::array::from_fn(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed as i32) as f32 * 1e-10
            });
            let v = a.process(&input, 48000.0, 1.0 / 60.0);
            if i > 90 {
                if v[6] > 0.5 {
                    events += 1;
                }
                assert!(v[10] < 0.15, "{}", v[10]);
                assert!(v[22] < 0.08, "{}", v[22]);
            }
        }
        assert!(events < 5, "{events}");
    }

    #[test]
    fn convergence_tracks_shared_changes_instead_of_band_level() {
        let mut varying = Correlation::default();
        let mut flat = Correlation::default();
        for i in 0..360 {
            let v = 0.4 + 0.2 * (TAU * i as f32 / 30.0).cos();
            varying.update([v, 0.4 * v, v + 0.2], 1.0 / 60.0);
            flat.update([0.6; 3], 1.0 / 60.0);
        }
        assert!(varying.update([0.6, 0.24, 0.8], 0.016) > 0.95);
        assert!(flat.update([0.6; 3], 0.016) < 0.4);
    }

    #[test]
    fn spectral_build_then_bass_return_triggers_one_drop() {
        let mut a = Analysis::new();
        for n in 0..160 {
            let freq = 300. * 2.0f32.powf(n as f32 / 34.0);
            let x = tone(freq, 48000.).map(|v| v * 0.25);
            a.process(&x, 48000., 0.02);
        }
        let v = a.process(&tone(85., 48000.), 48000., 0.02);
        assert!(v[8] > 0.4 && v[9] > 0.9, "{v:?}");
        for _ in 0..180 {
            a.process(&tone(85., 48000.), 48000., 0.02);
        }
        assert!(a.history.output[9] < 0.01);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn demo_excerpt() -> (Vec<f32>, usize) {
        use symphonia::core::{audio::SampleBuffer, io::MediaSourceStream, probe::Hint};
        let bytes = include_bytes!("../assets/demo.mp3");
        let stream = MediaSourceStream::new(
            Box::new(std::io::Cursor::new(&bytes[..])),
            Default::default(),
        );
        let mut hint = Hint::new();
        hint.with_extension("mp3");
        let mut file = symphonia::default::get_probe()
            .format(&hint, stream, &Default::default(), &Default::default())
            .unwrap()
            .format;
        let track = file.default_track().unwrap();
        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &Default::default())
            .unwrap();
        let rate = track.codec_params.sample_rate.unwrap() as usize;
        let mut pcm = Vec::new();
        while pcm.len() < rate * 45 {
            let Ok(packet) = file.next_packet() else {
                break;
            };
            let Ok(audio) = decoder.decode(&packet) else {
                continue;
            };
            let spec = *audio.spec();
            let mut buffer = SampleBuffer::<f32>::new(audio.capacity() as u64, spec);
            buffer.copy_interleaved_ref(audio);
            pcm.extend(
                buffer
                    .samples()
                    .chunks_exact(spec.channels.count())
                    .map(|x| x.iter().sum::<f32>() / x.len() as f32),
            );
        }
        (pcm, rate)
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn demo_passage_activates_each_single_pass_layer_without_a_preview() {
        use crate::{
            catalog::PRESETS,
            layers::{Mixer, COUNT as LAYERS},
            look::{Knobs, LAVA, MANDALA},
        };
        let (pcm, rate) = demo_excerpt();
        let mut analysis = Analysis::new();
        let dt = 1. / 60.;
        let song: Vec<_> = pcm
            .windows(N)
            .step_by(rate / 60)
            .map(|chunk| analysis.process(chunk.try_into().unwrap(), rate as f32, dt))
            .collect();
        for (scene, preset) in PRESETS.iter().enumerate() {
            if matches!(scene, MANDALA | LAVA) {
                continue;
            }
            let mut mixer = Mixer::default();
            let mut active = [0; LAYERS];
            for signals in &song {
                let frame = mixer.step(dt, &preset.defaults, signals, Knobs::default(), None, None);
                for (frames, channels) in active.iter_mut().zip(frame) {
                    *frames += usize::from(channels[1] > 0.10);
                }
            }
            eprintln!("{} active frames {active:?}", preset.hash);
            for (frames, name) in active.into_iter().zip(preset.names) {
                assert!(
                    frames > 5,
                    "{} {name} active for just {frames} frames",
                    preset.hash
                );
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn demo_music_splits_and_rejoins_the_choir_without_manual_cues() {
        use crate::look::{Look, LAVA};
        let (pcm, rate) = demo_excerpt();
        let mut a = Analysis::new();
        let mut engine = crate::engine::Engine::default();
        let mut look = Look {
            scene: LAVA,
            ..Default::default()
        };
        let mut detached = [false; 4];
        let mut completed = [0; 4];
        for chunk in pcm.windows(N).step_by(rate / 60) {
            let samples = chunk.try_into().unwrap();
            let signals = a.process(samples, rate as f32, 1. / 60.);
            let frame = engine.frame(&mut look, 1. / 60., signals, samples, &a.bars);
            for (i, body) in frame.bodies.as_chunks::<4>().0.iter().enumerate() {
                let gap = |a: &[f32; 4], b: &[f32; 4]| {
                    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]) - a[3] - b[3]
                };
                let tip = &body[3];
                let mut visible = body[..3].iter().filter(|p| p[3] > 0.);
                if tip[3] > 0.05 && visible.clone().all(|p| gap(p, tip) > 0.12) {
                    detached[i] = true;
                } else if detached[i] && (tip[3] == 0. || visible.any(|p| gap(p, tip) < 0.)) {
                    completed[i] += 1;
                    detached[i] = false;
                }
            }
        }
        assert!(
            completed.iter().all(|&count| count > 1),
            "split cycles {completed:?}"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn demo_music_has_dynamic_pulses_at_different_gains() {
        let (pcm, rate) = demo_excerpt();
        for gain in [0.1, 1.0] {
            let mut a = Analysis::new();
            let mut peaks = [0.0_f32; COUNT];
            let mut means = [0.0_f32; COUNT];
            let mut onsets = [0; COUNT];
            let mut frames = 0;
            for chunk in pcm.windows(N).step_by(rate / 60) {
                let input = std::array::from_fn(|i| gain * chunk[i]);
                let before = a.history.output;
                let out = a.process(&input, rate as f32, 1.0 / 60.);
                for (i, &v) in out.iter().enumerate() {
                    assert!((0.0..=1.0).contains(&v), "{} was {v}", SIGNALS[i]);
                    peaks[i] = peaks[i].max(v);
                    means[i] += v;
                    if v > before[i] + 0.25 {
                        onsets[i] += 1;
                    }
                }
                frames += 1;
            }
            for i in 0..COUNT {
                means[i] /= frames as f32;
                eprintln!(
                    "{} gain {gain}: mean {:.3}, peak {:.3}, pulses {}",
                    SIGNALS[i], means[i], peaks[i], onsets[i]
                );
            }
            assert!(onsets[3] > 8 && onsets[6] > 20);
            assert!((1..onsets[3] / 2).contains(&onsets[BASS_IMPACT]));
            assert!(peaks[BASS_IMPACT] > 0.56);
            assert!(peaks[3] > 0.75 && means[3] < 0.45);
            assert!(peaks[22] > 0.12, "harmony peak {}", peaks[22]);
        }
    }
}
