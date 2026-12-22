//! Interactive Ambient Lighting Engine & Wallpaper Extraction sandbox page.

use std::path::PathBuf;
use std::sync::mpsc;

use egui::{
    Align, Color32, ColorImage, CornerRadius, Event, Id, Key, Layout, Margin, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, vec2,
};
use egui_twoui::prelude::*;

use crate::{app::ShowcaseApp, data::ACCENT_PRESETS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuiltinWallpaper {
    Aurora,
    Sunset,
    Botanical,
    Glacier,
    CitrusTest,
}

impl BuiltinWallpaper {
    const ALL: [Self; 5] = [
        Self::Aurora,
        Self::Sunset,
        Self::Botanical,
        Self::Glacier,
        Self::CitrusTest,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Aurora => "Aurora",
            Self::Sunset => "Sunset",
            Self::Botanical => "Botanical",
            Self::Glacier => "Glacier",
            Self::CitrusTest => "Glare Guard",
        }
    }
}

struct CachedWallpaper {
    label: String,
    texture: TextureHandle,
    palette: AmbientPalette,
}

struct PendingImageLoad {
    label: String,
    rx: mpsc::Receiver<Result<(String, ColorImage, AmbientPalette), String>>,
}

pub(crate) struct AmbientSandboxState {
    pub(crate) stage_tab: usize, // 0: Orbs, 1: Top Wash, 2: Card Aura, 3: Key Halo
    pub(crate) selected_builtin: BuiltinWallpaper,
    pub(crate) custom_loaded: Option<CachedWallpaper>,
    pending_load: Option<PendingImageLoad>,
    pub(crate) builtins: Vec<Option<CachedWallpaper>>,
    pub(crate) path_input: String,
    pub(crate) path_field_focused: bool,
    pub(crate) error_message: Option<String>,

    // Editable backdrop state derived from active palette & preset
    pub(crate) custom_orbs: Vec<AmbientOrb>,
    pub(crate) selected_orb_idx: usize,
    pub(crate) intensity: f32,
    pub(crate) specular_sheen: f32,
    pub(crate) radius_scale: f32,
    pub(crate) harmonize_enabled: bool,
    pub(crate) active_palette: AmbientPalette,

    // Functional Key Halo mini-calculator state
    pub(crate) calc_display: String,
    pub(crate) calc_accum: f64,
    pub(crate) calc_pending_op: Option<char>,
    pub(crate) calc_fresh_entry: bool,
}

impl Default for AmbientSandboxState {
    fn default() -> Self {
        let seed_palette = AmbientPalette::from_seed(Color32::from_rgb(56, 122, 255));
        let default_backdrop = AmbientBackdrop::from_palette(&seed_palette, AmbientPreset::DualOrbs, true);
        Self {
            stage_tab: 0,
            selected_builtin: BuiltinWallpaper::Aurora,
            custom_loaded: None,
            pending_load: None,
            builtins: Vec::new(),
            path_input: String::new(),
            path_field_focused: false,
            error_message: None,
            custom_orbs: default_backdrop.orbs,
            selected_orb_idx: 0,
            intensity: 1.0,
            specular_sheen: 0.18,
            radius_scale: 1.0,
            harmonize_enabled: true,
            active_palette: seed_palette,
            calc_display: String::from("0"),
            calc_accum: 0.0,
            calc_pending_op: None,
            calc_fresh_entry: true,
        }
    }
}

impl AmbientSandboxState {
    pub(crate) fn ensure_builtins(&mut self, ctx: &egui::Context) {
        if self.builtins.len() == BuiltinWallpaper::ALL.len() {
            return;
        }
        self.builtins.clear();
        for kind in BuiltinWallpaper::ALL {
            let img = generate_procedural_wallpaper(kind, 128, 84);
            let palette = AmbientPalette::from_image(&img);
            let texture = ctx.load_texture(
                format!("twoui_amb_wp_{:?}", kind),
                img,
                TextureOptions::LINEAR,
            );
            self.builtins.push(Some(CachedWallpaper {
                label: kind.label().to_owned(),
                texture,
                palette,
            }));
        }
        self.apply_active_source(ctx.global_style().visuals.dark_mode);
    }

    fn apply_active_source(&mut self, dark_mode: bool) {
        let palette = if let Some(custom) = &self.custom_loaded {
            custom.palette.clone()
        } else {
            let idx = BuiltinWallpaper::ALL
                .iter()
                .position(|&k| k == self.selected_builtin)
                .unwrap_or(0);
            self.builtins
                .get(idx)
                .and_then(|o| o.as_ref())
                .map(|c| c.palette.clone())
                .unwrap_or_default()
        };
        self.active_palette = palette;
        self.sync_preset_orbs(dark_mode);
    }

    fn sync_preset_orbs(&mut self, dark_mode: bool) {
        let preset = match self.stage_tab {
            1 => AmbientPreset::TopWash,
            2 => AmbientPreset::CardAura,
            _ => AmbientPreset::DualOrbs,
        };
        let effective_palette = if self.harmonize_enabled {
            self.active_palette.clone()
        } else {
            raw_unharmonized_palette(&self.active_palette)
        };
        let bd = AmbientBackdrop::from_palette(&effective_palette, preset, dark_mode);
        self.custom_orbs = bd.orbs;
        self.selected_orb_idx = self.selected_orb_idx.min(self.custom_orbs.len().saturating_sub(1));
    }

    fn poll_pending_load(&mut self, ctx: &egui::Context) {
        let Some(pending) = &self.pending_load else {
            return;
        };
        match pending.rx.try_recv() {
            Ok(Ok((name, tex_img, palette))) => {
                let texture = ctx.load_texture("twoui_amb_custom_wp", tex_img, TextureOptions::LINEAR);
                self.custom_loaded = Some(CachedWallpaper {
                    label: name,
                    texture,
                    palette,
                });
                self.error_message = None;
                self.pending_load = None;
                self.apply_active_source(ctx.global_style().visuals.dark_mode);
            }
            Ok(Err(err)) => {
                self.error_message = Some(err);
                self.pending_load = None;
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.error_message = Some("Image loader worker exited unexpectedly".to_owned());
                self.pending_load = None;
            }
        }
    }

    fn spawn_decode_job(
        &mut self,
        ctx: &egui::Context,
        label: String,
        loader: impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static,
    ) {
        let (tx, rx) = mpsc::channel();
        let name_for_thread = label.clone();
        self.pending_load = Some(PendingImageLoad {
            label: label.clone(),
            rx,
        });
        self.error_message = None;
        ctx.request_repaint();

        std::thread::spawn(move || {
            let result = (|| {
                let bytes = loader()?;
                let dyn_img = image::load_from_memory(&bytes)
                    .map_err(|err| format!("Unsupported image ({name_for_thread}): {err}"))?;
                let rgba_img = dyn_img.to_rgba8();
                let (w, h) = rgba_img.dimensions();
                if w == 0 || h == 0 {
                    return Err(format!("Empty image: {name_for_thread}"));
                }
                let color_img =
                    ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba_img.as_raw());
                let palette = AmbientPalette::from_image(&color_img);
                let preview = dyn_img
                    .resize_to_fill(160, 104, image::imageops::FilterType::Triangle)
                    .to_rgba8();
                let (pw, ph) = preview.dimensions();
                let tex_img =
                    ColorImage::from_rgba_unmultiplied([pw as usize, ph as usize], preview.as_raw());
                Ok((name_for_thread, tex_img, palette))
            })();
            let _ = tx.send(result);
        });
    }

    fn load_image_bytes(&mut self, ctx: &egui::Context, name: &str, bytes: &[u8]) {
        let owned = bytes.to_vec();
        self.spawn_decode_job(ctx, name.to_owned(), move || Ok(owned));
    }

    fn load_image_path(&mut self, ctx: &egui::Context, raw_path: &str) {
        let trimmed = raw_path.trim().trim_matches('"');
        if trimmed.is_empty() {
            self.error_message = Some("Enter an image path or drop a file".to_owned());
            return;
        }
        let path = PathBuf::from(trimmed);
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("wallpaper")
            .to_owned();
        self.spawn_decode_job(ctx, name, move || {
            std::fs::read(&path).map_err(|err| format!("Cannot read file: {err}"))
        });
    }

    fn press_calc_key(&mut self, key: &str) {
        match key {
            "C" => {
                self.calc_display = String::from("0");
                self.calc_accum = 0.0;
                self.calc_pending_op = None;
                self.calc_fresh_entry = true;
            }
            "<-" => {
                if self.calc_fresh_entry || self.calc_display.len() <= 1 {
                    self.calc_display = String::from("0");
                    self.calc_fresh_entry = true;
                } else {
                    self.calc_display.pop();
                }
            }
            "+" | "-" | "*" | "/" => {
                let val: f64 = self.calc_display.parse().unwrap_or(0.0);
                if let Some(op) = self.calc_pending_op {
                    self.calc_accum = eval_calc(self.calc_accum, op, val);
                    self.calc_display = format_calc(self.calc_accum);
                } else {
                    self.calc_accum = val;
                }
                self.calc_pending_op = key.chars().next();
                self.calc_fresh_entry = true;
            }
            "=" => {
                let val: f64 = self.calc_display.parse().unwrap_or(0.0);
                if let Some(op) = self.calc_pending_op.take() {
                    let result = eval_calc(self.calc_accum, op, val);
                    self.calc_accum = result;
                    self.calc_display = format_calc(result);
                }
                self.calc_fresh_entry = true;
            }
            "." => {
                if self.calc_fresh_entry {
                    self.calc_display = String::from("0.");
                    self.calc_fresh_entry = false;
                } else if !self.calc_display.contains('.') {
                    self.calc_display.push('.');
                }
            }
            digit => {
                if self.calc_fresh_entry || self.calc_display == "0" {
                    self.calc_display = digit.to_owned();
                    self.calc_fresh_entry = false;
                } else if self.calc_display.len() < 12 {
                    self.calc_display.push_str(digit);
                }
            }
        }
    }
}

impl ShowcaseApp {
    pub(crate) fn render_ambient_page(&mut self, ui: &mut Ui) {
        let dark_mode = ui.style().visuals.dark_mode;
        self.ambient.ensure_builtins(ui.ctx());
        self.ambient.poll_pending_load(ui.ctx());

        // Handle dropped image files onto the window.
        let dropped = ui.ctx().input(|i| i.raw.dropped_files.clone());
        if let Some(file) = dropped.first() {
            let name = file
                .path()
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("dropped")
                .to_owned();
            match file.bytes() {
                Ok(bytes) if !bytes.is_empty() => {
                    self.ambient.load_image_bytes(ui.ctx(), &name, &bytes);
                }
                _ => {
                    let path_str = file.path().display().to_string();
                    if !path_str.is_empty() {
                        self.ambient.load_image_path(ui.ctx(), &path_str);
                    }
                }
            }
        }

        SectionHeader::new("Wallpaper Palette").show(ui);
        let mut clicked_builtin: Option<BuiltinWallpaper> = None;
        let mut clear_custom = false;
        let mut trigger_reset = false;
        let mut trigger_apply = false;
        let mut applied_accent_choice = Color32::TRANSPARENT;

        CardSection::new()
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 12.0;

                // Wallpaper selector thumbnails (built-in + optional loaded file).
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                    let custom_active = self.ambient.custom_loaded.is_some();
                    let tiles: Vec<(BuiltinWallpaper, egui::TextureId, String, bool)> =
                        BuiltinWallpaper::ALL
                            .iter()
                            .enumerate()
                            .filter_map(|(idx, &kind)| {
                                self.ambient.builtins.get(idx).and_then(|o| o.as_ref()).map(|c| {
                                    (
                                        kind,
                                        c.texture.id(),
                                        c.label.clone(),
                                        !custom_active && self.ambient.selected_builtin == kind,
                                    )
                                })
                            })
                            .collect();
                    for (kind, tex_id, label, is_selected) in tiles {
                        if wallpaper_tile(ui, tex_id, &label, is_selected).clicked() {
                            clicked_builtin = Some(kind);
                        }
                    }

                    if let Some(custom) = &self.ambient.custom_loaded {
                        if wallpaper_tile(ui, custom.texture.id(), &custom.label, true)
                            .on_hover_text("Click to remove custom wallpaper")
                            .clicked()
                        {
                            clear_custom = true;
                        }
                    }
                });

                // Path input + drop indicator.
                let is_hovering_file = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
                let mut submit_path = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let field_w = (ui.available_width() - 96.0).max(160.0);
                    let tf_resp = ui
                        .allocate_ui(vec2(field_w, 44.0), |ui| {
                            TwoUiTextField::new("amb_wp_path", &mut self.ambient.path_input)
                                .placeholder(if is_hovering_file {
                                    "Drop image to extract palette"
                                } else {
                                    "Image path (PNG, JPG, WebP) or drop file"
                                })
                                .clearable(true)
                                .show(ui)
                        })
                        .inner;
                    self.ambient.path_field_focused = tf_resp.focused;
                    if tf_resp.submitted || ui.add(TwoUiButton::contained("Load")).clicked() {
                        submit_path = true;
                    }
                });
                if submit_path {
                    let path = self.ambient.path_input.clone();
                    self.ambient.load_image_path(ui.ctx(), &path);
                }

                if let Some(pending) = &self.ambient.pending_load {
                    ui.horizontal(|ui| {
                        ui.add(TwoUiSpinner::indeterminate(SpinnerSize::Small));
                        ui.label(
                            RichText::new(format!("Loading {}...", pending.label))
                                .size(12.5)
                                .color(theme_from_ui(ui).palette.text_muted),
                        );
                    });
                }

                if let Some(err) = &self.ambient.error_message {
                    let err_color = theme_from_ui(ui).palette.functional_red;
                    ui.label(RichText::new(err).size(12.5).color(err_color));
                }

                // Raw vs Harmonized swatches + Apply to App action.
                let theme = theme_from_ui(ui);
                let muted = theme.palette.text_muted;
                let ap = &self.ambient.active_palette;
                applied_accent_choice = if self.ambient.harmonize_enabled {
                    ap.accent_color(dark_mode)
                } else {
                    ap.seed
                };

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(14.0, 8.0);

                    swatch_pair(ui, "Raw", &ap.raw_swatches, muted);
                    swatch_pair(ui, "Harmonized", &ap.harmonized_swatches, muted);
                    swatch_pair(
                        ui,
                        "Polarity",
                        &[ap.tone.primary_dark, ap.tone.primary_light],
                        muted,
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(TwoUiButton::outline("Reset")).clicked() {
                            trigger_reset = true;
                        }
                        if ui.add(TwoUiButton::primary("Apply to App")).clicked() {
                            trigger_apply = true;
                        }
                    });
                });
            });

        if clear_custom {
            self.ambient.custom_loaded = None;
            self.ambient.apply_active_source(dark_mode);
        }
        if let Some(kind) = clicked_builtin {
            self.ambient.custom_loaded = None;
            self.ambient.selected_builtin = kind;
            self.ambient.error_message = None;
            self.ambient.apply_active_source(dark_mode);
        }
        if trigger_reset {
            self.custom_accent = ACCENT_PRESETS[self.accent_index].1;
            self.sync_theme(ui.ctx());
            self.toast.show_message(ui.ctx(), "Restored default accent", 1.5);
        }
        if trigger_apply {
            self.custom_accent = applied_accent_choice;
            self.sync_theme(ui.ctx());
            self.toast.show_message(ui.ctx(), "Applied wallpaper accent", 1.5);
        }

        SectionHeader::new("Stage").show(ui);
        let prev_tab = self.ambient.stage_tab;
        CardSection::new()
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                SubTabBar::new(
                    "ambient_stage_tabs",
                    &["Orbs", "Top Wash", "Card Aura", "Key Halo"],
                    &mut self.ambient.stage_tab,
                )
                .show(ui);
            });

        if self.ambient.stage_tab != prev_tab && self.ambient.stage_tab < 3 {
            self.ambient.sync_preset_orbs(dark_mode);
        }

        ui.add_space(6.0);
        match self.ambient.stage_tab {
            0 | 1 => self.render_ambient_orb_stage(ui, dark_mode),
            2 => self.render_card_aura_stage(ui, dark_mode),
            _ => self.render_key_halo_stage(ui, dark_mode),
        }

        if self.ambient.stage_tab < 3 {
            self.render_ambient_controls(ui, dark_mode);
        }
    }

    fn build_stage_backdrop(&self) -> AmbientBackdrop {
        let scaled_orbs = self
            .ambient
            .custom_orbs
            .iter()
            .map(|o| {
                AmbientOrb::new(
                    o.center,
                    o.radius * self.ambient.radius_scale,
                    o.color,
                    o.intensity,
                )
            })
            .collect();
        AmbientBackdrop::from_orbs(scaled_orbs)
            .with_intensity(self.ambient.intensity)
            .with_specular_sheen(self.ambient.specular_sheen)
    }

    fn render_ambient_orb_stage(&mut self, ui: &mut Ui, dark_mode: bool) {
        let theme = theme_from_ui(ui);
        let surface_bg = if dark_mode {
            Color32::from_rgb(8, 9, 13)
        } else {
            theme.palette.surface
        };
        let stage_w = ui.available_width().max(260.0);
        let stage_h = 310.0;
        let (stage_rect, _) = ui.allocate_exact_size(vec2(stage_w, stage_h), Sense::hover());
        let rounding = CornerRadius::same(26);

        ui.painter().rect_filled(stage_rect, rounding, surface_bg);
        let backdrop = self.build_stage_backdrop();
        backdrop.paint_transitioned(
            ui,
            Id::unique("ambient_stage_backdrop"),
            stage_rect,
            rounding,
        );

        // Draggable orb anchor handles on stage.
        for idx in 0..self.ambient.custom_orbs.len() {
            let orb_center = self.ambient.custom_orbs[idx].center;
            let orb_color = self.ambient.custom_orbs[idx].color;
            let pos = Pos2::new(
                stage_rect.min.x + orb_center.x * stage_rect.width(),
                stage_rect.min.y + orb_center.y * stage_rect.height(),
            );
            let handle_rect = Rect::from_center_size(pos, vec2(26.0, 26.0));
            let resp = apply_interactive_cursor(
                ui.interact(
                    handle_rect,
                    Id::unique(("ambient_orb_drag", idx)),
                    Sense::drag().union(Sense::click()),
                ),
                true,
            );
            if resp.drag_started() || resp.clicked() {
                self.ambient.selected_orb_idx = idx;
            }
            if resp.dragged() {
                let next_pos = pos + resp.drag_delta();
                let nx = ((next_pos.x - stage_rect.min.x) / stage_rect.width().max(1.0))
                    .clamp(0.04, 0.96);
                let ny = ((next_pos.y - stage_rect.min.y) / stage_rect.height().max(1.0))
                    .clamp(0.04, 0.96);
                self.ambient.custom_orbs[idx].center = Pos2::new(nx, ny);
            }
            if resp.has_focus() {
                let step = 0.03;
                let mut dx = 0.0f32;
                let mut dy = 0.0f32;
                ui.input(|i| {
                    if i.key_pressed(Key::ArrowLeft) {
                        dx -= step;
                    }
                    if i.key_pressed(Key::ArrowRight) {
                        dx += step;
                    }
                    if i.key_pressed(Key::ArrowUp) {
                        dy -= step;
                    }
                    if i.key_pressed(Key::ArrowDown) {
                        dy += step;
                    }
                });
                if dx != 0.0 || dy != 0.0 {
                    let c = &mut self.ambient.custom_orbs[idx].center;
                    c.x = (c.x + dx).clamp(0.04, 0.96);
                    c.y = (c.y + dy).clamp(0.04, 0.96);
                }
            }

            let selected = self.ambient.selected_orb_idx == idx;
            let outer_contrast = if selected {
                theme.palette.primary_high
            } else {
                theme.palette.outline
            };
            let inner_contrast = contrast_foreground(orb_color);
            ui.painter()
                .circle_filled(pos, if selected { 9.0 } else { 7.0 }, orb_color);
            ui.painter().circle_stroke(
                pos,
                if selected { 10.0 } else { 8.0 },
                Stroke::new(1.5, inner_contrast),
            );
            ui.painter().circle_stroke(
                pos,
                if selected { 12.0 } else { 10.0 },
                Stroke::new(1.8, outer_contrast),
            );
            if resp.has_focus() {
                paint_focus_ring(
                    ui,
                    Rect::from_center_size(pos, vec2(22.0, 22.0)),
                    CornerRadius::same(11),
                    &theme.palette,
                );
            }
        }
    }

    fn render_card_aura_stage(&mut self, ui: &mut Ui, dark_mode: bool) {
        let theme = theme_from_ui(ui);
        let stage_bg = if dark_mode {
            Color32::from_rgb(7, 8, 12)
        } else {
            theme.palette.round_and_bg
        };
        let stage_w = ui.available_width().max(260.0);
        let (stage_rect, _) = ui.allocate_exact_size(vec2(stage_w, 290.0), Sense::hover());
        ui.painter()
            .rect_filled(stage_rect, CornerRadius::same(26), stage_bg);

        let card_rect = Rect::from_center_size(
            stage_rect.center(),
            vec2((stage_rect.width() - 48.0).min(420.0), 196.0),
        );
        let card_round = CornerRadius::same(26);
        let card_bg = if dark_mode {
            self.ambient.active_palette.tone.tint_surface_dark
        } else {
            self.ambient.active_palette.tone.tint_surface_light
        };

        ui.painter().rect_filled(card_rect, card_round, card_bg);
        paint_card_aura(
            ui.painter(),
            ui.ctx(),
            card_rect,
            card_round,
            &self.ambient.active_palette,
            dark_mode,
            self.ambient.intensity,
        );

        let accent = self.ambient.active_palette.accent_color(dark_mode);
        let title_pos = Pos2::new(card_rect.min.x + 24.0, card_rect.max.y - 54.0);
        ui.painter().text(
            title_pos,
            egui::Align2::LEFT_TOP,
            "Smart Ambient",
            font_id(ui, 20.0, TwoUiFontWeight::SemiBold),
            theme.palette.text_primary,
        );
        ui.painter().text(
            Pos2::new(card_rect.max.x - 24.0, card_rect.max.y - 48.0),
            egui::Align2::RIGHT_TOP,
            format!("Aura x{:.2}", self.ambient.intensity),
            font_id(ui, 13.0, TwoUiFontWeight::Medium),
            theme.palette.text_muted,
        );
        let emblem_rect = Rect::from_center_size(
            Pos2::new(card_rect.center().x, card_rect.center().y - 16.0),
            vec2(48.0, 48.0),
        );
        let emblem_resp = apply_interactive_cursor(
            ui.interact(
                emblem_rect,
                Id::unique("ambient_card_aura_emblem"),
                Sense::click(),
            ),
            true,
        )
        .on_hover_text("Click to cycle aura intensity");
        if emblem_resp.clicked() {
            self.ambient.intensity = if self.ambient.intensity < 0.85 {
                1.0
            } else if self.ambient.intensity < 1.2 {
                1.35
            } else {
                0.65
            };
        }
        ui.painter().circle_filled(
            emblem_rect.center(),
            22.0,
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 64),
        );
        ui.painter().circle_stroke(
            emblem_rect.center(),
            22.0,
            Stroke::new(1.5, accent),
        );
        TwoUiIcon::EdgeLight.paint(
            ui,
            Rect::from_center_size(emblem_rect.center(), vec2(22.0, 22.0)),
            accent,
        );
        if emblem_resp.has_focus() {
            paint_focus_ring(ui, emblem_rect, CornerRadius::same(24), &theme.palette);
        }
    }

    fn render_key_halo_stage(&mut self, ui: &mut Ui, dark_mode: bool) {
        if !self.ambient.path_field_focused {
            let events = ui.input(|i| i.events.clone());
            for ev in events {
                if let Event::Text(text) = ev {
                    for ch in text.chars() {
                        match ch {
                            '0'..='9' | '.' | '+' | '-' | '*' | '/' | '=' => {
                                let mut buf = [0u8; 4];
                                self.ambient.press_calc_key(ch.encode_utf8(&mut buf));
                            }
                            'c' | 'C' => self.ambient.press_calc_key("C"),
                            _ => {}
                        }
                    }
                }
            }
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                self.ambient.press_calc_key("=");
            } else if ui.input(|i| i.key_pressed(Key::Backspace)) {
                self.ambient.press_calc_key("<-");
            } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                self.ambient.press_calc_key("C");
            }
        }
        let theme = theme_from_ui(ui);
        let board_bg = if dark_mode {
            Color32::from_rgb(8, 9, 12)
        } else {
            theme.palette.surface
        };

        CardSection::new()
            .fill(board_bg)
            .inner_margin(Margin::symmetric(20, 18))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let display_w = ui.available_width().min(300.0);
                    let display_rect = ui
                        .allocate_exact_size(vec2(display_w, 56.0), Sense::hover())
                        .0;
                    ui.painter().text(
                        Pos2::new(display_rect.max.x - 8.0, display_rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        &self.ambient.calc_display,
                        font_id(ui, 32.0, TwoUiFontWeight::Medium),
                        theme.palette.text_primary,
                    );

                    ui.add_space(10.0);

                    let accent = self.ambient.active_palette.accent_color(dark_mode);
                    let red_role = harmonize_accent(Color32::from_rgb(244, 92, 92));
                    let op_role = accent;
                    let digit_role = if self.ambient.harmonize_enabled {
                        self.ambient.active_palette.secondary
                    } else {
                        accent
                    };

                    let rows: [[&str; 4]; 5] = [
                        ["C", "<-", "/", "*"],
                        ["7", "8", "9", "-"],
                        ["4", "5", "6", "+"],
                        ["1", "2", "3", "="],
                        ["0", ".", " ", " "],
                    ];

                    let key_size = 58.0;
                    let gap = 12.0;

                    for (r_idx, row) in rows.iter().enumerate() {
                        ui.allocate_ui(vec2(4.0 * key_size + 3.0 * gap, key_size), |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for (c_idx, &label) in row.iter().enumerate() {
                                    if label == " " {
                                        continue;
                                    }
                                    let w = if r_idx == 4 && c_idx == 0 {
                                        key_size * 2.0 + gap
                                    } else {
                                        key_size
                                    };
                                    let (rect, resp) =
                                        ui.allocate_exact_size(vec2(w, key_size), Sense::click());
                                    let resp = apply_interactive_cursor(resp, true);
                                    let rounding = CornerRadius::same(29);
                                    let hovered = resp.hovered();
                                    let pressed = resp.is_pointer_button_down_on();

                                    let is_equals = label == "=";
                                    let is_clear = label == "C" || label == "<-";
                                    let is_op = matches!(label, "/" | "*" | "-" | "+");

                                    let role_color = if is_clear {
                                        red_role
                                    } else if is_op || is_equals {
                                        op_role
                                    } else {
                                        digit_role
                                    };

                                    paint_reactive_halo(
                                        ui.painter(),
                                        ui.ctx(),
                                        Id::unique(("amb_calc_key", r_idx, c_idx)),
                                        rect,
                                        rounding,
                                        role_color,
                                        hovered,
                                        pressed,
                                    );

                                    let key_fill = if is_equals {
                                        op_role
                                    } else if dark_mode {
                                        Color32::from_rgb(28, 30, 35)
                                    } else {
                                        Color32::from_rgb(236, 238, 243)
                                    };
                                    ui.painter().rect_filled(rect, rounding, key_fill);

                                    let text_color = if is_equals {
                                        contrast_foreground(op_role)
                                    } else if is_clear {
                                        red_role
                                    } else if is_op {
                                        op_role
                                    } else {
                                        theme.palette.text_primary
                                    };
                                    if resp.has_focus() {
                                        paint_focus_ring(ui, rect, rounding, &theme.palette);
                                    }
                                    ui.painter().text(
                                        rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        label,
                                        font_id(ui, 21.0, TwoUiFontWeight::Medium),
                                        text_color,
                                    );

                                    if resp.clicked() {
                                        self.ambient.press_calc_key(label);
                                    }
                                }
                            });
                        });
                        if r_idx < rows.len() - 1 {
                            ui.add_space(gap);
                        }
                    }
                });
            });
    }

    fn render_ambient_controls(&mut self, ui: &mut Ui, dark_mode: bool) {
        ui.add_space(10.0);
        CardSection::new()
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                let muted = theme_from_ui(ui).palette.text_muted;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for i in 0..self.ambient.custom_orbs.len() {
                        let label = format!("Orb {}", i + 1);
                        if ui
                            .add(TwoUiChip::new(label).selected(self.ambient.selected_orb_idx == i))
                            .clicked()
                        {
                            self.ambient.selected_orb_idx = i;
                        }
                    }
                    if self.ambient.custom_orbs.len() < 4
                        && ui.add(TwoUiButton::contained("+ Orb")).clicked()
                    {
                        let next_col = self.ambient.active_palette.tertiary;
                        self.ambient.custom_orbs.push(AmbientOrb::new(
                            Pos2::new(0.50, 0.55),
                            0.58,
                            next_col,
                            0.36,
                        ));
                        self.ambient.selected_orb_idx = self.ambient.custom_orbs.len() - 1;
                    }
                    if self.ambient.custom_orbs.len() > 1
                        && ui.add(TwoUiButton::outline("- Orb")).clicked()
                    {
                        let remove_i = self
                            .ambient
                            .selected_orb_idx
                            .min(self.ambient.custom_orbs.len() - 1);
                        self.ambient.custom_orbs.remove(remove_i);
                        self.ambient.selected_orb_idx = self
                            .ambient
                            .selected_orb_idx
                            .min(self.ambient.custom_orbs.len() - 1);
                    }
                });

                if ui
                    .twoui_switch(&mut self.ambient.harmonize_enabled, "HSB Color Harmonizer")
                    .changed()
                {
                    self.ambient.sync_preset_orbs(dark_mode);
                }

                ui.label(
                    RichText::new(format!("Intensity {:.2}", self.ambient.intensity))
                        .size(13.0)
                        .color(muted),
                );
                ui.add(TwoUiSeekBar::new(&mut self.ambient.intensity, 0.1..=1.5));

                ui.label(
                    RichText::new(format!("Spread {:.2}", self.ambient.radius_scale))
                        .size(13.0)
                        .color(muted),
                );
                ui.add(TwoUiSeekBar::new(&mut self.ambient.radius_scale, 0.4..=1.5));

                ui.label(
                    RichText::new(format!("Rim Sheen {:.2}", self.ambient.specular_sheen))
                        .size(13.0)
                        .color(muted),
                );
                ui.add(TwoUiSeekBar::new(&mut self.ambient.specular_sheen, 0.0..=0.8));

                let sel_idx = self
                    .ambient
                    .selected_orb_idx
                    .min(self.ambient.custom_orbs.len().saturating_sub(1));
                if let Some(orb) = self.ambient.custom_orbs.get_mut(sel_idx) {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Orb {} Tint", sel_idx + 1))
                                .size(13.0)
                                .color(muted),
                        );
                        egui::color_picker::color_edit_button_srgba(
                            ui,
                            &mut orb.color,
                            egui::color_picker::Alpha::Opaque,
                        );
                    });
                }
            });
    }
}

fn wallpaper_tile(
    ui: &mut Ui,
    tex_id: egui::TextureId,
    label: &str,
    selected: bool,
) -> egui::Response {
    let size = vec2(84.0, 56.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = apply_interactive_cursor(resp, true);
    let rounding = CornerRadius::same(12);
    ui.painter().image(
        tex_id,
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );

    let band = Rect::from_min_max(Pos2::new(rect.min.x, rect.max.y - 19.0), rect.max);
    ui.painter().rect_filled(
        band,
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: 12,
            se: 12,
        },
        Color32::from_rgba_unmultiplied(8, 10, 14, 178),
    );
    ui.painter().text(
        band.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_id(ui, 11.0, TwoUiFontWeight::Medium),
        Color32::WHITE,
    );

    if selected {
        let primary = theme_from_ui(ui).palette.primary;
        ui.painter()
            .rect_stroke(rect, rounding, Stroke::new(2.2, primary), StrokeKind::Outside);
    }
    if resp.has_focus() {
        paint_focus_ring(ui, rect, rounding, &theme_from_ui(ui).palette);
    }
    resp
}

fn swatch_pair(ui: &mut Ui, label: &str, colors: &[Color32], muted: Color32) {
    let stroke_col = theme_from_ui(ui).palette.outline;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.label(RichText::new(label).size(12.5).color(muted));
        for &c in colors.iter().take(4) {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 8.5, c);
            ui.painter().circle_stroke(
                r.center(),
                8.5,
                Stroke::new(0.8, stroke_col),
            );
        }
    });
}

fn raw_unharmonized_palette(src: &AmbientPalette) -> AmbientPalette {
    let mut clone = src.clone();
    clone.primary = src.raw_swatches.first().copied().unwrap_or(src.seed);
    clone.secondary = src.raw_swatches.get(1).copied().unwrap_or(src.secondary);
    clone.tertiary = src.raw_swatches.get(2).copied().unwrap_or(src.tertiary);
    clone
}

fn eval_calc(acc: f64, op: char, rhs: f64) -> f64 {
    match op {
        '+' => acc + rhs,
        '-' => acc - rhs,
        '*' => acc * rhs,
        '/' => {
            if rhs.abs() < 1e-12 {
                0.0
            } else {
                acc / rhs
            }
        }
        _ => rhs,
    }
}

fn format_calc(val: f64) -> String {
    if val.abs() < 1e-12 {
        return String::from("0");
    }
    let rounded = val.round();
    if (val - rounded).abs() < 1e-9 && rounded.abs() < 1e12 {
        format!("{:.0}", rounded)
    } else {
        let s = format!("{val:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

fn generate_procedural_wallpaper(kind: BuiltinWallpaper, w: usize, h: usize) -> ColorImage {
    let (c_tl, c_tr, c_bl, c_br) = match kind {
        BuiltinWallpaper::Aurora => (
            [24.0, 210.0, 178.0],
            [72.0, 134.0, 255.0],
            [18.0, 32.0, 68.0],
            [126.0, 72.0, 232.0],
        ),
        BuiltinWallpaper::Sunset => (
            [252.0, 118.0, 82.0],
            [244.0, 68.0, 138.0],
            [68.0, 30.0, 74.0],
            [250.0, 176.0, 78.0],
        ),
        BuiltinWallpaper::Botanical => (
            [36.0, 186.0, 108.0],
            [86.0, 224.0, 152.0],
            [16.0, 56.0, 44.0],
            [64.0, 148.0, 134.0],
        ),
        BuiltinWallpaper::Glacier => (
            [88.0, 206.0, 252.0],
            [56.0, 122.0, 255.0],
            [16.0, 38.0, 66.0],
            [138.0, 188.0, 246.0],
        ),
        BuiltinWallpaper::CitrusTest => (
            [255.0, 240.0, 38.0], // Raw glare yellow H~54 for harmonizer demo
            [168.0, 255.0, 88.0], // Neon chartreuse
            [92.0, 84.0, 16.0],
            [255.0, 198.0, 52.0],
        ),
    };

    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let v = y as f32 / (h.saturating_sub(1)).max(1) as f32;
        for x in 0..w {
            let u = x as f32 / (w.saturating_sub(1)).max(1) as f32;
            let wave = 0.08 * ((u * 5.2 + v * 3.1).sin());
            let uu = (u + wave).clamp(0.0, 1.0);
            let vv = (v - wave * 0.6).clamp(0.0, 1.0);

            let lerp3 = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
                [
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                ]
            };
            let top = lerp3(c_tl, c_tr, uu);
            let bot = lerp3(c_bl, c_br, uu);
            let rgb = lerp3(top, bot, vv);
            rgba.push(rgb[0].round().clamp(0.0, 255.0) as u8);
            rgba.push(rgb[1].round().clamp(0.0, 255.0) as u8);
            rgba.push(rgb[2].round().clamp(0.0, 255.0) as u8);
            rgba.push(255);
        }
    }
    ColorImage::from_rgba_unmultiplied([w, h], &rgba)
}
