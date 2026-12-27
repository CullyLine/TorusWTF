//! Each voice has two moving masses. A pair of smaller lobes shapes the
//! meniscus between them. As the neck thins it retracts into both masses,
//! letting the same smooth-union surface separate and join continuously.
use crate::render::Frame;

type Ball = [f32; 4];

#[derive(Default)]
struct Mass {
    p: [f32; 3],
    v: [f32; 3],
}

impl Mass {
    fn follow(&mut self, goal: [f32; 3], rate: f32, dt: f32) {
        for (axis, target) in goal.into_iter().enumerate() {
            let force = rate * (rate * (target - self.p[axis]) - 1.19 * self.v[axis]);
            self.v[axis] += dt * force;
            self.p[axis] += dt * self.v[axis];
        }
    }
}

#[derive(Default)]
struct Voice {
    root: Mass,
    tip: Mass,
    tone: f32,
    average: f32,
    strike: f32,
    cue_time: f32,
    level: f32,
}

#[derive(Default)]
pub struct Liquid {
    voices: [Voice; 4],
    skin: [Ball; 16],
    ready: bool,
}

fn length([x, y, z]: [f32; 3]) -> f32 {
    (x * x + y * y + z * z).sqrt()
}

fn ball(p: [f32; 3], r: f32) -> Ball {
    // Leave space for the shader's smooth unions inside its tracing bound.
    let scale = (1.71 - r) / length(p).max(1.71 - r);
    [p[0] * scale, p[1] * scale, p[2] * scale, r]
}

fn polar(angle: f32, tilt: f32, radius: f32) -> [f32; 3] {
    let (s, c) = angle.sin_cos();
    let (z, planar) = tilt.sin_cos();
    [radius * planar * c, radius * planar * s, radius * z]
}

impl Liquid {
    // Drop the old track's envelopes while preserving the momentum of
    // each droplet. Pausing in mid-split now lets the liquid settle.
    pub fn clear_audio(&mut self) {
        for v in &mut self.voices {
            v.tone = 0.;
            v.strike = 0.;
            v.cue_time = 0.;
            v.average = 0.;
            v.level = 0.;
        }
    }

    pub fn split(&mut self, voice: usize) {
        for (i, body) in self.voices.iter_mut().enumerate() {
            // Reserve time to rejoin before another cue can pull this tip away.
            if (voice == 0 || voice == i + 1) && body.cue_time == 0. {
                body.cue_time = 1.1;
            }
        }
    }

    pub fn levels(&self) -> [f32; 4] {
        self.voices.each_ref().map(|v| v.level)
    }

    pub fn step(&mut self, dt: f32, time: f32, frame: &Frame, controls: [f32; 3]) -> [Ball; 16] {
        let dt = dt.clamp(0., 0.1);
        if self.ready && dt == 0. {
            return self.skin;
        }
        let [bass, mids, treble, kick] = frame.audio;
        let [snare, hat, _, swell] = frame.beat;
        let tones = [bass, mids, treble, swell];
        let hits = [kick, snare, hat, frame.mood[2]];
        let [stretch, split, grip] = controls;
        let twist = frame.tuning[1] - 0.5;
        let steps = ((dt * 180.).ceil() as usize).max(1);
        let h = dt / steps as f32;
        for (i, voice) in self.voices.iter_mut().enumerate() {
            let rate = [19., 25., 33., 14.][i];
            let size = [0.365, 0.285, 0.240, 0.305][i];
            // The bass lobe has the thickest neck and needs more travel
            // than the light treble lobe to break free on the same accent.
            let impulse = [0.82, 0.54, 0.45, 0.70][i];
            // Vocal confidence rises over a phrase. Compare it with a
            // longer baseline than the sharp drum envelopes.
            let baseline = if i == 3 { 0.92 } else { 0.31 };
            let sensitivity = if i == 3 { 1.65 } else { 1.0 };
            let phase = time * [0.72, 0.90, 1.12, 0.57][i] + i as f32 * 2.29;
            let angle = [-2.53, 0.24, -0.94, 1.99][i] + time * 0.29 + 0.41 * phase.sin();
            let tilt = [0.48, -0.56, -0.35, 0.53][i] + 0.53 * (phase * 0.71).sin();
            let root = 0.21 + 0.065 * (phase * 0.81).cos();
            let reach = [0.685, 0.665, 0.61, 0.665][i] + 0.055 * phase.sin();
            let curl = 0.39 * (phase * 0.93).cos() + 0.31 * twist;
            let lift = tilt + 0.40 * (phase + 0.83).sin();
            if !self.ready {
                voice.root.p = polar(angle, tilt, root);
                voice.tip.p = polar(angle + curl, lift, reach);
            }

            for _ in 0..steps {
                // Contrast against this voice's recent activity so sustained
                // sound can carry a long curve without holding the neck open.
                let accent = ((hits[i] - voice.average) * sensitivity)
                    .max(0.58 * (tones[i] - voice.tone))
                    .min(1.6);
                voice.average += (hits[i] - voice.average) * (1. - (-h / baseline).exp());
                voice.tone += (tones[i] - voice.tone) * (1. - (-h * rate * 0.7).exp());
                voice.strike = accent.max(voice.strike * (-h * rate / 2.85).exp());
                let cue = ((voice.cue_time - 0.50) / 0.15).clamp(0., 1.);
                voice.cue_time = (voice.cue_time - h).max(0.);
                let hit = voice.strike.max(cue);
                voice.level = (0.50 * voice.tone + hit).min(1.);

                let draw = (stretch * (0.19 * voice.tone + 0.14 * hit)).min(0.42);
                let throw = (split * voice.strike * impulse / (0.48 + 0.52 * grip))
                    .max(cue * 0.56)
                    .min(0.85);
                let mut base = polar(angle, tilt, root + 0.10 * hit);
                let mut end = polar(angle + curl + 0.44 * draw, lift, reach + draw + throw);

                // Surface tension acts over a finite range. The pearl tugs
                // the heavy core along until contact is lost, then coasts.
                let delta = std::array::from_fn(|d| voice.tip.p[d] - voice.root.p[d]);
                let gap = length(delta) - 1.68 * size;
                let pull = grip * (0.42 - gap).clamp(0., 0.25) * 0.40;
                for d in 0..3 {
                    base[d] += delta[d] * pull * 0.48;
                    end[d] -= delta[d] * pull;
                }
                voice.root.follow(base, rate * 0.69, h);
                voice.tip.follow(end, rate, h);
            }

            let a = voice.root.p;
            let b = voice.tip.p;
            let delta = std::array::from_fn(|d| b[d] - a[d]);
            let span = length(delta).max(0.001);
            let radius = size * (1. + 0.11 * voice.tone);
            let pearl = radius * 0.69;
            let gap = span - radius - pearl;
            let strain = ((gap - 0.04 * grip) / (1.34 * size)).clamp(0., 1.);
            let pinch = strain * strain * (3. - 2. * strain);
            let bend = polar(
                angle + std::f32::consts::FRAC_PI_2,
                phase + twist,
                size * (0.44 + 0.15 * twist) * (1. - pinch),
            );
            let neck = |p: [f32; 3], r: f32, sign: f32| {
                let along = (r / span).min(0.49) * (0.98 - 0.39 * pinch);
                let center = std::array::from_fn(|d| p[d] + delta[d] * sign * along + bend[d]);
                ball(center, radius * (0.61 + 0.05 * sign) * (1. - 0.69 * pinch))
            };
            self.skin[i * 4..i * 4 + 4].copy_from_slice(&[
                ball(a, radius),
                neck(a, radius, 1.),
                neck(b, pearl, -1.),
                ball(b, pearl),
            ]);
        }
        self.ready = true;
        self.skin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NORMAL: [f32; 3] = [1.; 3];

    fn gap(a: Ball, b: Ball) -> f32 {
        length(std::array::from_fn(|d| a[d] - b[d])) - a[3] - b[3]
    }

    #[test]
    fn each_attack_tears_its_own_neck_then_the_skin_rejoins() {
        for i in 0..4 {
            let mut played = Liquid::default();
            let mut idle = Liquid::default();
            let rest = Frame::default();
            let mut sound = rest;
            match i {
                0 => sound.audio[3] = 1.,
                1 => sound.beat[0] = 1.,
                2 => sound.beat[1] = 1.,
                _ => sound.mood[2] = 1.,
            }
            let mut detached = false;
            for tick in 0..100 {
                let t = tick as f32 / 60.;
                let frame = if (10..18).contains(&tick) {
                    &sound
                } else {
                    &rest
                };
                let a = played.step(1. / 60., t, frame, NORMAL);
                let b = idle.step(1. / 60., t, &rest, NORMAL);
                let start = i * 4;
                assert_eq!(a[..start], b[..start]);
                assert_eq!(a[start + 4..], b[start + 4..]);
                let body = &a[start..start + 4];
                // The clearance exceeds the shader's smooth-union blend.
                detached |= body[..2]
                    .iter()
                    .all(|&p| body[2..].iter().all(|&q| gap(p, q) > 0.12));
                if tick == 0 || tick == 99 {
                    assert!(body.windows(2).all(|pair| gap(pair[0], pair[1]) < 0.));
                }
            }
            assert!(detached, "voice {i} never split");
        }
    }

    #[test]
    fn cue_works_without_audio_and_is_consistent_across_frame_rates() {
        let pose = |fps| {
            let mut liquid = Liquid::default();
            for tick in 0..fps / 2 {
                if tick == fps / 5 {
                    liquid.split(0);
                }
                liquid.step(
                    1. / fps as f32,
                    tick as f32 / fps as f32,
                    &Frame::default(),
                    NORMAL,
                );
            }
            assert_eq!(liquid.levels(), [1.; 4]);
            liquid.skin
        };
        let slow = pose(30);
        let fast = pose(120);
        for (a, b) in slow.iter().flatten().zip(fast.iter().flatten()) {
            assert!((a - b).abs() < 0.04);
        }
    }

    #[test]
    fn extreme_motion_stays_inside_the_tracing_bound_and_pause_preserves_it() {
        let mut liquid = Liquid::default();
        for tick in 0..360 {
            let gain = if tick % 6 < 3 { 1.6 } else { 0. };
            let frame = Frame {
                audio: [gain; 4],
                beat: [gain; 4],
                mood: [gain; 4],
                tuning: [1., 3., 0., 8.],
                ..Default::default()
            };
            let dt = if tick % 60 == 0 { 5. } else { 0.03 };
            let pose = liquid.step(dt, tick as f32 * 0.045, &frame, [2.5, 2.5, 0.]);
            for [x, y, z, r] in pose {
                assert!(r > 0. && length([x, y, z]) + r < 1.72);
            }
            assert_eq!(liquid.step(0., 0., &Frame::default(), NORMAL), pose);
        }
    }
}
