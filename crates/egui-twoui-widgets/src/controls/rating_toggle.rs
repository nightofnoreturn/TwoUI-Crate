use egui::{
    pos2, vec2, Color32, CornerRadius, Key, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2, Widget, WidgetInfo,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_spring, animate_toggle, apply_interactive_cursor, ease_release, font_id,
    interaction_factors, interactive_fill, paint_focus_ring, paint_touch_ripple, recoil_rect,
    theme_from_ui, tokens::dimens, SpringConfig, TwoUiFontWeight,
};

/// Clamps `raw` to `0.0..=max_stars` and snaps to the nearest multiple of `step`.
pub fn snap_rating(raw: f32, max_stars: usize, step: f32) -> f32 {
    let max = max_stars as f32;
    let step = step.max(0.05);
    let clamped = raw.clamp(0.0, max);
    let snapped = (clamped / step).round() * step;
    snapped.clamp(0.0, max)
}

/// Interactive desktop-friendly star rating bar supporting full/half-step selection, hover preview,
/// keyboard arrow stepping, and read-only indicator mode.
pub struct TwoUiRatingBar<'a> {
    rating: &'a mut f32,
    num_stars: usize,
    step_size: f32,
    star_size: f32,
    spacing: f32,
    active_color: Option<Color32>,
    indicator: bool,
    enabled: bool,
}

impl<'a> TwoUiRatingBar<'a> {
    pub fn new(rating: &'a mut f32) -> Self {
        Self {
            rating,
            num_stars: 5,
            step_size: 0.5,
            star_size: 26.0,
            spacing: 6.0,
            active_color: None,
            indicator: false,
            enabled: true,
        }
    }

    pub fn num_stars(mut self, count: usize) -> Self {
        self.num_stars = count.clamp(1, 10);
        self
    }

    pub fn step_size(mut self, step: f32) -> Self {
        self.step_size = step.clamp(0.1, 1.0);
        self
    }

    pub fn star_size(mut self, size: f32) -> Self {
        self.star_size = size.clamp(14.0, 48.0);
        self
    }

    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }

    pub fn active_color(mut self, color: Color32) -> Self {
        self.active_color = Some(color);
        self
    }

    /// Makes the rating bar read-only (display only).
    pub fn indicator(mut self, is_indicator: bool) -> Self {
        self.indicator = is_indicator;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn rating_from_x(&self, row_left: f32, ptr_x: f32) -> f32 {
        let pitch = self.star_size + self.spacing;
        let rel_x = (ptr_x - row_left).max(0.0);
        let idx = (rel_x / pitch).floor().min((self.num_stars - 1) as f32);
        let in_star = ((rel_x - idx * pitch) / self.star_size).clamp(0.0, 1.0);
        let raw = if rel_x <= 3.0 { 0.0 } else { idx + in_star };
        snap_rating(raw, self.num_stars, self.step_size)
    }
}

impl Widget for TwoUiRatingBar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let interactive = !self.indicator && self.enabled && ui.is_enabled();
        let total_w =
            self.num_stars as f32 * self.star_size + (self.num_stars - 1) as f32 * self.spacing;
        let total_h = self.star_size + 6.0;

        let sense = if interactive {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(vec2(total_w, total_h), sense);
        let mut response = apply_interactive_cursor(response, interactive);

        let mut preview_rating = *self.rating;
        let mut hovered_star: Option<usize> = None;
        if interactive {
            if let Some(pos) = response.interact_pointer_pos() {
                if response.clicked() || response.dragged() {
                    let next = self.rating_from_x(rect.left(), pos.x);
                    if (next - *self.rating).abs() > 1e-4 {
                        *self.rating = next;
                        response.mark_changed();
                    }
                    preview_rating = *self.rating;
                }
            } else if response.hovered() {
                if let Some(pos) = ui.ctx().pointer_hover_pos() {
                    if rect.contains(pos) {
                        preview_rating = self.rating_from_x(rect.left(), pos.x);
                        let pitch = self.star_size + self.spacing;
                        hovered_star = Some(
                            (((pos.x - rect.left()).max(0.0) / pitch) as usize)
                                .min(self.num_stars - 1),
                        );
                    }
                }
            }

            if response.hovered() {
                let delta = if ui.input(|i| i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowUp))
                {
                    self.step_size
                } else if ui.input(|i| i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowDown))
                {
                    -self.step_size
                } else {
                    0.0
                };
                if delta.abs() > 1e-4 {
                    let next = snap_rating(*self.rating + delta, self.num_stars, self.step_size);
                    if (next - *self.rating).abs() > 1e-4 {
                        *self.rating = next;
                        response.mark_changed();
                        preview_rating = next;
                    }
                }
            }
        }

        if ui.is_rect_visible(rect) {
            let alpha = if self.enabled && ui.is_enabled() {
                1.0
            } else {
                0.42
            };
            let active_col = self.active_color.unwrap_or(p.primary).gamma_multiply(alpha);
            let inactive_col = p.text_muted.gamma_multiply(0.7 * alpha);
            let pitch = self.star_size + self.spacing;

            let expressive = theme_from_ui(ui).effects.expressive_motion;
            for i in 0..self.num_stars {
                let draw_size = if expressive {
                    let is_hov = hovered_star == Some(i);
                    let pop = animate_spring(
                        ui,
                        response.id.with(("star_pop", i)),
                        if is_hov { 1.0 } else { 0.0 },
                        SpringConfig::SNAPPY,
                    );
                    self.star_size * (1.0 + 0.12 * pop.clamp(0.0, 1.2))
                } else {
                    self.star_size
                };
                let cx = rect.left() + i as f32 * pitch + self.star_size * 0.5;
                let star_rect = Rect::from_center_size(pos2(cx, rect.center().y), Vec2::splat(draw_size));

                TwoUiIcon::StarOutline
                    .outlined()
                    .paint(ui, star_rect, inactive_col);

                let fill_frac = (preview_rating - i as f32).clamp(0.0, 1.0);
                if fill_frac > 0.01 {
                    if fill_frac >= 0.99 {
                        TwoUiIcon::Star.filled().paint(ui, star_rect, active_col);
                    } else {
                        let clip_rect = Rect::from_min_max(
                            star_rect.min,
                            pos2(
                                star_rect.left() + star_rect.width() * fill_frac,
                                star_rect.bottom(),
                            ),
                        );
                        let mut clip_ui = ui.new_child(UiBuilder::new().max_rect(clip_rect));
                        clip_ui.set_clip_rect(clip_rect);
                        TwoUiIcon::Star.filled().paint(&clip_ui, star_rect, active_col);
                    }
                }
            }
            if interactive && response.has_focus() {
                paint_focus_ring(ui, rect, CornerRadius::same(8), p);
            }
        }

        let current = *self.rating;
        response.widget_info(|| WidgetInfo::slider(interactive, f64::from(current), "Rating"));
        response
    }
}

/// Stateful pill toggle button with animated accent fill and outline-to-filled icon transition.
pub struct TwoUiToggleButton<'a> {
    checked: &'a mut bool,
    label: String,
    icon: Option<TwoUiIcon>,
    min_size: Option<Vec2>,
    enabled: bool,
}

impl<'a> TwoUiToggleButton<'a> {
    pub fn new(checked: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            checked,
            label: label.into(),
            icon: None,
            min_size: None,
            enabled: true,
        }
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn min_size(mut self, size: Vec2) -> Self {
        self.min_size = Some(size);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Widget for TwoUiToggleButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let is_enabled = self.enabled && ui.is_enabled();

        let font = font_id(
            ui,
            dimens::TEXT_BUTTON,
            if *self.checked {
                TwoUiFontWeight::SemiBold
            } else {
                TwoUiFontWeight::Medium
            },
        );
        let galley = ui
            .painter()
            .layout_no_wrap(self.label.clone(), font, Color32::WHITE);
        let icon_w = if self.icon.is_some() { 18.0 } else { 0.0 };
        let icon_gap = if self.icon.is_some() && !self.label.is_empty() {
            8.0
        } else {
            0.0
        };
        let min_sz = self
            .min_size
            .unwrap_or(vec2(72.0, dimens::BUTTON_MIN_HEIGHT));
        let width = (galley.size().x + icon_w + icon_gap + 34.0).max(min_sz.x);
        let height = (galley.size().y + 16.0).max(min_sz.y);

        let sense = if is_enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
        let mut response = apply_interactive_cursor(response, is_enabled);

        if is_enabled && response.clicked() {
            *self.checked = !*self.checked;
            response.mark_changed();
        }

        if ui.is_rect_visible(rect) {
            let (pt, ht) = if is_enabled {
                interaction_factors(ui, &response)
            } else {
                (0.0, 0.0)
            };
            let sel_t = animate_toggle(
                ui,
                response.id.with("tbtn_sel"),
                *self.checked,
                0.16,
                ease_release,
            );
            let alpha = if is_enabled { 1.0 } else { 0.42 };
            let radius = CornerRadius::same(dimens::BUTTON_CORNER_RADIUS);
            let base_fill = p.surface_container.lerp_to_gamma(p.primary, sel_t);
            let fill = interactive_fill(base_fill, p, ht, 0.0).gamma_multiply(alpha);
            let border = if *self.checked || theme.show_button_shapes {
                Stroke::NONE
            } else {
                Stroke::new(0.8, p.divider.gamma_multiply(alpha))
            };

            let paint_r = recoil_rect(rect, pt, 0.6);
            ui.painter()
                .rect(rect, radius, fill, border, StrokeKind::Inside);
            if is_enabled {
                paint_touch_ripple(ui, rect, radius, p, &response);
                if response.has_focus() {
                    paint_focus_ring(ui, rect, radius, p);
                }
            }

            let fg = p
                .text_primary
                .lerp_to_gamma(p.on_primary, sel_t)
                .gamma_multiply(alpha);
            let content_w = icon_w + icon_gap + galley.size().x;
            let sx = paint_r.center().x - content_w * 0.5;
            if let Some(icon) = self.icon {
                let icon_active = *self.checked
                    || (is_enabled && (response.hovered() || response.is_pointer_button_down_on()));
                icon.paint_for_state(
                    ui,
                    response.id,
                    Rect::from_center_size(
                        pos2(sx + icon_w * 0.5, paint_r.center().y),
                        Vec2::splat(icon_w),
                    ),
                    fg,
                    icon_active,
                );
            }
            if !self.label.is_empty() {
                ui.painter().galley(
                    pos2(
                        sx + icon_w + icon_gap,
                        paint_r.center().y - galley.size().y * 0.5,
                    ),
                    galley,
                    fg,
                );
            }
        }

        let checked_val = *self.checked;
        response.widget_info(|| {
            WidgetInfo::selected(Role::Button, is_enabled, checked_val, &self.label)
        });
        response
    }
}

#[cfg(test)]
mod tests {
    use super::snap_rating;

    #[test]
    fn snap_rating_clamps_and_steps() {
        assert!((snap_rating(-1.0, 5, 0.5) - 0.0).abs() < 1e-4);
        assert!((snap_rating(3.26, 5, 0.5) - 3.5).abs() < 1e-4);
        assert!((snap_rating(3.24, 5, 0.5) - 3.0).abs() < 1e-4);
        assert!((snap_rating(6.4, 5, 1.0) - 5.0).abs() < 1e-4);
    }
}
