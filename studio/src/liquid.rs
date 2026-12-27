//! Each arm has an independently sprung root, two tendril nodes and a
//! satellite. A zero radius removes a node from the field entirely.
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
    arm: [Mass; 2],
    cue_time: f32,
    level: f32,
}

#[derive(Default)]
pub struct Liquid {
    voices: [Voice; 4],
    skin: [Ball; 16],
    ready: bool,
    clock: f32,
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
            v.cue_time = 0.;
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

    pub fn step(&mut self, dt: f32, frame: &Frame, controls: [f32; 3]) -> [Ball; 16] {
        let dt = dt.clamp(0., 0.1);
        // At zero speed the masses freeze, but layer visibility must still
        // respond immediately to solo, mute and the envelope controls.
        // The global motion clock accelerates on several unrelated bands.
        // Integrate the scaffold's slow precession separately so changing a
        // spark or filament signal cannot shift every mass in the choir.
        self.clock += dt;
        let [stretch, split, grip] = controls;
        let twist = frame.tuning[1] - 0.5;
        let steps = ((dt * 180.).ceil() as usize).max(1);
        let h = dt / steps as f32;
        let [core, neck, pearl, _, _, _, gravity, nova] = frame.layers;
        let pull = 1. - (0.12 * gravity[0] + 0.20 * gravity[1]).min(0.48);
        let eject = (0.22 * nova[0] + 0.61 * nova[1]).min(1.);
        let scale = |amount: f32| amount.min(1.6).sqrt();
        for (i, voice) in self.voices.iter_mut().enumerate() {
            let rate = [19., 25., 33., 15.][i];
            let size = [0.375, 0.31, 0.268, 0.329][i];
            let phase = self.clock * [0.72, 0.90, 1.12, 0.57][i] + i as f32 * 2.29;
            let angle = [-2.53, 0.24, -0.94, 1.99][i] + self.clock * 0.29 + 0.39 * phase.sin();
            let tilt = [0.48, -0.56, -0.35, 0.53][i] + 0.48 * (phase * 0.71).sin();
            let span = |r: f32| r * pull + eject;
            let root = 0.23 + 0.055 * (phase * 0.81).cos() + 0.09 * core[1];
            let base = polar(angle, tilt + 0.1 * (core[3] + phase).sin(), span(root));
            let curl = 0.36 * (phase * 0.93).cos() + 0.24 * twist;
            let lift = 0.26 * (phase + 0.83).sin();
            let flex = (stretch * (0.07 * neck[0] + 0.21 * neck[1])).min(0.37);
            let bend = 0.27 * (neck[3] * 1.48 + phase).sin() + 0.38 * flex;
            let arm = [
                polar(
                    angle + 0.55 * curl - 0.44 * bend,
                    tilt + 0.43 * lift,
                    span(0.408 + 0.39 * flex),
                ),
                polar(
                    angle + curl + 0.32 * bend,
                    tilt + lift + 0.45 * bend,
                    span(0.614 + flex),
                ),
            ];

            // A manual split is an additional satellite cue. The engine
            // supplies a zero allowance when muted or soloing another layer.
            let cue = ((voice.cue_time - 0.46) / 0.20).clamp(0., 1.) * frame.framing[3];
            voice.cue_time = (voice.cue_time - dt).max(0.);
            let presence = pearl[0].max(cue);
            let wave = (pearl[3] * 1.58 + phase).sin();
            // The four lobes undulate at different rates. An accent throws
            // the outward-facing lobes further, so each hit favors a new
            // direction. A manually selected arm always gets its full cue.
            let strength = pearl[1] * (0.73 + 0.36 * wave);
            voice.level = strength.max(cue).min(1.);
            // Use the second half of a burst for the return journey. The
            // satellite should still be visible when it meets the core.
            let flight = ((0.61 - pearl[2]) / 0.34).clamp(0., 1.);
            let force = (strength * flight).max(cue * 0.84);
            let throw = (split * force / (0.48 + 0.52 * grip))
                .max(cue * 0.78)
                .min(0.96);
            let rest = 0.39 + 0.36 * (presence * flight).max(cue).min(1.) + 0.04 * phase.sin();
            let end = polar(angle + curl + 0.28 * wave, tilt + lift, span(rest + throw));
            if !self.ready {
                voice.root.p = base;
                voice.arm[0].p = arm[0];
                voice.arm[1].p = arm[1];
                voice.tip.p = polar(angle + curl, tilt + lift, rest);
            }

            // Keep the nodes mechanically independent. Their smooth union
            // forms a shared neck only where the visible surfaces meet.
            for _ in 0..steps {
                voice.root.follow(base, rate * 0.69, h);
                voice.arm[0].follow(arm[0], rate * 0.77, h);
                voice.arm[1].follow(arm[1], rate * 0.64, h);
                voice.tip.follow(end, rate, h);
            }
            let root_size = size * (1. + 0.22 * core[1]) * scale(core[0]);
            let neck_size = (0.19 + 0.14 * size) * scale(neck[0]) * (1. - 0.27 * flex);
            // Keep a thinning tendril contiguous until it has withdrawn,
            // even when the separate satellite layer is switched off.
            let stem = voice.arm[0].p;
            let delta = std::array::from_fn(|d| voice.arm[1].p[d] - stem[d]);
            let reach = (1.85 * neck_size / length(delta).max(0.00001)).min(1.);
            let end = std::array::from_fn(|d| stem[d] + reach * delta[d]);
            self.skin[i * 4..i * 4 + 4].copy_from_slice(&[
                ball(voice.root.p, root_size),
                ball(stem, neck_size),
                ball(end, neck_size * 0.86),
                ball(voice.tip.p, size * 0.69 * scale(presence)),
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

    fn pose(layers: [[f32; 4]; 8]) -> [Ball; 16] {
        let mut choir = Liquid::default();
        let frame = Frame {
            layers,
            ..Frame::default()
        };
        for _ in 0..24 {
            choir.step(1. / 60., &frame, NORMAL);
        }
        choir.skin
    }

    #[test]
    fn soloed_parts_are_independent_and_muted_parts_disappear() {
        let baseline = pose([[0.; 4]; 8]);
        for layer in 0..6 {
            let mut levels = [[0.; 4]; 8];
            levels[layer] = [1.; 4];
            let active = pose(levels);
            for (i, ball) in active.into_iter().enumerate() {
                if [0, 1, 1, 2][i % 4] == layer {
                    assert!(ball[3] > 0.);
                } else {
                    assert_eq!(ball, baseline[i]);
                    assert_eq!(ball[3], 0.);
                }
            }
        }
    }

    #[test]
    fn manual_split_works_in_silence_and_respects_satellite_mute() {
        for i in 0..4 {
            let mut choir = Liquid::default();
            let mut frame = Frame {
                framing: [0., 0., 0., 1.],
                ..Default::default()
            };
            frame.layers[0][0] = 1.;
            frame.layers[1][0] = 1.;
            choir.step(1. / 60., &frame, NORMAL);
            choir.split(i + 1);
            let mut detached = false;
            for tick in 0..75 {
                let balls = choir.step(1. / 60., &frame, NORMAL);
                let body = &balls[i * 4..i * 4 + 4];
                detached |= body[3][3] > 0. && body[..3].iter().all(|&p| gap(p, body[3]) > 0.12);
                for j in 0..4 {
                    if j != i || tick == 74 {
                        assert_eq!(balls[j * 4 + 3][3], 0.);
                    }
                }
            }
            assert!(detached);
            frame.framing[3] = 0.;
            choir.split(i + 1);
            assert_eq!(choir.step(1. / 60., &frame, NORMAL)[i * 4 + 3][3], 0.);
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
                    &Frame {
                        framing: [0., 0., 0., 1.],
                        ..Default::default()
                    },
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
                layers: [[1.9, gain, 0., tick as f32 * 0.045]; 8],
                tuning: [1., 3., 0., 8.],
                ..Default::default()
            };
            let dt = if tick % 60 == 0 { 5. } else { 0.03 };
            let pose = liquid.step(dt, &frame, [2.5, 2.5, 0.]);
            for [x, y, z, r] in pose {
                assert!(r > 0. && length([x, y, z]) + r < 1.72);
            }
            assert_eq!(liquid.step(0., &frame, [2.5, 2.5, 0.]), pose);
            let muted = liquid.step(0., &Frame::default(), NORMAL);
            assert!(muted.iter().all(|p| p[3] == 0.));
        }
    }
}
