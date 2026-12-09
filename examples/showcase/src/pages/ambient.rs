//! Interactive Ambient showcase page (Aura, Backdrop, Image Extraction, and Reactive Halo).

use egui::{
    pos2, vec2, Align, Align2, Color32, ColorImage, CornerRadius, CursorIcon, Frame, Id, Layout,
    Margin, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, Vec2,
};
use egui_twoui::prelude::*;

use crate::app::ShowcaseApp;

const AURA_SEEDS: [(&str, Color32); 5] = [
    ("Blue", Color32::from_rgb(0x38, 0x7A, 0xFF)),
    ("Teal", Color32::from_rgb(0x11, 0xA8, 0x5F)),
    ("Violet", Color32::from_rgb(0x7C, 0x5C, 0xFF)),
    ("Coral", Color32::from_rgb(0xE1, 0x4B, 0x6E)),
    // Raw neon yellow input demonstrates automatic 4-band HSB perceptual nudging.
    ("Amber", Color32::from_rgb(0xFF, 0xEA, 0x00)),
];

#[derive(Clone, Copy)]
struct ArtworkSpec {
    title: &'static str,
    artist: &'static str,
    c0: Color32,
    c1: Color32,
    c2: Color32,
}

const ARTWORKS: [ArtworkSpec; 3] = [
    ArtworkSpec {
        title: "Nocturne",
        artist: "M. Ito",
        c0: Color32::from_rgb(0x5B, 0x24, 0x3A),
        c1: Color32::from_rgb(0x9E, 0x3E, 0x68),
        c2: Color32::from_rgb(0x28, 0x16, 0x2A),
    },
    ArtworkSpec {
        title: "Deep Current",
        artist: "N. Park",
        c0: Color32::from_rgb(0x0E, 0x4A, 0x7A),
        c1: Color32::from_rgb(0x1B, 0x8C, 0x8F),
        c2: Color32::from_rgb(0x10, 0x22, 0x46),
    },
    ArtworkSpec {
        title: "Afterglow",
        artist: "S. Verma",
        c0: Color32::from_rgb(0x8E, 0x39, 0x1B),
        c1: Color32::from_rgb(0xC9, 0x5E, 0x32),
        c2: Color32::from_rgb(0x3A, 0x19, 0x2C),
    },
];

fn make_artwork_image(spec: ArtworkSpec) -> ColorImage {
    const N: usize = 64;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        let fy = y as f32 / (N - 1) as f32;
        for x in 0..N {
            let fx = x as f32 / (N - 1) as f32;
            let wave = ((fx * 3.8 + fy * 2.4).sin() * 0.5 + 0.5) * 0.75;
            let radial = 1.0 - (((fx - 0.38).hypot(fy - 0.35)) * 1.15).clamp(0.0, 1.0);
            let base = spec.c2.lerp_to_gamma(spec.c0, (fy * 0.8 + fx * 0.2).clamp(0.0, 1.0));
            let col = base.lerp_to_gamma(spec.c1, (wave * 0.45 + radial * 0.55).clamp(0.0, 1.0));
            rgba.extend_from_slice(&[col.r(), col.g(), col.b(), col.a()]);
        }
    }
    ColorImage::from_rgba_unmultiplied([N, N], &rgba)
}

fn cached_artwork(ctx: &egui::Context, idx: usize) -> (TextureHandle, AmbientPalette) {
    let key = Id::unique(("twoui_showcase_art", idx));
    if let Some(pair) = ctx.data(|d| d.get_temp::<(TextureHandle, AmbientPalette)>(key)) {
        return pair;
    }
    let spec = ARTWORKS[idx.min(ARTWORKS.len() - 1)];
    let img = make_artwork_image(spec);
    let pal = AmbientPalette::from_image(&img);
    let tex = ctx.load_texture(format!("ambient_art_{idx}"), img, TextureOptions::LINEAR);
    let pair = (tex, pal);
    ctx.data_mut(|d| d.insert_temp(key, pair.clone()));
    pair
}

impl ShowcaseApp {
    pub(crate) fn render_ambient_page(&mut self, ui: &mut Ui) {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let dark = theme.mode.is_dark();

        // 1. CardAura + 4-band HSB harmonizer
        SectionHeader::new("Aura").show(ui);
        let seed = AURA_SEEDS[self.ambient_aura_idx.min(AURA_SEEDS.len() - 1)].1;
        let harmonized = harmonize_primary_color(seed);
        let aura = CardAura::new(harmonized).bleed(26.0);

        let avail_w = ui.available_width().max(240.0);
        let card_size = vec2(avail_w, 152.0);
        let (card_rect, _) = ui.allocate_exact_size(card_size, Sense::hover());
        let card_r = CornerRadius::same(24);
        let icon_center = pos2(card_rect.center().x, card_rect.top() + 54.0);
        let aura = aura.icon_center(icon_center);

        if ui.is_rect_visible(card_rect) {
            aura.paint_behind(ui, card_rect, card_r);
            ui.painter().rect_filled(card_rect, card_r, p.surface);
            aura.paint_overlay(ui, card_rect, card_r);

            TwoUiIcon::Star.filled().paint(
                ui,
                Rect::from_center_size(icon_center, Vec2::splat(36.0)),
                harmonized,
            );

            let title_g = ui.painter().layout_no_wrap(
                AURA_SEEDS[self.ambient_aura_idx.min(AURA_SEEDS.len() - 1)]
                    .0
                    .to_owned(),
                font_id(ui, 18.0, TwoUiFontWeight::SemiBold),
                p.text_primary,
            );
            ui.painter().galley(
                pos2(card_rect.center().x - title_g.size().x * 0.5, card_rect.bottom() - 46.0),
                title_g,
                p.text_primary,
            );
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for (idx, (name, raw_col)) in AURA_SEEDS.iter().enumerate() {
                let col = harmonize_primary_color(*raw_col);
                let (dot_r, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                let resp = resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(*name);
                if resp.clicked() {
                    self.ambient_aura_idx = idx;
                }
                if ui.is_rect_visible(dot_r) {
                    ui.painter().circle_filled(dot_r.center(), 10.5, col);
                    if self.ambient_aura_idx == idx {
                        ui.painter().circle_stroke(
                            dot_r.center(),
                            13.0,
                            Stroke::new(2.0, p.text_primary),
                        );
                    }
                }
            }
        });

        ui.add_space(16.0);

        // 2. Full-Surface AmbientBackdrop scenes
        SectionHeader::new("Backdrop").show(ui);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            SubTabBar::new(
                "amb_scene_tabs",
                &["Timer", "Mood", "Music"],
                &mut self.ambient_scene_tab,
            )
            .show(ui);
            ui.twoui_checkbox(&mut self.ambient_drift, "Drift");
        });
        ui.add_space(10.0);

        let stage_w = ui.available_width().max(260.0);
        let stage_h = 264.0_f32;
        let (stage_rect, _) = ui.allocate_exact_size(vec2(stage_w, stage_h), Sense::hover());
        let stage_r = CornerRadius::same(26);
        let canvas_base = if dark {
            Color32::from_rgb(0x03, 0x03, 0x05)
        } else {
            Color32::from_rgb(0xF6, 0xF7, 0xFA)
        };
        ui.painter().rect_filled(stage_rect, stage_r, canvas_base);

        let mut stage_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(stage_rect)
                .layout(Layout::top_down(Align::Center)),
        );
        stage_ui.set_clip_rect(stage_rect);

        match self.ambient_scene_tab {
            0 => {
                let pal = AmbientPalette::from_colors(
                    Color32::from_rgb(0x7C, 0x5C, 0xFF),
                    Color32::from_rgb(0x2F, 0x58, 0xFF),
                );
                let mut bg = AmbientBackdrop::orbs(pal).corner_radius(stage_r);
                if self.ambient_drift {
                    bg = bg.drift(0.45, 0.055);
                }
                bg.paint(&stage_ui, stage_rect);

                stage_ui.add_space(56.0);
                stage_ui.label(
                    RichText::new("00 : 03 : 00")
                        .font(font_id(&stage_ui, 38.0, TwoUiFontWeight::Display))
                        .color(p.text_primary),
                );
                stage_ui.add_space(28.0);
                stage_ui.add(
                    TwoUiButton::primary("Start")
                        .min_size(vec2(108.0, 44.0))
                        .corner_radius(22),
                );
            }
            1 => {
                let pal = AmbientPalette::from_colors(
                    Color32::from_rgb(0xE6, 0x7E, 0x22),
                    Color32::from_rgb(0x11, 0xA8, 0x5F),
                );
                let mut bg = AmbientBackdrop::top_wash(pal).corner_radius(stage_r);
                if self.ambient_drift {
                    bg = bg.drift(0.35, 0.045);
                }
                bg.paint(&stage_ui, stage_rect);

                stage_ui.add_space(28.0);
                stage_ui.horizontal(|ui| {
                    let row_w = 244.0_f32;
                    let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                    ui.add_space(pad);
                    ui.spacing_mut().item_spacing.x = 16.0;
                    for (title, val, ring_col) in [
                        ("Energy", "78%", harmonize_primary_color(Color32::from_rgb(0x27, 0xAE, 0x60))),
                        ("Sleep", "41", harmonize_primary_color(Color32::from_rgb(0xE6, 0x5B, 0x17))),
                    ] {
                        let (cr, _) = ui.allocate_exact_size(vec2(114.0, 148.0), Sense::hover());
                        ui.painter().rect_filled(
                            cr,
                            CornerRadius::same(22),
                            p.surface.gamma_multiply(0.82),
                        );
                        let rc = pos2(cr.center().x, cr.center().y + 10.0);
                        ui.painter().circle_stroke(
                            rc,
                            30.0,
                            Stroke::new(5.5, p.progress_track),
                        );
                        ui.painter().circle_stroke(rc, 30.0, Stroke::new(5.5, ring_col));
                        ui.painter().text(
                            pos2(cr.left() + 14.0, cr.top() + 14.0),
                            Align2::LEFT_TOP,
                            title,
                            font_id(ui, 13.0, TwoUiFontWeight::Medium),
                            p.text_secondary,
                        );
                        ui.painter().text(
                            rc,
                            Align2::CENTER_CENTER,
                            val,
                            font_id(ui, 18.0, TwoUiFontWeight::SemiBold),
                            p.text_primary,
                        );
                    }
                });
            }
            _ => {
                let (tex, target_pal) = cached_artwork(ui.ctx(), self.ambient_music_idx);
                let pal = AmbientPalette::animate(
                    ui.ctx(),
                    Id::unique("twoui_showcase_music_pal"),
                    target_pal,
                    0.45,
                );
                let mut bg = AmbientBackdrop::artwork(pal).corner_radius(stage_r);
                if self.ambient_drift {
                    bg = bg.drift(0.35, 0.05);
                }
                bg.paint(&stage_ui, stage_rect);

                let spec = ARTWORKS[self.ambient_music_idx.min(ARTWORKS.len() - 1)];
                stage_ui.add_space(22.0);
                stage_ui.horizontal(|ui| {
                    let row_w = 248.0_f32;
                    let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                    ui.add_space(pad);
                    ui.spacing_mut().item_spacing.x = 14.0;
                    for idx in 0..ARTWORKS.len() {
                        let (t_thumb, _) = cached_artwork(ui.ctx(), idx);
                        let sz = if idx == self.ambient_music_idx { 84.0 } else { 68.0 };
                        let (tr, resp) = ui.allocate_exact_size(vec2(sz, sz), Sense::click());
                        let resp = resp
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(ARTWORKS[idx].title);
                        if resp.clicked() {
                            self.ambient_music_idx = idx;
                        }
                        ui.painter().image(
                            t_thumb.id(),
                            tr,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        if idx == self.ambient_music_idx {
                            ui.painter().rect_stroke(
                                tr,
                                CornerRadius::same(12),
                                Stroke::new(2.0, pal.primary),
                                StrokeKind::Inside,
                            );
                        }
                    }
                });

                stage_ui.add_space(12.0);
                stage_ui.label(
                    RichText::new(spec.title)
                        .font(font_id(&stage_ui, 17.0, TwoUiFontWeight::SemiBold))
                        .color(p.text_primary),
                );
                stage_ui.label(
                    RichText::new(spec.artist)
                        .font(font_id(&stage_ui, 13.0, TwoUiFontWeight::Regular))
                        .color(p.text_secondary),
                );
                stage_ui.add_space(8.0);
                stage_ui.horizontal(|ui| {
                    let row_w = 132.0_f32;
                    let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                    ui.add_space(pad);
                    ui.spacing_mut().item_spacing.x = 12.0;
                    if ui
                        .add(
                            TwoUiIconButton::new(TwoUiIcon::Back)
                                .size(36.0)
                                .icon_size(18.0),
                        )
                        .clicked()
                    {
                        self.ambient_music_idx = (self.ambient_music_idx + ARTWORKS.len() - 1) % ARTWORKS.len();
                    }
                    let play_icon = if self.ambient_playing {
                        TwoUiIcon::ControlPause
                    } else {
                        TwoUiIcon::ControlPlay
                    };
                    if ui
                        .add(
                            TwoUiIconButton::new(play_icon)
                                .size(38.0)
                                .icon_size(20.0)
                                .fill(p.primary)
                                .tint(p.on_primary),
                        )
                        .clicked()
                    {
                        self.ambient_playing = !self.ambient_playing;
                    }
                    if ui
                        .add(
                            TwoUiIconButton::new(TwoUiIcon::ChevronRight)
                                .size(36.0)
                                .icon_size(18.0),
                        )
                        .clicked()
                    {
                        self.ambient_music_idx = (self.ambient_music_idx + 1) % ARTWORKS.len();
                    }
                });
                let _ = tex;
            }
        }

        ui.add_space(18.0);

        // 3. ReactiveHalo Calculator Keypad
        SectionHeader::new("Reactive Halo").show(ui);
        let pad_bg = if dark {
            Color32::from_rgb(0x05, 0x05, 0x07)
        } else {
            p.surface
        };
        Frame::NONE
            .fill(pad_bg)
            .corner_radius(CornerRadius::same(26))
            .inner_margin(Margin::symmetric(20, 18))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let disp_w = 248.0_f32;
                    let (dr, _) = ui.allocate_exact_size(vec2(disp_w, 42.0), Sense::hover());
                    ui.painter().text(
                        pos2(dr.right() - 8.0, dr.center().y),
                        Align2::RIGHT_CENTER,
                        &self.calc_display,
                        font_id(ui, 30.0, TwoUiFontWeight::Display),
                        p.text_primary,
                    );
                    ui.add_space(10.0);

                    let digit_glow = harmonize_primary_color(Color32::from_rgb(0x14, 0xB8, 0x9A));
                    let clear_glow = p.functional_red;
                    let op_glow = harmonize_primary_color(Color32::from_rgb(0x2E, 0xCC, 0x71));

                    let rows = [
                        [("C", true, clear_glow), ("<", false, clear_glow), ("%", false, op_glow), ("/", false, op_glow)],
                        [("7", false, digit_glow), ("8", false, digit_glow), ("9", false, digit_glow), ("*", false, op_glow)],
                        [("4", false, digit_glow), ("5", false, digit_glow), ("6", false, digit_glow), ("-", false, op_glow)],
                        [("1", false, digit_glow), ("2", false, digit_glow), ("3", false, digit_glow), ("+", false, op_glow)],
                        [("+/-", false, digit_glow), ("0", false, digit_glow), (".", false, digit_glow), ("=", true, op_glow)],
                    ];

                    for row in rows {
                        ui.horizontal(|ui| {
                            let row_w = 4.0 * 54.0 + 3.0 * 10.0;
                            let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                            ui.add_space(pad);
                            ui.spacing_mut().item_spacing.x = 10.0;

                            for (lbl, accent_fill, halo_col) in row {
                                let (kr, resp) =
                                    ui.allocate_exact_size(vec2(54.0, 54.0), Sense::click());
                                let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                                let rr = CornerRadius::same(27);

                                if ui.is_rect_visible(kr) {
                                    let bg = if accent_fill && lbl == "=" {
                                        halo_col
                                    } else {
                                        p.surface_container
                                    };
                                    ui.painter().rect_filled(kr, rr, bg);
                                    ReactiveHalo::new(halo_col)
                                        .spread(15.0)
                                        .proximity_radius(92.0)
                                        .paint(ui, kr, rr, &resp);

                                    let fg = if accent_fill && lbl == "=" {
                                        p.on_primary
                                    } else if lbl == "C" || lbl == "<" {
                                        clear_glow
                                    } else if matches!(lbl, "/" | "*" | "-" | "+" | "%") {
                                        op_glow
                                    } else {
                                        p.text_primary
                                    };
                                    ui.painter().text(
                                        kr.center(),
                                        Align2::CENTER_CENTER,
                                        lbl,
                                        font_id(ui, 20.0, TwoUiFontWeight::Medium),
                                        fg,
                                    );
                                }

                                if resp.clicked() {
                                    self.apply_calc_key(lbl);
                                }
                            }
                        });
                        ui.add_space(10.0);
                    }
                });
            });

        ui.add_space(24.0);
    }

    fn apply_calc_key(&mut self, key: &str) {
        match key {
            "C" => {
                self.calc_display = "0".to_owned();
                self.calc_acc = None;
                self.calc_op = None;
                self.calc_reset_next = false;
            }
            "<" => {
                if !self.calc_reset_next {
                    self.calc_display.pop();
                    if self.calc_display.is_empty() || self.calc_display == "-" {
                        self.calc_display = "0".to_owned();
                    }
                }
            }
            "+/-" => {
                if self.calc_display != "0" {
                    if self.calc_display.starts_with('-') {
                        self.calc_display.remove(0);
                    } else {
                        self.calc_display.insert(0, '-');
                    }
                }
            }
            "%" => {
                if let Ok(v) = self.calc_display.parse::<f64>() {
                    self.calc_display = format_calc(v * 0.01);
                }
            }
            "." => {
                if self.calc_reset_next {
                    self.calc_display = "0.".to_owned();
                    self.calc_reset_next = false;
                } else if !self.calc_display.contains('.') {
                    self.calc_display.push('.');
                }
            }
            "/" | "*" | "-" | "+" => {
                let cur = self.calc_display.parse::<f64>().unwrap_or(0.0);
                if let (Some(acc), Some(op)) = (self.calc_acc, self.calc_op) {
                    if !self.calc_reset_next {
                        let res = eval_calc(acc, cur, op);
                        self.calc_display = format_calc(res);
                        self.calc_acc = Some(res);
                    }
                } else {
                    self.calc_acc = Some(cur);
                }
                self.calc_op = key.chars().next();
                self.calc_reset_next = true;
            }
            "=" => {
                let cur = self.calc_display.parse::<f64>().unwrap_or(0.0);
                if let (Some(acc), Some(op)) = (self.calc_acc, self.calc_op) {
                    let res = eval_calc(acc, cur, op);
                    self.calc_display = format_calc(res);
                }
                self.calc_acc = None;
                self.calc_op = None;
                self.calc_reset_next = true;
            }
            d => {
                if self.calc_reset_next || self.calc_display == "0" {
                    self.calc_display = d.to_owned();
                    self.calc_reset_next = false;
                } else if self.calc_display.len() < 12 {
                    self.calc_display.push_str(d);
                }
            }
        }
    }
}

fn eval_calc(a: f64, b: f64, op: char) -> f64 {
    match op {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => if b.abs() > 1e-12 { a / b } else { 0.0 },
        _ => b,
    }
}

fn format_calc(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_owned();
    }
    let s = format!("{:.6}", v);
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}
