//! Dedicated Motion Studio page for authoring, previewing, and exporting ambient keyframe clips.

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Id, Key, Layout, Margin, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, Ui,
};
use egui_twoui::prelude::*;

use crate::app::ShowcaseApp;

const PRESET_LABELS: [&str; 5] = [
    "Loading Orbit",
    "Thinking",
    "Pulse Once",
    "Horizon Sweep",
    "Blank",
];

fn make_preset(idx: usize) -> AmbientClip {
    match idx {
        0 => AmbientClip::loading_orbit(),
        1 => AmbientClip::thinking(),
        2 => AmbientClip::pulse_once(),
        3 => AmbientClip::horizon_sweep(),
        _ => AmbientClip::blank(),
    }
}

pub(crate) struct MotionStudioState {
    pub(crate) player: AmbientPlayer,
    pub(crate) active_preset_idx: usize,
    pub(crate) selected_kf_idx: usize,
    pub(crate) selected_orb_idx: usize,
    pub(crate) overlay_mode: usize, // 0: None, 1: Spinner, 2: Card
    pub(crate) import_open: bool,
    pub(crate) import_draft: String,
    pub(crate) import_error: Option<String>,
}

impl Default for MotionStudioState {
    fn default() -> Self {
        Self {
            player: AmbientPlayer::new(AmbientClip::loading_orbit()),
            active_preset_idx: 0,
            selected_kf_idx: 0,
            selected_orb_idx: 0,
            overlay_mode: 1,
            import_open: false,
            import_draft: String::new(),
            import_error: None,
        }
    }
}

impl MotionStudioState {
    fn clamp_indices(&mut self) {
        let kf_len = self.player.clip.keyframes.len();
        self.selected_kf_idx = self.selected_kf_idx.min(kf_len.saturating_sub(1));
        let orb_len = self
            .player
            .clip
            .keyframes
            .get(self.selected_kf_idx)
            .map_or(0, |k| k.orbs.len());
        self.selected_orb_idx = self.selected_orb_idx.min(orb_len.saturating_sub(1));
    }

    fn select_preset(&mut self, idx: usize) {
        self.active_preset_idx = idx;
        self.player.set_clip(make_preset(idx));
        self.player.playing = true;
        self.selected_kf_idx = 0;
        self.selected_orb_idx = 0;
        self.import_error = None;
    }

    fn add_keyframe_at_playhead(&mut self, palette: &AmbientPalette, dark_mode: bool) {
        let t = self.player.display_time();
        let sampled = self.player.clip.sample(t, palette, dark_mode);
        let base_roles: Vec<AmbientColorRole> = self
            .player
            .clip
            .keyframes
            .get(self.selected_kf_idx)
            .map(|k| k.orbs.iter().map(|o| o.color).collect())
            .unwrap_or_default();

        let orbs: Vec<AmbientOrbTrackPoint> = sampled
            .orbs
            .into_iter()
            .enumerate()
            .map(|(i, orb)| {
                let role = base_roles.get(i).copied().unwrap_or(match i {
                    0 => AmbientColorRole::Primary,
                    1 => AmbientColorRole::Secondary,
                    2 => AmbientColorRole::Tertiary,
                    _ => AmbientColorRole::Custom(orb.color),
                });
                AmbientOrbTrackPoint::new(orb.center, orb.radius, orb.intensity, role)
            })
            .collect();

        self.player.clip.keyframes.push(AmbientKeyframe::new(
            t,
            AmbientEasing::SineInOut,
            sampled.specular_sheen,
            orbs,
        ));
        self.player.clip.normalize_keyframes();

        if let Some(pos) = self
            .player
            .clip
            .keyframes
            .iter()
            .position(|k| (k.time_s - t).abs() < 1e-3)
        {
            self.selected_kf_idx = pos;
        }
        self.clamp_indices();
    }

    fn delete_selected_keyframe(&mut self) {
        if self.player.clip.keyframes.len() <= 2 {
            return;
        }
        self.clamp_indices();
        self.player.clip.keyframes.remove(self.selected_kf_idx);
        self.player.clip.normalize_keyframes();
        self.clamp_indices();
        if let Some(kf) = self.player.clip.keyframes.get(self.selected_kf_idx) {
            self.player.scrub_to(kf.time_s);
        }
    }
}

impl ShowcaseApp {
    pub(crate) fn render_motion_studio_page(&mut self, ui: &mut Ui) {
        let dark_mode = ui.style().visuals.dark_mode;
        self.ambient.ensure_builtins(ui.ctx());
        self.motion_studio.clamp_indices();

        let palette = self.ambient.active_palette.clone();

        // Top presets & context overlay row.
        SectionHeader::new("Presets").show(ui);
        let mut chosen_preset: Option<usize> = None;
        CardSection::new()
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    for (idx, label) in PRESET_LABELS.iter().enumerate() {
                        let sel = self.motion_studio.active_preset_idx == idx;
                        if ui.add(TwoUiChip::new(*label).selected(sel)).clicked() {
                            chosen_preset = Some(idx);
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let overlays = ["Card", "Spinner", "None"];
                        for (rev_i, label) in overlays.iter().enumerate() {
                            let mode_i = 2 - rev_i;
                            if ui
                                .add(
                                    TwoUiChip::new(*label)
                                        .selected(self.motion_studio.overlay_mode == mode_i),
                                )
                                .clicked()
                            {
                                self.motion_studio.overlay_mode = mode_i;
                            }
                        }
                    });
                });
            });
        if let Some(idx) = chosen_preset {
            self.motion_studio.select_preset(idx);
        }

        // Interactive live preview stage.
        ui.add_space(10.0);
        self.render_motion_stage(ui, &palette, dark_mode);

        // Timeline transport & visual track.
        ui.add_space(10.0);
        self.render_motion_timeline(ui, &palette, dark_mode);

        // Keyframe & orb inspector.
        ui.add_space(10.0);
        self.render_motion_inspector(ui, &palette, dark_mode);

        // Export & JSON import panel.
        ui.add_space(10.0);
        self.render_motion_export(ui);
        ui.add_space(24.0);
    }

    fn render_motion_stage(&mut self, ui: &mut Ui, palette: &AmbientPalette, dark_mode: bool) {
        let theme = theme_from_ui(ui);
        let stage_bg = if dark_mode {
            Color32::from_rgb(8, 9, 13)
        } else {
            theme.palette.surface
        };
        let stage_w = ui.available_width().max(260.0);
        let stage_h = 286.0;
        let (stage_rect, _) = ui.allocate_exact_size(vec2(stage_w, stage_h), Sense::hover());
        let rounding = CornerRadius::same(26);

        ui.painter().rect_filled(stage_rect, rounding, stage_bg);
        self.motion_studio
            .player
            .paint(ui, stage_rect, rounding, palette, dark_mode);

        // Optional context overlay (spinner or card preview).
        match self.motion_studio.overlay_mode {
            1 => {
                let spin_rect = Rect::from_center_size(stage_rect.center(), vec2(46.0, 46.0));
                TwoUiSpinner::paint_indeterminate_at(ui, spin_rect, 4.0, &theme.palette);
            }
            2 => {
                let card_rect = Rect::from_center_size(
                    stage_rect.center(),
                    vec2((stage_rect.width() - 96.0).clamp(160.0, 320.0), 116.0),
                );
                let fill = if dark_mode {
                    Color32::from_rgba_unmultiplied(18, 20, 26, 178)
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 196)
                };
                ui.painter()
                    .rect_filled(card_rect, CornerRadius::same(22), fill);
                ui.painter().rect_stroke(
                    card_rect,
                    CornerRadius::same(22),
                    Stroke::new(1.0, theme.palette.outline.gamma_multiply(0.5)),
                    StrokeKind::Inside,
                );
                ui.painter().text(
                    card_rect.center(),
                    Align2::CENTER_CENTER,
                    &self.motion_studio.player.clip.name,
                    font_id(ui, 16.0, TwoUiFontWeight::SemiBold),
                    theme.palette.text_primary,
                );
            }
            _ => {}
        }

        // Editable orb handles for the currently selected keyframe (shown while paused).
        if !self.motion_studio.player.playing {
            let kf_idx = self.motion_studio.selected_kf_idx;
            let orb_count = self
                .motion_studio
                .player
                .clip
                .keyframes
                .get(kf_idx)
                .map_or(0, |k| k.orbs.len());

            for idx in 0..orb_count {
                let (orb_center, orb_role) = {
                    let orb = &self.motion_studio.player.clip.keyframes[kf_idx].orbs[idx];
                    (orb.center, orb.color)
                };
                let orb_col = orb_role.resolve(palette, dark_mode);
                let pos = pos2(
                    stage_rect.min.x + orb_center.x * stage_rect.width(),
                    stage_rect.min.y + orb_center.y * stage_rect.height(),
                );
                let handle_rect = Rect::from_center_size(pos, vec2(26.0, 26.0));
                let resp = apply_interactive_cursor(
                    ui.interact(
                        handle_rect,
                        Id::unique(("motion_studio_orb_drag", kf_idx, idx)),
                        Sense::drag().union(Sense::click()),
                    ),
                    true,
                );

                if resp.drag_started() || resp.clicked() {
                    self.motion_studio.selected_orb_idx = idx;
                }
                if resp.dragged() {
                    let next_pos = pos + resp.drag_delta();
                    let nx = ((next_pos.x - stage_rect.min.x) / stage_rect.width().max(1.0))
                        .clamp(0.02, 0.98);
                    let ny = ((next_pos.y - stage_rect.min.y) / stage_rect.height().max(1.0))
                        .clamp(0.02, 0.98);
                    self.motion_studio.player.clip.keyframes[kf_idx].orbs[idx].center =
                        Pos2::new(nx, ny);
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
                        let c = &mut self.motion_studio.player.clip.keyframes[kf_idx].orbs[idx]
                            .center;
                        c.x = (c.x + dx).clamp(0.02, 0.98);
                        c.y = (c.y + dy).clamp(0.02, 0.98);
                    }
                }

                let selected = self.motion_studio.selected_orb_idx == idx;
                let outer_col = if selected {
                    theme.palette.primary_high
                } else {
                    theme.palette.outline
                };
                ui.painter()
                    .circle_filled(pos, if selected { 9.0 } else { 7.0 }, orb_col);
                ui.painter().circle_stroke(
                    pos,
                    if selected { 10.0 } else { 8.0 },
                    Stroke::new(1.5, contrast_foreground(orb_col)),
                );
                ui.painter().circle_stroke(
                    pos,
                    if selected { 12.0 } else { 10.0 },
                    Stroke::new(1.8, outer_col),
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
    }

    fn render_motion_timeline(&mut self, ui: &mut Ui, palette: &AmbientPalette, dark_mode: bool) {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let can_delete = self.motion_studio.player.clip.keyframes.len() > 2;
        let mut do_add_kf = false;
        let mut do_del_kf = false;
        let mut new_duration = self.motion_studio.player.clip.duration_s;

        CardSection::new()
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 12.0;

                // Transport buttons & loop selector.
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    let play_lbl = if self.motion_studio.player.playing {
                        "Pause"
                    } else {
                        "Play"
                    };
                    if ui.add(TwoUiButton::primary(play_lbl)).clicked() {
                        if !self.motion_studio.player.playing
                            && self.motion_studio.player.clip.loop_mode == AmbientLoopMode::Once
                            && self.motion_studio.player.display_time()
                                >= self.motion_studio.player.clip.duration_s - 0.01
                        {
                            self.motion_studio.player.restart();
                        } else {
                            self.motion_studio.player.playing = !self.motion_studio.player.playing;
                        }
                    }
                    if ui.add(TwoUiButton::outline("Restart")).clicked() {
                        self.motion_studio.player.restart();
                    }

                    for mode in AmbientLoopMode::ALL {
                        let sel = self.motion_studio.player.clip.loop_mode == mode;
                        if ui.add(TwoUiChip::new(mode.label()).selected(sel)).clicked() {
                            self.motion_studio.player.clip.loop_mode = mode;
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(TwoUiButton::outline("Delete").enabled(can_delete))
                            .clicked()
                        {
                            do_del_kf = true;
                        }
                        if ui.add(TwoUiButton::contained("+ Keyframe")).clicked() {
                            do_add_kf = true;
                        }
                        let t_cur = self.motion_studio.player.display_time();
                        let t_dur = self.motion_studio.player.clip.duration_s;
                        ui.label(
                            RichText::new(format!("{t_cur:.2}s / {t_dur:.2}s"))
                                .size(13.0)
                                .color(p.text_muted),
                        );
                    });
                });

                // Interactive timeline track with scrubber & keyframe diamonds.
                let track_w = ui.available_width().max(180.0);
                let track_h = 42.0;
                let (track_rect, scrub_resp) =
                    ui.allocate_exact_size(vec2(track_w, track_h), Sense::click_and_drag());
                let scrub_resp = apply_interactive_cursor(scrub_resp, true);
                let pad_x = 14.0;
                let inner_left = track_rect.left() + pad_x;
                let inner_right = (track_rect.right() - pad_x).max(inner_left + 10.0);
                let inner_w = inner_right - inner_left;
                let dur = self.motion_studio.player.clip.duration_s.max(0.1);
                let bar_y = track_rect.center().y;

                ui.painter()
                    .rect_filled(track_rect, CornerRadius::same(12), p.surface_container);

                // Ruler ticks (5 intervals).
                for i in 0..=4 {
                    let frac = i as f32 / 4.0;
                    let tx = inner_left + frac * inner_w;
                    ui.painter().line_segment(
                        [pos2(tx, track_rect.top() + 6.0), pos2(tx, track_rect.top() + 12.0)],
                        Stroke::new(1.0, p.divider),
                    );
                }

                let cur_frac = (self.motion_studio.player.display_time() / dur).clamp(0.0, 1.0);
                let playhead_x = inner_left + cur_frac * inner_w;
                let rail_rect =
                    Rect::from_min_max(pos2(inner_left, bar_y - 2.0), pos2(inner_right, bar_y + 2.0));
                ui.painter()
                    .rect_filled(rail_rect, CornerRadius::same(2), p.progress_track);
                let prog_rect =
                    Rect::from_min_max(pos2(inner_left, bar_y - 2.0), pos2(playhead_x, bar_y + 2.0));
                ui.painter()
                    .rect_filled(prog_rect, CornerRadius::same(2), p.primary);

                if scrub_resp.clicked() || scrub_resp.dragged() {
                    if let Some(pos) = scrub_resp.interact_pointer_pos() {
                        let frac = ((pos.x - inner_left) / inner_w).clamp(0.0, 1.0);
                        self.motion_studio.player.playing = false;
                        self.motion_studio.player.scrub_to(frac * dur);
                    }
                }

                // Keyframe diamond markers.
                let kf_times: Vec<f32> = self
                    .motion_studio
                    .player
                    .clip
                    .keyframes
                    .iter()
                    .map(|k| k.time_s)
                    .collect();
                for (ki, kt) in kf_times.into_iter().enumerate() {
                    let kx = inner_left + (kt / dur).clamp(0.0, 1.0) * inner_w;
                    let k_center = pos2(kx, bar_y);
                    let hit = Rect::from_center_size(k_center, vec2(20.0, 24.0));
                    let k_resp = apply_interactive_cursor(
                        ui.interact(
                            hit,
                            Id::unique(("motion_kf_marker", ki)),
                            Sense::click(),
                        ),
                        true,
                    );
                    if k_resp.clicked() {
                        self.motion_studio.selected_kf_idx = ki;
                        self.motion_studio.player.playing = false;
                        self.motion_studio.player.scrub_to(kt);
                    }

                    let is_sel = self.motion_studio.selected_kf_idx == ki;
                    let r = if is_sel { 7.0 } else { 5.5 };
                    let diamond = vec![
                        pos2(k_center.x, k_center.y - r),
                        pos2(k_center.x + r, k_center.y),
                        pos2(k_center.x, k_center.y + r),
                        pos2(k_center.x - r, k_center.y),
                    ];
                    let fill = if is_sel { p.primary_high } else { p.surface };
                    ui.painter().add(egui::Shape::convex_polygon(
                        diamond,
                        fill,
                        Stroke::new(1.5, if is_sel { p.on_primary } else { p.outline }),
                    ));
                    if k_resp.has_focus() {
                        paint_focus_ring(ui, hit, CornerRadius::same(6), p);
                    }
                }

                // Playhead needle.
                ui.painter().line_segment(
                    [
                        pos2(playhead_x, track_rect.top() + 4.0),
                        pos2(playhead_x, track_rect.bottom() - 4.0),
                    ],
                    Stroke::new(2.0, p.text_primary),
                );
                if scrub_resp.has_focus() {
                    paint_focus_ring(ui, track_rect, CornerRadius::same(12), p);
                }

                // Speed & duration controls.
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    let half_w = ((ui.available_width() - 18.0) * 0.5).max(120.0);
                    ui.allocate_ui(vec2(half_w, 46.0), |ui| {
                        ui.label(
                            RichText::new(format!("Speed {:.2}x", self.motion_studio.player.speed))
                                .size(13.0)
                                .color(p.text_muted),
                        );
                        ui.add(TwoUiSeekBar::new(
                            &mut self.motion_studio.player.speed,
                            0.25..=2.0,
                        ));
                    });
                    ui.allocate_ui(vec2(half_w, 46.0), |ui| {
                        ui.label(
                            RichText::new(format!("Duration {:.2}s", new_duration))
                                .size(13.0)
                                .color(p.text_muted),
                        );
                        ui.add(TwoUiSeekBar::new(&mut new_duration, 0.5..=6.0));
                    });
                });
            });

        if (new_duration - self.motion_studio.player.clip.duration_s).abs() > 0.005 {
            let old_dur = self.motion_studio.player.clip.duration_s.max(0.1);
            let scale = new_duration / old_dur;
            self.motion_studio.player.clip.duration_s = new_duration;
            for kf in &mut self.motion_studio.player.clip.keyframes {
                kf.time_s *= scale;
            }
            self.motion_studio.player.clip.normalize_keyframes();
            self.motion_studio
                .player
                .scrub_to(self.motion_studio.player.display_time() * scale);
        }
        if do_add_kf {
            self.motion_studio.add_keyframe_at_playhead(palette, dark_mode);
        }
        if do_del_kf {
            self.motion_studio.delete_selected_keyframe();
        }
    }

    fn render_motion_inspector(&mut self, ui: &mut Ui, palette: &AmbientPalette, dark_mode: bool) {
        let p = theme_from_ui(ui).palette;
        let kf_idx = self.motion_studio.selected_kf_idx;
        let dur = self.motion_studio.player.clip.duration_s.max(0.1);
        let mut need_sort = false;

        SectionHeader::new(format!("Keyframe {}", kf_idx + 1)).show(ui);
        CardSection::new()
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;

                // Easing selector.
                let cur_easing = self.motion_studio.player.clip.keyframes[kf_idx].easing;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    ui.label(RichText::new("Easing").size(13.0).color(p.text_muted));
                    for easing in AmbientEasing::ALL {
                        if ui
                            .add(TwoUiChip::new(easing.label()).selected(cur_easing == easing))
                            .clicked()
                        {
                            self.motion_studio.player.clip.keyframes[kf_idx].easing = easing;
                        }
                    }
                });

                // Time & Rim sheen sliders.
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    let half_w = ((ui.available_width() - 18.0) * 0.5).max(120.0);
                    ui.allocate_ui(vec2(half_w, 46.0), |ui| {
                        let t_val = &mut self.motion_studio.player.clip.keyframes[kf_idx].time_s;
                        ui.label(
                            RichText::new(format!("Time {:.2}s", *t_val))
                                .size(13.0)
                                .color(p.text_muted),
                        );
                        if ui.add(TwoUiSeekBar::new(t_val, 0.0..=dur)).changed() {
                            need_sort = true;
                        }
                    });
                    ui.allocate_ui(vec2(half_w, 46.0), |ui| {
                        let sheen =
                            &mut self.motion_studio.player.clip.keyframes[kf_idx].specular_sheen;
                        ui.label(
                            RichText::new(format!("Rim Sheen {:.2}", *sheen))
                                .size(13.0)
                                .color(p.text_muted),
                        );
                        ui.add(TwoUiSeekBar::new(sheen, 0.0..=0.8));
                    });
                });

                // Orb selector & add/remove buttons.
                let orb_count = self.motion_studio.player.clip.keyframes[kf_idx].orbs.len();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    for oi in 0..orb_count {
                        let sel = self.motion_studio.selected_orb_idx == oi;
                        if ui
                            .add(TwoUiChip::new(format!("Orb {}", oi + 1)).selected(sel))
                            .clicked()
                        {
                            self.motion_studio.selected_orb_idx = oi;
                        }
                    }
                    if ui
                        .add(TwoUiButton::contained("+ Orb").enabled(orb_count < 4))
                        .clicked()
                    {
                        let role = match orb_count {
                            0 => AmbientColorRole::Primary,
                            1 => AmbientColorRole::Secondary,
                            _ => AmbientColorRole::Tertiary,
                        };
                        self.motion_studio.player.clip.keyframes[kf_idx]
                            .orbs
                            .push(AmbientOrbTrackPoint::new(
                                Pos2::new(0.50, 0.50),
                                0.54,
                                0.38,
                                role,
                            ));
                        self.motion_studio.selected_orb_idx = orb_count;
                    }
                    if ui
                        .add(TwoUiButton::outline("- Orb").enabled(orb_count > 1))
                        .clicked()
                    {
                        let rm = self.motion_studio.selected_orb_idx.min(orb_count - 1);
                        self.motion_studio.player.clip.keyframes[kf_idx]
                            .orbs
                            .remove(rm);
                        self.motion_studio.clamp_indices();
                    }
                });

                let oi = self
                    .motion_studio
                    .selected_orb_idx
                    .min(self.motion_studio.player.clip.keyframes[kf_idx].orbs.len().saturating_sub(1));
                if let Some(orb) = self.motion_studio.player.clip.keyframes[kf_idx]
                    .orbs
                    .get_mut(oi)
                {
                    let cur_role = orb.color;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        ui.label(RichText::new("Color Role").size(13.0).color(p.text_muted));
                        if ui
                            .add(
                                TwoUiChip::new("Primary")
                                    .selected(matches!(cur_role, AmbientColorRole::Primary)),
                            )
                            .clicked()
                        {
                            orb.color = AmbientColorRole::Primary;
                        }
                        if ui
                            .add(
                                TwoUiChip::new("Secondary")
                                    .selected(matches!(cur_role, AmbientColorRole::Secondary)),
                            )
                            .clicked()
                        {
                            orb.color = AmbientColorRole::Secondary;
                        }
                        if ui
                            .add(
                                TwoUiChip::new("Tertiary")
                                    .selected(matches!(cur_role, AmbientColorRole::Tertiary)),
                            )
                            .clicked()
                        {
                            orb.color = AmbientColorRole::Tertiary;
                        }
                        if ui
                            .add(
                                TwoUiChip::new("Custom")
                                    .selected(matches!(cur_role, AmbientColorRole::Custom(_))),
                            )
                            .clicked()
                        {
                            let seed = cur_role.resolve(palette, dark_mode);
                            orb.color = AmbientColorRole::Custom(seed);
                        }
                        if let AmbientColorRole::Custom(mut custom_col) = orb.color {
                            if egui::color_picker::color_edit_button_srgba(
                                ui,
                                &mut custom_col,
                                egui::color_picker::Alpha::Opaque,
                            )
                            .changed()
                            {
                                orb.color = AmbientColorRole::Custom(custom_col);
                            }
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 18.0;
                        let half_w = ((ui.available_width() - 18.0) * 0.5).max(120.0);
                        ui.allocate_ui(vec2(half_w, 46.0), |ui| {
                            ui.label(
                                RichText::new(format!("Radius {:.2}", orb.radius))
                                    .size(13.0)
                                    .color(p.text_muted),
                            );
                            ui.add(TwoUiSeekBar::new(&mut orb.radius, 0.15..=1.25));
                        });
                        ui.allocate_ui(vec2(half_w, 46.0), |ui| {
                            ui.label(
                                RichText::new(format!("Intensity {:.2}", orb.intensity))
                                    .size(13.0)
                                    .color(p.text_muted),
                            );
                            ui.add(TwoUiSeekBar::new(&mut orb.intensity, 0.0..=1.0));
                        });
                    });
                }
            });

        if need_sort {
            let target_t = self.motion_studio.player.clip.keyframes[kf_idx].time_s;
            self.motion_studio.player.clip.normalize_keyframes();
            if let Some(pos) = self
                .motion_studio
                .player
                .clip
                .keyframes
                .iter()
                .position(|k| (k.time_s - target_t).abs() < 1e-3)
            {
                self.motion_studio.selected_kf_idx = pos;
            }
            self.motion_studio.player.scrub_to(target_t);
        }
    }

    fn render_motion_export(&mut self, ui: &mut Ui) {
        let p = theme_from_ui(ui).palette;
        let mut copy_json = false;
        let mut copy_rust = false;
        let mut do_import = false;

        SectionHeader::new("Export & Import").show(ui);
        CardSection::new()
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    if ui.add(TwoUiButton::primary("Copy JSON")).clicked() {
                        copy_json = true;
                    }
                    if ui.add(TwoUiButton::contained("Copy Rust")).clicked() {
                        copy_rust = true;
                    }
                    let imp_lbl = if self.motion_studio.import_open {
                        "Hide Import"
                    } else {
                        "Import JSON"
                    };
                    if ui.add(TwoUiButton::outline(imp_lbl)).clicked() {
                        self.motion_studio.import_open = !self.motion_studio.import_open;
                        if self.motion_studio.import_open && self.motion_studio.import_draft.is_empty()
                        {
                            self.motion_studio.import_draft =
                                self.motion_studio.player.clip.to_json();
                        }
                        self.motion_studio.import_error = None;
                    }
                });

                if self.motion_studio.import_open {
                    TwoUiTextField::new("motion_json_import", &mut self.motion_studio.import_draft)
                        .placeholder("Paste AmbientClip JSON here")
                        .multiline_rows(5)
                        .show(ui);
                    if let Some(err) = &self.motion_studio.import_error {
                        ui.label(RichText::new(err).size(12.5).color(p.functional_red));
                    }
                    if ui.add(TwoUiButton::contained("Load JSON")).clicked() {
                        do_import = true;
                    }
                }
            });

        if copy_json {
            let json = self.motion_studio.player.clip.to_json();
            ui.ctx().copy_text(json);
            self.toast.show_message(ui.ctx(), "Copied clip JSON", 1.5);
        }
        if copy_rust {
            let snippet = self.motion_studio.player.clip.to_rust_snippet();
            ui.ctx().copy_text(snippet);
            self.toast.show_message(ui.ctx(), "Copied Rust snippet", 1.5);
        }
        if do_import {
            match AmbientClip::from_json(&self.motion_studio.import_draft) {
                Ok(clip) => {
                    self.motion_studio.player.set_clip(clip);
                    self.motion_studio.player.playing = true;
                    self.motion_studio.selected_kf_idx = 0;
                    self.motion_studio.selected_orb_idx = 0;
                    self.motion_studio.import_error = None;
                    self.toast.show_message(ui.ctx(), "Imported clip", 1.6);
                }
                Err(err) => {
                    self.motion_studio.import_error = Some(err);
                }
            }
        }
    }
}
