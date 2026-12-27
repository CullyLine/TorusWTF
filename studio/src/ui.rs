use super::*;
use crate::look::{PALETTES, SCENES};
use std::f32::consts::TAU;

pub const BG: Color32 = Color32::from_rgb(11, 13, 21);
const LINE: Color32 = Color32::from_rgb(37, 41, 55);
const HUD: Color32 = Color32::from_rgb(18, 21, 32);
const HI: Color32 = Color32::from_rgb(235, 241, 254);
const DIM: Color32 = Color32::from_rgb(153, 162, 187);
const ICE: Color32 = Color32::from_rgb(109, 235, 222);
const DARK: Color32 = Color32::from_rgb(9, 34, 37);

fn rgb(num: u32) -> Color32 {
    Color32::from_rgb((num >> 16) as u8, (num >> 8) as u8, num as u8)
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn label(ui: &Ui, p: Pos2, anchor: Align2, t: &str, size: f32, c: Color32) {
    ui.painter()
        .text(p, anchor, t, FontId::proportional(size), c);
}
fn mono(ui: &Ui, p: Pos2, anchor: Align2, t: &str, size: f32, c: Color32) {
    ui.painter().text(p, anchor, t, FontId::monospace(size), c);
}
fn outline(ui: &Ui, r: Rect, c: Color32) {
    ui.painter()
        .rect_stroke(r, 8, Stroke::new(1.0_f32, c), StrokeKind::Inside);
}
fn press(ui: &Ui, r: Rect, name: &str) -> Response {
    let res = ui
        .interact(r, ui.id().with(name), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    if res.has_focus() {
        outline(ui, r.expand(2.), ICE);
    }
    res
}
fn symbol(ui: &Ui, o: Pos2, k: &str, c: Color32) {
    let paint = ui.painter();
    let s = Stroke::new(1.55_f32, c);
    let line = |path: &[(f32, f32)]| {
        paint.add(Shape::line(
            path.iter().map(|&(x, y)| o + vec2(x, y)).collect(),
            s,
        ));
    };
    match k {
        "File" => {
            line(&[
                (-8., 6.),
                (-8., -6.),
                (-2., -6.),
                (0., -4.),
                (8., -4.),
                (8., 6.),
                (-8., 6.),
            ]);
            line(&[(-7., -1.), (7., -1.)]);
        }
        "Mic" => {
            paint.rect_stroke(
                Rect::from_center_size(o - vec2(0., 3.), vec2(6., 11.)),
                3,
                s,
                StrokeKind::Middle,
            );
            line(&[
                (-6., -1.),
                (-6., 1.),
                (-4., 4.),
                (0., 5.),
                (4., 4.),
                (6., 1.),
                (6., -1.),
            ]);
            line(&[(0., 5.), (0., 8.)]);
        }
        "System" => {
            paint.rect_stroke(
                Rect::from_center_size(o - vec2(0., 1.), vec2(16., 11.)),
                2,
                s,
                StrokeKind::Middle,
            );
            line(&[(-4., 8.), (4., 8.)]);
            line(&[(0., 5.), (0., 8.)]);
        }
        "Play" => {
            paint.add(Shape::convex_polygon(
                vec![o + vec2(-4., -7.), o + vec2(7., 0.), o + vec2(-4., 7.)],
                c,
                Stroke::NONE,
            ));
        }
        "Pause" => {
            for x in [-3., 3.] {
                paint.rect_filled(Rect::from_center_size(o + vec2(x, 0.), vec2(3., 13.)), 1, c);
            }
        }
        "Stop" => {
            paint.rect_filled(Rect::from_center_size(o, vec2(12., 12.)), 2, c);
        }
        "Full" => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    line(&[(x * 3., y * 7.), (x * 7., y * 7.), (x * 7., y * 3.)]);
                }
            }
        }
        "Photo" => {
            line(&[
                (-8., 6.),
                (-8., -4.),
                (-4., -4.),
                (-2., -7.),
                (2., -7.),
                (4., -4.),
                (8., -4.),
                (8., 6.),
                (-8., 6.),
            ]);
            paint.circle_stroke(o, 3., s);
        }
        "Controls" => {
            for (y, x) in [(-5., -3.), (0., 4.), (5., -1.)] {
                line(&[(-8., y), (8., y)]);
                paint.circle_filled(o + vec2(x, y), 2.3, c);
            }
        }
        "Save" => line(&[
            (-5., 8.),
            (-5., -7.),
            (5., -7.),
            (5., 8.),
            (0., 4.),
            (-5., 8.),
        ]),
        "Volume" | "Mute" => {
            line(&[
                (-8., -3.),
                (-5., -3.),
                (-1., -7.),
                (-1., 7.),
                (-5., 3.),
                (-8., 3.),
                (-8., -3.),
            ]);
            if k == "Volume" {
                line(&[(3., -3.), (4., 0.), (3., 3.)]);
                line(&[(6., -6.), (8., 0.), (6., 6.)]);
            } else {
                line(&[(3., -2.), (7., 2.)]);
                line(&[(7., -2.), (3., 2.)]);
            }
        }
        _ => {}
    }
}
fn button(ui: &Ui, r: Rect, name: &str, icon: &str, caption: &str, selected: bool) -> bool {
    let response = press(ui, r, name);
    let hover = response.hovered();
    let fill = if selected {
        DARK
    } else if hover {
        LINE
    } else {
        HUD
    };
    let text = if selected {
        ICE
    } else if hover {
        Color32::WHITE
    } else {
        HI
    };
    ui.painter().rect_filled(r, 8, fill);
    outline(ui, r, if selected { rgb(0x32615f) } else { LINE });
    let x = if caption.is_empty() {
        r.center().x
    } else {
        r.left() + 19.
    };
    symbol(ui, pos2(x, r.center().y), icon, text);
    if !caption.is_empty() {
        if icon.is_empty() {
            label(ui, r.center(), Align2::CENTER_CENTER, caption, 13., text);
        } else {
            label(
                ui,
                pos2(x + 15., r.center().y),
                Align2::LEFT_CENTER,
                caption,
                13.,
                text,
            );
        }
    }
    response.on_hover_text(name).clicked()
}

fn track(ui: &Ui, r: Rect, name: &str, t: f32, c: Color32) -> Option<f32> {
    let res = ui
        .interact(r, ui.id().with(name), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    res.widget_info(|| WidgetInfo::slider(true, t as f64, name));
    let mut change = None;
    if (res.clicked() || res.dragged()) && res.interact_pointer_pos().is_some() {
        change = res
            .interact_pointer_pos()
            .map(|p| ((p.x - r.left()) / r.width()).clamp(0., 1.));
    }
    if res.has_focus() {
        if ui.input(|i| i.key_pressed(Key::ArrowUp)) {
            change = Some((t + 0.025).min(1.));
        }
        if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
            change = Some((t - 0.025).max(0.));
        }
    }
    let paint = ui.painter();
    let y = r.center().y;
    let x = r.left() + r.width() * change.unwrap_or(t).clamp(0., 1.);
    paint.rect_filled(rect(r.left(), y - 1.75, r.width(), 3.5), 2, rgb(0x323848));
    paint.rect_filled(rect(r.left(), y - 1.75, x - r.left(), 3.5), 2, c);
    let radius = if res.hovered() || res.dragged() || res.has_focus() {
        6.5
    } else {
        4.5
    };
    paint.circle_filled(pos2(x, y), radius, HI);
    change
}
fn clock(seconds: f32) -> String {
    let s = seconds as u32;
    format!("{}:{:02}", s / 60, s % 60)
}
fn glyph(ui: &Ui, o: Pos2, kind: usize, r: f32, c: Color32) {
    for j in 0..6 {
        let phase = j as f32 * TAU / 6.;
        let points = (0..=80)
            .map(|i| {
                let a = i as f32 * TAU / 80.;
                let (b, k) = match kind {
                    1 => (a, 0.82 + 0.22 * (5. * a + phase * 0.48).sin()),
                    2 => (a + phase, 0.7 + 0.33 * (a + 0.9).sin()),
                    _ => (a, 0.87 + 0.17 * (a * 2. + phase).sin()),
                };
                o + vec2(b.cos(), b.sin() * if kind == 0 { 0.72 } else { 0.88 }) * k * r
            })
            .map(|p| o + emath::Rot2::from_angle(-0.52) * (p - o))
            .collect();
        ui.painter().add(Shape::line(
            points,
            Stroke::new(1.0_f32, c.gamma_multiply(0.75)),
        ));
    }
}

impl Studio {
    pub(super) fn draw(&mut self, ui: &mut Ui, signal: [f32; 4]) {
        let bounds = ui.max_rect();
        let (w, h) = (bounds.width(), bounds.height());
        let compact = w < 740.;
        // Creation can happen before the host knows the actual canvas size.
        if self.last_compact != Some(compact) {
            self.panel = !compact;
            self.last_compact = Some(compact);
        }
        let clean = self.focus || self.capture.is_some();
        let sidebar = if self.panel && !clean {
            w.min(286.)
        } else {
            0.
        };
        let top = if clean { 0. } else { 64. };
        let bottom = if clean { 0. } else { 76. };
        let stage = rect(
            0.,
            top,
            if compact { w } else { w - sidebar },
            (h - top - bottom).max(1.),
        );
        let ppp = ui.ctx().pixels_per_point();
        let l = self.look;
        let params = render::Frame {
            screen: [
                stage.width() * ppp,
                stage.height() * ppp,
                self.motion,
                self.clock,
            ],
            audio: signal,
            tuning: [l.zoom, l.twist, l.glow, l.scene as f32],
            colors: PALETTES[l.palette].1.map(|num| {
                let c = rgb(num);
                [
                    c.r() as f32 / 255.,
                    c.g() as f32 / 255.,
                    c.b() as f32 / 255.,
                    1.,
                ]
            }),
        };
        ui.painter()
            .add(eframe::egui_wgpu::Callback::new_paint_callback(
                stage, params,
            ));
        if clean {
            if self.capture.is_none() && press(ui, stage, "Show controls").clicked() {
                if self.fullscreen {
                    self.toggle_fullscreen(ui.ctx());
                } else {
                    self.focus = false;
                }
            }
            return;
        }
        self.header(ui, w);
        self.player(ui, w, h - 38.);
        if sidebar > 0. {
            let area = rect(w - sidebar, top, sidebar, stage.height());
            ui.painter().rect_filled(area, 0, BG);
            ui.painter()
                .vline(area.left(), area.y_range(), Stroke::new(1.0_f32, LINE));
            let mut inner = ui.new_child(UiBuilder::new().max_rect(area));
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(&mut inner, |ui| {
                    let origin = ui.cursor().min;
                    let height = stage.height().clamp(510., 690.);
                    ui.set_min_size(vec2(sidebar - 10., height));
                    self.controls(ui, origin, sidebar, height);
                });
        }
        if !compact || !self.panel {
            let y = stage.bottom() - 30.;
            let o = pos2(23., y);
            mono(
                ui,
                o,
                Align2::LEFT_CENTER,
                &format!("0{}  /  03", self.look.scene + 1),
                12.,
                ICE,
            );
            label(
                ui,
                o + vec2(80., 0.),
                Align2::LEFT_CENTER,
                SCENES[l.scene],
                15.,
                HI,
            );
            if stage.width() > 264. {
                let b = rect(stage.right() - 52., y - 17., 34., 34.);
                if button(ui, b, "Full screen  •  F", "Full", "", false) {
                    self.toggle_fullscreen(ui.ctx());
                }
                if button(
                    ui,
                    b.translate(vec2(-42., 0.)),
                    "Save PNG  •  S",
                    "Photo",
                    "",
                    false,
                ) {
                    self.capture(ui.ctx());
                }
            }
        }
        if let Some(msg) = self
            .notice
            .as_ref()
            .filter(|n| n.1 > self.clock)
            .map(|v| &v.0)
            .or(self.state.error.as_ref())
        {
            let r = rect(14., top + 12., (w - 28.).min(430.), 52.);
            ui.painter().rect_filled(r, 8, HUD);
            outline(ui, r, LINE);
            let galley =
                ui.painter()
                    .layout(msg.clone(), FontId::proportional(13.), HI, r.width() - 28.);
            ui.painter()
                .with_clip_rect(r)
                .galley(r.center() - galley.size() * 0.5, galley, HI);
        }
    }

    fn header(&mut self, ui: &Ui, w: f32) {
        let tiny = w < 600.;
        glyph(ui, pos2(34., 32.), 0, 18., ICE);
        label(ui, pos2(60., 30.), Align2::LEFT_CENTER, "torus", 26., HI);
        if w >= 800. {
            mono(ui, pos2(136., 34.), Align2::LEFT_CENTER, "STUDIO", 11., DIM);
        }
        let last = w - 56.;
        if button(
            ui,
            rect(last, 14., 36., 36.),
            "Toggle controls",
            "Controls",
            "",
            self.panel,
        ) {
            self.panel = !self.panel;
        }
        let system = if cfg!(target_arch = "wasm32") {
            "Tab audio"
        } else {
            "System"
        };
        let mut right = last - 12.;
        for (cmd, ico, title, name, selected, width) in [
            (
                Command::System,
                "System",
                system,
                "Capture device or tab audio",
                self.state.source == Source::System,
                108.,
            ),
            (
                Command::Mic,
                "Mic",
                "Mic",
                "Use microphone",
                self.state.source == Source::Mic,
                78.,
            ),
            (
                Command::Open,
                "File",
                "Open audio",
                "Open local audio",
                self.state.source == Source::File,
                119.,
            ),
        ] {
            let width = if tiny { 36. } else { width };
            if button(
                ui,
                rect(right - width, 14., width, 36.),
                name,
                ico,
                if tiny { "" } else { title },
                selected,
            ) {
                self.act(if selected && ico != "File" {
                    Command::Stop
                } else {
                    cmd
                });
            }
            right -= width + 8.;
        }
        ui.painter().hline(0.0..=w, 63., Stroke::new(1.0_f32, LINE));
    }

    fn controls(&mut self, ui: &Ui, start: Pos2, width: f32, height: f32) {
        let x = start.x + 20.;
        let len = width - 40.;
        let end = x + len;
        let mut y = start.y + 27.;
        let shades = PALETTES[self.look.palette].1.map(rgb);
        mono(ui, pos2(x, y), Align2::LEFT_CENTER, "SCENE", 12., DIM);
        let rr = rect(end - 53., y - 12., 54., 24.);
        let res = press(ui, rr, "Reset all settings");
        label(
            ui,
            rr.right_center(),
            Align2::RIGHT_CENTER,
            "Reset",
            13.,
            if res.hovered() { HI } else { DIM },
        );
        if res.clicked() {
            self.look = Look::default();
        }
        y += 22.;
        let cell = (len - 16.) / 3.;
        for (i, title) in SCENES.iter().enumerate() {
            let r = rect(x + i as f32 * (cell + 8.), y, cell, 78.);
            let res = press(ui, r, title);
            if res.clicked() {
                self.look.scene = i;
            }
            let active = self.look.scene == i;
            ui.painter().rect_filled(
                r,
                8,
                if active {
                    DARK
                } else if res.hovered() {
                    LINE
                } else {
                    HUD
                },
            );
            outline(ui, r, if active { ICE } else { LINE });
            glyph(ui, pos2(r.center().x, y + 27.), i, 18., shades[i]);
            label(
                ui,
                pos2(r.center().x, y + 60.),
                Align2::CENTER_CENTER,
                title,
                13.,
                if active { ICE } else { HI },
            );
        }
        y += 105.;
        mono(ui, pos2(x, y), Align2::LEFT_CENTER, "PALETTE", 12., DIM);
        label(
            ui,
            pos2(end, y),
            Align2::RIGHT_CENTER,
            PALETTES[self.look.palette].0,
            13.,
            HI,
        );
        y += 19.;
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
        y += 52.;
        ui.painter().hline(x..=end, y, Stroke::new(1.0_f32, LINE));
        y += 28.;
        let step = (height - 326.) / 5.;
        let l = &mut self.look;
        for (name, v, min, max) in [
            ("Reactivity", &mut l.reaction, 0., 2.),
            ("Speed", &mut l.speed, 0., 2.),
            ("Zoom", &mut l.zoom, 0.65, 1.6),
            ("Twist", &mut l.twist, 0., 1.),
            ("Glow", &mut l.glow, 0., 1.),
        ] {
            label(ui, pos2(x, y), Align2::LEFT_CENTER, name, 14., HI);
            let value = if matches!(name, "Speed" | "Zoom") {
                format!("{v:.2}x")
            } else {
                format!("{:.0}%", *v * 100.)
            };
            mono(ui, pos2(end, y), Align2::RIGHT_CENTER, &value, 12., DIM);
            if let Some(t) = track(
                ui,
                rect(x + 3., y + 7., len - 6., 21.),
                name,
                (*v - min) / (max - min),
                ICE,
            ) {
                *v = min + (max - min) * t;
            }
            y += step;
        }
        let bottom = start.y + height - 57.;
        let saved = self.favorite == Some(self.look);
        if button(
            ui,
            rect(x, bottom, len * 0.58, 37.),
            "Save on this device",
            "Save",
            if saved { "Saved" } else { "Save look" },
            saved,
        ) {
            if look::save(&self.look).is_some() {
                self.favorite = Some(self.look);
                self.notify("Look saved on this device");
            } else {
                self.notify("Local storage unavailable");
            }
        }
        if button(
            ui,
            rect(x + len * 0.58 + 8., bottom, len * 0.42 - 8., 37.),
            "Restore saved look",
            "",
            "Restore",
            false,
        ) {
            if let Some(l) = self.favorite {
                self.look = l;
            } else {
                self.notify("Save a look first");
            }
        }
    }

    fn player(&mut self, ui: &Ui, w: f32, y: f32) {
        ui.painter()
            .hline(0.0..=w, y - 38., Stroke::new(1.0_f32, LINE));
        let s = self.state.clone();
        let live = matches!(s.source, Source::Mic | Source::System);
        let play = if live {
            "Stop"
        } else if s.playing {
            "Pause"
        } else {
            "Play"
        };
        let o = pos2(42., y);
        let res = press(ui, Rect::from_center_size(o, vec2(46., 46.)), play);
        ui.painter()
            .circle_filled(o, 21., if res.hovered() { HI } else { ICE });
        symbol(ui, o, play, DARK);
        if res.clicked() {
            self.play();
        }
        let demo = s.source == Source::None;
        let name = if demo { "Play demo" } else { &s.name };
        let limit = (w * 0.24).clamp(100., 225.);
        let name_rect = rect(74., y - 23., limit, 46.);
        let mut text = name
            .chars()
            .take((limit / 8.2) as usize)
            .collect::<String>();
        if text.len() < name.len() {
            text.push('…');
        }
        label(ui, pos2(76., y - 9.), Align2::LEFT_CENTER, &text, 15., HI);
        mono(
            ui,
            pos2(76., y + 12.),
            Align2::LEFT_CENTER,
            if demo {
                "DEMO AUDIO"
            } else if live {
                "LIVE INPUT"
            } else if s.playing {
                "PLAYING"
            } else {
                "PAUSED"
            },
            10.,
            DIM,
        );
        if press(ui, name_rect, "Playback")
            .on_hover_text(name)
            .clicked()
        {
            self.play();
        }
        let left = limit + 90.;
        let right = if w > 640. && !live { w - 184. } else { w - 28. };
        if !live && !demo && w > 850. {
            // Meter the analyzed signal before the output gain, even when muted.
            for (i, &energy) in self.analyser.bars.iter().enumerate() {
                let x = w * 0.40 + (i as f32 - 17.5) * 4.;
                let height = 2.0 + energy * 22.0;
                let color = if energy < 0.03 { LINE } else { ICE };
                ui.painter()
                    .rect_filled(rect(x, 32. - height * 0.5, 2., height), 1, color);
            }
        }
        if live || demo {
            let space = (right - left).min(340.);
            let dx = space / 36.;
            for (i, b) in self.analyser.bars.iter().enumerate() {
                let v = if live { *b } else { 0. };
                let pt = pos2((right + left - space) * 0.5 + dx * (i as f32 + 0.5), y);
                ui.painter().rect_filled(
                    Rect::from_center_size(pt, vec2((dx * 0.5).max(1.), 3. + v * 34.)),
                    2,
                    if live { ICE } else { rgb(0x444959) },
                );
            }
        } else if right - left > 115. {
            mono(
                ui,
                pos2(left, y),
                Align2::LEFT_CENTER,
                &clock(s.position),
                12.,
                HI,
            );
            mono(
                ui,
                pos2(right, y),
                Align2::RIGHT_CENTER,
                &clock(s.duration),
                12.,
                DIM,
            );
            if s.duration > 0. {
                if let Some(t) = track(
                    ui,
                    rect(left + 54., y - 14., right - left - 108., 28.),
                    "Seek",
                    s.position / s.duration,
                    ICE,
                ) {
                    self.act(Command::Seek(t * s.duration));
                }
            }
        }
        if w > 640. && !live {
            let vr = rect(w - 155., y - 16., 32., 32.);
            let v = if self.volume > 0. { "Volume" } else { "Mute" };
            symbol(ui, vr.center(), v, DIM);
            let change = if press(ui, vr, "Toggle mute").clicked() {
                Some(if self.volume > 0. {
                    0.
                } else {
                    self.unmuted_volume
                })
            } else {
                track(
                    ui,
                    rect(w - 112., y - 12., 84., 24.),
                    "Output volume",
                    self.volume,
                    DIM,
                )
            };
            if let Some(vol) = change {
                if vol > 0. {
                    self.unmuted_volume = vol;
                }
                self.volume = vol;
                self.act(Command::Volume(vol));
            }
        }
    }
}
