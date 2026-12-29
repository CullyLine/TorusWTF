//! The original single-look slot is read only for migration. A valid empty
//! library records intentional deletion so the legacy look never reappears.
use super::*;
use crate::look::storage;
use serde::{Deserialize, Serialize};

const SLOT: &str = "presets.v1";
pub(super) const NAME_LIMIT: usize = 48;
const WIDTH: usize = 84;
const HEIGHT: usize = 48;

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Preset {
    pub name: String,
    pub look: Look,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    preview: String,
    #[serde(skip)]
    pub texture: Option<TextureHandle>,
}

impl Preset {
    pub fn new(name: String, look: Look, image: Option<&ColorImage>) -> Self {
        Self {
            name,
            look,
            preview: image.map(thumbnail).unwrap_or_default(),
            texture: None,
        }
    }

    fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name.chars().count() <= NAME_LIMIT
            && !self.name.chars().any(char::is_control)
            && self.look.valid()
            && (self.preview.is_empty()
                || (self.preview.len() == WIDTH * HEIGHT * 4
                    && self.preview.bytes().all(|b| b.is_ascii_hexdigit())))
    }

    pub fn image(&self) -> Option<ColorImage> {
        if self.preview.is_empty() {
            return None;
        }
        let mut pixels = Vec::with_capacity(WIDTH * HEIGHT);
        for p in self.preview.as_bytes().as_chunks::<4>().0 {
            let word = u16::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok()?;
            pixels.push(Color32::from_rgb(
                ((word >> 11) * 255 / 31) as u8,
                (((word >> 5) & 63) * 255 / 63) as u8,
                ((word & 31) * 255 / 31) as u8,
            ));
        }
        Some(ColorImage {
            size: [WIDTH, HEIGHT],
            pixels,
        })
    }

    pub fn import(text: &str) -> Result<Self, &'static str> {
        serde_json::from_str::<Self>(text)
            .ok()
            .filter(Self::valid)
            .ok_or("This file isn't a valid Torus preset.")
    }
}

// Small fixed-size RGB565 previews keep local storage predictable. The
// browser never needs to decode an arbitrary image supplied in a JSON file.
fn thumbnail(image: &ColorImage) -> String {
    use std::fmt::Write;
    let [w, h] = image.size;
    if w == 0 || h == 0 {
        return String::new();
    }
    let scale = (w as f32 / WIDTH as f32).min(h as f32 / HEIGHT as f32);
    let x0 = (w as f32 - WIDTH as f32 * scale) / 2.;
    let y0 = (h as f32 - HEIGHT as f32 * scale) / 2.;
    let mut out = String::with_capacity(WIDTH * HEIGHT * 4);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let mut rgb = [0u16; 3];
            // Average a small grid so fine particle trails survive downsampling.
            for iy in 0..4 {
                for ix in 0..4 {
                    let sx = (x0 + (x as f32 + (ix as f32 + 0.5) / 4.) * scale) as usize;
                    let sy = (y0 + (y as f32 + (iy as f32 + 0.5) / 4.) * scale) as usize;
                    let px = image[(sx.min(w - 1), sy.min(h - 1))];
                    rgb[0] += px.r() as u16;
                    rgb[1] += px.g() as u16;
                    rgb[2] += px.b() as u16;
                }
            }
            let word = ((rgb[0] >> 7) << 11) | ((rgb[1] >> 6) << 5) | (rgb[2] >> 7);
            write!(out, "{word:04x}").unwrap();
        }
    }
    out
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub(super) struct Library {
    pub items: Vec<Preset>,
    pub current: Option<usize>,
    #[serde(skip)]
    original: Option<std::sync::Arc<str>>,
}

impl Library {
    pub fn load() -> Result<Self, &'static str> {
        if let Some(text) = storage::read(SLOT) {
            let mut stored = serde_json::from_str::<Self>(&text)
                .ok()
                .filter(Self::valid)
                .ok_or("Could not read this library. Your saved data has been left intact.")?;
            stored.original = Some(text.into());
            return Ok(stored);
        }
        let mut library = Self::default();
        if let Some(look) = look::legacy_look() {
            library
                .items
                .push(Preset::new("Saved look".into(), look, None));
            library.current = Some(0);
        }
        Ok(library)
    }

    fn valid(&self) -> bool {
        self.items.iter().all(Preset::valid) && self.current.is_none_or(|i| i < self.items.len())
    }

    pub fn save(&mut self) -> Result<(), &'static str> {
        if !self.valid() {
            return Err("Check the preset name and settings.");
        }
        if storage::read(SLOT).as_deref() != self.original.as_deref() {
            return Err("Presets changed in another window. Reopen My Presets to refresh.");
        }
        let text = serde_json::to_string(self).map_err(|_| "Cannot encode this preset.")?;
        storage::write(SLOT, &text)
            .ok_or("Local storage unavailable or full. No changes saved.")?;
        self.original = Some(text.into());
        Ok(())
    }

    pub fn used(&self, name: &str, except: Option<usize>) -> bool {
        self.items
            .iter()
            .enumerate()
            .any(|(i, p)| Some(i) != except && p.name.eq_ignore_ascii_case(name))
    }

    pub fn unique(&self, name: &str) -> String {
        let name = name.trim();
        if !self.used(name, None) {
            return name.to_owned();
        }
        for n in 2.. {
            let suffix = format!(" ({n})");
            let base: String = name.chars().take(NAME_LIMIT - suffix.len()).collect();
            let candidate = format!("{base}{suffix}");
            if !self.used(&candidate, None) {
                return candidate;
            }
        }
        unreachable!()
    }

    pub fn append(&mut self, mut preset: Preset) {
        preset.name = self.unique(&preset.name);
        self.items.push(preset);
    }

    pub fn delete(&mut self, i: usize) {
        self.items.remove(i);
        self.current = self
            .current
            .filter(|&index| index != i)
            .map(|index| index - usize::from(index > i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_preset_keeps_mix_and_capture_and_rejects_invalid_fields() {
        let img = ColorImage::new([2, 3], Color32::from_rgb(255, 0, 0));
        let mut look = Look::default();
        look.mixes.flower_layers[1].amount = 0.15;
        let preset = Preset::new("Bloom".into(), look, Some(&img));
        let json = serde_json::to_string(&preset).unwrap();
        let saved = Preset::import(&json).unwrap();
        assert_eq!(saved.look, look);
        let image = saved.image().unwrap();
        assert_eq!(image.size, [WIDTH, HEIGHT]);
        assert_eq!(image.pixels[0], Color32::RED);
        let mut invalid = serde_json::to_value(&preset).unwrap();
        invalid["look"]["scene"] = 999.into();
        assert!(Preset::import(&invalid.to_string()).is_err());
        invalid["look"]["scene"] = 3.into();
        invalid["preview"] = "invalid".into();
        assert!(Preset::import(&invalid.to_string()).is_err());
    }

    #[test]
    fn duplicate_and_delete_keep_the_selected_preset() {
        let mut lib = Library::default();
        let p = Preset::new("水".repeat(NAME_LIMIT), Look::default(), None);
        lib.append(p.clone());
        lib.append(p);
        assert!(lib.items[1].name.ends_with(" (2)"));
        assert!(lib.valid());
        lib.current = Some(1);
        lib.delete(0);
        assert_eq!(lib.current, Some(0));
        lib.delete(0);
        assert!(lib.current.is_none() && lib.valid());
    }
}
