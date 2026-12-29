//! A short mixer for playing live. Selecting a row opens just that
//! element's envelope, without putting 8 sets of sliders on the main page.
use super::*;
use crate::layers::{Layer, Mode};

const TINT: Color32 = Color32::from_rgb(191, 157, 255);
const GOLD: Color32 = Color32::from_rgb(255, 186, 114);

fn tint(mode: Mode) -> Color32 {
    match mode {
        Mode::Continuous => ICE,
        Mode::Reveal => TINT,
        Mode::Burst => GOLD,
    }
}

fn visible(ui: &Ui, r: Rect, layer: &mut Layer) {
    let on = layer.enabled;
    let response = press(ui, r, if on { "Mute layer" } else { "Enable layer" });
    if response.clicked() {
        layer.enabled = !on;
    }
    let eye = r.center();
    let color = if response.hovered() {
        HI
    } else if on {
        ICE
    } else {
        DIM
    };
    let stroke = Stroke::new(1.25_f32, color);
    for s in [-1., 1.] {
        ui.painter().add(Shape::line(
            (0..=12)
                .map(|i| {
                    let x = (i as f32 - 6.) / 6.;
                    eye + vec2(x * 8., s * 5. * (1. - x * x))
                })
                .collect(),
            stroke,
        ));
    }
    if on {
        ui.painter().circle_filled(eye, 2.35, color);
    } else {
        ui.painter()
            .line_segment([eye - vec2(7., -7.), eye + vec2(7., -7.)], stroke);
    }
}

fn mix_row(ui: &mut Ui, layer: &mut Layer, name: &str, presence: f32) -> (bool, bool) {
    let r = area(ui, 43.);
    let x = r.left();
    let y = r.top();
    let active = layer.enabled && layer.amount > 0.;
    let ink = if active { tint(layer.mode) } else { DIM };
    let pick = rect(x + 32., y, r.width() - 128., 42.);
    let edit = press(ui, pick, name).on_hover_text("Edit signal, amount and timing");
    ui.painter()
        .rect_filled(r, 7, if edit.hovered() { LINE } else { HUD });
    visible(ui, rect(x, y + 3., 31., 36.), layer);
    label(
        ui,
        pos2(pick.left() + 2., y + 12.),
        Align2::LEFT_CENTER,
        name,
        13.,
        if layer.enabled { HI } else { DIM },
    );
    let mode = layer.mode.name();
    let source = SIGNALS[layer.source];
    let summary = format!("{source}  ·  {mode}");
    label(
        ui,
        pos2(pick.left() + 2., y + 28.),
        Align2::LEFT_CENTER,
        &summary,
        11.5,
        if active { ink } else { DIM },
    );
    let bar = rect(pick.left() + 2., y + 39., pick.width() - 9., 2.);
    ui.painter().rect_filled(bar, 1, LINE);
    if layer.enabled && presence > 0. {
        ui.painter().rect_filled(
            rect(bar.left(), bar.top(), bar.width() * presence.min(1.), 2.),
            1,
            ink,
        );
    }

    let value = rect(r.right() - 93., y + 8., 54., 26.);
    let mut amount = layer.amount * 100.;
    let mut field = ui.new_child(UiBuilder::new().id_salt("mix").max_rect(value));
    let drag = field
        .put(
            value,
            DragValue::new(&mut amount)
                .suffix("%")
                .range(0.0..=200.0)
                .speed(0.6)
                .fixed_decimals(0),
        )
        .on_hover_text("Drag to mix, or double-click to enter up to 200%");
    if drag.changed() {
        layer.amount = amount * 0.01;
    }
    let play = rect(r.right() - 35., y + 5., 31., 32.);
    let audition = press(ui, play, "Preview layer").on_hover_text(if active {
        "Preview a full hit without audio"
    } else {
        "Enable this layer and raise its amount to preview"
    });
    if audition.hovered() {
        ui.painter().rect_filled(play, 6, LINE);
    }
    symbol(ui, play.center(), "Play", if active { ink } else { LINE });
    (edit.clicked(), active && audition.clicked())
}

fn envelope_controls(
    ui: &mut Ui,
    layer: &mut Layer,
    signals: &[f32; crate::analysis::COUNT],
    live: Option<f32>,
) {
    ui.add_space(3.);
    select(ui, "Signal", &mut layer.source, &SIGNALS);
    ui.label(RichText::new(HINTS[layer.source]).size(12.).color(DIM));
    let row = area(ui, 28.);
    let unit = (row.width() - 8.) / 10.;
    let mut left = row.left();
    for (mode, share) in [
        (Mode::Continuous, 4.),
        (Mode::Reveal, 3.),
        (Mode::Burst, 3.),
    ] {
        let box_ = rect(left, row.top(), unit * share, 28.);
        if button(ui, box_, mode.name(), "", mode.name(), layer.mode == mode) {
            layer.mode = mode;
        }
        left += box_.width() + 4.;
    }
    let info = match layer.mode {
        Mode::Continuous => "Always visible. The signal drives movement.",
        Mode::Reveal => "Appears above the threshold and fades back out.",
        Mode::Burst => "One pulse per crossing. It ends even on a held note.",
    };
    ui.label(RichText::new(info).size(12.).color(tint(layer.mode)));
    slider(
        ui,
        "Amount",
        &mut layer.amount,
        0.0..=1.,
        0.0..=2.,
        "%",
        live,
    );
    slider(
        ui,
        "Threshold",
        &mut layer.threshold,
        0.0..=1.,
        0.0..=1.,
        "%",
        Some(signals[layer.source]),
    );
    slider(
        ui,
        "Attack",
        &mut layer.attack,
        0.0..=1.,
        0.0..=3.,
        " s",
        None,
    );
    slider(
        ui,
        "Release",
        &mut layer.release,
        0.01..=3.,
        0.01..=10.,
        " s",
        None,
    );
}

impl Studio {
    pub(super) fn background_controls(&mut self, ui: &mut Ui) {
        let last = self.look.background;
        select(ui, "World", &mut self.look.background, &BACKGROUNDS);
        let bg = self.look.background;
        if last != bg {
            self.sky_edit = None;
        }
        if bg == 0 {
            ui.label(RichText::new("Choose a world to mix its three layers.").color(DIM));
            return;
        }
        let names = look::SKY_NAMES[bg];
        if let Some(i) = self.sky_edit {
            let bar = area(ui, 29.);
            let back = rect(bar.left(), bar.top(), 67., 29.);
            if button(ui, back, "All background layers", "", "‹ Back", false) {
                self.sky_edit = None;
                return;
            }
            label(
                ui,
                pos2(back.right() + 9., bar.center().y),
                Align2::LEFT_CENTER,
                names[i],
                13.,
                HI,
            );
            if button(
                ui,
                rect(bar.right() - 64., bar.top(), 64., 29.),
                "Restore layer defaults",
                "",
                "Reset",
                false,
            ) {
                self.look.skies[bg][i] = look::default_skies()[bg][i];
                self.engine.effects.sky_mixer.reset_layer(i);
            }
            let target = [SkyBase, SkyDetail, SkyDust][i];
            let routed = self
                .look
                .routes
                .iter()
                .flatten()
                .any(|r| r.enabled && r.target == target);
            let layer = &mut self.look.skies[bg][i];
            let row = area(ui, 28.);
            if button(
                ui,
                rect(row.left(), row.top(), 79., 28.),
                "Enable layer",
                "",
                if layer.enabled { "On" } else { "Off" },
                layer.enabled,
            ) {
                layer.enabled = !layer.enabled;
            }
            if button(
                ui,
                rect(row.right() - 113., row.top(), 113., 28.),
                "Preview layer",
                "Play",
                "Preview",
                false,
            ) {
                self.engine.effects.sky_preview = Some(i);
            }
            envelope_controls(
                ui,
                layer,
                &self.engine.signals,
                routed.then_some(*target.knob(&mut self.engine.live)),
            );
            let add = area(ui, 28.);
            if button(
                ui,
                add,
                "Route to the same slot in any world",
                "",
                "+ Modulate amount",
                false,
            ) {
                let source = layer.source;
                self.add_layer_route(i, target, source);
            }
            return;
        }
        sliders(ui, self, &[BackgroundLight, BackgroundSpeed]);
        section(ui, "BACKGROUND LAYERS");
        for (id, name) in names.into_iter().enumerate() {
            let presence = self.engine.effects.meters[id];
            let (edit, audition) = ui
                .push_id(("sky", bg, id), |ui| {
                    mix_row(ui, &mut self.look.skies[bg][id], name, presence)
                })
                .inner;
            if edit {
                self.sky_edit = Some(id);
            }
            if audition {
                self.engine.effects.sky_preview = Some(id);
            }
        }
        section(ui, "SPACE & MOTION");
        sliders(ui, self, &[Density, Parallax, SkyScale, Rotation, Gravity]);
        ui.label(
            RichText::new(
                "Gravity pushes particles out on kicks and pulls them back between beats.",
            )
            .size(12.)
            .color(DIM),
        );
    }

    pub(crate) fn open_layers(&mut self, active: bool) {
        self.tab = if active { 3 } else { 0 };
        self.editing_layer = None;
        self.engine.solo = None;
        self.engine.preview = None;
    }

    pub(super) fn layer_controls(&mut self, ui: &mut Ui) {
        let Some(target) = self.look.layer_target() else {
            return;
        };
        let scene = self.look.scene;
        let preset = &PRESETS[scene];
        let names = &preset.names;
        let defaults = &preset.defaults;
        if let Some((edited, id)) = self.editing_layer {
            if edited == scene {
                ui.push_id((scene, id), |ui| {
                    self.layer_detail(ui, id, names[id], defaults[id], target)
                });
                return;
            }
            // A scene cut can also come from a modulation route or shortcut.
            self.open_layers(true);
        }
        let r = area(ui, 26.);
        let choice = rect(r.left(), r.top(), r.width() - 100., 26.);
        let mut picker = ui.new_child(UiBuilder::new().max_rect(choice));
        ComboBox::from_id_salt("layer preset")
            .width(choice.width())
            .selected_text(RichText::new(SCENES[scene]).color(ICE))
            .show_ui(&mut picker, |ui| {
                for (i, name) in SCENES.iter().enumerate() {
                    ui.selectable_value(&mut self.look.scene, i, *name);
                }
            });
        if self.look.scene != scene {
            self.open_layers(self.look.layer_target().is_some());
            return;
        }
        let reset = rect(r.right() - 90., r.top(), 90., 25.);
        let restore = press(ui, reset, "Reset layers")
            .on_hover_text("Restore this scene’s eight layer settings");
        label(
            ui,
            r.right_center(),
            Align2::RIGHT_CENTER,
            "Reset layers",
            12.5,
            if restore.hovered() { ICE } else { DIM },
        );
        if restore.clicked() {
            *self.look.layers_mut() = *defaults;
            self.engine.reset_layers();
        }
        for (id, name) in names.iter().enumerate() {
            let presence = self.engine.presence[id];
            let (edit, audition) = ui
                .push_id((scene, id), |ui| {
                    mix_row(ui, &mut self.look.layers_mut()[id], name, presence)
                })
                .inner;
            if edit {
                self.editing_layer = Some((scene, id));
            }
            if audition {
                self.engine.preview = Some(id);
            }
        }
        ui.label(
            RichText::new("Select a name to edit. Drag a number to mix.")
                .size(12.)
                .color(DIM),
        );
    }

    fn layer_detail(&mut self, ui: &mut Ui, id: usize, name: &str, default: Layer, target: Target) {
        let header = area(ui, 28.);
        let back = rect(header.left(), header.top(), 72., 27.);
        if button(ui, back, "Back to all layers", "", "‹ Layers", false) {
            self.open_layers(true);
            return;
        }
        label(
            ui,
            pos2(back.right() + 10., header.center().y),
            Align2::LEFT_CENTER,
            name,
            14.,
            HI,
        );
        let reset = rect(header.right() - 48., header.top(), 48., 27.);
        let undo = press(ui, reset, "Reset this layer");
        label(
            ui,
            header.right_center(),
            Align2::RIGHT_CENTER,
            "Reset",
            12.5,
            if undo.hovered() { ICE } else { DIM },
        );
        if undo.clicked() {
            self.look.layers_mut()[id] = default;
            self.engine.reset_layer(id);
        }

        let routed = self
            .look
            .routes
            .iter()
            .flatten()
            .any(|r| r.enabled && r.target == target && r.layer == id);
        let layer = &mut self.look.layers_mut()[id];
        let tools = area(ui, 29.);
        let (x, y) = (tools.left(), tools.top());
        let w = (tools.width() - 12.) * 0.29;
        if button(
            ui,
            rect(x, y, w, 29.),
            "Enable layer",
            "",
            if layer.enabled { "On" } else { "Off" },
            layer.enabled,
        ) {
            layer.enabled = !layer.enabled;
            if !layer.enabled {
                self.engine.solo = None;
            }
        }
        let solo = self.engine.solo == Some(id);
        if button(
            ui,
            rect(x + w + 6., y, w, 29.),
            "Isolate this layer until you leave its editor",
            "",
            "Solo",
            solo,
        ) {
            if !solo && (!layer.enabled || (layer.amount == 0. && !routed)) {
                self.notify("Enable this layer and raise its amount to solo");
                return;
            }
            self.engine.solo = (!solo).then_some(id);
            if !solo {
                self.engine.preview = Some(id);
            }
        }
        if button(
            ui,
            rect(x + 2. * w + 12., y, tools.width() - 2. * w - 12., 29.),
            "Preview one hit",
            "Play",
            "Preview",
            false,
        ) {
            if !layer.enabled || layer.amount == 0. {
                self.notify("Enable the layer and raise its amount to preview");
                return;
            }
            self.engine.preview = Some(id);
        }
        envelope_controls(
            ui,
            layer,
            &self.engine.signals,
            routed.then_some(self.engine.layer_amounts[id]),
        );
        let add = area(ui, 28.);
        if button(
            ui,
            add,
            "Create a modulation route for this amount",
            "",
            "+ Modulate amount",
            false,
        ) {
            let source = layer.source;
            self.add_layer_route(id, target, source);
        }
    }

    fn add_layer_route(&mut self, id: usize, target: Target, source: usize) {
        let Some(index) = self.look.routes.iter().position(Option::is_none) else {
            self.notify("All 12 routes are in use. Remove one in Modulation first.");
            return;
        };
        self.look.routes[index] = Some(Route {
            layer: id,
            ..Route::new(source, target, 0.5)
        });
        self.editing_route = index;
        self.open_layers(false);
        self.tab = 2;
    }
}
