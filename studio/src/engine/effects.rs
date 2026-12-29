use super::*;

/// Use real seconds for screen pulses. Stopping or reversing the scene clock
/// must not turn a short hit into permanent tearing or stall a traveling ring.
#[derive(Default)]
pub struct Effects {
    clock: f32,
    shock_age: f32,
    shock_power: f32,
    previous: f32,
    gravity_age: f32,
    rotation: f32,
    last_scene: Option<(usize, bool)>,
    transition: f32,
    pub preview_glitch: f32,
    pub preview_wave: bool,
    pub sky_preview: Option<usize>,
    pub meters: [f32; 3],
    pub sky_mixer: layers::Mixer<3>,
    background: usize,
    warm: bool,
}

impl Effects {
    pub(super) fn clear(&mut self) {
        self.warm = false;
        self.sky_mixer.clear_audio();
        self.shock_power = 0.;
        self.previous = 0.;
        self.sky_preview = None;
        self.transition = 1.;
        self.gravity_age = 1.;
        self.preview_glitch = 0.;
        self.preview_wave = false;
    }

    pub(super) fn step(
        &mut self,
        look: &Look,
        k: Knobs,
        signals: &[f32; COUNT],
        dt: f32,
        frame: &mut Frame,
    ) {
        self.clock += dt;
        let glitch = k.glitch.max(self.preview_glitch);
        self.preview_glitch *= (-dt / 0.14).exp();
        frame.distortion = [glitch, look.glitch_type as f32, self.clock, dt];

        // Latch the height at the leading edge. The ring reaches the edge
        // even if the modulation release is much shorter than its journey.
        let wave_routed = look
            .routes
            .iter()
            .flatten()
            .any(|r| r.enabled && r.target == Target::Shockwave);
        let rising =
            k.shockwave > 0.005 && (self.previous < 0.005 || k.shockwave > self.previous + 0.04);
        let repeat = !wave_routed && k.shockwave > 0.005 && self.shock_age >= 1.15;
        if self.preview_wave
            || repeat
            || (rising && (self.shock_power == 0. || self.shock_age > 0.18))
        {
            self.shock_power = if self.preview_wave { 1.0 } else { k.shockwave };
            self.shock_age = 0.;
            self.preview_wave = false;
        }
        self.previous = k.shockwave;
        self.shock_age += dt;
        if self.shock_age >= 0.8 {
            self.shock_power = 0.;
        }

        let scene = (look.scene, look.spatial());
        let changed = self
            .last_scene
            .replace(scene)
            .is_some_and(|prev| prev != scene);
        if look.transition == 0 || !self.warm {
            self.transition = 1.;
        } else if changed {
            self.transition = 0.;
        } else {
            self.transition = (self.transition + dt / 0.88).min(1.);
        }
        let temporal = look.transition != 0
            || look.background == ECHOES
            || k.feedback > 0.001
            || look.glitch_type == 3 && glitch > 0.001
            || look.routes.iter().flatten().any(|r| {
                r.enabled
                    && (r.target == Target::Feedback
                        || (r.target == Target::Glitch && look.glitch_type == 3))
            });
        let valid =
            self.warm && (!changed || look.transition != 0) && self.background == look.background;
        frame.transition = [
            look.transition as f32,
            self.transition,
            f32::from(valid),
            k.time_warp,
        ];
        frame.trace = [
            k.feedback,
            self.shock_power,
            (self.shock_age / 0.8).min(1.),
            f32::from(temporal),
        ];
        self.warm = temporal;

        if self.background != look.background {
            self.sky_mixer = Default::default();
            self.sky_preview = None;
            self.background = look.background;
            self.rotation = 0.;
            self.gravity_age = 1.;
        }
        self.rotation += dt * k.rotation * 0.37 * k.background_speed;
        if signals[3] > 0.55 && self.gravity_age > 0.45 {
            self.gravity_age = 0.;
        }
        self.gravity_age = (self.gravity_age + dt * 1.65).min(1.);
        let mut layers = look.skies[look.background];
        for (layer, amount) in layers
            .iter_mut()
            .zip([k.sky_base, k.sky_detail, k.sky_dust])
        {
            layer.amount = amount;
        }
        let mix = self.sky_mixer.step(
            dt,
            &layers,
            signals,
            Knobs {
                speed: k.background_speed,
                ..k
            },
            None,
            self.sky_preview.take(),
        );
        frame.sky = [k.density, k.parallax, k.sky_scale, self.rotation];
        frame.sky_mix = [mix[0][0], mix[1][0], mix[2][0], k.gravity];
        frame.sky_drive = [mix[0][1], mix[1][1], mix[2][1], self.gravity_age];
        frame.sky_time = [mix[0][3], mix[1][3], mix[2][3], 0.];
        self.meters = std::array::from_fn(|i| {
            mix[i][usize::from(layers[i].mode == layers::Mode::Continuous)]
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_accents_are_independent_and_wave_outlives_hit() {
        let mut e = Engine::default();
        let mut look = geometry_heaven();
        let mut a = [0.; COUNT];
        a[crate::analysis::BASS_IMPACT] = 1.;
        let bass = e.frame(&mut look, 0.016, a, &[0.; N], &[0.; 36]);
        assert_eq!(bass.distortion[0], 0.9);
        assert_eq!(bass.fx[0], 0.);
        assert_eq!(bass.trace[1], 0.);
        a.fill(0.);
        a[9] = 1.;
        let hit = e.frame(&mut look, 0.016, a, &[0.; N], &[0.; 36]);
        assert!(hit.trace[1] > 1.);
        let later = e.frame(&mut look, 0.38, [0.; COUNT], &[0.; N], &[0.; 36]);
        assert_eq!(hit.trace[1], later.trace[1]);
        assert!(later.trace[2] > hit.trace[2]);
        let past = e.frame(&mut look, 0.44, [0.; COUNT], &[0.; N], &[0.; 36]);
        assert_eq!(past.trace[1], 0.);
        assert_eq!(look, geometry_heaven());
    }

    #[test]
    fn harmony_opens_only_the_lace_and_background_mixes_survive_switches() {
        let mut e = Engine::default();
        let mut l = geometry_heaven();
        let mut a = [0.; COUNT];
        let rest = e.frame(&mut l, 0.1, a, &[0.; N], &[0.; 36]);
        assert_eq!(rest.sky_mix, [1., 0., 0., 0.]);
        a[22] = 1.;
        let hit = e.frame(&mut l, 0.15, a, &[0.; N], &[0.; 36]);
        assert_eq!(hit.sky_mix, [1., 1., 0., 0.]);
        l.skies[5][0].enabled = false;
        l.background = 6;
        let switched = e.frame(&mut l, 0.1, a, &[0.; N], &[0.; 36]);
        assert_eq!(switched.sky_mix[0], 1.);
        assert_eq!(switched.transition[2], 0.);
        l.background = 5;
        assert_eq!(
            e.frame(&mut l, 0.1, [0.; COUNT], &[0.; N], &[0.; 36])
                .sky_mix,
            [0.; 4]
        );
    }
}
