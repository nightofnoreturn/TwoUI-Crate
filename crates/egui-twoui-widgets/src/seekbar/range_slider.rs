use std::ops::RangeInclusive;

use egui::{
    pos2, vec2, Area, Color32, CornerRadius, CursorIcon, Key, Order, Rect, Response, Role, Sense,
    Ui, Widget, WidgetInfo,
};
use egui_twoui_tokens::{
    animate_spring, animate_toggle, ease_sine_out_80, font_id, interaction_factors,
    theme_from_ui, tokens::gray, SpringConfig, TwoUiFontWeight,
};

/// Clamps `(low, high)` into `min..=max`, optionally snaps both to `step`, and enforces at
/// least `min_sep` separation between the two bounds.
pub fn clamp_range_values(
    low: f32,
    high: f32,
    min: f32,
    max: f32,
    min_sep: f32,
    step: Option<f32>,
) -> (f32, f32) {
    let (lo_bound, hi_bound) = if min <= max { (min, max) } else { (max, min) };
    let span = (hi_bound - lo_bound).max(0.0);
    let sep = min_sep.clamp(0.0, span);

    let snap = |v: f32| -> f32 {
        let clamped = v.clamp(lo_bound, hi_bound);
        if let Some(s) = step {
            let s = s.max(1e-4);
            let k = ((clamped - lo_bound) / s).round();
            (lo_bound + k * s).clamp(lo_bound, hi_bound)
        } else {
            clamped
        }
    };

    let mut a = snap(low);
    let mut b = snap(high);
    if a > b {
        std::mem::swap(&mut a, &mut b);
    }
    if b - a < sep {
        let center = 0.5 * (a + b);
        a = (center - 0.5 * sep).max(lo_bound);
        b = (a + sep).min(hi_bound);
        a = (b - sep).max(lo_bound);
    }
    (a, b)
}

/// Dual-thumb horizontal range slider with desktop hover/wheel/keyboard ergonomics and floating
/// value bubbles.
pub struct TwoUiRangeSlider<'a> {
    low: &'a mut f32,
    high: &'a mut f32,
    range: RangeInclusive<f32>,
    min_separation: f32,
    step: Option<f32>,
    show_value_bubble: Option<bool>,
    enabled: bool,
}

impl<'a> TwoUiRangeSlider<'a> {
    pub fn new(low: &'a mut f32, high: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            low,
            high,
            range,
            min_separation: 0.0,
            step: None,
            show_value_bubble: None,
            enabled: true,
        }
    }

    /// Sets the minimum separation allowed between the lower and upper thumbs.
    pub fn min_separation(mut self, sep: f32) -> Self {
        self.min_separation = sep.max(0.0);
        self
    }

    /// Snaps both thumbs to fixed increments of `step`.
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step.max(1e-4));
        self
    }

    pub fn show_value_bubble(mut self, show: bool) -> Self {
        self.show_value_bubble = Some(show);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn format_val(v: f32) -> String {
        if (v - v.round()).abs() < 0.05 {
            format!("{:.0}", v.round())
        } else {
            format!("{v:.1}")
        }
    }

    fn paint_value_bubble(
        ui: &Ui,
        id: egui::Id,
        thumb_pos: egui::Pos2,
        value: f32,
        bubble_t: f32,
    ) {
        if bubble_t <= 0.01 {
            return;
        }
        let theme = theme_from_ui(ui);
        let bg = if theme.mode.is_dark() {
            Color32::from_rgba_unmultiplied(0x3A, 0x3A, 0x3D, 0xEB)
        } else {
            Color32::from_rgba_unmultiplied(0x25, 0x25, 0x28, 0xEB)
        }
        .gamma_multiply(bubble_t);
        let fg = gray::GRAY_01.gamma_multiply(bubble_t);
        let text = Self::format_val(value);
        let galley =
            ui.painter()
                .layout_no_wrap(text, font_id(ui, 12.5, TwoUiFontWeight::SemiBold), fg);
        let pill_size = vec2((galley.size().x + 18.0).max(32.0), 26.0);
        let screen = ui.ctx().content_rect();
        let raw_pos = pos2(
            thumb_pos.x - pill_size.x * 0.5,
            thumb_pos.y - 40.0 - (1.0 - bubble_t) * 4.0,
        );
        let clamped_pos = pos2(
            raw_pos.x.clamp(
                screen.left() + 8.0,
                (screen.right() - pill_size.x - 8.0).max(screen.left() + 8.0),
            ),
            raw_pos.y.clamp(
                screen.top() + 8.0,
                (screen.bottom() - pill_size.y - 8.0).max(screen.top() + 8.0),
            ),
        );
        Area::new(id)
            .order(Order::Tooltip)
            .interactable(false)
            .fixed_pos(clamped_pos)
            .show(ui.ctx(), |ui| {
                let (br, _) = ui.allocate_exact_size(pill_size, Sense::hover());
                ui.painter().rect_filled(br, CornerRadius::same(13), bg);
                ui.painter().galley(
                    pos2(
                        br.center().x - galley.size().x * 0.5,
                        br.center().y - galley.size().y * 0.5,
                    ),
                    galley,
                    fg,
                );
            });
    }
}

impl Widget for TwoUiRangeSlider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let is_enabled = self.enabled && ui.is_enabled();

        let min = *self.range.start();
        let max = *self.range.end();
        let span = (max - min).max(1e-5);

        let (clamped_lo, clamped_hi) =
            clamp_range_values(*self.low, *self.high, min, max, self.min_separation, self.step);
        *self.low = clamped_lo;
        *self.high = clamped_hi;

        let width = ui.available_width().max(120.0);
        let sense = if is_enabled {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, 36.0), sense);

        let pad = 16.0_f32;
        let left = rect.left() + pad;
        let right = (rect.right() - pad).max(left + 1.0);
        let usable_w = right - left;

        let lo_t = ((*self.low - min) / span).clamp(0.0, 1.0);
        let hi_t = ((*self.high - min) / span).clamp(0.0, 1.0);
        let lo_x = egui::lerp(left..=right, lo_t);
        let hi_x = egui::lerp(left..=right, hi_t);

        let active_key = response.id.with("rng_active_thumb");
        let mut active_thumb: Option<u8> = ui.ctx().data(|d| d.get_temp::<Option<u8>>(active_key)).unwrap_or(None);

        let dragging = is_enabled && (response.dragged() || response.is_pointer_button_down_on());
        if is_enabled {
            response = response.on_hover_cursor(if dragging {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
        }

        if is_enabled {
            if let Some(pos) = response.interact_pointer_pos() {
                if response.drag_started() || response.clicked() || active_thumb.is_none() {
                    let dl = (pos.x - lo_x).abs();
                    let dh = (pos.x - hi_x).abs();
                    let chosen = if (dl - dh).abs() < 1.0 {
                        if pos.x >= hi_x { 1 } else { 0 }
                    } else if dl <= dh {
                        0
                    } else {
                        1
                    };
                    active_thumb = Some(chosen);
                }

                if response.dragged() || response.clicked() {
                    let frac = ((pos.x - left) / usable_w).clamp(0.0, 1.0);
                    let target_val = min + frac * span;
                    let (next_lo, next_hi) = match active_thumb {
                        Some(0) => {
                            let max_lo = (*self.high - self.min_separation.min(span)).max(min);
                            let raw_lo = target_val.min(max_lo);
                            clamp_range_values(
                                raw_lo,
                                *self.high,
                                min,
                                max,
                                self.min_separation,
                                self.step,
                            )
                        }
                        _ => {
                            let min_hi = (*self.low + self.min_separation.min(span)).min(max);
                            let raw_hi = target_val.max(min_hi);
                            clamp_range_values(
                                *self.low,
                                raw_hi,
                                min,
                                max,
                                self.min_separation,
                                self.step,
                            )
                        }
                    };
                    if (next_lo - *self.low).abs() > 1e-4 || (next_hi - *self.high).abs() > 1e-4 {
                        *self.low = next_lo;
                        *self.high = next_hi;
                        response.mark_changed();
                    }
                }
            } else if !dragging && active_thumb.is_some() && !response.has_focus() {
                // Preserve last active thumb while focused for keyboard nudging; clear on blur.
            }

            if response.drag_started() || response.clicked() {
                response.request_focus();
            }

            if response.hovered() {
                let wheel_y = ui.input(|i| i.smooth_scroll_delta.y);
                if wheel_y.abs() > 0.25 {
                    let step_delta = self.step.unwrap_or(span * 0.02) * wheel_y.signum();
                    let target = if let Some(hpos) = ui.ctx().pointer_hover_pos() {
                        if (hpos.x - lo_x).abs() <= (hpos.x - hi_x).abs() {
                            0
                        } else {
                            1
                        }
                    } else {
                        active_thumb.unwrap_or(1)
                    };
                    active_thumb = Some(target);
                    let (nlo, nhi) = if target == 0 {
                        clamp_range_values(
                            *self.low + step_delta,
                            *self.high,
                            min,
                            max,
                            self.min_separation,
                            self.step,
                        )
                    } else {
                        clamp_range_values(
                            *self.low,
                            *self.high + step_delta,
                            min,
                            max,
                            self.min_separation,
                            self.step,
                        )
                    };
                    if (nlo - *self.low).abs() > 1e-4 || (nhi - *self.high).abs() > 1e-4 {
                        *self.low = nlo;
                        *self.high = nhi;
                        response.mark_changed();
                    }
                }
            }

            if response.has_focus() {
                let key_dir = if ui.input(|i| i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowUp))
                {
                    1.0
                } else if ui.input(|i| i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowDown))
                {
                    -1.0
                } else {
                    0.0
                };
                if key_dir != 0.0 {
                    let delta = self.step.unwrap_or(span * 0.02) * key_dir;
                    let thumb = active_thumb.unwrap_or(1);
                    let (nlo, nhi) = if thumb == 0 {
                        clamp_range_values(
                            *self.low + delta,
                            *self.high,
                            min,
                            max,
                            self.min_separation,
                            self.step,
                        )
                    } else {
                        clamp_range_values(
                            *self.low,
                            *self.high + delta,
                            min,
                            max,
                            self.min_separation,
                            self.step,
                        )
                    };
                    if (nlo - *self.low).abs() > 1e-4 || (nhi - *self.high).abs() > 1e-4 {
                        *self.low = nlo;
                        *self.high = nhi;
                        response.mark_changed();
                    }
                }
            }
        }

        ui.ctx().data_mut(|d| d.insert_temp(active_key, active_thumb));

        if ui.is_rect_visible(rect) {
            let (pt, ht) = if is_enabled {
                interaction_factors(ui, &response)
            } else {
                (0.0, 0.0)
            };
            let expand_t = animate_toggle(
                ui,
                response.id.with("rng_expand"),
                dragging || response.hovered(),
                0.15,
                ease_sine_out_80,
            );
            let alpha = if is_enabled { 1.0 } else { 0.42 };
            let track_h = egui::lerp(12.0..=18.0, expand_t);
            let cy = rect.center().y;

            let lo_t_now = ((*self.low - min) / span).clamp(0.0, 1.0);
            let hi_t_now = ((*self.high - min) / span).clamp(0.0, 1.0);
            let lx = egui::lerp(left..=right, lo_t_now);
            let hx = egui::lerp(left..=right, hi_t_now);

            let track_r = Rect::from_min_max(
                pos2(left - 8.0, cy - track_h * 0.5),
                pos2(right + 8.0, cy + track_h * 0.5),
            );
            ui.painter().rect_filled(
                track_r,
                CornerRadius::same((track_h * 0.5).ceil() as u8),
                p.progress_track.gamma_multiply(alpha),
            );

            let active_r = Rect::from_min_max(
                pos2(lx - 6.0, cy - track_h * 0.5),
                pos2(hx + 6.0, cy + track_h * 0.5),
            );
            ui.painter().rect_filled(
                active_r,
                CornerRadius::same((track_h * 0.5).ceil() as u8),
                p.primary.gamma_multiply(alpha),
            );

            let effects = theme_from_ui(ui).effects;
            for (thumb_idx, tx) in [(0u8, lx), (1u8, hx)] {
                let is_act = dragging && active_thumb == Some(thumb_idx);
                let center = pos2(tx, cy);
                let outer_r = if effects.expressive_motion {
                    let pop = animate_spring(
                        ui,
                        response.id.with(("rng_pop", thumb_idx)),
                        if is_act {
                            1.0
                        } else if ht > 0.05 {
                            0.4
                        } else {
                            0.0
                        },
                        SpringConfig::SNAPPY,
                    );
                    (9.5 + 2.5 * pop.clamp(0.0, 1.2)) * (1.0 - 0.04 * pt)
                } else {
                    let pop = animate_toggle(
                        ui,
                        response.id.with(("rng_pop", thumb_idx)),
                        is_act,
                        0.14,
                        ease_sine_out_80,
                    );
                    (9.5 + 1.5 * pop) * (1.0 - 0.04 * pt)
                };
                ui.painter()
                    .circle_filled(center, outer_r, p.primary.gamma_multiply(alpha));
                ui.painter()
                    .circle_filled(center, outer_r * 0.44, p.surface.gamma_multiply(alpha));
            }

            if self.show_value_bubble.unwrap_or(effects.slider_value_bubble) {
                let bubble_t = animate_toggle(
                    ui,
                    response.id.with("rng_bubble"),
                    dragging,
                    0.14,
                    ease_sine_out_80,
                );
                if bubble_t > 0.01 {
                    let (tx, val, tag) = match active_thumb {
                        Some(0) => (lx, *self.low, "rng_b_lo"),
                        _ => (hx, *self.high, "rng_b_hi"),
                    };
                    Self::paint_value_bubble(
                        ui,
                        response.id.with(tag),
                        pos2(tx, cy),
                        val,
                        bubble_t,
                    );
                }
            }
        }

        let mid = f64::from((*self.low + *self.high) * 0.5);
        response.widget_info(|| WidgetInfo::slider(is_enabled, mid, "Range slider"));
        let _ = Role::Slider;
        response
    }
}

#[cfg(test)]
mod tests {
    use super::clamp_range_values;

    #[test]
    fn clamps_snaps_and_enforces_separation() {
        let (lo, hi) = clamp_range_values(-5.0, 120.0, 0.0, 100.0, 10.0, Some(5.0));
        assert_eq!((lo, hi), (0.0, 100.0));

        let (lo2, hi2) = clamp_range_values(48.0, 50.0, 0.0, 100.0, 15.0, None);
        assert!((hi2 - lo2 - 15.0).abs() < 1e-4);
        assert!(lo2 >= 0.0 && hi2 <= 100.0);

        let (lo3, hi3) = clamp_range_values(70.0, 30.0, 0.0, 100.0, 0.0, Some(10.0));
        assert_eq!((lo3, hi3), (30.0, 70.0));
    }
}
