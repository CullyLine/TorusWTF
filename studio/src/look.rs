use serde::{Deserialize, Serialize};

pub const SCENES: [&str; 3] = ["Helix", "Bloom", "Vortex"];
pub const PALETTES: [(&str, [u32; 3]); 6] = [
    ("Aurora", [0x49f4e4, 0x4485ff, 0xca78ff]),
    ("Ember", [0xffe1a2, 0xff7345, 0xff287a]),
    ("Orchid", [0xff8cdb, 0xc446f5, 0x7162ff]),
    ("Tidal", [0xcaff80, 0x16efaa, 0x22acef]),
    ("Solar", [0xff627c, 0xffb14f, 0xfff2ae]),
    ("Pearl", [0xffffff, 0xc4d6ef, 0x9599b4]),
];

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub scene: usize,
    pub palette: usize,
    pub reaction: f32,
    pub speed: f32,
    pub zoom: f32,
    pub twist: f32,
    pub glow: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            scene: 0,
            palette: 0,
            reaction: 1.0,
            speed: 1.0,
            zoom: 1.0,
            twist: 0.5,
            glow: 0.55,
        }
    }
}

impl Look {
    fn valid(&self) -> bool {
        self.scene < SCENES.len()
            && self.palette < PALETTES.len()
            && (0.0..=2.0).contains(&self.reaction)
            && (0.0..=2.0).contains(&self.speed)
            && (0.65..=1.6).contains(&self.zoom)
            && (0.0..=1.0).contains(&self.twist)
            && (0.0..=1.0).contains(&self.glow)
    }
}

fn decode(text: &str) -> Option<Look> {
    serde_json::from_str(text).ok().filter(Look::valid)
}

pub fn load() -> Option<Look> {
    decode(&storage::read()?)
}

pub fn save(look: &Look) -> Option<()> {
    if !look.valid() {
        return None;
    }
    storage::write(&serde_json::to_string(look).ok()?)
}

#[cfg(target_arch = "wasm32")]
mod storage {
    const KEY: &str = "torus.studio.look.v1";

    fn local() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn read() -> Option<String> {
        local()?.get_item(KEY).ok()?
    }

    pub fn write(text: &str) -> Option<()> {
        local()?.set_item(KEY, text).ok()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::{fs, path::PathBuf};

    fn path() -> Option<PathBuf> {
        let app = directories::ProjectDirs::from("wtf", "Torus", "Torus Studio")?;
        Some(app.config_dir().join("look.v1.json"))
    }

    pub fn read() -> Option<String> {
        fs::read_to_string(path()?).ok()
    }

    pub fn write(text: &str) -> Option<()> {
        let path = path()?;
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
    fn round_trip_preserves_defaults_and_limits() {
        let look = Look {
            scene: SCENES.len() - 1,
            palette: PALETTES.len() - 1,
            reaction: 0.0,
            speed: 2.0,
            zoom: 0.65,
            twist: 1.0,
            glow: 0.0,
        };
        for value in [Look::default(), look, Look { zoom: 1.6, ..look }] {
            let text = serde_json::to_string(&value).unwrap();
            assert_eq!(decode(&text), Some(value));
        }
    }

    #[test]
    fn rejects_corrupt_or_out_of_bounds_looks() {
        assert_eq!(decode("not json"), None);
        assert_eq!(decode("{}"), None);
        let base = Look::default();
        for value in [
            Look { scene: 3, ..base },
            Look { palette: 6, ..base },
            Look {
                reaction: -0.1,
                ..base
            },
            Look { speed: 2.1, ..base },
            Look { zoom: 0.64, ..base },
            Look { zoom: 1.61, ..base },
            Look {
                twist: -0.1,
                ..base
            },
            Look { glow: 1.1, ..base },
        ] {
            assert_eq!(decode(&serde_json::to_string(&value).unwrap()), None);
        }
        assert!(!Look {
            speed: f32::NAN,
            ..base
        }
        .valid());
    }
}
