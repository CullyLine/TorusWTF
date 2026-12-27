//! Per-element controls and their independent performance envelopes.
//! The two scenes share the same eight slots but keep their own settings.
use crate::{analysis, look::Knobs};
use serde::{Deserialize, Serialize};

pub const COUNT: usize = 8;
pub const FLOWER_NAMES: [&str; COUNT] = [
    "Primary petals",
    "Secondary petals",
    "Sacred geometry",
    "Orbiting particles",
    "Energy rings",
    "Filaments",
    "Celestial halo",
    "Fractal blooms",
];
pub const LAVA_NAMES: [&str; COUNT] = [
    "Molten core",
    "Tendrils",
    "Satellite droplets",
    "Micro droplets",
    "Internal filaments",
    "Shockwaves",
    "Gravity field",
    "Supernova",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Continuous,
    Reveal,
    Burst,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Continuous => "Continuous",
            Self::Reveal => "Reveal",
            Self::Burst => "Burst",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub enabled: bool,
    pub source: usize,
    pub amount: f32,
    pub mode: Mode,
    pub threshold: f32,
    pub attack: f32,
    pub release: f32,
}

impl Layer {
    fn new(
        source: usize,
        mode: Mode,
        amount: f32,
        threshold: f32,
        attack: f32,
        release: f32,
    ) -> Self {
        Self {
            enabled: true,
            source,
            mode,
            amount,
            threshold,
            attack,
            release,
        }
    }

    pub fn valid(&self) -> bool {
        self.source < analysis::COUNT
            && (0.0..=2.0).contains(&self.amount)
            && (0.0..=1.0).contains(&self.threshold)
            && (0.0..=3.0).contains(&self.attack)
            && (0.01..=10.0).contains(&self.release)
    }
}

pub fn flower() -> [Layer; COUNT] {
    use Mode::*;
    [
        Layer::new(0, Continuous, 1., 0., 0.035, 0.24), // Bass
        Layer::new(1, Reveal, 1., 0.49, 0.15, 0.47),    // Mids
        Layer::new(10, Reveal, 0.9, 0.31, 0.14, 0.54),  // Voice
        Layer::new(5, Burst, 0.95, 0.48, 0.02, 0.44),   // Hi-hat
        Layer::new(3, Burst, 0.95, 0.50, 0.04, 0.90),   // Kick
        Layer::new(22, Reveal, 0.9, 0.24, 0.12, 0.38),  // Harmony
        Layer::new(7, Reveal, 0.7, 0.57, 0.55, 0.97),   // Swell
        Layer::new(9, Burst, 1., 0.50, 0.15, 2.0),      // Drop
    ]
}

pub fn lava() -> [Layer; COUNT] {
    use Mode::*;
    [
        Layer::new(0, Continuous, 1., 0., 0.03, 0.22),  // Bass
        Layer::new(1, Reveal, 1., 0.44, 0.11, 0.42),    // Mids
        Layer::new(3, Burst, 1., 0.48, 0.025, 0.675),   // Kick
        Layer::new(5, Burst, 0.82, 0.49, 0.02, 0.40),   // Hi-hat
        Layer::new(10, Reveal, 0.96, 0.30, 0.12, 0.50), // Voice
        Layer::new(4, Burst, 0.85, 0.55, 0.03, 0.85),   // Snare
        Layer::new(8, Reveal, 1., 0.22, 0.26, 0.55),    // Tension
        Layer::new(9, Burst, 1., 0.50, 0.10, 2.0),      // Drop
    ]
}

#[derive(Default)]
struct Envelope {
    binding: Option<(usize, Mode)>,
    high: bool,
    strength: f32,
    gate: f32,
    age: Option<f32>,
    preview_left: f32,
}

fn ease(x: f32) -> f32 {
    x * x * (3. - 2. * x)
}

impl Envelope {
    /// Return visibility, activity and normalized progress before the level
    /// fader. Muting an output or automating its amount never retriggers it.
    fn follow(&mut self, layer: Layer, input: f32, dt: f32, k: Knobs, preview: bool) -> [f32; 3] {
        let binding = layer.enabled.then_some((layer.source, layer.mode));
        if self.binding != binding {
            *self = Self {
                binding,
                ..Self::default()
            };
        }
        if !layer.enabled {
            return [0.; 3];
        }

        // Compare with the same 0..1 signal shown in the UI. A quieter
        // rearming threshold prevents chatter near the crossing.
        let gain = if matches!(layer.source, 3..=6 | 9 | 13 | 19) {
            k.punch * 1.32
        } else {
            k.intensity * 1.12
        };
        let raw = input * gain * k.reaction;
        let driven = raw / (1. + (raw / 1.6).powi(2)).sqrt();
        let threshold = layer.threshold * if self.high { 0.76 } else { 1. };
        let open = raw > 0. && input >= threshold;
        let rising = open && !self.high;
        self.high = open;

        let (envelope, progress) = if layer.mode == Mode::Burst {
            // Let an event finish even if its trigger ends immediately.
            // A held note or retrigger during travel cannot reset the wave.
            if preview || (rising && self.age.is_none()) {
                self.age = Some(dt.min(layer.attack));
                self.strength = if preview { 1.2 } else { driven };
            } else if let Some(age) = &mut self.age {
                *age += dt;
            }
            let Some(age) = self.age else {
                return [0.; 3];
            };
            let lifetime = layer.attack + layer.release;
            if age >= lifetime {
                self.age = None;
                return [0.; 3];
            }
            let envelope = if age < layer.attack {
                ease(age / layer.attack)
            } else {
                1. - ease((age - layer.attack) / layer.release)
            };
            // A positive phase also distinguishes a traveling burst from
            // a looping effect on a continuous layer with zero attack.
            (envelope, (age / lifetime).max(0.0001))
        } else {
            if preview {
                self.preview_left = layer.attack + 0.4;
            }
            let audition = self.preview_left > 0.;
            self.preview_left = (self.preview_left - dt).max(0.);
            if open || audition {
                self.gate = (self.gate + dt / layer.attack.max(0.0001)).min(1.);
                self.strength = if audition { 1.2 } else { driven };
            } else {
                self.gate = (self.gate - dt / layer.release).max(0.);
            }
            (ease(self.gate), 0.)
        };
        let presence = if layer.mode == Mode::Continuous {
            1.
        } else {
            // Make quieter estimated signals (lead, voice, tension) visible
            // while retaining a clear distinction between soft and loud.
            self.strength.sqrt().min(1.) * envelope
        };
        [presence, self.strength * envelope, progress]
    }
}

#[derive(Default)]
pub struct Mixer {
    envelopes: [Envelope; COUNT],
    clocks: [f32; COUNT],
}

impl Mixer {
    pub fn reset_layer(&mut self, id: usize) {
        self.envelopes[id] = Envelope::default();
    }

    pub fn clear_audio(&mut self) {
        self.envelopes = Default::default();
    }

    /// Shader channels are presence, activity, burst progress and local
    /// motion time. The clock survives remaps, scene edits and transport cuts.
    pub fn step(
        &mut self,
        dt: f32,
        settings: &[Layer; COUNT],
        signals: &[f32; analysis::COUNT],
        knobs: Knobs,
        solo: Option<usize>,
        preview: Option<usize>,
    ) -> [[f32; 4]; COUNT] {
        std::array::from_fn(|i| {
            let layer = settings[i];
            let [presence, activity, progress] = self.envelopes[i].follow(
                layer,
                signals[layer.source],
                dt,
                knobs,
                preview == Some(i),
            );
            let drive = (activity * layer.amount).min(1.6);
            self.clocks[i] += dt * knobs.speed * (1. + 0.85 * drive);
            if layer.amount == 0. || solo.is_some_and(|index| index != i) {
                return [0., 0., 0., self.clocks[i]];
            }
            [presence * layer.amount, drive, progress, self.clocks[i]]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUIET: [f32; analysis::COUNT] = [0.; analysis::COUNT];

    #[test]
    fn defaults_have_one_resting_layer_and_seven_independent_accents() {
        for settings in [flower(), lava()] {
            let mut mixer = Mixer::default();
            let rest = mixer.step(0.02, &settings, &QUIET, Knobs::default(), None, None);
            assert_eq!(rest[0][..3], [1., 0., 0.]);
            assert!(rest[1..].iter().all(|v| v[..3] == [0.; 3]));
            for (i, layer) in settings.iter().enumerate() {
                assert!(layer.valid());
                mixer.clear_audio();
                let mut signals = QUIET;
                signals[layer.source] = 1.;
                let hit = mixer.step(0.02, &settings, &signals, Knobs::default(), None, None);
                for (j, frame) in hit.iter().enumerate() {
                    assert_eq!(frame[0] > 0., j == i || j == 0);
                    assert_eq!(frame[1] > 0., j == i);
                    assert!(frame[3] > rest[j][3]);
                }
            }
        }
    }

    #[test]
    fn resetting_one_layer_keeps_other_bursts_in_flight_and_clocks_running() {
        let settings = lava();
        let mut mixer = Mixer::default();
        let mut signals = QUIET;
        signals[settings[2].source] = 1.;
        signals[settings[3].source] = 1.;
        let start = mixer.step(0.03, &settings, &signals, Knobs::default(), None, None);
        assert!(start[2][0] > 0. && start[3][0] > 0.);
        mixer.reset_layer(2);
        let after = mixer.step(0.01, &settings, &QUIET, Knobs::default(), None, None);
        assert_eq!(after[2][0], 0.);
        assert!(after[2][3] > start[2][3]);
        assert!(after[3][0] > 0. && after[3][2] > start[3][2]);
    }

    #[test]
    fn reveal_ignores_quiet_inputs_and_fades_completely_after_release() {
        let layer = Layer::new(2, Mode::Reveal, 1., 0.5, 0.1, 0.2);
        let mut gate = Envelope::default();
        let mut follow = |signal| gate.follow(layer, signal, 0.05, Knobs::default(), false)[0];
        assert_eq!(follow(0.49), 0.);
        let halfway = follow(0.8);
        assert!(halfway > 0. && halfway < follow(0.8));
        let held = follow(0.49);
        let release = follow(0.);
        assert!(held > release && release > 0.);
        for _ in 0..3 {
            follow(0.);
        }
        assert_eq!(follow(0.), 0.);
    }

    #[test]
    fn burst_completes_under_repeated_hits_and_rearms_only_on_a_new_edge() {
        let layer = Layer::new(3, Mode::Burst, 1., 0.5, 0., 0.5);
        let mut gate = Envelope::default();
        let mut follow = |signal| gate.follow(layer, signal, 0.05, Knobs::default(), false);
        assert!(follow(1.)[2] > 0.);
        let early = follow(0.)[2];
        assert!(follow(1.)[2] > early);
        for _ in 0..12 {
            follow(1.);
        }
        assert_eq!(follow(1.), [0.; 3]);
        assert_eq!(follow(0.4), [0.; 3]);
        assert_eq!(follow(1.), [0.; 3]);
        follow(0.);
        assert!(follow(1.)[0] > 0.);
    }

    #[test]
    fn fader_and_solo_preserve_progress_but_remapping_clears_a_burst() {
        let mut mixer = Mixer::default();
        let mut settings = lava();
        let mut run = |layer: Layer, trigger, solo| {
            settings[2] = layer;
            mixer.step(0.05, &settings, &QUIET, Knobs::default(), solo, trigger)[2]
        };
        let mut layer = lava()[2];
        layer.amount = 0.;
        assert_eq!(run(layer, Some(2), None)[..3], [0.; 3]);
        layer.amount = 1.;
        assert_eq!(run(layer, None, Some(0))[..3], [0.; 3]);
        let active = run(layer, None, None);
        assert!(active[0] > 0. && active[2] > 0.1);
        layer.source = 1;
        let remapped = run(layer, None, None);
        assert_eq!(remapped[..3], [0.; 3]);
        assert!(remapped[3] > active[3]);
        layer.enabled = false;
        assert_eq!(run(layer, Some(2), None)[..3], [0.; 3]);
    }

    #[test]
    fn preview_auditions_every_mode_then_returns_to_rest() {
        let mut mixer = Mixer::default();
        let settings = flower();
        for (i, layer) in settings.iter().enumerate() {
            let mut peak = 0_f32;
            let mut current = [0.; 4];
            for frame in 0..200 {
                current = mixer.step(
                    0.02,
                    &settings,
                    &QUIET,
                    Knobs::default(),
                    Some(i),
                    (frame == 0).then_some(i),
                )[i];
                peak = peak.max(current[1]);
            }
            assert!(peak >= layer.amount);
            assert_eq!(current[1], 0.);
            assert_eq!(current[0] > 0., layer.mode == Mode::Continuous);
        }
    }
}
