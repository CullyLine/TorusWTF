//! A short spectrum for live visual response. Samples are never sent to a server.
use rustfft::{num_complex::Complex32, Fft, FftPlanner};
use std::{f32::consts::TAU, sync::Arc};

pub const N: usize = 2048;

pub struct Analysis {
    fft: Arc<dyn Fft<f32>>,
    window: [f32; N],
    buffer: Vec<Complex32>,
    scratch: Vec<Complex32>,
    bands: [f32; 3],
    bass_floor: f32,
    hit: f32,
    cooldown: f32,
    pub bars: [f32; 36],
}

fn follow(value: &mut f32, target: f32, dt: f32, attack: f32, release: f32) {
    let tau = if *value < target { attack } else { release };
    *value += (target - *value) * (1.0 - (-dt / tau).exp());
}

impl Analysis {
    pub fn new() -> Self {
        let fft = FftPlanner::new().plan_fft_forward(N);
        Self {
            scratch: vec![Complex32::default(); fft.get_inplace_scratch_len()],
            fft,
            window: std::array::from_fn(|i| 0.5 - 0.5 * (i as f32 * TAU / N as f32).cos()),
            buffer: vec![Complex32::default(); N],
            bands: [0.0; 3],
            bars: [0.0; 36],
            bass_floor: 0.0,
            hit: 0.0,
            cooldown: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.bands.fill(0.0);
        self.bars.fill(0.0);
        self.hit = 0.0;
        self.cooldown = 0.0;
        self.bass_floor = 0.0;
    }

    pub fn process(&mut self, samples: &[f32; N], sample_rate: f32, dt: f32) -> [f32; 4] {
        let mut energy = [0.0_f32; 3];
        let mut bars = [0.0_f32; 36];
        for ((buf, &x), w) in self.buffer.iter_mut().zip(samples).zip(&self.window) {
            *buf = Complex32::new(
                if x.is_finite() {
                    x.clamp(-1., 1.) * w
                } else {
                    0.
                },
                0.0,
            );
        }
        self.fft
            .process_with_scratch(&mut self.buffer, &mut self.scratch);
        for (i, value) in self.buffer[1..N / 2].iter().enumerate() {
            let freq = (i + 1) as f32 * sample_rate / N as f32;
            if !(20.0..=20000.0).contains(&freq) {
                continue;
            }
            let power = value.norm_sqr() * (2.0 / (0.375 * (N * N) as f32));
            let band = if freq < 250. {
                0
            } else if freq < 2000. {
                1
            } else {
                2
            };
            energy[band] += power;
            let bar = ((freq / 40.0).log2() * 4.) as usize;
            bars[bar.min(35)] += power;
        }
        for (bar, power) in self.bars.iter_mut().zip(bars) {
            follow(bar, (power.sqrt() * 4.).sqrt().min(1.), dt, 0.025, 0.18);
        }
        let peaks = energy.map(f32::sqrt);
        self.cooldown -= dt;
        self.hit *= (-dt / 0.145).exp();
        let onset = peaks[0] - 1.25 * self.bass_floor;
        if onset > 0.035 && self.cooldown <= 0. {
            self.hit = (onset * 7.0).min(1.);
            self.cooldown = 0.16;
        }
        follow(&mut self.bass_floor, peaks[0], dt, 0.18, 0.32);
        for (i, &x) in peaks.iter().enumerate() {
            let target = 1.0 - (-x * [5., 7., 12.][i]).exp();
            follow(&mut self.bands[i], target, dt, 0.035, 0.21);
        }
        [self.bands[0], self.bands[1], self.bands[2], self.hit]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, rate: f32) -> [f32; N] {
        std::array::from_fn(|i| (TAU * i as f32 * hz / rate).sin() * 0.25)
    }

    #[test]
    fn separates_bands_across_devices() {
        for rate in [44100., 48000., 96000.] {
            for (band, hz) in [110., 920., 7000.].iter().enumerate() {
                let out = Analysis::new().process(&tone(*hz, rate), rate, 0.05);
                assert!(
                    out[band] > 0.4 && out[(band + 1) % 3] < 0.05 && out[(band + 2) % 3] < 0.05,
                    "{out:?}"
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
        assert!(a.process(&x, 48000., 0.02)[3] < 0.01);
        a.reset();
        assert_eq!(a.process(&[f32::NAN; N], 48000., 0.02), [0.; 4]);
    }
}
