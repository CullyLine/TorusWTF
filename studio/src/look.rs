pub use crate::catalog::SCENES;
use crate::{
    catalog::{Mix, Mixes, PRESETS},
    layers::{self, Layer},
};
use serde::{Deserialize, Serialize};

pub const PALETTES: [(&str, [u32; 3]); 6] = [
    ("Aurora", [0x49f4e4, 0x4485ff, 0xca78ff]),
    ("Ember", [0xffe1a2, 0xff7345, 0xff287a]),
    ("Orchid", [0xff8cdb, 0xc446f5, 0x7162ff]),
    ("Tidal", [0xcaff80, 0x16efaa, 0x22acef]),
    ("Solar", [0xff627c, 0xffb14f, 0xfff2ae]),
    ("Pearl", [0xffffff, 0xc4d6ef, 0x9599b4]),
];

pub const PAINT: usize = 11;
pub const STYLES: [&str; 12] = [
    "None",
    "Matrix",
    "Pixel 8",
    "Cartoon",
    "Bubble Melt",
    "Octagram Bloom",
    "Pyramid Cathedral",
    "Creation Well",
    "Sea Glass",
    "Firefly Hug",
    "Velvet Aurora",
    "Paint Spill",
];
pub const GLITCHES: [&str; 5] = [
    "Digital Tear",
    "RGB Fracture",
    "Signal Loss",
    "Datamosh",
    "Reality Break",
];
pub const TRANSITIONS: [&str; 4] = ["Cut", "Dissolve", "Singularity", "Portal"];
pub const BACKGROUNDS: [&str; 13] = [
    "None",
    "Nebula",
    "Starfield",
    "Aurora",
    "Glow",
    "Infinite Mandala",
    "Liquid Cosmos",
    "Neural Universe",
    "Fractal Cathedral",
    "Event Horizon",
    "Bioluminescence",
    "Digital Rain",
    "Echoes",
];
pub const ECHOES: usize = BACKGROUNDS.len() - 1;
pub const SKY_NAMES: [[&str; 3]; BACKGROUNDS.len()] = [
    ["", "", ""],
    ["Gas clouds", "Stars", "Dust"],
    ["Distant stars", "Near stars", "Dust"],
    ["Far curtain", "Near curtain", "Stars"],
    ["Cool halo", "Warm halo", "Haze"],
    ["Lotus wheels", "Sacred lace", "Orbit pearls"],
    ["Cloud bands", "Silk currents", "Ion mist"],
    ["Axons", "Synapses", "Sparks"],
    ["Vaults", "Rose windows", "Prism dust"],
    ["Photon rings", "Accretion disk", "Lensed stars"],
    ["Bells", "Tentacles", "Spores"],
    ["Code columns", "Tracers", "Bytes"],
    ["Near echo", "Far echo", "Stardust"],
];

pub type Skies = [[Layer; 3]; BACKGROUNDS.len()];
pub fn default_skies() -> Skies {
    use layers::Mode::{Burst, Continuous, Reveal};
    let sources = [
        [0, 1, 2],
        [10, 11, 5],
        [7, 0, 5],
        [10, 1, 11],
        [0, 1, 7],
        [7, 22, 5],
        [14, 10, 11],
        [1, 13, 3],
        [7, 22, 11],
        [14, 0, 6],
        [1, 10, 5],
        [14, 2, 4],
        [7, 17, 11],
    ];
    std::array::from_fn(|i| {
        let [a, b, c] = sources[i];
        let detail = if matches!(i, 5 | 7 | 8 | 10) {
            Reveal
        } else {
            Continuous
        };
        let particles = if matches!(i, 5 | 7 | 9 | 11) {
            Burst
        } else {
            Continuous
        };
        [
            Layer::new(a, Continuous, 1., 0.05, 0.1, 0.55),
            Layer::new(b, detail, 1., 0.21, 0.12, 0.68),
            Layer::new(c, particles, 1., 0.26, 0.02, 0.36),
        ]
    })
}
pub const CAMERAS: [&str; 6] = ["Still", "Drift", "Orbit", "Dive", "Cinematic", "Flow"];
pub const SLOTS: usize = 12;
pub const MANDALA: usize = 3;
pub const LAVA: usize = 8;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curve {
    Linear,
    Soft,
    Sharp,
    Gate,
    Pulse,
}
impl Curve {
    pub const ALL: [Self; 5] = [
        Self::Linear,
        Self::Soft,
        Self::Sharp,
        Self::Gate,
        Self::Pulse,
    ];
}

// A single definition supplies the sidebar, routing menus and persistence limits.
// The thumb range is deliberately narrower than the numeric editing range.
macro_rules! controls {
    ($($id:ident $field:ident $name:literal $default:literal $low:literal $high:literal $limit:literal),+ $(,)?) => {
        #[derive(Serialize,Deserialize,Debug,Clone,Copy,PartialEq,Eq)]
        #[serde(rename_all="snake_case")]
        pub enum Target { $($id),+, HelixLayer, BloomLayer, VortexLayer, MandalaLayer, FlowLayer, TorusLayer, WaveformLayer, TunnelLayer, ChoirLayer, PlasmaLayer, NextScene, PreviousScene, RandomScene, NextPalette, RandomPalette, NextStyle, RandomStyle, NextShot, FlyThrough, SplitChoir }
        #[derive(Serialize,Deserialize,Debug,Clone,Copy,PartialEq)]
        #[serde(default)]
        pub struct Knobs { $(pub $field:f32),+ }
        impl Default for Knobs {
            fn default()->Self{ Self {$($field:$default),+} }
        }
        impl Target {
            pub const KNOBS:&[Self]=&[$(Self::$id),+];
            pub const EVENTS:&[Self]=&[Self::NextScene, Self::PreviousScene, Self::RandomScene, Self::NextPalette, Self::RandomPalette, Self::NextStyle, Self::RandomStyle, Self::NextShot, Self::FlyThrough, Self::SplitChoir];
            pub fn name(self)->&'static str {match self { $(Self::$id=>$name,)+
                Self::HelixLayer
                | Self::BloomLayer
                | Self::VortexLayer
                | Self::MandalaLayer
                | Self::FlowLayer
                | Self::TorusLayer
                | Self::WaveformLayer
                | Self::TunnelLayer
                | Self::ChoirLayer
                | Self::PlasmaLayer => "Layer amount",
                Self::NextScene=>"Next scene", Self::PreviousScene=>"Previous scene", Self::RandomScene=>"Random scene", Self::RandomPalette=>"Random palette", Self::RandomStyle=>"Random style",Self::NextPalette=>"Next palette",Self::NextStyle=>"Next style",Self::NextShot=>"Next shot", Self::FlyThrough=>"Fly through", Self::SplitChoir=>"Split choir",
            }}
            pub fn range(self)->(f32,f32,f32){match self { $(Self::$id=>($low,$high,$limit),)+ _=>(0.,1.,1.) }}
            pub fn knob(self,k:&mut Knobs)->&mut f32 {match self { $(Self::$id=>&mut k.$field,)+ _=>unreachable!() }}
        }
    }
}
controls!(
    Reaction reaction "Reactivity" 1.25 0. 2. 8.,
    Intensity intensity "Intensity" 1. 0. 1. 4.,
    Punch punch "Punch" 1. 0. 1. 4.,
    Speed speed "Speed" 0.87 0. 2. 6.,
    Zoom zoom "Zoom" 0.86 0.25 1.6 4.,
    Twist twist "Twist" 0.5 0. 1. 3.,
    Particles particles "Particles" 1. 0. 2. 5.,
    InnerFold inner_fold "Inner fold" 0.5 0. 1. 2.,
    MiddleFold middle_fold "Middle fold" 0.5 0. 1. 2.,
    OuterFold outer_fold "Outer fold" 0.5 0. 1. 2.,
    Spacing spacing "Layer spacing" 1. 0. 1.5 2.,
    Stretch stretch "Stretch" 1. 0. 2. 2.5,
    SplitForce split_force "Split force" 1. 0. 2. 2.5,
    Cohesion cohesion "Cohesion" 1. 0. 2. 2.5,
    WaveHeight wave_height "Wave height" 0.58 0. 1. 3.,
    Brightness brightness "Brightness" 0.81 0. 1. 3.,
    Glow glow "Glow" 0.43 0. 1. 3.,
    Amount amount "Style amount" 0. 0. 1. 2.,
    BackgroundLight background_light "Background light" 0.56 0. 1. 3.,
    BackgroundSpeed background_speed "Background speed" 0.8 0. 2. 6.,
    Density density "Density" 1. 0. 2. 3.,
    Parallax parallax "Depth" 1. 0. 2. 3.,
    SkyScale sky_scale "Background scale" 1. 0.2 2. 4.,
    Rotation rotation "Rotation" 0. -1. 1. 3.,
    Gravity gravity "Gravity" 0. 0. 1. 2.,
    SkyBase sky_base "Sky • Base" 1. 0. 1. 2.,
    SkyDetail sky_detail "Sky • Detail" 1. 0. 1. 2.,
    SkyDust sky_dust "Sky • Particles" 1. 0. 1. 2.,
    CameraSpeed camera_speed "Camera speed" 0.62 0. 2. 8.,
    Travel travel "Camera range" 0.84 0. 1. 2.,
    Recoil recoil "Kick motion" 0.5 0. 1. 3.,
    Defocus defocus "Focus blur" 0. 0. 1. 2.,
    Flash flash "Flash" 0. 0. 1. 2.,
    Burst burst "Emitter burst" 0. 0. 1. 4.,
    Hue hue "Hue shift" 0. 0. 1. 4.,
    Glitch glitch "Glitch amount" 0. 0. 1. 2.,
    Feedback feedback "Feedback" 0. 0. 1. 1.,
    Shockwave shockwave "Shockwave" 0. 0. 1. 2.,
    TimeWarp time_warp "Time warp" 0. 0. 2. 2.,
);
impl Target {
    pub fn layer_scene(self) -> Option<usize> {
        PRESETS.iter().position(|preset| preset.target == self)
    }

    pub fn crown(self) -> Option<usize> {
        match self {
            Self::InnerFold => Some(0),
            Self::MiddleFold => Some(1),
            Self::OuterFold => Some(2),
            _ => None,
        }
    }
    pub fn floor(self) -> f32 {
        match self {
            Self::Zoom => 0.08,
            Self::SkyScale => 0.2,
            Self::Rotation => -3.,
            _ => 0.,
        }
    }
    pub fn event(self) -> bool {
        Self::EVENTS.contains(&self)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Route {
    pub enabled: bool,
    /// Zero drives a whole crown. Petals 1 through 8 rotate with the crown.
    #[serde(default)]
    pub petal: usize,
    /// Zero cues the entire choir, 1 through 4 cue a single body.
    #[serde(default)]
    pub voice: usize,
    #[serde(default)]
    pub layer: usize,
    pub source: usize,
    pub target: Target,
    pub depth: f32,
    pub curve: Curve,
    pub threshold: f32,
    pub release: f32,
}
impl Route {
    pub fn petal_id(self) -> Option<usize> {
        let crown = self.target.crown()?;
        let sector = self.petal.checked_sub(1)?;
        (sector < 8).then(|| 8 * crown + sector)
    }
    pub fn new(source: usize, target: Target, depth: f32) -> Self {
        Self {
            enabled: true,
            petal: 0,
            voice: 0,
            layer: 0,
            source,
            target,
            depth,
            curve: Curve::Linear,
            threshold: 0.48,
            release: 0.22,
        }
    }
    fn valid(self) -> bool {
        self.source < crate::analysis::COUNT
            && self.petal <= 8
            && self.voice <= 4
            && self.layer < layers::COUNT
            && (-8.0..=8.).contains(&self.depth)
            && (0.01..=1.).contains(&self.threshold)
            && (0.0..=10.).contains(&self.release)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub scene: usize,
    #[serde(default)]
    pub classic_mandala: bool,
    #[serde(default)]
    pub classic_lava: bool,
    #[serde(flatten)]
    pub mixes: Mixes,
    #[serde(default)]
    pub manual_flight: bool,
    pub palette: usize,
    #[serde(default)]
    pub style: usize,
    #[serde(default)]
    pub background: usize,
    #[serde(default = "default_skies")]
    pub skies: Skies,
    #[serde(default)]
    pub glitch_type: usize,
    #[serde(default)]
    pub transition: usize,
    #[serde(default)]
    pub camera: usize,
    #[serde(default)]
    pub routes: [Option<Route>; SLOTS],
    #[serde(flatten)]
    pub knobs: Knobs,
}

impl Default for Look {
    fn default() -> Self {
        let mut routes = [None; SLOTS];
        routes[0] = Some(Route {
            curve: Curve::Sharp,
            release: 0.115,
            ..Route::new(6, Target::Amount, 0.74)
        });
        routes[1] = Some(Route {
            release: 0.65,
            ..Route::new(7, Target::CameraSpeed, 1.35)
        });
        Self {
            scene: MANDALA,
            classic_mandala: false,
            classic_lava: false,
            mixes: Mixes::default(),
            manual_flight: false,
            palette: 0,
            style: 5,
            background: 1,
            skies: default_skies(),
            glitch_type: 0,
            transition: 0,
            camera: 4,
            routes,
            knobs: Knobs::default(),
        }
    }
}

pub fn geometry_heaven() -> Look {
    let mut look = Look {
        background: 5,
        glitch_type: 1,
        transition: 3,
        ..Look::default()
    };
    look.knobs.rotation = -0.23;
    look.knobs.background_light = 0.69;
    look.routes[0] = Some(Route {
        curve: Curve::Soft,
        release: 0.46,
        ..Route::new(6, Target::Amount, 1.5)
    });
    look.routes[2] = Some(bass_glitch());
    look.routes[3] = Some(Route {
        curve: Curve::Pulse,
        threshold: 0.57,
        release: 0.15,
        ..Route::new(9, Target::Shockwave, 1.2)
    });
    look.routes[4] = Some(Route {
        release: 0.42,
        ..Route::new(17, Target::Feedback, 0.74)
    });
    look
}

pub fn bass_glitch() -> Route {
    Route {
        curve: Curve::Pulse,
        threshold: 0.56,
        release: 0.12,
        ..Route::new(crate::analysis::BASS_IMPACT, Target::Glitch, 0.9)
    }
}

impl Look {
    pub fn layer_target(&self) -> Option<Target> {
        match self.scene {
            MANDALA if self.classic_mandala => None,
            LAVA if self.classic_lava => None,
            scene => Some(PRESETS[scene].target),
        }
    }

    pub fn layers(&self) -> &Mix {
        self.mixes.all()[self.scene]
    }

    pub fn layers_mut(&mut self) -> &mut Mix {
        self.mixes.get_mut(self.scene)
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn from_hash(hash: &str) -> Option<Self> {
        if hash == "#geometry-heaven-ii" {
            return Some(geometry_heaven());
        }
        if hash == "#paint-spill" {
            let mut look = Self {
                style: PAINT,
                palette: 2,
                ..Self::default()
            };
            look.knobs.amount = 0.87;
            look.routes[0] = Some(Route {
                curve: Curve::Soft,
                release: 0.46,
                ..Route::new(6, Target::Amount, 0.55)
            });
            return Some(look);
        }
        let scene = PRESETS.iter().position(|p| p.hash == hash)?;
        Some(Self {
            scene,
            palette: PRESETS[scene].palette,
            ..Self::default()
        })
    }

    pub fn spatial(&self) -> bool {
        self.mandala_3d() || self.lava_3d()
    }
    pub fn lava_3d(&self) -> bool {
        self.scene == LAVA && !self.classic_lava
    }
    pub fn mandala_3d(&self) -> bool {
        self.scene == MANDALA && !self.classic_mandala
    }
    pub(crate) fn valid(&self) -> bool {
        let mut values = self.knobs;
        self.scene < SCENES.len()
            && self.palette < PALETTES.len()
            && self.style < STYLES.len()
            && self.background < BACKGROUNDS.len()
            && self.glitch_type < GLITCHES.len()
            && self.transition < TRANSITIONS.len()
            && self.skies.iter().flatten().all(Layer::valid)
            && self.camera < CAMERAS.len()
            && self.mixes.all().into_iter().flatten().all(Layer::valid)
            && self.routes.iter().flatten().all(|r| r.valid())
            && Target::KNOBS
                .iter()
                .all(|k| (k.floor()..=k.range().2).contains(k.knob(&mut values)))
    }
}

fn decode(text: &str) -> Option<Look> {
    serde_json::from_str(text).ok().filter(Look::valid)
}

pub fn legacy_look() -> Option<Look> {
    decode(&storage::read("look.v1")?)
}

#[cfg(target_arch = "wasm32")]
pub(crate) mod storage {
    fn local() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn read(slot: &str) -> Option<String> {
        local()?.get_item(&format!("torus.studio.{slot}")).ok()?
    }

    pub fn write(slot: &str, text: &str) -> Option<()> {
        local()?
            .set_item(&format!("torus.studio.{slot}"), text)
            .ok()
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod storage {
    use std::{fs, path::PathBuf};

    fn path(slot: &str) -> Option<PathBuf> {
        let app = directories::ProjectDirs::from("wtf", "Torus", "Torus Studio")?;
        Some(app.config_dir().join(format!("{slot}.json")))
    }

    pub fn read(slot: &str) -> Option<String> {
        fs::read_to_string(path(slot)?).ok()
    }

    pub fn write(slot: &str, text: &str) -> Option<()> {
        let path = path(slot)?;
        fs::create_dir_all(path.parent()?).ok()?;
        // Keep the previous look intact if a write is interrupted.
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, text).ok()?;
        fs::rename(temp, path).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paint_spill_is_an_opt_in_style_and_survives_preset_round_trips() {
        let demo = Look::from_hash("#paint-spill").unwrap();
        assert_eq!(STYLES[demo.style], "Paint Spill");
        assert_eq!(STYLES[10], "Velvet Aurora");
        assert!(demo.knobs.amount > 0.);
        assert_eq!(Look::default().knobs.amount, 0.);
        assert_eq!(decode(&serde_json::to_string(&demo).unwrap()), Some(demo));
    }
    #[test]
    fn geometry_heaven_opens_without_a_local_library_and_round_trips() {
        let demo = Look::from_hash("#geometry-heaven-ii").unwrap();
        assert_eq!(demo, geometry_heaven());
        assert_eq!(demo.knobs.amount, 0.);
        assert_eq!(demo.style, 5);
        let route = demo.routes[0].unwrap();
        assert_eq!(
            (route.depth, route.release, route.curve),
            (1.5, 0.46, Curve::Soft)
        );
        assert_eq!(decode(&serde_json::to_string(&demo).unwrap()), Some(demo));
    }
    #[test]
    fn every_scene_link_opens_a_unique_mix_and_preserves_all_edits() {
        let mut show = Look::default();
        for (i, preset) in PRESETS.iter().enumerate() {
            let fresh = Look::from_hash(preset.hash).unwrap();
            assert!(fresh.valid());
            assert_eq!(fresh.scene, i);
            assert_eq!(fresh.layer_target().unwrap().layer_scene(), Some(i));
            assert_eq!(fresh.layers(), &preset.defaults);
            show.scene = i;
            show.layers_mut()[0].amount = (i as f32 + 1.) / 10.;
            show.layers_mut()[1].enabled = false;
            show.routes[i] = Some(Route {
                layer: i % layers::COUNT,
                ..Route::new(i, preset.target, 0.65)
            });
        }
        for (i, mix) in show.mixes.all().iter().enumerate() {
            assert_eq!(mix[0].amount, (i as f32 + 1.) / 10.);
            assert!(!mix[1].enabled);
        }
        assert_eq!(decode(&serde_json::to_string(&show).unwrap()), Some(show));
        assert!(Look::from_hash("#other").is_none());
        show.mixes.flow_layers[4].source = crate::analysis::COUNT;
        assert!(!show.valid());
    }

    #[test]
    fn earlier_two_scene_looks_keep_mix_keys_and_layer_targets() {
        let mut show = Look::default();
        show.mixes.flower_layers[3].amount = 1.8;
        show.mixes.lava_layers[4].mode = layers::Mode::Burst;
        show.routes[0] = Some(Route::new(2, Target::MandalaLayer, 0.4));
        show.routes[1] = Some(Route::new(5, Target::ChoirLayer, -0.2));
        let mut legacy = serde_json::to_value(show).unwrap();
        let keys = legacy.as_object_mut().unwrap();
        keys.retain(|key, _| {
            !key.ends_with("_layers") || matches!(key.as_str(), "flower_layers" | "lava_layers")
        });
        assert_eq!(
            legacy["flower_layers"][3]["amount"],
            serde_json::json!(1.8_f32)
        );
        assert_eq!(legacy["routes"][0]["target"], "mandala_layer");
        assert_eq!(legacy["routes"][1]["target"], "choir_layer");
        assert_eq!(decode(&legacy.to_string()), Some(show));
    }

    #[test]
    fn saved_looks_preserve_routes_and_overrides() {
        let mut look = Look::default();
        look.knobs.reaction = 3.85;
        look.manual_flight = true;
        look.mixes.lava_layers[0].amount = 1.6;
        look.mixes.flower_layers[3].enabled = false;
        look.mixes.flower_layers[4].source = 7;
        look.routes[6] = Some(Route {
            layer: 6,
            ..Route::new(8, Target::MandalaLayer, 0.6)
        });
        look.classic_lava = true;
        look.knobs.split_force = 2.25;
        look.routes[3] = Some(Route {
            voice: 4,
            ..Route::new(6, Target::SplitChoir, 1.)
        });
        look.knobs.spacing = 1.35;
        look.routes[4] = Some(Route {
            petal: 8,
            ..Route::new(3, Target::OuterFold, -0.22)
        });
        look.routes[5] = Some(Route::new(21, Target::Hue, -1.5));
        assert_eq!(decode(&serde_json::to_string(&look).unwrap()), Some(look));
        let first=decode(r#"{"scene":1,"palette":2,"reaction":1.3,"speed":2.0,"zoom":0.65,"twist":0.2,"glow":0.55}"#).unwrap();
        assert_eq!(first.knobs.reaction, 1.3);
        assert_eq!(first.knobs.zoom, 0.65);
        assert_eq!(first.scene, 1);
        assert!(first.routes.iter().all(Option::is_none));
        assert_eq!(first.knobs.inner_fold, 0.5);
        assert!(!first.manual_flight);
        let lava = decode(r#"{"scene":8,"palette":1}"#).unwrap();
        assert!(lava.lava_3d());
        assert_eq!(lava.mixes.lava_layers, PRESETS[LAVA].defaults);
        assert_eq!(lava.mixes.flower_layers, PRESETS[MANDALA].defaults);
        assert_eq!(lava.knobs.cohesion, 1.);
        let legacy:Route=serde_json::from_str(r#"{"enabled":true,"source":4,"target":"zoom","depth":0.25,"curve":"Linear","threshold":0.5,"release":0.5}"#).unwrap();
        assert_eq!(legacy.petal, 0);
    }
    #[test]
    fn rejects_invalid_data() {
        for data in [
            "not json",
            "{}",
            r#"{"scene":10,"palette":0}"#,
            r#"{"scene":0,"palette":6}"#,
            r#"{"scene":0,"palette":0,"zoom":0.0}"#,
        ] {
            assert!(decode(data).is_none());
        }
        let mut look = Look::default();
        look.routes[2] = Some(Route::new(crate::analysis::COUNT, Target::Zoom, 1.));
        assert!(!look.valid());
        look.routes[2] = None;
        look.mixes.lava_layers[5].source = crate::analysis::COUNT;
        assert!(!look.valid());
        look.mixes.lava_layers = PRESETS[LAVA].defaults;
        look.knobs.reaction = f32::NAN;
        assert!(!look.valid());
    }
}
