//! Names and defaults in shader order. Persist each mix under its own key so
//! older saved looks retain their edits when a new scene joins the catalog.
use crate::{
    layers::{Layer, Mode::*, COUNT},
    look::Target,
};
use serde::{Deserialize, Serialize};

pub type Mix = [Layer; COUNT];

pub struct Preset {
    pub target: Target,
    pub names: [&'static str; COUNT],
    pub defaults: Mix,
    #[cfg(any(test, target_arch = "wasm32"))]
    pub hash: &'static str,
    #[cfg(any(test, target_arch = "wasm32"))]
    pub palette: usize,
}

macro_rules! catalog {
    ($( $title:literal $key:ident $target:ident $hash:literal $palette:literal {
        $( $name:literal => $settings:expr, )+
    } )+) => {
        pub const SCENES: [&str; 10] = [$($title),+];
        pub static PRESETS: [Preset; SCENES.len()] = [$(Preset {
            target: Target::$target,
            names: [$($name),+],
            defaults: [$($settings),+],
            #[cfg(any(test, target_arch = "wasm32"))]
            hash: $hash,
            #[cfg(any(test, target_arch = "wasm32"))]
            palette: $palette,
        }),+];

        #[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
        #[serde(default)]
        pub struct Mixes {
            $(pub $key: Mix),+
        }
        impl Default for Mixes {
            fn default() -> Self {
                Self { $($key: [$($settings),+]),+ }
            }
        }
        impl Mixes {
            pub fn all(&self) -> [&Mix; SCENES.len()] {
                [$(&self.$key),+]
            }
            pub fn get_mut(&mut self, scene: usize) -> &mut Mix {
                [$(&mut self.$key),+].into_iter().nth(scene).unwrap()
            }
        }
    }
}

// Each row specifies the signal, response, amount, threshold, attack and release.
catalog! {
    "Helix" helix_layers HelixLayer "#helix" 0 {
        "Woven strands"       => Layer::new(0, Continuous, 1., 0., 0.035, 0.24), // Bass
        "Countercoil"         => Layer::new(1, Reveal, 0.92, 0.74, 0.09, 0.27), // Mids
        "Ladder bonds"        => Layer::new(22, Reveal, 1., 0.21, 0.1, 0.4), // Harmony
        "Ion sparks"          => Layer::new(5, Burst, 0.97, 0.48, 0.02, 0.46), // Hi-hat
        "Charge packets"      => Layer::new(3, Burst, 1., 0.5, 0.028, 0.76), // Kick
        "Crystal joints"      => Layer::new(4, Burst, 0.95, 0.51, 0.035, 0.63), // Snare
        "Resonant loops"      => Layer::new(10, Reveal, 0.94, 0.32, 0.14, 0.45), // Voice
        "Unwinding coils"     => Layer::new(20, Burst, 1., 0.275, 0.18, 2.25), // Convergence
    }
    "Bloom" bloom_layers BloomLayer "#bloom" 2 {
        "Silk petals"         => Layer::new(1, Continuous, 1., 0., 0.06, 0.27), // Mids
        "Sepals"              => Layer::new(14, Reveal, 0.94, 0.28, 0.14, 0.36), // Bassline
        "Leaf veins"          => Layer::new(10, Reveal, 1., 0.27, 0.1, 0.44), // Voice
        "Pollen"              => Layer::new(5, Burst, 0.9, 0.45, 0.018, 0.56), // Hi-hat
        "Seed spiral"         => Layer::new(3, Burst, 1., 0.52, 0.06, 0.78), // Kick
        "Dewdrops"            => Layer::new(11, Reveal, 0.91, 0.57, 0.06, 0.29), // Shimmer
        "Inner corolla"       => Layer::new(22, Reveal, 0.95, 0.22, 0.14, 0.59), // Harmony
        "Windblown petals"    => Layer::new(16, Burst, 1., 0.71, 0.24, 2.67), // Section
    }
    "Vortex" vortex_layers VortexLayer "#vortex" 4 {
        "Spiral arms"         => Layer::new(0, Continuous, 1., 0., 0.04, 0.21), // Bass
        "Infall streams"      => Layer::new(1, Reveal, 0.92, 0.72, 0.1, 0.27), // Mids
        "Photon ring"         => Layer::new(15, Reveal, 1., 0.23, 0.13, 0.46), // Lead
        "Meteors"             => Layer::new(5, Burst, 1., 0.47, 0.02, 0.5), // Hi-hat
        "Implosion"           => Layer::new(3, Burst, 1., 0.55, 0.045, 0.82), // Kick
        "Plasma forks"        => Layer::new(4, Burst, 0.93, 0.58, 0.02, 0.54), // Snare
        "Accretion disk"      => Layer::new(8, Reveal, 0.88, 0.24, 0.22, 0.61), // Tension
        "Wormhole"            => Layer::new(20, Burst, 1., 0.305, 0.15, 2.39), // Convergence
    }
    "Cosmic Mandala" flower_layers MandalaLayer "#cosmic-mandala" 0 {
        "Primary petals"      => Layer::new(0, Continuous, 1., 0., 0.035, 0.24), // Bass
        "Secondary petals"    => Layer::new(1, Reveal, 1., 0.49, 0.15, 0.47), // Mids
        "Sacred geometry"     => Layer::new(10, Reveal, 0.9, 0.31, 0.14, 0.54), // Voice
        "Orbiting particles"  => Layer::new(5, Burst, 0.95, 0.48, 0.02, 0.44), // Hi-hat
        "Energy rings"        => Layer::new(3, Burst, 0.95, 0.5, 0.04, 0.9), // Kick
        "Filaments"           => Layer::new(22, Reveal, 0.9, 0.24, 0.12, 0.38), // Harmony
        "Celestial halo"      => Layer::new(7, Reveal, 0.7, 0.57, 0.55, 0.97), // Swell
        "Fractal blooms"      => Layer::new(9, Burst, 1., 0.5, 0.15, 2.), // Drop
    }
    "Flow Field" flow_layers FlowLayer "#flow-field" 3 {
        "Main current"        => Layer::new(0, Continuous, 1., 0., 0.045, 0.29), // Bass
        "Counterflow"         => Layer::new(1, Reveal, 0.91, 0.73, 0.12, 0.32), // Mids
        "Silk streamers"      => Layer::new(10, Reveal, 1., 0.3, 0.1, 0.47), // Voice
        "Fireflies"           => Layer::new(5, Burst, 0.92, 0.45, 0.02, 0.52), // Hi-hat
        "Twin whirlpools"     => Layer::new(3, Burst, 1., 0.5, 0.06, 0.75), // Kick
        "Skipping stones"     => Layer::new(4, Burst, 0.95, 0.53, 0.035, 0.69), // Snare
        "Aurora folds"        => Layer::new(8, Reveal, 0.86, 0.21, 0.2, 0.68), // Tension
        "Meteor swarm"        => Layer::new(17, Burst, 1., 0.43, 0.16, 2.15), // Afterglow
    }
    "Torus Field" torus_layers TorusLayer "#torus-field" 0 {
        "Liquid metal"        => Layer::new(0, Continuous, 1., 0., 0.034, 0.24), // Bass
        "Braided bands"       => Layer::new(1, Reveal, 0.98, 0.75, 0.1, 0.31), // Mids
        "Orbit pearls"        => Layer::new(5, Burst, 1., 0.48, 0.021, 0.58), // Hi-hat
        "Pulse hoops"         => Layer::new(3, Burst, 1., 0.51, 0.045, 0.84), // Kick
        "Crystal spokes"      => Layer::new(4, Burst, 0.87, 0.54, 0.025, 0.59), // Snare
        "Inner knot"          => Layer::new(22, Reveal, 0.95, 0.21, 0.11, 0.47), // Harmony
        "Magnetic arcs"       => Layer::new(8, Reveal, 0.96, 0.2, 0.15, 0.58), // Tension
        "Prism shards"        => Layer::new(20, Burst, 1., 0.285, 0.08, 1.9), // Convergence
    }
    "Volumetric Waveform" waveform_layers WaveformLayer "#volumetric-waveform" 0 {
        "Wave ribbon"         => Layer::new(12, Continuous, 1., 0., 0.025, 0.17), // Energy
        "Depth slices"        => Layer::new(1, Reveal, 0.92, 0.72, 0.085, 0.29), // Mids
        "Sub wave"            => Layer::new(0, Reveal, 0.92, 0.71, 0.07, 0.27), // Bass
        "Spark spray"         => Layer::new(5, Burst, 0.99, 0.46, 0.017, 0.41), // Hi-hat
        "Impact fronts"       => Layer::new(3, Burst, 0.97, 0.56, 0.025, 0.65), // Kick
        "Spectrum fins"       => Layer::new(2, Reveal, 0.9, 0.76, 0.045, 0.18), // Highs
        "Harmonic threads"    => Layer::new(22, Reveal, 0.91, 0.23, 0.14, 0.43), // Harmony
        "Sonic wings"         => Layer::new(16, Burst, 1., 0.735, 0.1, 2.1), // Section
    }
    "Tunnel" tunnel_layers TunnelLayer "#tunnel" 2 {
        "Octagon gates"       => Layer::new(0, Continuous, 1., 0., 0.046, 0.24), // Bass
        "Hull panels"         => Layer::new(1, Reveal, 0.88, 0.72, 0.115, 0.32), // Mids
        "Chase lights"        => Layer::new(4, Burst, 1., 0.51, 0.024, 0.62), // Snare
        "Speed trails"        => Layer::new(5, Burst, 1., 0.45, 0.022, 0.43), // Hi-hat
        "Ribbon rails"        => Layer::new(15, Reveal, 1., 0.24, 0.11, 0.43), // Lead
        "Sonic boom"          => Layer::new(3, Burst, 1., 0.51, 0.035, 0.76), // Kick
        "Distant star"        => Layer::new(17, Reveal, 0.9, 0.3, 0.52, 0.97), // Afterglow
        "Warp iris"           => Layer::new(8, Burst, 1., 0.36, 0.14, 1.9), // Tension
    }
    "Lava Choir" lava_layers ChoirLayer "#lava-choir" 1 {
        "Molten core"         => Layer::new(0, Continuous, 1., 0., 0.03, 0.22), // Bass
        "Tendrils"            => Layer::new(1, Reveal, 1., 0.44, 0.11, 0.42), // Mids
        "Satellite droplets"  => Layer::new(3, Burst, 1., 0.48, 0.025, 0.675), // Kick
        "Micro droplets"      => Layer::new(5, Burst, 0.82, 0.49, 0.02, 0.4), // Hi-hat
        "Internal filaments"  => Layer::new(10, Reveal, 0.96, 0.3, 0.12, 0.5), // Voice
        "Shockwaves"          => Layer::new(4, Burst, 0.85, 0.55, 0.03, 0.85), // Snare
        "Gravity field"       => Layer::new(8, Reveal, 1., 0.22, 0.26, 0.55), // Tension
        "Supernova"           => Layer::new(9, Burst, 1., 0.5, 0.1, 2.), // Drop
    }
    "Plasma Globe" plasma_layers PlasmaLayer "#plasma-globe" 0 {
        "Glass globe"         => Layer::new(0, Continuous, 1., 0., 0.04, 0.25), // Bass
        "Plasma arcs"         => Layer::new(1, Reveal, 1., 0.68, 0.085, 0.35), // Mids
        "Fork lightning"      => Layer::new(4, Burst, 1., 0.54, 0.019, 0.5), // Snare
        "Electrons"           => Layer::new(5, Burst, 1., 0.45, 0.015, 0.42), // Hi-hat
        "Magnetic loops"      => Layer::new(10, Reveal, 1., 0.29, 0.14, 0.53), // Voice
        "Ion wave"            => Layer::new(3, Burst, 0.97, 0.5, 0.042, 0.76), // Kick
        "Aurora veil"         => Layer::new(22, Reveal, 0.9, 0.24, 0.18, 0.64), // Harmony
        "Solar flares"        => Layer::new(17, Burst, 1., 0.37, 0.14, 1.9), // Afterglow
    }
}
