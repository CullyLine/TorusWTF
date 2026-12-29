use super::*;
use crate::{
    analysis::{HINTS, SIGNALS},
    catalog::PRESETS,
    look::{Curve, Route, Target, BACKGROUNDS, CAMERAS, SLOTS, STYLES},
};
use Target::*;
mod layers_panel;

const CHOIR: [&str; 5] = ["All four", "Body 1", "Body 2", "Body 3", "Body 4"];

fn area(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_space(vec2(ui.available_width(), h)).1
}
fn section(ui: &mut Ui, name: &str) {
    let r = area(ui, 26.);
    mono(ui, r.left_center(), Align2::LEFT_CENTER, name, 11.5, ICE);
}
fn select(ui: &mut Ui, title: &str, index: &mut usize, list: &[&str]) {
    ui.push_id(title, |ui| {
        ui.horizontal(|ui| {
            ui.add_sized(
                [86., 27.],
                Label::new(RichText::new(title).color(HI)).halign(Align::LEFT),
            );
            ComboBox::from_id_salt("choice")
                .width(ui.available_width())
                .height(314.)
                .selected_text(RichText::new(list[*index]).color(HI))
                .show_ui(ui, |ui| {
                    for (i, name) in list.iter().enumerate() {
                        ui.selectable_value(index, i, *name);
                    }
                });
        });
    });
}
fn sliders(ui: &mut Ui, s: &mut Studio, keys: &[Target]) {
    for &key in keys {
        let (min, max, limit) = key.range();
        let value = key.knob(&mut s.look.knobs);
        let live = *key.knob(&mut s.engine.live);
        let routed = s
            .look
            .routes
            .iter()
            .flatten()
            .any(|r| r.enabled && r.target == key && r.petal_id().is_none());
        let suffix = match key {
            CameraSpeed | Speed | BackgroundSpeed | Zoom | SkyScale => "x",
            _ => "%",
        };
        let title = if key == CameraSpeed && s.look.camera == 4 {
            "Cinematic speed"
        } else {
            key.name()
        };
        slider(
            ui,
            title,
            value,
            min..=max,
            key.floor()..=limit,
            suffix,
            routed.then_some(live),
        );
    }
}

fn slider(
    ui: &mut Ui,
    name: &str,
    v: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    limits: std::ops::RangeInclusive<f32>,
    unit: &str,
    live: Option<f32>,
) {
    let (min, max) = range.into_inner();
    let (lo, hi) = limits.into_inner();
    let (scale, precision) = if unit == "%" { (100., 0) } else { (1., 2) };
    let r = area(ui, 35.);
    let (x, y) = (r.left(), r.top());
    label(ui, pos2(x, y + 11.), Align2::LEFT_CENTER, name, 13.5, HI);
    let mut display = *v * scale;
    if let Some(output) = live {
        let prefix = if name == "Threshold" { "In" } else { "→" };
        mono(
            ui,
            pos2(r.right() - 79., y + 11.),
            Align2::RIGHT_CENTER,
            &format!("{prefix} {:.*}{}", precision, output * scale, unit),
            11.,
            ICE,
        );
    }
    // put() advances its parent cursor to the supplied rect. Isolate the
    // editor so the next control stays below the full slider, not the number.
    let input = rect(r.right() - 72., y, 72., 23.);
    let mut editor = ui.new_child(UiBuilder::new().id_salt(name).max_rect(input));
    let resp = editor.put(
        input,
        DragValue::new(&mut display)
            .speed(0.01 * scale)
            .range(lo * scale..=hi * scale)
            .fixed_decimals(precision)
            .suffix(unit),
    );
    if resp.changed() {
        *v = (display / scale).clamp(lo, hi);
    }
    resp.on_hover_text(format!(
        "Double-click to type a value up to {:.*}{}",
        precision,
        hi * scale,
        unit
    ));
    let bar = rect(x + 4., y + 22., r.width() - 8., 17.);
    if let Some(t) = track(ui, bar, name, (*v - min) / (max - min), ICE) {
        *v = min + (max - min) * t;
    }
    if let Some(output) = live {
        let x = bar.left() + bar.width() * ((output - min) / (max - min)).clamp(0., 1.);
        ui.painter().vline(
            x,
            (bar.center().y - 5.)..=(bar.center().y + 5.),
            Stroke::new(2_f32, rgb(0xe5a0ff)),
        );
    }
}

impl Studio {
    pub(super) fn controls(&mut self, ui: &mut Ui, bounds: Rect) {
        let pad = 18.;
        let x = bounds.left() + pad;
        let len = bounds.width() - 2. * pad;
        let style = ui.style_mut();
        style.spacing.item_spacing = vec2(6., 5.);
        style.spacing.interact_size.y = 24.;
        style.visuals.widgets.inactive.bg_fill = HUD;
        style.visuals.widgets.inactive.weak_bg_fill = HUD;
        style.visuals.widgets.inactive.fg_stroke.color = HI;
        style.visuals.widgets.hovered.weak_bg_fill = LINE;
        style.visuals.selection.bg_fill = rgb(0x245654);
        style.visuals.override_text_color = Some(HI);
        style.spacing.scroll.bar_width = 6.;
        style.spacing.scroll.floating_width = 3.;
        style.spacing.scroll.dormant_handle_opacity = 0.45;
        let layered = self.look.layer_target().is_some();
        if self.tab == 3 && !layered {
            self.open_layers(false);
        }
        let mut tx = x;
        for (i, name, portion) in [
            (0, "Scene", 0.22),
            (3, "Layers", 0.236),
            (1, "Style", 0.20),
            (2, "Modulation", 0.344),
        ] {
            if i == 3 && !layered {
                continue;
            }
            let width = if layered {
                (len - 18.) * portion
            } else {
                (len - 12.) * if i == 2 { 0.412 } else { 0.294 }
            };
            if button(
                ui,
                rect(tx, bounds.top() + 13., width, 32.),
                name,
                "",
                name,
                self.tab == i,
            ) {
                self.open_layers(i == 3);
                self.tab = i;
            }
            tx += width + 6.;
        }
        let body = rect(
            x,
            bounds.top() + 53.,
            len + 11.,
            (bounds.height() - 114.).max(1.),
        );
        let mut inner = ui.new_child(UiBuilder::new().max_rect(body));
        inner.set_clip_rect(body.expand2(vec2(4., 0.)).intersect(bounds));
        ScrollArea::vertical()
            .id_salt((
                self.tab,
                self.editing_layer,
                self.look.scene,
                self.style_page,
                self.sky_edit,
            ))
            .auto_shrink([false, false])
            .show(&mut inner, |ui| {
                ui.set_width(len);
                match self.tab {
                    0 => self.scene_controls(ui),
                    1 => self.style_controls(ui),
                    3 => self.layer_controls(ui),
                    _ => self.modulation(ui),
                }
                ui.add_space(3.);
            });
        let bottom = bounds.bottom() - 49.;
        ui.painter()
            .hline(x..=x + len, bottom - 11., Stroke::new(1_f32, LINE));
        if button(
            ui,
            rect(x, bottom, len * 0.58, 37.),
            "Browse presets on this device",
            "Save",
            "My Presets",
            self.presets.is_open(),
        ) {
            self.presets.browse();
        }
        if button(
            ui,
            rect(x + len * 0.58 + 8., bottom, len * 0.42 - 8., 37.),
            "Save a new preset on this device",
            "",
            "+ Save",
            false,
        ) {
            self.presets.new_preset(&self.look);
        }
    }

    fn scene_controls(&mut self, ui: &mut Ui) {
        let head = area(ui, 26.);
        mono(
            ui,
            head.left_center(),
            Align2::LEFT_CENTER,
            "SCENE",
            11.5,
            ICE,
        );
        let reset = rect(head.right() - 78., head.top(), 78., 24.);
        let reset_action = press(ui, reset, "Reset look")
            .on_hover_text("Reset all scene, style and modulation settings to Cosmic Mandala");
        label(
            ui,
            reset.right_center(),
            Align2::RIGHT_CENTER,
            "Defaults",
            12.5,
            if reset_action.hovered() { ICE } else { DIM },
        );
        if reset_action.clicked() {
            self.look = Look::default();
            self.engine.clear_audio();
            self.editing_route = 0;
        }
        select(ui, "Visualizer", &mut self.look.scene, &SCENES);
        let r = area(ui, 29.);
        let x = r.left();
        let y = r.top();
        let len = r.width();
        let cw = (len - 5. * 8.) / 6.;
        for (i, (name, colors)) in PALETTES.iter().enumerate() {
            let r = rect(x + (cw + 8.) * i as f32, y, cw, 29.);
            let res = press(ui, r, name);
            if res.clicked() {
                self.look.palette = i;
            }
            if self.look.palette == i || res.hovered() {
                outline(ui, r, if self.look.palette == i { HI } else { DIM });
            }
            let part = r.shrink(4.);
            let gradient = colors.map(rgb);
            let mut mesh = Mesh::default();
            for (idx, color) in gradient.into_iter().enumerate() {
                let p = part.left() + (idx as f32) * part.width() * 0.5;
                mesh.colored_vertex(pos2(p, part.top()), color);
                mesh.colored_vertex(pos2(p, part.bottom()), color);
            }
            mesh.indices = vec![0, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 5];
            ui.painter().add(Shape::mesh(mesh));
            res.on_hover_text(*name);
        }

        if matches!(self.look.scene, look::MANDALA | look::LAVA) {
            ui.add_space(4.);
            self.spatial_controls(ui);
        }
        section(ui, "AUDIO RESPONSE");
        sliders(ui, self, &[Reaction, Intensity, Punch]);
        section(ui, "GEOMETRY");
        if self.look.scene == 6 {
            sliders(ui, self, &[WaveHeight]);
        }
        sliders(ui, self, &[Speed, Zoom, Twist, Particles]);
        ui.label(
            RichText::new("Double-click a number to go past the slider.")
                .size(12.)
                .color(DIM),
        );
    }
    fn spatial_controls(&mut self, ui: &mut Ui) {
        let lava = self.look.scene == look::LAVA;
        let classic = if lava {
            &mut self.look.classic_lava
        } else {
            &mut self.look.classic_mandala
        };
        let row = area(ui, 29.);
        let w = (row.width() - 12.) * 0.25;
        for (i, caption) in ["3D", "Classic"].iter().enumerate() {
            if button(
                ui,
                rect(row.left() + (w + 6.) * i as f32, row.top(), w, 29.),
                caption,
                "",
                caption,
                *classic == (i == 1),
            ) {
                *classic = i == 1;
            }
        }
        let action = rect(row.right() - 2. * w, row.top(), 2. * w, 29.);
        if lava {
            if button(
                ui,
                action,
                "Split all four voices, then draw them back  •  B",
                "",
                "Split choir   B",
                false,
            ) {
                *classic = false;
                self.engine.liquid.split(0);
            }
            if !*classic {
                self.lava_controls(ui);
            }
            return;
        }
        let flying = self.engine.flight.active();
        if button(
            ui,
            action,
            "Fly through all three crowns  •  D",
            "",
            if flying {
                "In flight"
            } else {
                "Fly through   D"
            },
            flying,
        ) {
            *classic = false;
            self.engine.flight.launch();
        }
        if *classic {
            return;
        }
        ui.horizontal(|ui| {
            let mut auto = !self.look.manual_flight;
            let toggle = ui.checkbox(&mut auto, "Auto flight");
            if toggle.on_hover_text("Cinematic and Dive cross the center at intervals. Turn off to cue each flight.").changed() {
                self.look.manual_flight = !auto;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("Drag the scene to orbit").color(DIM).size(12.));
            });
        });
        sliders(ui, self, &[Spacing, InnerFold, MiddleFold, OuterFold]);
        ui.label(RichText::new("Primary petals frame the center. Secondary petals bloom in between. Choose their signals in Layers.").color(DIM).size(12.));
    }
    fn lava_controls(&mut self, ui: &mut Ui) {
        let levels = self.engine.liquid.levels();
        let r = area(ui, 30.);
        let width = (r.width() - 18.) * 0.25;
        let [low, mid, high] = PALETTES[self.look.palette].1.map(rgb);
        let colors = [low, mid, high, low.lerp_to_gamma(high, 0.5)];
        for (i, color) in colors.into_iter().enumerate() {
            let name = CHOIR[i + 1];
            let tip = "Split this body using the Satellite droplets layer.";
            let x = r.left() + (width + 6.) * i as f32;
            let bar = rect(x, r.bottom() - 6., width, 3.);
            let meter = press(ui, rect(x, r.top(), width, r.height()), name).on_hover_text(tip);
            if meter.clicked() {
                self.engine.liquid.split(i + 1);
            }
            label(
                ui,
                pos2(x, r.top() + 10.),
                Align2::LEFT_CENTER,
                name,
                12.5,
                if meter.hovered() { color } else { HI },
            );
            ui.painter().rect_filled(bar, 1, LINE);
            ui.painter()
                .rect_filled(rect(x, bar.top(), width * levels[i], 3.), 1, color);
        }
        sliders(ui, self, &[Stretch, SplitForce, Cohesion]);
        ui.label(
            RichText::new("Tap a body to split it. Drag the scene to orbit.")
                .color(DIM)
                .size(12.),
        );
    }

    fn style_controls(&mut self, ui: &mut Ui) {
        let bar = area(ui, 31.);
        let mut left = bar.left();
        for (id, name, share) in [
            (0, "Screen", 0.28),
            (1, "Accents", 0.31),
            (2, "Background", 0.41),
        ] {
            let tab = rect(left, bar.top(), bar.width() * share, 29.);
            let response = press(ui, tab, name);
            if response.clicked() {
                self.style_page = id;
                self.sky_edit = None;
            }
            let current = self.style_page == id;
            label(
                ui,
                tab.center(),
                Align2::CENTER_CENTER,
                name,
                13.,
                if current {
                    ICE
                } else if response.hovered() {
                    HI
                } else {
                    DIM
                },
            );
            ui.painter().hline(
                tab.x_range(),
                tab.bottom(),
                Stroke::new(
                    if current { 2_f32 } else { 1_f32 },
                    if current { ICE } else { LINE },
                ),
            );
            left = tab.right();
        }
        if self.style_page == 2 {
            self.background_controls(ui);
            return;
        }
        if self.style_page == 1 {
            self.accents(ui);
            return;
        }
        section(ui, "SCREEN STYLE");
        select(ui, "Effect", &mut self.look.style, &STYLES);
        sliders(ui, self, &[Amount, Brightness, Glow, Hue]);
        section(ui, "CAMERA");
        select(ui, "Motion", &mut self.look.camera, &CAMERAS);
        if self.look.camera != 0 {
            sliders(ui, self, &[CameraSpeed, Travel, Recoil]);
        }
        section(ui, "SCENE CHANGES");
        select(
            ui,
            "Transition",
            &mut self.look.transition,
            &look::TRANSITIONS,
        );
        ui.label(
            RichText::new("Try the arrow keys to switch visualizers.")
                .size(12.)
                .color(DIM),
        );
    }

    fn accents(&mut self, ui: &mut Ui) {
        section(ui, "GLITCH");
        select(ui, "Type", &mut self.look.glitch_type, &look::GLITCHES);
        sliders(ui, self, &[Glitch]);
        let r = area(ui, 29.);
        let split = r.width() * 0.42;
        if button(
            ui,
            rect(r.left(), r.top(), split, 29.),
            "Preview a glitch",
            "Play",
            "Preview",
            false,
        ) {
            self.engine.effects.preview_glitch = 1.;
        }
        let existing = self.look.routes.iter().position(|s| {
            s.is_some_and(|r| r.target == Glitch && r.source == crate::analysis::BASS_IMPACT)
        });
        if button(
            ui,
            rect(r.left() + split + 6., r.top(), r.width() - split - 6., 29.),
            "Route strong bass hits to Glitch amount",
            "",
            if existing.is_some() {
                "Edit Bass Impact"
            } else {
                "+ Bass Impact"
            },
            existing.is_some(),
        ) {
            if let Some(i) = existing {
                self.editing_route = i;
                self.tab = 2;
            } else if let Some(i) = self.look.routes.iter().position(Option::is_none) {
                self.look.routes[i] = Some(look::bass_glitch());
                self.editing_route = i;
                self.notify("Bass Impact now triggers the glitch");
            } else {
                self.notify("All 12 routes are in use");
            }
        }
        section(ui, "MOTION");
        sliders(ui, self, &[Feedback, Shockwave]);
        let wave = area(ui, 26.);
        if button(
            ui,
            wave,
            "Send one shockwave across the image",
            "Play",
            "Preview shockwave",
            false,
        ) {
            self.engine.effects.preview_wave = true;
        }
        sliders(ui, self, &[TimeWarp]);
        ui.label(
            RichText::new("0% live   ·   100% freeze   ·   200% rewind")
                .size(12.)
                .color(DIM),
        );
        section(ui, "LIGHT & PARTICLES");
        sliders(ui, self, &[Defocus, Flash, Burst]);
    }

    fn modulation(&mut self, ui: &mut Ui) {
        let mandala = self.look.mandala_3d();
        let lava = self.look.lava_3d();
        let active = self.look.layer_target();
        let slots = &mut self.look.routes;
        if slots[self.editing_route].is_none() {
            self.editing_route = slots.iter().position(Option::is_some).unwrap_or(0);
        }
        let count = slots.iter().flatten().count();
        let head = area(ui, 32.);
        mono(
            ui,
            head.left_center(),
            Align2::LEFT_CENTER,
            &format!("ROUTES  {count} / {SLOTS}"),
            11.5,
            ICE,
        );
        if count < SLOTS
            && button(
                ui,
                rect(head.right() - 92., head.top(), 92., 30.),
                "Add route",
                "",
                "+ Add route",
                false,
            )
        {
            let i = slots.iter().position(Option::is_none).unwrap();
            slots[i] = Some(Route::new(3, Zoom, 0.18));
            self.editing_route = i;
        }
        for (i, r) in slots.iter_mut().enumerate() {
            if r.is_none() {
                continue;
            }
            ui.push_id(i, |ui| {
                let route = r.as_mut().unwrap();
                let row = area(ui, 30.);
                let edit = self.editing_route == i;
                ui.painter()
                    .rect_filled(row, 6, if edit { DARK } else { HUD });
                ui.put(
                    rect(row.left() + 5., row.top() + 2., 23., 26.),
                    Checkbox::without_text(&mut route.enabled),
                )
                .on_hover_text("Enable route");
                let pick = rect(row.left() + 30., row.top(), row.width() - 60., 30.);
                let mut text = format!("{}    /    {}", SIGNALS[route.source], route.target.name());
                if let Some(scene) = route.target.layer_scene() {
                    text = format!(
                        "{}    /    {}",
                        SIGNALS[route.source], PRESETS[scene].names[route.layer]
                    );
                } else if route.petal_id().is_some() {
                    text.push_str(&format!(" #{}", route.petal));
                } else if route.target == SplitChoir && route.voice > 0 {
                    text.push_str(&format!(" · {}", CHOIR[route.voice]));
                }
                let select_route = press(ui, pick, "Edit route");
                let select_route = if let Some(scene) = route.target.layer_scene() {
                    select_route.on_hover_text(SCENES[scene])
                } else {
                    select_route
                };
                if select_route.clicked() {
                    self.editing_route = i;
                }
                label(
                    ui,
                    pick.left_center(),
                    Align2::LEFT_CENTER,
                    &text,
                    13.,
                    if !route.enabled
                        || (route.target.layer_scene().is_some() && active != Some(route.target))
                    {
                        DIM
                    } else if edit {
                        ICE
                    } else {
                        HI
                    },
                );
                let del = rect(row.right() - 29., row.top(), 29., 30.);
                let remove = press(ui, del, "Delete route").on_hover_text("Delete route");
                label(
                    ui,
                    del.center(),
                    Align2::CENTER_CENTER,
                    "×",
                    18.,
                    if remove.hovered() { HI } else { DIM },
                );
                if remove.clicked() {
                    *r = None;
                }
            });
        }
        if let Some(r) = &mut slots[self.editing_route] {
            section(ui, "EDIT ROUTE");
            select(ui, "Signal", &mut r.source, &SIGNALS);
            ui.horizontal(|ui| {
                ui.add_sized([86., 27.], Label::new("Target").halign(Align::LEFT));
                ComboBox::from_id_salt("target")
                    .width(ui.available_width())
                    .height(320.)
                    .selected_text(r.target.name())
                    .show_ui(ui, |ui| {
                        // A single menu item opens scene and layer pickers. New
                        // assignments start on the scene being performed.
                        let layer_target = if r.target.layer_scene().is_some() {
                            r.target
                        } else {
                            PRESETS[self.look.scene].target
                        };
                        for &key in std::iter::once(&layer_target)
                            .chain(Target::KNOBS)
                            .chain(Target::EVENTS)
                        {
                            if key == NextScene || key == Reaction {
                                ui.separator();
                            }
                            if ui
                                .selectable_value(&mut r.target, key, key.name())
                                .changed()
                                && key.event()
                            {
                                r.release = 1.;
                            }
                        }
                    });
            });
            if let Some(mut scene) = r.target.layer_scene() {
                select(ui, "Scene", &mut scene, &SCENES);
                r.target = PRESETS[scene].target;
                select(ui, "Layer", &mut r.layer, &PRESETS[scene].names);
            }
            if r.target.crown().is_some() {
                select(
                    ui,
                    "Petal",
                    &mut r.petal,
                    &[
                        "All eight",
                        "Petal 1",
                        "Petal 2",
                        "Petal 3",
                        "Petal 4",
                        "Petal 5",
                        "Petal 6",
                        "Petal 7",
                        "Petal 8",
                    ],
                );
            }
            if r.target == SplitChoir {
                select(ui, "Body", &mut r.voice, &CHOIR);
            }
            if !r.target.event() {
                let mut idx = Curve::ALL.iter().position(|c| *c == r.curve).unwrap();
                select(
                    ui,
                    "Response",
                    &mut idx,
                    &["Linear", "Soft", "Sharp", "Gate", "Pulse"],
                );
                r.curve = Curve::ALL[idx];
                slider(ui, "Depth", &mut r.depth, -1.5..=1.5, -8.0..=8.0, "%", None);
            }
            if r.target.event() || matches!(r.curve, Curve::Gate | Curve::Pulse) {
                slider(
                    ui,
                    "Threshold",
                    &mut r.threshold,
                    0.01..=1.,
                    0.01..=1.,
                    "%",
                    None,
                );
            }
            slider(
                ui,
                if r.target.event() {
                    "Cooldown"
                } else {
                    "Release"
                },
                &mut r.release,
                0.0..=2.,
                0.0..=10.,
                " s",
                None,
            );
            let hint = match r.target {
                MandalaLayer if !mandala => "Choose Cosmic Mandala in 3D for this route.",
                ChoirLayer if !lava => "Choose Lava Choir in 3D for this route.",
                target if target.layer_scene().is_some() && active != Some(target) => "This route is active only while its scene is playing.",
                target if target.layer_scene().is_some() => "Depth adjusts the layer amount. Use Continuous to let this route control visibility from zero.",
                Stretch | SplitForce | Cohesion | SplitChoir if !lava => "Choose Lava Choir in 3D for this route.",
                SplitChoir => "Each rising edge splits the selected bodies. Allow time for the droplets to rejoin.",
                Spacing | InnerFold | MiddleFold | OuterFold | FlyThrough if !mandala => {
                    "Choose Cosmic Mandala in 3D for this route."
                }
                FlyThrough => {
                    "Triggers a flight on the rising edge. Further hits wait until the flight ends."
                }
                Amount if self.look.style == 0 => "Select an effect in Style to see this route.",
                CameraSpeed | Travel | NextShot | Recoil if self.look.camera == 0 => {
                    "Select a moving camera in Style to see this route."
                }
                WaveHeight if self.look.scene != 6 => {
                    "Select Volumetric Waveform to see this route."
                }
                BackgroundLight | BackgroundSpeed | SkyBase | SkyDust | SkyDetail | SkyScale | Density | Parallax | Rotation | Gravity if self.look.background == 0 => {
                    "Select a background in Style to see this route."
                }
                SkyBase | SkyDetail | SkyDust => "Adjusts the first, second or third layer of the current background.",
                Shockwave => "Use Pulse for an expanding ripple on each strong hit.",
                TimeWarp => "100% freezes the scene. 200% rewinds up to two seconds. Audio keeps playing.",
                Glitch => "Choose a glitch in Style → Accents. Try Bass Impact with a short Pulse.",
                _ if r.target.event() => "Fires once as the signal crosses the threshold.",
                _ if r.curve == Curve::Gate => "Holds above the threshold, then fades.",
                _ if r.curve == Curve::Pulse => "Each threshold crossing sends a single pulse.",
                _ => "Depth adds to the base. Use a negative value to pull it down.",
            };
            ui.label(RichText::new(hint).size(12.).color(DIM));
        }
        section(ui, "LIVE SIGNALS");
        ui.label(
            RichText::new(
                "Select a meter to set the signal. Voice and instrument labels are estimates.",
            )
            .size(12.)
            .color(DIM),
        );
        for row in 0..SIGNALS.len().div_ceil(2) {
            let bounds = area(ui, 26.);
            let w = (bounds.width() - 14.) * 0.5;
            for col in 0..2 {
                let i = row * 2 + col;
                if i == SIGNALS.len() {
                    break;
                }
                let r = rect(bounds.left() + (w + 14.) * col as f32, bounds.top(), w, 26.);
                let response = press(ui, r, SIGNALS[i]).on_hover_text(HINTS[i]);
                if response.clicked() {
                    slots[self.editing_route]
                        .get_or_insert(Route::new(i, Zoom, 0.18))
                        .source = i;
                }
                let v = self.engine.signals[i];
                let selected = slots[self.editing_route].is_some_and(|route| route.source == i);
                let color = if selected || response.hovered() {
                    ICE
                } else {
                    HI
                };
                label(ui, r.left_top(), Align2::LEFT_TOP, SIGNALS[i], 12.5, color);
                mono(
                    ui,
                    r.right_top(),
                    Align2::RIGHT_TOP,
                    &format!("{:02.0}", v * 100.),
                    11.,
                    DIM,
                );
                let bar = rect(r.left(), r.bottom() - 7., r.width(), 3.);
                ui.painter().rect_filled(bar, 1, LINE);
                ui.painter().rect_filled(
                    rect(bar.left(), bar.top(), bar.width() * v, 3.),
                    1,
                    if selected { ICE } else { rgb(0x938dfc) },
                );
            }
        }
    }
}
