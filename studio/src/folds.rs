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
fn local_band(frame: &Frame, source: usize, sector: usize) -> f32 {
    let (start, count) = [(0, 10), (10, 13), (23, 13)][source];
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
    /// The two primary crowns surround a separately driven middle crown.
    pub fn step(
        &mut self,
        dt: f32,
        frame: &Frame,
        fold: [f32; 24],
        sources: [usize; 2],
    ) -> [[f32; 4]; 24] {
        let twist = frame.tuning[1] - 0.5;
        let primary = frame.layers[0][3];
        let secondary = frame.layers[1][3];
        let spin = [
            0.18 * primary - 0.62 * twist,
            0.5 * FRAC_PI_4 - 0.15 * secondary,
            0.092 * primary + 0.62 * twist,
        ];
        let dt = dt.clamp(0., 0.1);
        std::array::from_fn(|id| {
            let layer = id / 8;
            let sector = id % 8;
            let phase = sector as f32 * FRAC_PI_4;
            let blade = &mut self.blades[id];
            let group = usize::from(layer == 1);
            let source = sources[group];
            let [_, drive, _, t] = frame.layers[group];
            // Only subdivide the spectrum when this group actually listens
            // to a band. A remap to a hit or voice must silence the old band.
            let wave = (2. * phase + 0.88 * t + layer as f32 * 2.1).sin();
            let tone = if source < 3 {
                drive * (0.50 + 0.71 * local_band(frame, source, sector).min(1.2))
            } else {
                drive * (0.88 + 0.24 * wave)
            };
            let level = tone * (1. + 0.19 * wave);
            let decay = [0.060, 0.105, 0.155][layer] + 0.007 * sector as f32;
            blade.energy = level.max(blade.energy * (-dt / decay).exp()).min(1.5);

            // Counter-fold at different rates. The explicit per-petal
            // modulation routes remain additive to the selected motion.
            let home = fold[id].clamp(0., 2.);
            let pose = home * (0.19 + 0.87 * home);
            let reach = [0.78, 0.7, -0.84][layer] * (0.92 + 0.24 * wave);
            let goal = pose + 0.12 * wave + reach * tone;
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
        frame.layers[0] = [1., 1., 0., 0.];
        let b = quiet.step(0.08, &frame, [0.5; 24], [2, 1]);
        frame.bars[5][3] = 1.; // First treble bar
        let a = played.step(0.08, &frame, [0.5; 24], [2, 1]);
        assert!(a[0][1] > a[4][1] + 0.15);
        assert!(a[4][1] > b[4][1] + 0.1);
        for id in 0..24 {
            if !matches!(id, 0 | 4 | 16 | 20) {
                assert_eq!(a[id], b[id]);
            }
        }
    }

    #[test]
    fn remapped_percussion_only_folds_the_chosen_group() {
        let mut frame = Frame::default();
        let rest = Crowns::default().step(0.08, &frame, [0.5; 24], [4, 5]);
        frame.layers[1] = [1., 1., 0., 0.];
        frame.bars = [[1.; 4]; 9];
        frame.audio = [1.; 4];
        let struck = Crowns::default().step(0.08, &frame, [0.5; 24], [4, 5]);
        assert_eq!(rest[..8], struck[..8]);
        assert_eq!(rest[16..], struck[16..]);
        assert!(struck[9][1] > rest[9][1] + 0.2);
    }

    #[test]
    fn full_scale_interleaved_attacks_preserve_tip_clearance() {
        let mut crowns = Crowns::default();
        let mut frame = Frame::default();
        for i in 0..240 {
            let level = if i % 4 < 2 { 1.6 } else { 0. };
            frame.layers = [[1., level, 0., i as f32 * 0.03]; 8];
            frame.audio = [level; 4];
            frame.beat = [level; 4];
            frame.bars = [[level; 4]; 9];
            for [_, hinge, bend, light] in crowns.step(1. / 30., &frame, [level; 24], [0, 1]) {
                assert!((-0.60..=1.23).contains(&hinge));
                assert!((-0.45..=0.45).contains(&bend));
                assert!(hinge + bend <= 1.45001);
                assert!((0.0..=1.5).contains(&light));
            }
        }
        crowns.clear_audio();
        for petal in crowns.step(0., &Frame::default(), [0.5; 24], [0, 1]) {
            assert_eq!(petal[3], 0.);
        }
    }
}
