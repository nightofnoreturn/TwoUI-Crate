use egui::{
    pos2, vec2, Align, Color32, CornerRadius, Frame, Key, Layout, Margin, Popup, Rect, Response,
    Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_toggle, apply_interactive_cursor, ease_release, font_id, interaction_factors,
    interactive_fill, paint_focus_ring, paint_touch_ripple, recoil_rect, show_frosted_frame,
    theme_from_ui, ElevationTier, TwoUiFontWeight,
};

use super::{show_action_menu_item, TwoUiButtonStyle};

/// Item definition for [`TwoUiButtonToggleGroup`].
#[derive(Clone, Copy)]
pub struct ToggleGroupItem<'a> {
    pub label: &'a str,
    pub icon: Option<TwoUiIcon>,
}

impl<'a> ToggleGroupItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label, icon: None }
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

enum ToggleGroupMode<'a> {
    Single(&'a mut usize),
    Multi(&'a mut [bool]),
}

/// Connected horizontal segmented toggle group supporting single-select or multi-select modes
/// with concentric inner/outer corner radii.
pub struct TwoUiButtonToggleGroup<'a> {
    id_salt: &'a str,
    items: &'a [ToggleGroupItem<'a>],
    mode: ToggleGroupMode<'a>,
    selection_required: bool,
    fill_width: bool,
    enabled: bool,
}

impl<'a> TwoUiButtonToggleGroup<'a> {
    pub fn single(
        id_salt: &'a str,
        items: &'a [ToggleGroupItem<'a>],
        selected: &'a mut usize,
    ) -> Self {
        Self {
            id_salt,
            items,
            mode: ToggleGroupMode::Single(selected),
            selection_required: true,
            fill_width: false,
            enabled: true,
        }
    }

    pub fn multi(
        id_salt: &'a str,
        items: &'a [ToggleGroupItem<'a>],
        selected: &'a mut [bool],
    ) -> Self {
        Self {
            id_salt,
            items,
            mode: ToggleGroupMode::Multi(selected),
            selection_required: false,
            fill_width: false,
            enabled: true,
        }
    }

    pub fn selection_required(mut self, required: bool) -> Self {
        self.selection_required = required;
        self
    }

    pub fn fill_width(mut self, fill: bool) -> Self {
        self.fill_width = fill;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        ui.push_id(self.id_salt, |ui| {
            let count = self.items.len();
            if count == 0 {
                let (_, resp) = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
                return resp;
            }

            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let is_enabled = self.enabled && ui.is_enabled();
            let gap = 2.0_f32;
            let seg_h = 40.0_f32;

            let font = font_id(ui, 14.0, TwoUiFontWeight::Medium);
            let mut seg_widths: Vec<f32> = Vec::with_capacity(count);
            for item in self.items {
                let g = ui
                    .painter()
                    .layout_no_wrap(item.label.to_owned(), font.clone(), Color32::WHITE);
                let icon_w = if item.icon.is_some() { 18.0 } else { 0.0 };
                let icon_gap = if item.icon.is_some() && !item.label.is_empty() {
                    6.0
                } else {
                    0.0
                };
                seg_widths.push((g.size().x + icon_w + icon_gap + 28.0).max(54.0));
            }
            if self.fill_width {
                let each = ((ui.available_width() - gap * (count.saturating_sub(1)) as f32)
                    / count as f32)
                    .max(48.0);
                for w in &mut seg_widths {
                    *w = (*w).max(each);
                }
            }

            let mut mode = self.mode;
            let selection_required = self.selection_required;
            let mut combined: Option<Response> = None;
            let mut changed = false;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, item) in self.items.iter().enumerate() {
                    let is_sel = match &mode {
                        ToggleGroupMode::Single(idx) => **idx == i,
                        ToggleGroupMode::Multi(flags) => flags.get(i).copied().unwrap_or(false),
                    };
                    let sense = if is_enabled {
                        Sense::click()
                    } else {
                        Sense::hover()
                    };
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(seg_widths[i], seg_h), sense);
                    let resp = apply_interactive_cursor(resp, is_enabled);

                    if is_enabled && resp.clicked() {
                        match &mut mode {
                            ToggleGroupMode::Single(idx) => {
                                if **idx != i {
                                    **idx = i;
                                    changed = true;
                                }
                            }
                            ToggleGroupMode::Multi(flags) => {
                                let active_count = flags.iter().filter(|&&v| v).count();
                                if let Some(slot) = flags.get_mut(i) {
                                    if !(*slot && selection_required && active_count <= 1) {
                                        *slot = !*slot;
                                        changed = true;
                                    }
                                }
                            }
                        }
                    }

                    if ui.is_rect_visible(rect) {
                        let (pt, ht) = if is_enabled {
                            interaction_factors(ui, &resp)
                        } else {
                            (0.0, 0.0)
                        };
                        let sel_t = animate_toggle(
                            ui,
                            resp.id.with("tg_sel"),
                            is_sel,
                            0.16,
                            ease_release,
                        );
                        let alpha = if is_enabled { 1.0 } else { 0.42 };
                        let inner_r = egui::lerp(6.0..=16.0, sel_t).round() as u8;
                        let outer_r = 18_u8;
                        let left_r = if i == 0 { outer_r } else { inner_r };
                        let right_r = if i + 1 == count { outer_r } else { inner_r };
                        let radius = CornerRadius {
                            nw: left_r,
                            sw: left_r,
                            ne: right_r,
                            se: right_r,
                        };

                        let base_fill = p.surface_container.lerp_to_gamma(p.primary, sel_t);
                        let fill = interactive_fill(base_fill, p, ht, 0.0).gamma_multiply(alpha);
                        let paint_r = recoil_rect(rect, pt, 0.5);
                        ui.painter().rect_filled(paint_r, radius, fill);
                        if is_enabled {
                            paint_touch_ripple(ui, paint_r, radius, p, &resp);
                            if resp.has_focus() {
                                paint_focus_ring(ui, paint_r, radius, p);
                            }
                        }

                        let fg = p
                            .text_primary
                            .lerp_to_gamma(p.on_primary, sel_t)
                            .gamma_multiply(alpha);
                        let g = ui.painter().layout_no_wrap(
                            item.label.to_owned(),
                            font_id(
                                ui,
                                14.0,
                                if is_sel {
                                    TwoUiFontWeight::SemiBold
                                } else {
                                    TwoUiFontWeight::Medium
                                },
                            ),
                            fg,
                        );
                        let icon_w = if item.icon.is_some() { 18.0 } else { 0.0 };
                        let icon_gap = if item.icon.is_some() && !item.label.is_empty() {
                            6.0
                        } else {
                            0.0
                        };
                        let total_w = icon_w + icon_gap + g.size().x;
                        let sx = paint_r.center().x - total_w * 0.5;
                        if let Some(icon) = item.icon {
                            let icon_active = is_sel
                                || (is_enabled && (resp.hovered() || resp.is_pointer_button_down_on()));
                            icon.paint_for_state(
                                ui,
                                resp.id,
                                Rect::from_center_size(
                                    pos2(sx + icon_w * 0.5, paint_r.center().y),
                                    Vec2::splat(icon_w),
                                ),
                                fg,
                                icon_active,
                            );
                        }
                        if !item.label.is_empty() {
                            ui.painter().galley(
                                pos2(sx + icon_w + icon_gap, paint_r.center().y - g.size().y * 0.5),
                                g,
                                fg,
                            );
                        }
                    }

                    resp.widget_info(|| {
                        WidgetInfo::selected(Role::Button, is_enabled, is_sel, item.label)
                    });
                    combined = Some(match combined.take() {
                        Some(prev) => prev.union(resp),
                        None => resp,
                    });
                }
            });

            let mut resp = combined.expect("non-empty toggle group");
            if changed {
                resp.mark_changed();
            }
            resp
        })
        .inner
    }
}

/// Secondary dropdown action item inside a [`TwoUiSplitButton`].
#[derive(Clone, Copy)]
pub struct SplitMenuItem<'a> {
    pub label: &'a str,
    pub icon: Option<TwoUiIcon>,
    pub enabled: bool,
}

impl<'a> SplitMenuItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            enabled: true,
        }
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Response returned by [`TwoUiSplitButton::show`].
pub struct TwoUiSplitButtonResponse {
    /// `true` when the leading primary button was clicked.
    pub primary_clicked: bool,
    /// Index of a dropdown menu item clicked this frame, if any.
    pub menu_clicked: Option<usize>,
    /// Combined response covering the leading and trailing segments.
    pub response: Response,
}

/// Split action button combining a leading primary pill and an attached chevron menu trigger
/// opening a borderless frosted popup.
pub struct TwoUiSplitButton<'a> {
    id_salt: &'a str,
    label: String,
    icon: Option<TwoUiIcon>,
    menu_items: &'a [SplitMenuItem<'a>],
    style: TwoUiButtonStyle,
    enabled: bool,
}

impl<'a> TwoUiSplitButton<'a> {
    pub fn new(
        id_salt: &'a str,
        label: impl Into<String>,
        menu_items: &'a [SplitMenuItem<'a>],
    ) -> Self {
        Self {
            id_salt,
            label: label.into(),
            icon: None,
            menu_items,
            style: TwoUiButtonStyle::Primary,
            enabled: true,
        }
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn style(mut self, style: TwoUiButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> TwoUiSplitButtonResponse {
        ui.push_id(self.id_salt, |ui| {
            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let dark = theme.mode.is_dark();
            let is_enabled = self.enabled && ui.is_enabled();

            let (base_fill, fg_col, stroke) = match self.style {
                TwoUiButtonStyle::Primary | TwoUiButtonStyle::ContainedPrimary => {
                    (p.primary, p.on_primary, Stroke::NONE)
                }
                TwoUiButtonStyle::Default | TwoUiButtonStyle::Contained => {
                    (p.surface_container, p.text_primary, Stroke::NONE)
                }
                TwoUiButtonStyle::Outline => (
                    Color32::TRANSPARENT,
                    p.outline_button,
                    Stroke::new(0.9, p.outline_button.gamma_multiply(0.55)),
                ),
                TwoUiButtonStyle::Transparent | TwoUiButtonStyle::ContainedTransparent => {
                    (Color32::TRANSPARENT, p.text_primary, Stroke::NONE)
                }
                TwoUiButtonStyle::Destructive => {
                    (p.functional_red.gamma_multiply(0.14), p.functional_red, Stroke::NONE)
                }
            };

            let font = font_id(ui, 14.5, TwoUiFontWeight::Medium);
            let lg = ui
                .painter()
                .layout_no_wrap(self.label.clone(), font, fg_col);
            let icon_w = if self.icon.is_some() { 18.0 } else { 0.0 };
            let icon_gap = if self.icon.is_some() && !self.label.is_empty() {
                7.0
            } else {
                0.0
            };
            let lead_w = (lg.size().x + icon_w + icon_gap + 32.0).max(88.0);
            let trail_w = 38.0;
            let height = 40.0;
            let sense = if is_enabled {
                Sense::click()
            } else {
                Sense::hover()
            };

            let (lead_r, trail_r, mut lead_resp, mut trail_resp) = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let (lr, lresp) = ui.allocate_exact_size(vec2(lead_w, height), sense);
                    let (tr, tresp) = ui.allocate_exact_size(vec2(trail_w, height), sense);
                    (lr, tr, lresp, tresp)
                })
                .inner;

            lead_resp = apply_interactive_cursor(lead_resp, is_enabled);
            trail_resp = apply_interactive_cursor(trail_resp, is_enabled);

            let alpha = if is_enabled { 1.0 } else { 0.42 };
            let lead_radius = CornerRadius {
                nw: 18,
                sw: 18,
                ne: 6,
                se: 6,
            };
            let trail_radius = CornerRadius {
                nw: 6,
                sw: 6,
                ne: 18,
                se: 18,
            };

            if ui.is_rect_visible(lead_r) {
                let (pt, ht) = if is_enabled {
                    interaction_factors(ui, &lead_resp)
                } else {
                    (0.0, 0.0)
                };
                let fill = interactive_fill(base_fill, p, ht, 0.0).gamma_multiply(alpha);
                let paint_r = recoil_rect(lead_r, pt, 0.6);
                ui.painter()
                    .rect(paint_r, lead_radius, fill, stroke, StrokeKind::Inside);
                if is_enabled {
                    paint_touch_ripple(ui, paint_r, lead_radius, p, &lead_resp);
                    if lead_resp.has_focus() {
                        paint_focus_ring(ui, paint_r, lead_radius, p);
                    }
                }
                let fg = fg_col.gamma_multiply(alpha);
                let content_w = icon_w + icon_gap + lg.size().x;
                let sx = paint_r.center().x - content_w * 0.5;
                if let Some(icon) = self.icon {
                    let active = matches!(
                        self.style,
                        TwoUiButtonStyle::Primary | TwoUiButtonStyle::ContainedPrimary
                    ) || (is_enabled && (lead_resp.hovered() || lead_resp.is_pointer_button_down_on()));
                    icon.paint_for_state(
                        ui,
                        lead_resp.id,
                        Rect::from_center_size(
                            pos2(sx + icon_w * 0.5, paint_r.center().y),
                            Vec2::splat(icon_w),
                        ),
                        fg,
                        active,
                    );
                }
                ui.painter().galley(
                    pos2(
                        sx + icon_w + icon_gap,
                        paint_r.center().y - lg.size().y * 0.5,
                    ),
                    lg,
                    fg,
                );
            }

            if ui.is_rect_visible(trail_r) {
                let (pt, ht) = if is_enabled {
                    interaction_factors(ui, &trail_resp)
                } else {
                    (0.0, 0.0)
                };
                let fill = interactive_fill(base_fill, p, ht, 0.0).gamma_multiply(alpha);
                let paint_r = recoil_rect(trail_r, pt, 0.6);
                ui.painter()
                    .rect(paint_r, trail_radius, fill, stroke, StrokeKind::Inside);
                if is_enabled {
                    paint_touch_ripple(ui, paint_r, trail_radius, p, &trail_resp);
                    if trail_resp.has_focus() {
                        paint_focus_ring(ui, paint_r, trail_radius, p);
                    }
                }
                TwoUiIcon::ChevronDown.paint(
                    ui,
                    Rect::from_center_size(paint_r.center(), Vec2::splat(16.0)),
                    fg_col.gamma_multiply(alpha),
                );
            }

            let mut menu_clicked: Option<usize> = None;
            if is_enabled && !self.menu_items.is_empty() {
                Popup::menu(&trail_resp)
                    .frame(Frame::NONE)
                    .width(200.0)
                    .show(|ui| {
                        show_frosted_frame(
                            ui,
                            CornerRadius::same(22),
                            p.floating_surface,
                            Margin::symmetric(6, 6),
                            ElevationTier::Md,
                            dark,
                            |ui| {
                                if ui.input(|i| i.key_pressed(Key::Escape)) {
                                    ui.close();
                                }
                                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    for (idx, item) in self.menu_items.iter().enumerate() {
                                        let row_resp = show_action_menu_item(
                                            ui,
                                            item.label,
                                            item.icon,
                                            item.enabled,
                                            p,
                                        );
                                        if item.enabled && row_resp.clicked() {
                                            menu_clicked = Some(idx);
                                            ui.close();
                                        }
                                    }
                                });
                            },
                        );
                    });
            }

            let primary_clicked = is_enabled && lead_resp.clicked();
            let mut combined = lead_resp.union(trail_resp);
            if menu_clicked.is_some() {
                combined.mark_changed();
            }
            TwoUiSplitButtonResponse {
                primary_clicked,
                menu_clicked,
                response: combined,
            }
        })
        .inner
    }
}
