//! Lava Choir orbits a single volume. A Mandala traversal moves from the
//! front of one flower to the next, rebasing at the end for precision.
use crate::{
    look::{Knobs, Look},
    render::Frame,
};
use std::f32::consts::TAU;

const REPEAT: f32 = 4.4;
const RADIUS: f32 = 2.55;
const DURATION: f32 = 6.5;

#[derive(Default)]
pub struct Flight {
    rest: f32,
    phase: Option<f32>,
    manual: bool,
    drag: [f32; 2],
    hold: f32,
    clearance: f32,
}

fn ease(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Flight {
    pub fn active(&self) -> bool {
        self.phase.is_some()
    }

    pub fn launch(&mut self) {
        if !self.active() {
            self.manual = true;
            self.phase = Some(0.);
        }
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.drag[0] = (self.drag[0] - dx).clamp(-1.32, 1.32);
        self.drag[1] = (self.drag[1] + dy).clamp(-1.15, 1.15);
        self.hold = 1.65;
        self.rest = 0.;
    }

    fn ease_drag(&mut self, dt: f32) {
        self.hold = (self.hold - dt).max(0.);
        if self.hold == 0. {
            for d in &mut self.drag {
                *d *= (-dt * 1.62).exp();
            }
        }
    }

    pub fn orbit_choir(&mut self, dt: f32, look: &Look, k: Knobs, frame: &mut Frame) {
        self.rest = 0.;
        self.phase = None;
        self.ease_drag(dt);
        let [pan, lift, bank, t] = frame.eye;
        let sweep = match look.camera {
            2 => 0.54 * t,
            4 => 0.24 * t + 0.28 * pan,
            5 => 0.13 * t,
            _ => 0.,
        };
        let yaw = sweep + 1.55 * pan + self.drag[0];
        let pitch = (1.42 * lift + self.drag[1]).clamp(-1.45, 1.45);
        let out = Self::orient(frame, yaw, pitch, 0.73 * bank);
        let dolly = frame.tuning[0] / k.zoom;
        // Protect the short side of the frame at default zoom. Project
        // each sphere onto the two tangent planes of the camera frustum.
        // Reserve a little more room as the voices launch, then ease back
        // slowly so quick hits don't cause a series of camera jumps.
        let focal = 2.42 * Knobs::default().zoom;
        let slope = focal / 0.93;
        let mut bound: f32 = 0.;
        for [x, y, z, r] in frame.bodies {
            if r <= 0. {
                continue;
            }
            let dot = |axis: [f32; 4]| x * axis[0] + y * axis[1] + z * axis[2];
            let span = dot(frame.right).abs().max(dot(frame.up).abs());
            bound = bound.max(span * slope + (r + 0.015) * slope.hypot(1.) - dot(frame.forward));
        }
        self.clearance = bound.max(self.clearance - dt * 0.67);
        let still = 1.74 * slope.hypot(1.);
        let moving = (3.48 / dolly).clamp(2.44, 5.3).max(self.clearance);
        let travel = if look.camera == 0 {
            0.
        } else {
            ease(0., 0.35, k.travel)
        };
        let distance = still + (moving - still) * travel;
        frame.observer = [
            out[0] * distance,
            out[1] * distance,
            out[2] * distance,
            2.42 * k.zoom,
        ];
    }

    fn orient(frame: &mut Frame, yaw: f32, pitch: f32, roll: f32) -> [f32; 3] {
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let (sr, cr) = roll.sin_cos();
        let out = [sy * cp, sp, cy * cp];
        let right = [cy, 0., -sy];
        let up = [-sy * sp, cp, -cy * sp];
        for i in 0..3 {
            frame.forward[i] = -out[i];
            frame.right[i] = right[i] * cr + up[i] * sr;
            frame.up[i] = up[i] * cr - right[i] * sr;
        }
        out
    }

    fn advance(&mut self, dt: f32, look: &Look, k: Knobs) -> f32 {
        self.ease_drag(dt);
        if self.phase.is_none() {
            if look.manual_flight
                || !matches!(look.camera, 3 | 4)
                || self.hold > 0.
                || k.travel <= 0.
            {
                self.rest = 0.;
                return 0.;
            }
            self.rest += dt * k.camera_speed;
            let wait = if look.camera == 3 { 1.5 } else { 9.5 };
            if self.rest < wait {
                return 0.;
            }
            self.phase = Some(0.);
            self.manual = false;
        }
        self.rest = 0.;
        // Prevent a route pulling camera speed to zero from trapping the
        // viewer inside a crown. Repeated beats never restart a moving shot.
        let speed = k
            .camera_speed
            .clamp(if self.manual { 1.0 } else { 0.46 }, 2.45);
        let phase = self.phase.unwrap() + dt * speed / DURATION;
        if phase >= 1. {
            self.phase = None;
            return 0.;
        }
        self.phase = Some(phase);
        phase
    }

    pub fn update(&mut self, dt: f32, look: &Look, k: Knobs, frame: &mut Frame) {
        self.clearance = 0.;
        let p = self.advance(dt, look, k);
        // Ease at the endpoints, hold nearly constant speed through the
        // three hoops. Keep the lens inside the clear central aperture.
        let travel = p - (TAU * p).sin() * 0.095 - (TAU * 2. * p).sin() * 0.029;
        let dive = ease(0., 0.396, travel) * (1. - ease(0.74, 1., travel));
        let inside = ease(0.18, 0.5, travel) * (1. - ease(0.54, 0.90, travel));
        let [a, b, c, _] = frame.eye;
        let yaw = (1.36 * a + self.drag[0]).clamp(-1.32, 1.32) * (1. - dive);
        let pitch = (1.28 * b + self.drag[1]).clamp(-1.14, 1.14) * (1. - dive);
        let roll = c + 0.62 * dive * (p * TAU - 0.8).sin();
        let out = Self::orient(frame, yaw, pitch, roll);
        let wiggle = TAU * p;
        // Short-side focal length, in half-frame units. Widen on entry
        // to keep the next flower and nearby hinge detail in the same shot.
        let focal = (2.22 - 1.35 * inside - 0.18 * dive) * frame.tuning[0];
        frame.observer = [
            RADIUS * out[0] + 0.048 * dive * wiggle.sin(),
            RADIUS * out[1] + 0.039 * dive * (wiggle * 2.).cos(),
            RADIUS * out[2] - REPEAT * travel,
            focal,
        ];
        frame.bloom = [0.17 + 0.21 * k.spacing, travel, REPEAT, inside];
        // From the side, the projected outer hoop is an ellipse whose
        // center drifts toward its near edge. Find the midpoint between
        // its two tangent rays on each axis and compensate most of that
        // drift. Release the framing as the camera passes through the iris.
        let back = frame.bloom[0] + 0.028;
        let depth = RADIUS + back * out[2];
        let r2 = 1.18_f32.powi(2);
        let offset = (back * depth + r2 * out[2]) / (depth * depth - r2 * (1. - out[2] * out[2]));
        let shift = |axis: f32| (axis * offset * 0.79).clamp(-0.142, 0.142) * focal * (1. - dive);
        frame.framing[0] = shift(frame.right[2]);
        frame.framing[1] = shift(frame.up[2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wide_orbit_keeps_outer_ring_in_frame() {
        let mut flight = Flight::default();
        let look = Look::default();
        for n in 0..90 {
            let angle = n as f32 * TAU / 90.;
            let mut f = Frame {
                eye: [
                    0.5 * angle.sin(),
                    0.39 * angle.cos(),
                    0.45 * angle.cos(),
                    0.,
                ],
                tuning: [0.98, 0., 0., 3.],
                ..Frame::default()
            };
            flight.update(0., &look, look.knobs, &mut f);
            for index in 0..64 {
                let a = index as f32 * TAU / 64.;
                let delta = [
                    1.18 * a.cos() - f.observer[0],
                    1.18 * a.sin() - f.observer[1],
                    -f.bloom[0] - f.observer[2],
                ];
                let dot =
                    |axis: [f32; 4]| delta[0] * axis[0] + delta[1] * axis[1] + delta[2] * axis[2];
                for (i, axis) in [f.right, f.up].into_iter().enumerate() {
                    let projected = f.observer[3] * dot(axis) / dot(f.forward) + f.framing[i];
                    assert!(
                        projected.abs() < 1.,
                        "Cropped rim at {angle} / {a}: {projected}"
                    );
                }
            }
        }
    }
    #[test]
    fn passes_all_three_hinges_in_order_with_clearance() {
        let mut look = Look::default();
        let mut flight = Flight::default();
        let mut frame = Frame {
            eye: [0.61, -0.29, 0.09, 1.],
            tuning: [0.86, 0., 0., 3.],
            ..Frame::default()
        };
        flight.orbit(-0.75, 0.34);
        flight.launch();
        let mut crossed = 0;
        look.knobs.spacing = 2.;
        for _ in 0..410 {
            flight.update(1. / 60., &look, look.knobs, &mut frame);
            let [x, y, z, f] = frame.observer;
            assert!(f > 0. && f.is_finite());
            if crossed < 3 && z < frame.bloom[0] * (1. - crossed as f32) && frame.bloom[1] > 0.30 {
                assert!(x.hypot(y) < 0.08);
                crossed += 1;
            }
            for axis in [frame.right, frame.up, frame.forward] {
                assert!((axis.iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 0.0001);
            }
        }
        assert_eq!(crossed, 3);
        assert!(!flight.active());
        assert!(frame.observer[2] > 1.);
    }
    #[test]
    fn manual_mode_waits_for_a_cue_and_repeated_cues_do_not_restart() {
        let look = Look {
            manual_flight: true,
            ..Look::default()
        };
        let mut flight = Flight::default();
        for _ in 0..400 {
            assert_eq!(flight.advance(0.1, &look, look.knobs), 0.);
        }
        flight.launch();
        let before = flight.advance(0.1, &look, look.knobs);
        flight.launch();
        assert!(flight.advance(0.1, &look, look.knobs) > before);
    }
}
