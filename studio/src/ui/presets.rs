//! Compact footer library shared by desktop and web.
use super::*;
use library::{Library, Preset, NAME_LIMIT};
mod files;
mod library;

#[derive(Clone, Copy, PartialEq, Default)]
enum Dialog {
    #[default]
    Closed,
    Browse,
    Save,
    Rename(usize),
    Update(usize),
    Delete(usize),
}

enum Action {
    Close,
    Browse,
    Load(usize),
    Starter,
    Import,
    Export(usize),
    Rename(usize),
    Duplicate(usize),
    Update(usize),
    Delete(usize),
    Confirm,
}

#[derive(Default)]
pub(crate) struct Presets {
    library: Library,
    dialog: Dialog,
    expanded: Option<usize>,
    name: String,
    focus: bool,
    error: Option<&'static str>,
    capture: Option<(String, Look, Option<usize>)>,
    import: files::Import,
}

impl Presets {
    pub fn load() -> Self {
        let mut state = Self::default();
        state.refresh();
        state
    }
    fn refresh(&mut self) {
        self.error = match Library::load() {
            Ok(lib) => {
                self.library = lib;
                None
            }
            Err(err) => Some(err),
        };
        self.expanded = None;
    }
    pub fn current(&self) -> Option<Look> {
        Some(self.library.items.get(self.library.current?)?.look)
    }
    pub fn is_open(&self) -> bool {
        self.dialog != Dialog::Closed
    }
    pub fn needs_capture(&self) -> bool {
        self.capture.is_some()
    }

    pub fn browse(&mut self) {
        self.refresh();
        self.dialog = Dialog::Browse;
    }

    pub fn new_preset(&mut self, look: &Look) {
        self.refresh();
        self.name = self.library.unique(if *look == look::geometry_heaven() {
            "Geometry Heaven II"
        } else {
            SCENES[look.scene]
        });
        self.dialog = Dialog::Save;
        self.focus = true;
    }

    // Commit only after the complete, validated library reaches storage.
    fn edit(&mut self, edit: impl FnOnce(&mut Library)) -> Result<(), &'static str> {
        let mut next = self.library.clone();
        edit(&mut next);
        next.save()?;
        self.library = next;
        Ok(())
    }

    fn list(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        ui.horizontal(|ui| {
            ui.heading(RichText::new("My Presets").color(HI));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Done").clicked() {
                    action = Some(Action::Close);
                }
                if ui
                    .button("Import")
                    .on_hover_text("Open a Torus preset JSON file")
                    .clicked()
                {
                    action = Some(Action::Import);
                }
            });
        });
        ui.label(RichText::new("Saved on this device").color(DIM));
        ui.separator();
        if self.library.items.is_empty() {
            ui.add_space(8.);
            ui.label("Choose + Save in the sidebar to keep your current mix.");
            ui.add_space(8.);
        } else {
            ScrollArea::vertical()
                .max_height((ui.ctx().screen_rect().height() - 200.).clamp(55., 365.))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (index, item) in self.library.items.iter_mut().enumerate().rev() {
                        ui.push_id(index, |ui| {
                            let expanded = self.expanded == Some(index);
                            let r = ui.allocate_space(vec2(ui.available_width(), 56.)).1;
                            let small = r.width() < 350.;
                            let picture = Rect::from_center_size(
                                pos2(r.left() + if small { 28. } else { 42. }, r.center().y),
                                if small {
                                    vec2(56., 32.)
                                } else {
                                    vec2(84., 48.)
                                },
                            );
                            if ui.is_rect_visible(r) {
                                if item.texture.is_none() {
                                    if let Some(img) = item.image() {
                                        item.texture = Some(ui.ctx().load_texture(
                                            "Preset",
                                            img,
                                            TextureOptions::LINEAR,
                                        ));
                                    }
                                }
                                if let Some(tex) = &item.texture {
                                    ui.painter().image(
                                        tex.id(),
                                        picture,
                                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                        Color32::WHITE,
                                    );
                                } else {
                                    ui.painter().rect_filled(picture, 5, BG);
                                    glyph(
                                        ui,
                                        picture.center(),
                                        item.look.scene % 3,
                                        picture.height() * 0.37,
                                        rgb(PALETTES[item.look.palette].1[0]),
                                    );
                                }
                            }
                            let y = r.center().y - 15.;
                            let x = picture.right() + 9.;
                            let text_rect = Rect::from_min_max(
                                pos2(x, r.top()),
                                pos2((r.right() - 105.).max(x), r.bottom()),
                            );
                            let mut text = ui.new_child(UiBuilder::new().max_rect(text_rect));
                            text.set_clip_rect(ui.clip_rect().intersect(text_rect));
                            text.add_space(8.);
                            text.add(
                                Label::new(RichText::new(&item.name).color(HI).strong()).truncate(),
                            )
                            .on_hover_text(&item.name);
                            text.add(
                                Label::new(
                                    RichText::new(SCENES[item.look.scene]).color(DIM).size(12.),
                                )
                                .truncate(),
                            );
                            let hit = Rect::from_min_max(picture.min, text_rect.right_bottom());
                            if press(ui, hit, "Apply preset")
                                .on_hover_text(&item.name)
                                .clicked()
                                || button(
                                    ui,
                                    rect(r.right() - 99., y, 56., 30.),
                                    "Load preset",
                                    "",
                                    "Load",
                                    false,
                                )
                            {
                                action = Some(Action::Load(index));
                            }
                            if button(
                                ui,
                                rect(r.right() - 37., y, 37., 30.),
                                "Manage preset",
                                "",
                                "•••",
                                expanded,
                            ) {
                                self.expanded = (!expanded).then_some(index);
                            }
                            if expanded {
                                ui.horizontal_wrapped(|ui| {
                                    for (title, event) in [
                                        ("Rename", Action::Rename(index)),
                                        ("Duplicate", Action::Duplicate(index)),
                                        ("Update", Action::Update(index)),
                                        ("Export", Action::Export(index)),
                                        ("Delete", Action::Delete(index)),
                                    ] {
                                        if ui.button(title).clicked() {
                                            action = Some(event);
                                        }
                                    }
                                });
                            }
                            ui.separator();
                        });
                    }
                });
        }
        if ui
            .link("Try Geometry Heaven II")
            .on_hover_text("Preview a starter mix without saving it")
            .clicked()
        {
            action = Some(Action::Starter);
        }
        action
    }

    fn editor(&mut self, ui: &mut Ui) -> Option<Action> {
        let (title, positive) = match self.dialog {
            Dialog::Save => ("New preset", "Save"),
            Dialog::Rename(_) => ("Rename preset", "Rename"),
            Dialog::Delete(_) => ("Delete preset?", "Delete"),
            Dialog::Update(_) => ("Update preset?", "Update"),
            _ => return None,
        };
        ui.heading(RichText::new(title).color(HI));
        let mut enter = false;
        match self.dialog {
            Dialog::Delete(i) => {
                ui.label(format!(
                    "Remove “{}” from this device?",
                    self.library.items[i].name
                ));
            }
            Dialog::Update(i) => {
                ui.label(format!(
                    "Replace “{}” with your current settings?",
                    self.library.items[i].name
                ));
            }
            _ => {
                ui.label(RichText::new("Preset name").color(DIM));
                let mut edit = TextEdit::singleline(&mut self.name)
                    .char_limit(NAME_LIMIT)
                    .desired_width(f32::INFINITY)
                    .show(ui);
                if std::mem::take(&mut self.focus) {
                    edit.response.request_focus();
                    edit.state
                        .cursor
                        .set_char_range(Some(egui::text::CCursorRange::two(
                            egui::text::CCursor::new(0),
                            egui::text::CCursor::new(self.name.chars().count()),
                        )));
                    edit.state.store(ui.ctx(), edit.response.id);
                }
                enter = edit.response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            }
        }
        ui.add_space(6.);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                return Some(if self.dialog == Dialog::Save {
                    Action::Close
                } else {
                    Action::Browse
                });
            }
            if ui
                .add(Button::new(RichText::new(positive).color(ICE)).fill(DARK))
                .clicked()
                || enter
            {
                return Some(Action::Confirm);
            }
            None
        })
        .inner
    }
}

impl Studio {
    pub(crate) fn finish_save(&mut self, image: Option<&ColorImage>) {
        let Some((name, look, replace)) = self.presets.capture.take() else {
            return;
        };
        let item = Preset::new(name, look, image);
        let result = self.presets.edit(|lib| {
            if let Some(i) = replace {
                lib.items[i] = item;
                lib.current = Some(i);
            } else {
                lib.current = Some(lib.items.len());
                lib.items.push(item);
            }
        });
        match result {
            Ok(()) => {
                self.presets.dialog = Dialog::Closed;
                self.notify("Preset saved on this device");
            }
            Err(msg) => self.presets.error = Some(msg),
        }
    }

    fn apply_preset(&mut self, look: Look) {
        self.look = look;
        self.editing_layer = None;
        self.sky_edit = None;
        self.editing_route = 0;
        self.engine.solo = None;
        self.engine.clear_audio();
        self.presets.dialog = Dialog::Closed;
    }

    pub(super) fn preset_dialog(&mut self, ctx: &Context) {
        let p = &mut self.presets;
        if !p.is_open() {
            return;
        }
        if let Some(selection) = p.import.take() {
            p.error = selection
                .and_then(|item| p.edit(|lib| lib.append(item)))
                .err();
            p.dialog = Dialog::Browse;
        }
        let dialog = Modal::new(Id::new("preset_dialog"))
            .frame(
                egui::Frame::new()
                    .inner_margin(16)
                    .fill(HUD)
                    .stroke(Stroke::new(1_f32, LINE))
                    .corner_radius(12),
            )
            .show(ctx, |ui| {
                let width = if p.dialog == Dialog::Browse {
                    430.
                } else {
                    345.
                };
                ui.set_width((ctx.screen_rect().width() - 50.).clamp(180., width));
                ui.spacing_mut().item_spacing = vec2(7., 7.);
                ui.spacing_mut().interact_size.y = 28.;
                ui.visuals_mut().hyperlink_color = ICE;
                ui.visuals_mut().override_text_color = Some(HI);
                ui.visuals_mut().widgets.inactive.weak_bg_fill = LINE;
                let event = if p.dialog == Dialog::Browse {
                    p.list(ui)
                } else {
                    p.editor(ui)
                };
                if let Some(message) = p.error {
                    ui.colored_label(rgb(0xffb19c), message);
                }
                event
            });
        if dialog.should_close() {
            p.dialog = Dialog::Closed;
            return;
        }
        if let Some(action) = dialog.inner {
            p.error = None;
            if let Err(message) = self.preset_action(action) {
                self.presets.error = Some(message);
            }
        }
    }

    fn preset_action(&mut self, action: Action) -> Result<(), &'static str> {
        let p = &mut self.presets;
        match action {
            Action::Close => p.dialog = Dialog::Closed,
            Action::Browse => p.dialog = Dialog::Browse,
            Action::Import => p.import.open()?,
            Action::Export(i) => files::export(&p.library.items[i])?,
            Action::Starter => self.apply_preset(look::geometry_heaven()),
            Action::Load(i) => {
                let look = p.library.items[i].look;
                if p.library.current != Some(i) {
                    p.edit(|lib| lib.current = Some(i))?;
                }
                self.apply_preset(look);
            }
            Action::Duplicate(i) => {
                p.edit(|lib| lib.append(lib.items[i].clone()))?;
                p.expanded = None;
            }
            Action::Delete(i) => p.dialog = Dialog::Delete(i),
            Action::Update(i) => p.dialog = Dialog::Update(i),
            Action::Rename(i) => {
                p.dialog = Dialog::Rename(i);
                p.name.clone_from(&p.library.items[i].name);
                p.focus = true;
            }
            Action::Confirm => {
                match p.dialog {
                    Dialog::Delete(i) => p.edit(|lib| lib.delete(i))?,
                    Dialog::Update(i) => {
                        p.capture = Some((p.library.items[i].name.clone(), self.look, Some(i)));
                        return Ok(());
                    }
                    Dialog::Save | Dialog::Rename(_) => {
                        let name = p.name.trim().to_owned();
                        if name.is_empty() {
                            return Err("Enter a name.");
                        }
                        let index = if let Dialog::Rename(i) = p.dialog {
                            Some(i)
                        } else {
                            None
                        };
                        if p.library.used(&name, index) {
                            return Err("Choose a different name. That preset already exists.");
                        }
                        if let Some(i) = index {
                            p.edit(|lib| lib.items[i].name = name)?;
                        } else {
                            p.capture = Some((name, self.look, None));
                            return Ok(());
                        }
                    }
                    _ => {}
                }
                p.expanded = None;
                p.dialog = Dialog::Browse;
            }
        }
        Ok(())
    }
}
