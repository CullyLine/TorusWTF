//! Four voices, each a spring tetrahedron. The renderer blends the four
//! particle radii of each voice into a single glossy skin.
const RADII: [f32; 4] = [0.32, 0.191, 0.162, 0.137];
const AXES: [[f32; 3]; 4] = [
    [0.57735, 0.57735, 0.57735],
    [-0.57735, -0.57735, 0.57735],
    [0.57735, -0.57735, -0.57735],
    [-0.57735, 0.57735, -0.57735],
];

#[derive(Clone, Copy, Default)]
struct Node {
    p: [f32; 3],
    v: [f32; 3],
}

pub struct Choir {
    nodes: [Node; 16],
}

fn anchor(group: usize, time: f32) -> [f32; 3] {
    if group == 0 {
        return [
            0.048 * (time * 0.62).cos(),
            0.056 * (time * 0.51).sin(),
            0.0,
        ];
    }
    let phase = 2.094395 * group as f32 + time * 0.245;
    let orbit = 0.605 + 0.072 * (phase * 2.0 + time * 0.39).sin();
    [
        orbit * phase.cos(),
        orbit * phase.sin(),
        0.225 * (phase + time * 0.36).sin(),
    ]
}

impl Default for Choir {
    fn default() -> Self {
        let nodes = std::array::from_fn(|i| {
            let center = anchor(i / 4, 0.0);
            Node {
                p: std::array::from_fn(|d| center[d] + AXES[i % 4][d] * RADII[i / 4] * 0.55),
                v: [0.0; 3],
            }
        });
        Self { nodes }
    }
}

impl Choir {
    pub fn step(&mut self, dt: f32, time: f32, audio: [f32; 4], beat: [f32; 4]) -> [[f32; 4]; 16] {
        let limit = |v: f32| {
            if v.is_finite() {
                v.clamp(0.0, 1.5)
            } else {
                0.0
            }
        };
        let [bass, mid, high, kick] = audio.map(limit);
        let [snare, hat, impact, swell] = beat.map(limit);
        let notes = [bass, mid, high, swell];
        let hits = [kick, snare, hat, impact];
        let dt = limit(dt).min(0.1);
        let time = if time.is_finite() { time } else { 0.0 };
        // Semi-implicit integration with bounded substeps, including after
        // restoring a minimized window. Pause leaves momentum untouched.
        let steps = ((dt * 120.0).ceil() as usize).max(1);
        let h = dt / steps as f32;
        for substep in 0..steps {
            let t = time - h * (steps - substep - 1) as f32;
            let mut forces = [[0.0; 3]; 16];
            for group in 0..4 {
                let center = anchor(group, t);
                let phase = t * (0.72 + 0.22 * group as f32) + 2.1 * group as f32;
                let (s, c) = phase.sin_cos();
                let (u, v) = (phase * 0.69).sin_cos();
                let r = RADII[group] * (0.55 + 0.10 * notes[group]);
                for (j, &[x, y, z]) in AXES.iter().enumerate() {
                    let i = group * 4 + j;
                    let hit = hits[group];
                    let a = x * c + z * s;
                    let b = z * c - x * s;
                    let orientation = [
                        a * (1.0 + 0.64 * hit),
                        (y * v - b * u) * (1.0 - 0.58 * hit),
                        (y * u + b * v) * (1.0 + 0.28 * hit),
                    ];
                    for d in 0..3 {
                        let goal = center[d] + r * orientation[d];
                        forces[i][d] = 62.0 * (goal - self.nodes[i].p[d])
                            - 6.6 * self.nodes[i].v[d]
                            + orientation[d]
                                * r
                                * (28.0 * hit + 10.0 * (phase * 2.3 + j as f32).sin());
                    }
                }
            }
            for i in 0..16 {
                for j in i + 1..16 {
                    let delta: [f32; 3] =
                        std::array::from_fn(|d| self.nodes[j].p[d] - self.nodes[i].p[d]);
                    let len = delta.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-5);
                    // Six internal springs support each volume. Separate
                    // voices repel on contact but remain free to slide.
                    let a = i / 4;
                    let b = j / 4;
                    let f = if a == b {
                        41.0 * (len - RADII[a] * (0.90 + 0.10 * notes[a]))
                    } else {
                        47.0 * (len - 0.86 * (RADII[a] + RADII[b])).min(0.0)
                    };
                    for d in 0..3 {
                        let force = delta[d] * f / len;
                        forces[i][d] += force;
                        forces[j][d] -= force;
                    }
                }
            }
            for (node, force) in self.nodes.iter_mut().zip(forces) {
                for (d, f) in force.into_iter().enumerate() {
                    node.v[d] += h * f;
                    node.p[d] += h * node.v[d];
                }
            }
        }
        std::array::from_fn(|i| {
            let [x, y, z] = self.nodes[i].p;
            let group = i / 4;
            let radius = RADII[group] * (1.0 - 0.063 * (i % 4) as f32 + 0.054 * notes[group]);
            [x, y, z, radius]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sustained_motion_stays_finite_and_framed() {
        let mut choir = Choir::default();
        for i in 0..1200 {
            let dt = if i % 97 == 0 { 2.0 } else { 1.0 / 60.0 };
            let impulse = if i % 15 < 3 { 1.5 } else { 0.0 };
            let bodies = choir.step(dt, i as f32 / 60.0, [1.3, 0.8, 1.0, impulse], [impulse; 4]);
            for [x, y, z, r] in bodies {
                assert!(x.hypot(y) < 1.05 && z.abs() < 0.7 && r > 0.0 && r < 0.4);
            }
        }
    }

    #[test]
    fn kick_leaves_momentum_and_zero_dt_freezes_it() {
        let mut choir = Choir::default();
        let mut quiet = Choir::default();
        let silence = [0.0; 4];
        let mut at_hit = [[0.0; 4]; 16];
        for i in 1..=4 {
            let t = i as f32 / 60.0;
            at_hit = choir.step(1.0 / 60.0, t, [0.0, 0.0, 0.0, 1.0], silence);
            quiet.step(1.0 / 60.0, t, silence, silence);
        }
        assert_eq!(at_hit, choir.step(0.0, 0.1, silence, silence));
        let after = choir.step(1.0 / 60.0, 5.0 / 60.0, silence, silence);
        let baseline = quiet.step(1.0 / 60.0, 5.0 / 60.0, silence, silence);
        assert!((after[0][0] - baseline[0][0]).abs() > 0.005);
    }
}
