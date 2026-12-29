use super::library::Preset;

const LIMIT: usize = 256 * 1024;
const TOO_BIG: &str = "Preset files must be smaller than 256 KiB.";
const READ_ERROR: &str = "Could not read preset file.";
type Selection = Result<String, &'static str>;

#[derive(Default)]
pub(super) struct Import {
    #[cfg(target_arch = "wasm32")]
    picker: Option<Picker>,
    pending: std::rc::Rc<std::cell::RefCell<Option<Selection>>>,
}

impl Import {
    pub fn take(&mut self) -> Option<Result<Preset, &'static str>> {
        self.pending
            .borrow_mut()
            .take()
            .map(|r| r.and_then(|s| Preset::import(&s)))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn open(&mut self) -> Result<(), &'static str> {
        use std::io::Read;
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Import Torus preset")
            .add_filter("Torus preset", &["json"])
            .pick_file()
        {
            let mut text = String::new();
            std::fs::File::open(path)
                .and_then(|f| f.take(LIMIT as u64 + 1).read_to_string(&mut text))
                .map_err(|_| READ_ERROR)?;
            if text.len() > LIMIT {
                return Err(TOO_BIG);
            }
            *self.pending.borrow_mut() = Some(Ok(text));
        }
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn open(&mut self) -> Result<(), &'static str> {
        use wasm_bindgen::{closure::Closure, JsCast};
        use wasm_bindgen_futures::{spawn_local, JsFuture};
        use web_sys::{Event, HtmlInputElement};
        let input = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|doc| doc.create_element("input").ok())
            .and_then(|el| el.dyn_into::<HtmlInputElement>().ok())
            .ok_or("File selection unavailable.")?;
        input.set_type("file");
        input.set_accept(".json,application/json");
        let pending = self.pending.clone();
        let change = Closure::new(move |event: Event| {
            let Some(file) = event
                .target()
                .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
                .and_then(|field| field.files())
                .and_then(|files| files.get(0))
            else {
                return;
            };
            let pending = pending.clone();
            spawn_local(async move {
                let text = if file.size() > LIMIT as f64 {
                    Err(TOO_BIG)
                } else {
                    JsFuture::from(file.text())
                        .await
                        .ok()
                        .and_then(|js| js.as_string())
                        .ok_or(READ_ERROR)
                };
                *pending.borrow_mut() = Some(text);
            });
        });
        input.set_onchange(Some(change.as_ref().unchecked_ref()));
        input.click();
        self.picker = Some(Picker {
            input,
            _change: change,
        });
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
struct Picker {
    input: web_sys::HtmlInputElement,
    _change: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for Picker {
    fn drop(&mut self) {
        self.input.set_onchange(None);
    }
}

pub(super) fn export(preset: &Preset) -> Result<(), &'static str> {
    let bytes = serde_json::to_vec_pretty(preset).map_err(|_| "Could not encode preset.")?;
    let stem: String = preset
        .name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let filename = format!("torus-{stem}.json");
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = rfd::FileDialog::new()
        .set_title("Export Torus preset")
        .add_filter("Torus preset", &["json"])
        .set_file_name(filename)
        .save_file()
    {
        std::fs::write(path, bytes).map_err(|_| "Could not save this preset.")?;
    }
    #[cfg(target_arch = "wasm32")]
    crate::snapshot::download(&bytes, "application/json", &filename)
        .map_err(|_| "Could not download the preset.")?;
    Ok(())
}
