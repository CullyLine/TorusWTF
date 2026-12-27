//! The three crowns turn as rigid rings. Each blade has two degrees of
//! freedom on that ring, a hinge at its root and a slower, flexible tip.
use crate::render::Frame;
use std::f32::consts::FRAC_PI_4;

#[derive(Default, Clone, Copy)]
struct Spring {
    angle: f32,
    velocity: f32,
}

impl Spring {
    // Exact solution for a constant target over this audio frame with
    // damping ratio 0.6. A long frame cannot destabilize the fast hinges.
    fn step(&mut self, target: f32, omega: f32, dt: f32) -> f32 {
        let offset = self.angle - target;
        let decay = (-0.6 * omega * dt).exp();
        let (s, c) = (0.8 * omega * dt).sin_cos();
        let travel = s / (0.8 * omega);
        self.angle =
            target + decay * (offset * c + (self.velocity + 0.6 * omega * offset) * travel);
        self.velocity = decay
            * (self.velocity * c - (omega * omega * offset + 0.6 * omega * self.velocity) * travel);
        self.angle
    }
}

#[derive(Default, Clone, Copy)]
struct Blade {
    root: Spring,
    tip: Spring,
    energy: f32,
}

#[derive(Default)]
pub struct Crowns {
    blades: [Blade; 24],
}

// Partition the 36 logarithmic FFT bars at approximately 226 Hz and 2 kHz.
// Opposite petals share a sub-band but favor different ends of it. Taking
// the peak avoids dead bass petals where narrow bars fall between FFT bins.
fn local_band(frame: &Frame, layer: usize, sector: usize) -> f32 {
    let (start, count) = [(23, 13), (10, 13), (0, 10)][layer];
    let pair = sector % 4;
    let lo = start + count * pair / 4;
    let hi = start + count * (pair + 1) / 4;
    let mut peak = 0.0_f32;
    for bin in lo..hi {
        let u = (bin - lo) as f32 / (hi - lo - 1) as f32;
        let weight = if sector < 4 {
            1. - 0.58 * u
        } else {
            0.42 + 0.58 * u
        };
        peak = peak.max(frame.bars[bin / 4][bin % 4] * weight);
    }
    peak
}

impl Crowns {
    pub fn clear_audio(&mut self) {
        for blade in &mut self.blades {
            blade.energy = 0.;
            blade.root.velocity = 0.;
            blade.tip.velocity = 0.;
        }
    }

    /// Fold controls run from open (0) through cupped (0.5) to upright (1).
    /// Each output packs azimuth, hinge angle, tip bend and local light level.
    /// Crown order runs from the inner treble petals to the outer bass petals.
    pub fn step(&mut self, dt: f32, frame: &Frame, fold: [f32; 24]) -> [[f32; 4]; 24] {
        let t = frame.screen[2];
        let [kicks, snares, bass, mids] = frame.travel;
        let twist = frame.tuning[1] - 0.5;
        let spin = [
            0.16 * t + 0.20 * snares + 0.16 * mids - 0.62 * twist,
            0.5 * FRAC_PI_4 - 0.10 * t - 0.17 * mids - 0.11 * kicks,
            0.058 * t + 0.12 * bass + 0.14 * kicks + 0.62 * twist,
        ];
        let hits = [frame.beat[1], frame.beat[0], frame.audio[3]];
        let accent = [frame.mood[3], frame.mood[2], frame.audio[0]];
        let dt = dt.clamp(0., 0.1);
        std::array::from_fn(|id| {
            let layer = id / 8;
            let sector = id % 8;
            let phase = sector as f32 * FRAC_PI_4;
            let blade = &mut self.blades[id];
            let tone = local_band(frame, layer, sector);
            let body = frame.audio[2 - layer];

            // Alternating pairs lead the percussion, then pass the emphasis
            // around the ring. The spectrum breaks this symmetry note by note.
            let wave = (2. * phase + 0.78 * t + layer as f32 * 2.1).sin();
            let hit = hits[layer] * (0.78 + 0.27 * wave);
            let level = 0.62 * tone + 0.24 * body + 0.22 * accent[layer] + 0.7 * hit;
            let decay = [0.060, 0.105, 0.155][layer] + 0.007 * sector as f32;
            blade.energy = level.max(blade.energy * (-dt / decay).exp()).min(1.5);

            // Hats curl the small front petals. The midrange follows voices
            // and snaps open on snares. Kicks unfurl the heavy outer crown.
            let home = fold[id].clamp(0., 2.);
            let pose = home * (0.19 + 0.87 * home);
            let strength = 0.17 * body + 0.56 * tone + [0.11, 0.39, 0.20][layer] * accent[layer];
            let strike = [0.74, -0.86, -1.30][layer] * hit;
            let goal = pose + 0.12 * wave + strength + strike - 0.34 * frame.mood[1];
            let rate = [46., 32., 24.][layer] * (1. + 0.17 * (phase + 0.4).cos());
            let root = blade
                .root
                .step(goal.clamp(-0.60, 1.23), rate, dt)
                .clamp(-0.60, 1.23);

            // Inertia initially bends the tip against root motion. As the
            // root stops, the tip follows through and damps out independently.
            let flex = 0.09 * wave + 0.18 * tone - 0.018 * blade.root.velocity;
            let tip = blade.tip.step(flex, 0.69 * rate, dt).clamp(-0.45, 0.45);
            [
                spin[layer] + phase,
                root,
                tip.min(1.45 - root),
                blade.energy,
            ]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_note_folds_its_own_pair_with_different_strengths() {
        let mut frame = Frame::default();
        let mut played = Crowns::default();
        let mut quiet = Crowns::default();
        frame.bars[5][3] = 1.; // First treble bar
        let a = played.step(0.08, &frame, [0.5; 24]);
        let b = quiet.step(0.08, &Frame::default(), [0.5; 24]);
        assert!(a[0][1] > a[4][1] + 0.15);
        assert!(a[4][1] > b[4][1] + 0.1);
        for id in 0..24 {
            if id != 0 && id != 4 {
                assert_eq!(a[id], b[id]);
            }
        }
    }

    #[test]
    fn percussion_addresses_distinct_crowns() {
        let quiet = Crowns::default().step(0.08, &Frame::default(), [0.5; 24]);
        for layer in 0..3 {
            let mut frame = Frame::default();
            match layer {
                0 => frame.beat[1] = 1.,
                1 => frame.beat[0] = 1.,
                _ => frame.audio[3] = 1.,
            }
            let struck = Crowns::default().step(0.08, &frame, [0.5; 24]);
            for id in 0..24 {
                if id / 8 == layer {
                    let change = struck[id][1] - quiet[id][1];
                    assert!(if layer == 0 {
                        change > 0.2
                    } else {
                        change < -0.2
                    });
                } else {
                    assert_eq!(struck[id], quiet[id]);
                }
            }
        }
    }

    #[test]
    fn full_scale_interleaved_attacks_preserve_tip_clearance() {
        let mut crowns = Crowns::default();
        let mut frame = Frame::default();
        for i in 0..240 {
            let level = if i % 4 < 2 { 1.6 } else { 0. };
            frame.audio = [level; 4];
            frame.beat = [level; 4];
            frame.bars = [[level; 4]; 9];
            for [_, hinge, bend, light] in crowns.step(1. / 30., &frame, [level; 24]) {
                assert!((-0.60..=1.23).contains(&hinge));
                assert!((-0.45..=0.45).contains(&bend));
                assert!(hinge + bend <= 1.45001);
                assert!((0.0..=1.5).contains(&light));
            }
        }
        crowns.clear_audio();
        for petal in crowns.step(0., &Frame::default(), [0.5; 24]) {
            assert_eq!(petal[3], 0.);
        }
    }
}
