//! Modulation operates on a fresh copy of the saved values every frame.
//! Camera, particles and winding phases integrate velocity, never time * speed.
use crate::{
    analysis::{COUNT, N},
    layers,
    look::*,
    render::Frame,
    softbody::Choir,
};
mod effects;
mod rewind;

#[derive(Default)]
struct Envelope {
    last: Option<Route>,
    value: f32,
    high: bool,
    cooldown: f32,
}

impl Envelope {
    fn follow(&mut self, route: Route, x: f32, dt: f32) -> (f32, bool) {
        if self.last.is_none_or(|r| {
            r.source != route.source
                || r.target != route.target
                || r.curve != route.curve
                || r.petal != route.petal
                || r.voice != route.voice
                || r.layer != route.layer
        }) {
            *self = Self::default();
        }
        self.last = Some(route);
        self.cooldown = (self.cooldown - dt).max(0.);
        let edge = !self.high && x >= route.threshold && self.cooldown == 0.;
        if x >= route.threshold {
            self.high = true;
        }
        if x < route.threshold * 0.72 {
            self.high = false;
        }
        if edge {
            self.cooldown = if route.target.event() {
                route.release
            } else {
                0.08
            };
        }
        let target = match route.curve {
            Curve::Linear => x,
            Curve::Soft => x.sqrt(),
            Curve::Sharp => x * x,
            Curve::Gate => u8::from(self.high) as f32,
            Curve::Pulse => u8::from(edge) as f32,
        };
        let release = route.release.max(0.001);
        self.value = target.max(self.value * (-dt / release).exp());
        (self.value * route.depth, edge)
    }
}

#[derive(Default)]
pub struct Engine {
    pub signals: [f32; COUNT],
    pub live: Knobs,
    routes: [Envelope; SLOTS],
    shot: f32,
    sequence: u32,
    spray: f32,
    camera: f32,
    motion: f32,
    background: f32,
    pub effects: effects::Effects,
    rewind: rewind::Rewind,
    travel: [f32; 4],
    choir: Choir,
    pub liquid: crate::liquid::Liquid,
    orbit: f32,
    layer_time: f32,
    layer_scene: Option<Target>,
    mixer: layers::Mixer,
    pub solo: Option<usize>,
    pub preview: Option<usize>,
    pub layer_amounts: [f32; layers::COUNT],
    pub presence: [f32; layers::COUNT],
    crowns: crate::folds::Crowns,
    pub flight: crate::flight::Flight,
}

impl Engine {
    pub fn reset_layer(&mut self, id: usize) {
        self.mixer.reset_layer(id);
        if self.preview == Some(id) {
            self.preview = None;
        }
    }

    pub fn reset_layers(&mut self) {
        self.solo = None;
        self.preview = None;
        self.mixer.clear_audio();
    }

    pub fn clear_audio(&mut self) {
        self.rewind.clear();
        self.effects.clear();
        self.mixer.clear_audio();
        self.preview = None;
        self.liquid.clear_audio();
        self.crowns.clear_audio();
        self.routes = Default::default();
        self.signals.fill(0.);
    }

    fn apply_routes(&mut self, look: &mut Look, dt: f32) -> [f32; 24] {
        let mut offsets = [0.; 24];
        let mut layer_delta = [[0.; layers::COUNT]; SCENES.len()];
        let mut k = look.knobs;
        [k.sky_base, k.sky_detail, k.sky_dust] = look.skies[look.background].map(|l| l.amount);
        for (env, slot) in self.routes.iter_mut().zip(look.routes) {
            let Some(route) = slot.filter(|r| r.enabled) else {
                *env = Envelope::default();
                continue;
            };
            let (delta, edge) = env.follow(route, self.signals[route.source], dt);
            if let Some(id) = route.petal_id() {
                offsets[id] += delta;
            } else if let Some(scene) = route.target.layer_scene() {
                layer_delta[scene][route.layer] += delta;
            } else if !route.target.event() {
                *route.target.knob(&mut k) += delta;
            } else if edge {
                // A shuffle never re-selects the current scene. Keep the same
                // sequence on native and Wasm so a performance is repeatable.
                self.sequence = self.sequence.wrapping_mul(1664525).wrapping_add(1013904223);
                let shuffle = |index: usize, count: usize| {
                    (index + 1 + ((self.sequence >> 8) as usize % (count - 1))) % count
                };
                match route.target {
                    Target::NextScene => look.scene = (look.scene + 1) % SCENES.len(),
                    Target::PreviousScene => {
                        look.scene = (look.scene + SCENES.len() - 1) % SCENES.len()
                    }
                    Target::RandomScene => look.scene = shuffle(look.scene, SCENES.len()),
                    Target::RandomPalette => look.palette = shuffle(look.palette, PALETTES.len()),
                    Target::RandomStyle => {
                        look.style = 1 + shuffle(look.style.saturating_sub(1), STYLES.len() - 1)
                    }
                    Target::NextPalette => look.palette = (look.palette + 1) % PALETTES.len(),
                    Target::NextStyle => look.style = 1 + look.style % (STYLES.len() - 1),
                    Target::NextShot => self.shot += 4.25,
                    Target::FlyThrough if look.mandala_3d() => self.flight.launch(),
                    Target::SplitChoir if look.lava_3d() => self.liquid.split(route.voice),
                    Target::FlyThrough | Target::SplitChoir => {}
                    _ => unreachable!(),
                }
            }
        }
        let folds = [k.inner_fold, k.middle_fold, k.outer_fold];
        for &target in Target::KNOBS {
            let v = target.knob(&mut k);
            *v = v.clamp(target.floor(), target.range().2);
        }
        // Scene changes are actions too. Choose the final scene's bank
        // after every route has run, independent of the order of the slots.
        let delta = layer_delta[look.scene];
        self.layer_amounts =
            std::array::from_fn(|i| (look.layers()[i].amount + delta[i]).clamp(0., 2.));
        self.live = k;
        std::array::from_fn(|id| folds[id / 8] + offsets[id])
    }

    fn camera_pose(&self, mode: usize, k: Knobs, beat: [f32; 4], kick: f32) -> ([f32; 4], f32) {
        let t = self.camera + self.shot;
        let (yaw, pitch, bank, dolly) = match mode {
            1 => (
                0.16 * (t * 0.28).sin(),
                0.1 * (t * 0.32).cos(),
                0.08 * (t * 0.24).sin(),
                0.035 * (t * 0.3).cos(),
            ),
            2 => (
                0.52 * (t * 0.58).sin(),
                0.4 * (t * 0.58).cos(),
                0.23 * t,
                0.07 * (t * 0.58).sin(),
            ),
            3 => (
                0.22 * (t * 0.51).cos(),
                0.29 * (t * 0.42).sin(),
                0.22 * (t * 0.31).cos(),
                0.25 * (t * 0.85).sin(),
            ),
            4 => {
                // Eased crane, long roll and reverse dolly on different periods.
                let pan = 0.44 * (t * 0.48).sin() + 0.14 * (t * 0.89).sin();
                let lift = 0.33 * (t * 0.57).sin() - 0.12 * (t * 0.3).cos();
                let roll = 0.45 * (t * 0.32).sin() + 0.22 * (t * 0.18).sin();
                (
                    pan,
                    lift,
                    roll,
                    0.12 * (t * 0.62).sin() - 0.045 * (t * 0.31).sin(),
                )
            }
            5 => (
                0.39 * (t * 0.45 + self.travel[2] * 0.36).sin(),
                0.35 * (t * 0.54 + self.travel[3] * 0.41).sin(),
                0.2 * (t * 0.6).sin() + self.travel[1] * 0.075,
                0.09 * (t * 0.79).sin() + 0.04 * beat[3],
            ),
            _ => return ([0.; 4], 1.),
        };
        let r = k.travel;
        let impulse = 0.082 * k.recoil * kick;
        (
            [
                yaw * r,
                pitch * r,
                (bank + 0.037 * k.recoil * beat[0]) * r,
                t * r,
            ],
            (1. + r * (dolly + impulse)).clamp(0.48, 2.),
        )
    }

    pub fn frame(
        &mut self,
        look: &mut Look,
        dt: f32,
        signals: [f32; COUNT],
        samples: &[f32; N],
        bars: &[f32; 36],
    ) -> Frame {
        self.signals = signals;
        let folds = self.apply_routes(look, dt);
        let k = self.live;
        // Leave headroom at 200% and keep quiet parts distinct from transients.
        let drive = |x: f32, gain: f32| {
            let z = x * gain * k.reaction;
            z / (1. + (z / 1.6).powi(2)).sqrt()
        };
        let body = |i: usize| drive(signals[i], k.intensity * 1.12);
        let hit = |i: usize| drive(signals[i], k.punch * 1.32);
        let audio = [body(0), body(1), body(2), hit(3)];
        let beat = [hit(4), hit(5), hit(6), body(7)];
        let mood = [body(8), hit(9), body(10), body(11)];
        let elapsed = dt * k.speed;
        self.motion += elapsed * (1. + 0.43 * audio[1] + 0.72 * beat[2] + 0.55 * mood[1]);
        self.background += dt * k.background_speed * (1. + 0.58 * beat[3] + 0.17 * audio[0]);
        self.camera += dt * k.camera_speed;
        self.spray += dt * k.burst;
        for (phase, rate) in
            self.travel
                .iter_mut()
                .zip([audio[3] * 7., beat[0] * 6., audio[0], audio[1]])
        {
            *phase += elapsed * rate;
        }
        let (eye, dolly) = self.camera_pose(look.camera, k, beat, audio[3]);
        let mut frame = Frame {
            screen: [0., 0., self.motion, self.background],
            audio,
            beat,
            mood,
            eye,
            travel: self.travel,
            tuning: [k.zoom * dolly, k.twist, k.glow, look.scene as f32],
            detail: [k.particles, k.wave_height, k.intensity, k.punch],
            lens: [
                k.brightness,
                k.background_light,
                look.background as f32,
                look.style as f32,
            ],
            fx: [k.amount, k.hue, self.camera, body(12)],
            accents: [k.defocus, k.flash, k.burst, self.spray],
            colors: PALETTES[look.palette].1.map(|num| {
                [
                    (num >> 16) as f32 / 255.,
                    ((num >> 8) & 255) as f32 / 255.,
                    (num & 255) as f32 / 255.,
                    1.,
                ]
            }),
            ..Frame::default()
        };
        for (slot, chunk) in frame
            .wave
            .iter_mut()
            .flatten()
            .zip(samples.as_chunks::<{ N / 128 }>().0)
        {
            let mean = chunk.iter().sum::<f32>() / chunk.len() as f32;
            *slot = if mean.is_finite() {
                drive(mean.clamp(-1., 1.), k.intensity)
            } else {
                0.
            };
        }
        for (slot, &value) in frame.bars.iter_mut().flatten().zip(bars) {
            *slot = drive(value, k.intensity);
        }
        if self.layer_scene != look.layer_target() {
            self.solo = None;
            self.preview = None;
            self.mixer = Default::default();
            self.layer_scene = look.layer_target();
        }
        if self.layer_scene.is_some() {
            // Keep unrelated hits out of geometry and its clocks. Camera,
            // backdrop and screen effects retain their separate modulation.
            self.layer_time += elapsed;
            frame.screen[2] = self.layer_time;
            let mut settings = *look.layers();
            for (layer, amount) in settings.iter_mut().zip(self.layer_amounts) {
                layer.amount = amount;
            }
            frame.layers =
                self.mixer
                    .step(dt, &settings, &signals, k, self.solo, self.preview.take());
            self.presence = std::array::from_fn(|i| {
                let channel = usize::from(settings[i].mode == layers::Mode::Continuous);
                frame.layers[i][channel]
            });
        }
        if look.lava_3d() {
            // Manual splits can launch a dormant satellite, but cannot
            // override a mute, a zero amount or a different solo layer.
            if look.mixes.lava_layers[2].enabled && self.solo.is_none_or(|i| i == 2) {
                frame.framing[3] = self.layer_amounts[2];
            }
            // Accumulate angular travel so range modulation cannot multiply
            // a long-running clock and fling the camera around the choir.
            self.orbit += dt * k.camera_speed * k.travel;
            frame.eye[3] = self.orbit + self.shot * k.travel;
            frame.bodies =
                self.liquid
                    .step(elapsed, &frame, [k.stretch, k.split_force, k.cohesion]);
            frame.liquid = self.liquid.levels();
            self.flight.orbit_choir(dt, look, k, &mut frame);
        } else {
            self.liquid = Default::default();
            if look.scene == LAVA {
                frame.bodies = self.choir.step(elapsed, self.motion, audio, beat);
            }
            if look.mandala_3d() {
                frame.petals = self.crowns.step(
                    dt,
                    &frame,
                    folds,
                    [
                        look.mixes.flower_layers[0].source,
                        look.mixes.flower_layers[1].source,
                    ],
                );
                let mut camera = *look;
                camera.manual_flight |= self.solo.is_some();
                self.flight.update(dt, &camera, k, &mut frame);
            } else {
                self.flight = Default::default();
            }
        }
        self.effects.step(look, k, &signals, dt, &mut frame);
        self.rewind.sample(frame, dt, k.time_warp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scene_cuts_select_only_the_destination_mix_in_either_route_order() {
        let mut look = Look {
            scene: 0,
            ..Default::default()
        };
        for (i, preset) in crate::catalog::PRESETS.iter().enumerate() {
            look.mixes.get_mut(i)[0].amount = 0.;
            look.routes[i] = Some(Route::new(1, preset.target, (i as f32 + 1.) * 0.1));
        }
        look.routes[SLOTS - 1] = Some(Route::new(21, Target::NextScene, 1.));
        for _ in 0..2 {
            let mut engine = Engine::default();
            let mut signals = [0.; COUNT];
            signals[1] = 1.;
            for i in 0..SCENES.len() {
                signals[21] = 0.;
                engine.frame(&mut look, 0.25, signals, &[0.; N], &[0.; 36]);
                engine.solo = Some(3);
                engine.preview = Some(3);
                signals[21] = 1.;
                let frame = engine.frame(&mut look, 0.01, signals, &[0.; N], &[0.; 36]);
                let next = (i + 1) % SCENES.len();
                assert_eq!(look.scene, next);
                assert_eq!(engine.solo, None);
                assert_eq!(frame.layers[0][0], (next as f32 + 1.) * 0.1);
                assert_eq!(frame.layers[3][0], 0.);
            }
            look.routes.reverse();
        }
    }

    #[test]
    fn layer_amount_can_grow_from_zero_without_changing_a_different_scene() {
        let mut e = Engine::default();
        let mut look = Look::default();
        look.mixes.flower_layers[2].amount = 0.;
        look.mixes.flower_layers[2].mode = layers::Mode::Continuous;
        look.routes[2] = Some(Route {
            layer: 2,
            ..Route::new(11, Target::MandalaLayer, 0.8)
        });
        look.routes[3] = Some(Route {
            layer: 2,
            ..Route::new(11, Target::ChoirLayer, -0.6)
        });
        let mut signals = [0.; COUNT];
        let quiet = e.frame(&mut look, 0.016, signals, &[0.; N], &[0.; 36]);
        assert_eq!(quiet.layers[2][0], 0.);
        signals[11] = 0.5;
        for _ in 0..30 {
            let frame = e.frame(&mut look, 0.016, signals, &[0.; N], &[0.; 36]);
            assert_eq!(frame.layers[2][0], 0.4);
            assert_eq!(frame.layers[0][1], 0.);
        }
        assert_eq!(look.mixes.flower_layers[2].amount, 0.);
        e.solo = Some(2);
        look.scene = LAVA;
        let frame = e.frame(&mut look, 0.016, signals, &[0.; N], &[0.; 36]);
        assert_eq!(e.solo, None);
        assert_eq!(e.layer_amounts[2], 0.7);
        assert_eq!(
            frame.layers[2][0], 0.,
            "a routed amount still respects the kick gate"
        );
        assert_eq!(frame.layers[0][0], 1.);
    }

    #[test]
    fn unrelated_percussion_does_not_move_the_base_object() {
        for scene in 0..SCENES.len() {
            let mut quiet = Engine::default();
            let mut played = Engine::default();
            let mut look = Look {
                scene,
                camera: 0,
                ..Default::default()
            };
            let mut signals = [0.; COUNT];
            signals[5] = 1.;
            for _ in 0..15 {
                let a = quiet.frame(&mut look, 0.02, [0.; COUNT], &[0.; N], &[0.; 36]);
                let b = played.frame(&mut look, 0.02, signals, &[0.; N], &[1.; 36]);
                let hat = look.layers().iter().position(|l| l.source == 5).unwrap();
                assert!(b.layers[hat][0] > 0.);
                for i in 0..layers::COUNT {
                    if i != hat {
                        assert_eq!(a.layers[i], b.layers[i]);
                    }
                }
                assert_eq!(a.petals, b.petals);
                assert_eq!(a.bodies, b.bodies);
            }
        }
    }

    #[test]
    fn individual_route_moves_only_its_petal_and_combines_with_crown() {
        let mut e = Engine::default();
        let mut look = Look::default();
        look.routes[2] = Some(Route {
            petal: 6,
            ..Route::new(10, Target::MiddleFold, 0.5)
        });
        look.routes[3] = Some(Route::new(4, Target::MiddleFold, -0.2));
        e.signals[10] = 0.8;
        e.signals[4] = 0.5;
        let levels = e.apply_routes(&mut look, 0.016);
        for (i, &f) in levels.iter().enumerate() {
            let expected = match i {
                13 => 0.8,
                8..=15 => 0.4,
                _ => 0.5,
            };
            assert!((f - expected).abs() < 0.001);
        }
        assert_eq!(look.knobs.middle_fold, 0.5);
    }
    #[test]
    fn routed_split_is_local_and_classic_uses_its_own_camera() {
        let mut engine = Engine::default();
        let mut look = Look {
            scene: LAVA,
            ..Default::default()
        };
        look.routes[2] = Some(Route {
            voice: 3,
            ..Route::new(9, Target::SplitChoir, 1.)
        });
        look.routes[3] = Some(Route::new(9, Target::Cohesion, -0.35));
        let mut signals = [0.; COUNT];
        signals[9] = 1.;
        let mut view = engine.frame(&mut look, 0.02, signals, &[0.; N], &[0.; 36]);
        assert_eq!(view.liquid, [0., 0., 1., 0.]);
        assert_eq!(engine.live.cohesion, 0.65);
        assert_eq!(look.knobs.cohesion, 1.);
        // A held gate fires once, leaving time for the bodies to regroup.
        for _ in 0..100 {
            view = engine.frame(&mut look, 0.02, signals, &[0.; N], &[0.; 36]);
        }
        assert_eq!(view.liquid, [0.; 4]);
        assert!(view.observer[3] > 0.);
        look.classic_lava = true;
        let flat = engine.frame(&mut look, 0.02, signals, &[0.; N], &[0.; 36]);
        assert_eq!(flat.observer[3], 0.);
        assert!(flat.bodies.iter().all(|b| b[3] > 0.));
        assert!(!look.spatial());
    }

    #[test]
    fn choir_camera_keeps_bursts_in_frame_from_every_angle() {
        let mut engine = Engine::default();
        let mut look = Look {
            scene: LAVA,
            ..Default::default()
        };
        for tick in 0..900 {
            look.camera = tick / 150;
            if tick % 80 == 0 {
                engine.liquid.split(0);
                engine.flight.orbit(1.1, -0.5);
            }
            let hit = if tick % 19 < 4 { 1. } else { 0. };
            let view = engine.frame(&mut look, 1. / 60., [hit; COUNT], &[0.; N], &[0.; 36]);
            for [x, y, z, r] in view.bodies {
                let [a, b, c, f] = view.observer;
                let dot =
                    |axis: [f32; 4]| (x - a) * axis[0] + (y - b) * axis[1] + (z - c) * axis[2];
                for axis in [view.right, view.up] {
                    let extent = f * dot(axis).abs() + r * f.hypot(1.);
                    assert!(extent < dot(view.forward), "clipped body on tick {tick}");
                }
            }
        }
    }

    #[test]
    fn drop_can_cue_a_manual_pass_and_classic_mode_exits_it() {
        let mut e = Engine::default();
        let mut look = Look {
            manual_flight: true,
            ..Look::default()
        };
        look.routes[2] = Some(Route::new(9, Target::FlyThrough, 1.));
        let mut signals = [0.; COUNT];
        signals[9] = 1.;
        let view = e.frame(&mut look, 0.016, signals, &[0.; N], &[0.; 36]);
        assert!(view.bloom[1] > 0. && e.flight.active());
        look.classic_mandala = true;
        let view = e.frame(&mut look, 0.016, signals, &[0.; N], &[0.; 36]);
        assert_eq!(view.observer[3], 0.);
        assert!(!e.flight.active());
    }
    #[test]
    fn routes_grow_from_zero_and_never_accumulate() {
        let mut e = Engine::default();
        let mut look = Look::default();
        e.signals[6] = 1.;
        for _ in 0..120 {
            e.apply_routes(&mut look, 0.016);
        }
        assert_eq!(look.knobs.amount, 0.);
        let peak = look.routes[0].unwrap().depth;
        assert!(peak > 0.5);
        assert_eq!(e.live.amount, peak);
        look.routes[2] = Some(Route::new(6, Target::Amount, -0.25));
        e.apply_routes(&mut look, 0.016);
        assert!((e.live.amount - (peak - 0.25)).abs() < 0.001);
        e.clear_audio();
        e.apply_routes(&mut look, 0.016);
        assert_eq!(e.live.amount, 0.);
    }
    #[test]
    fn timed_pulse_fades_while_gate_holds() {
        for (curve, expected) in [(Curve::Pulse, (-1_f32).exp()), (Curve::Gate, 1.)] {
            let mut env = Envelope::default();
            let route = Route {
                curve,
                release: 0.5,
                ..Route::new(0, Target::Particles, 1.)
            };
            assert_eq!(env.follow(route, 0.8, 0.01), (1., true));
            for _ in 0..49 {
                assert!(!env.follow(route, 0.8, 0.01).1);
            }
            assert!((env.follow(route, 0.8, 0.01).0 - expected).abs() < 0.0001);
            env.follow(route, 0.1, 0.01);
            assert!(env.follow(route, 0.8, 0.01).1);
        }
    }
    #[test]
    fn shuffle_commands_choose_a_new_valid_option() {
        let mut look = Look::default();
        let mut e = Engine::default();
        for (i, target) in [
            Target::RandomScene,
            Target::RandomPalette,
            Target::RandomStyle,
        ]
        .into_iter()
        .enumerate()
        {
            look.routes[i] = Some(Route::new(9, target, 1.));
        }
        for _ in 0..100 {
            let prev = look;
            e.signals[9] = 1.;
            e.apply_routes(&mut look, 0.05);
            assert!(look.scene < SCENES.len() && look.scene != prev.scene);
            assert!(look.palette < PALETTES.len() && look.palette != prev.palette);
            assert!(look.style > 0 && look.style < STYLES.len() && look.style != prev.style);
            e.clear_audio();
        }
    }
    #[test]
    fn sustained_input_does_not_repeat_events() {
        let mut e = Engine::default();
        let mut look = Look::default();
        look.routes[0] = Some(Route::new(3, Target::NextPalette, 1.));
        for x in [0., 1., 1., 0.42, 0.6, 0.92, 0.1, 0.7] {
            e.signals[3] = x;
            e.apply_routes(&mut look, 0.1);
        }
        assert_eq!(look.palette, 2);
    }
    #[test]
    fn response_has_headroom_and_camera_integrates_speed() {
        let mut e = Engine::default();
        let mut l = Look::default();
        let mut run = |level, gain, speed| {
            l.knobs.reaction = gain;
            l.knobs.camera_speed = speed;
            e.frame(&mut l, 0.02, [level; COUNT], &[0.; N], &[0.; 36])
        };
        let quiet = run(0.55, 2., 1.);
        let full = run(1., 2., 1.);
        assert!(full.audio[0] > quiet.audio[0] + 0.2);
        assert!(run(1., 1., 1.).audio[3] < full.audio[3]);
        let low = run(0., 0., 0.5);
        let high = run(0., 0., 2.);
        assert!(high.eye[3] - low.eye[3] < 0.075);
        assert_eq!(low.audio, [0.; 4]);
    }
}
