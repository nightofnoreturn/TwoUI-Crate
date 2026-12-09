use std::sync::Arc;

use egui::{
    pos2, vec2, Galley, Id, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo,
};
use egui_twoui_tokens::{
    animate_spring, animate_toggle, apply_interactive_cursor, cubic_bezier, ease_elastic_40,
    ease_sine_out_70, ease_sine_out_80, font_id, interaction_factors, paint_focus_ring,
    theme_from_ui, SpringConfig, TwoUiFontWeight, TwoUiPalette,
};

const CONTROL_BOX_SIZE: f32 = 22.0;

fn layout_control(
    ui: &mut Ui,
    label: Option<&str>,
    is_enabled: bool,
    p: &TwoUiPalette,
) -> (Rect, Response, Option<Arc<Galley>>) {
    let sense = if is_enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let text_col = if is_enabled {
        p.text_primary
    } else {
        p.text_disabled
    };
    let text_galley = label.map(|lbl| {
        ui.painter().layout_no_wrap(
            lbl.to_owned(),
            font_id(ui, 15.5, TwoUiFontWeight::Regular),
            text_col,
        )
    });
    let width = match &text_galley {
        Some(g) => CONTROL_BOX_SIZE + 12.0 + g.size().x,
        None => CONTROL_BOX_SIZE + 4.0,
    };
    let height = text_galley
        .as_ref()
        .map_or(CONTROL_BOX_SIZE + 6.0, |g| g.size().y.max(CONTROL_BOX_SIZE) + 8.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
    (rect, response, text_galley)
}

fn paint_control_label(
    ui: &Ui,
    rect: Rect,
    galley: Option<Arc<Galley>>,
    is_enabled: bool,
    p: &TwoUiPalette,
) {
    if let Some(galley) = galley {
        let text_pos = pos2(
            rect.left() + CONTROL_BOX_SIZE + 14.0,
            rect.center().y - galley.size().y * 0.5,
        );
        let text_col = if is_enabled {
            p.text_primary
        } else {
            p.text_disabled
        };
        ui.painter().galley(text_pos, galley, text_col);
    }
}

/// Circular animated checkbox.
pub struct TwoUiCheckBox<'a> {
    checked: &'a mut bool,
    label: Option<String>,
    enabled: bool,
}

impl<'a> TwoUiCheckBox<'a> {
    pub fn new(checked: &'a mut bool) -> Self {
        Self {
            checked,
            label: None,
            enabled: true,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Paints a circular checkbox centered at `center` without allocating UI space.
    pub fn paint_only(
        ui: &Ui,
        anim_id: Id,
        center: egui::Pos2,
        checked: bool,
        enabled: bool,
        press_t: f32,
    ) {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let raw_t = ui
            .ctx()
            .animate_bool_with_time(anim_id, checked, 0.22);
        let check_t = if theme.effects.expressive_motion && checked {
            ease_elastic_40(raw_t)
        } else {
            ease_sine_out_70(raw_t)
        };

        let r = (CONTROL_BOX_SIZE * 0.5) * (1.0 - 0.08 * press_t);
        let alpha = if enabled { 1.0 } else { 0.4 };
        let clamped_t = check_t.clamp(0.0, 1.0);

        if raw_t > 0.01 {
            ui.painter().circle_filled(
                center,
                r * (0.82 + 0.18 * check_t),
                p.primary.gamma_multiply(clamped_t * alpha),
            );
        }
        if raw_t < 0.99 {
            let ring_color = p.text_muted.gamma_multiply((1.0 - raw_t) * alpha);
            ui.painter()
                .circle_stroke(center, r, Stroke::new(1.75, ring_color));
        }
        let draw_t = ease_sine_out_80(((raw_t - 0.18) / 0.82).clamp(0.0, 1.0));
        if draw_t > 0.01 {
            let s = CONTROL_BOX_SIZE;
            let p0 = center + vec2(-0.27 * s, 0.02 * s);
            let p1 = center + vec2(-0.07 * s, 0.23 * s);
            let p2 = center + vec2(0.28 * s, -0.20 * s);
            let l1 = p0.distance(p1);
            let l2 = p1.distance(p2);
            let dist = draw_t * (l1 + l2);
            let chk_col = p.on_primary.gamma_multiply(alpha * draw_t.min(1.0));
            let stroke = Stroke::new(2.1, chk_col);

            let u1 = (dist / l1.max(1e-3)).clamp(0.0, 1.0);
            let end1 = p0.lerp(p1, u1);
            ui.painter().line_segment([p0, end1], stroke);
            ui.painter().circle_filled(p0, 1.05, chk_col);
            ui.painter().circle_filled(end1, 1.05, chk_col);
            if dist > l1 {
                let u2 = ((dist - l1) / l2.max(1e-3)).clamp(0.0, 1.0);
                let end2 = p1.lerp(p2, u2);
                ui.painter().line_segment([p1, end2], stroke);
                ui.painter().circle_filled(end2, 1.05, chk_col);
            }
        }
    }
}

impl Widget for TwoUiCheckBox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let is_enabled = self.enabled && ui.is_enabled();
        let (rect, response, text_galley) =
            layout_control(ui, self.label.as_deref(), is_enabled, p);
        let mut response = apply_interactive_cursor(response, is_enabled);

        if is_enabled && response.clicked() {
            *self.checked = !*self.checked;
            response.mark_changed();
        }

        if ui.is_rect_visible(rect) {
            let (press_t, _) = if is_enabled {
                interaction_factors(ui, &response)
            } else {
                (0.0, 0.0)
            };

            let circle_center = pos2(rect.left() + CONTROL_BOX_SIZE * 0.5 + 2.0, rect.center().y);
            if press_t > 0.001 {
                ui.painter().circle_filled(
                    circle_center,
                    CONTROL_BOX_SIZE * 0.56,
                    p.press_overlay.gamma_multiply(press_t),
                );
            }

            Self::paint_only(
                ui,
                response.id.with("twoui_chk"),
                circle_center,
                *self.checked,
                is_enabled,
                press_t,
            );
            if is_enabled && response.has_focus() {
                let focus_r =
                    Rect::from_center_size(circle_center, vec2(CONTROL_BOX_SIZE, CONTROL_BOX_SIZE));
                paint_focus_ring(ui, focus_r, egui::CornerRadius::same(11), p);
            }

            paint_control_label(ui, rect, text_galley, is_enabled, p);
        }

        let checked_val = *self.checked;
        let acc_label = self.label.as_deref().unwrap_or("CheckBox");
        response.widget_info(|| {
            WidgetInfo::selected(Role::CheckBox, is_enabled, checked_val, acc_label)
        });
        response
    }
}

/// Circular animated radio button.
pub struct TwoUiRadioButton {
    selected: bool,
    label: Option<String>,
    enabled: bool,
}

impl TwoUiRadioButton {
    pub fn new(selected: bool) -> Self {
        Self {
            selected,
            label: None,
            enabled: true,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Paints a radio button centered at `center` without allocating UI space.
    pub fn paint_only(
        ui: &Ui,
        anim_id: Id,
        center: egui::Pos2,
        selected: bool,
        enabled: bool,
        press_t: f32,
    ) {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let ring_t = animate_toggle(ui, anim_id.with("ring"), selected, 0.14, ease_sine_out_80);
        let expressive = theme.effects.expressive_motion;
        let dot_t = if expressive {
            animate_spring(
                ui,
                anim_id.with("dot"),
                if selected { 1.0 } else { 0.0 },
                SpringConfig::BOUNCY,
            )
        } else {
            animate_toggle(ui, anim_id.with("dot"), selected, 0.23, |u| {
                cubic_bezier(0.365, 0.483, 0.0, 1.215, u)
            })
        };
        let alpha = if enabled { 1.0 } else { 0.4 };
        let ring_pulse = if expressive {
            1.0 + 0.08 * (ring_t * (1.0 - ring_t) * 4.0)
        } else {
            1.0
        };
        let outer_r = 10.0 * (1.0 - 0.08 * press_t) * ring_pulse;

        let ring_color = p
            .text_muted
            .lerp_to_gamma(p.primary, ring_t.clamp(0.0, 1.0))
            .gamma_multiply(alpha);
        ui.painter()
            .circle_stroke(center, outer_r, Stroke::new(1.85, ring_color));

        if dot_t > 0.02 {
            ui.painter().circle_filled(
                center,
                (5.2 * dot_t).max(0.0),
                p.primary.gamma_multiply(alpha * dot_t.clamp(0.0, 1.0)),
            );
        }
    }
}

impl Widget for TwoUiRadioButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let is_enabled = self.enabled && ui.is_enabled();
        let (rect, response, text_galley) =
            layout_control(ui, self.label.as_deref(), is_enabled, p);
        let response = apply_interactive_cursor(response, is_enabled);

        if ui.is_rect_visible(rect) {
            let (press_t, _) = if is_enabled {
                interaction_factors(ui, &response)
            } else {
                (0.0, 0.0)
            };
            let center = pos2(rect.left() + CONTROL_BOX_SIZE * 0.5 + 2.0, rect.center().y);
            if press_t > 0.001 {
                ui.painter().circle_filled(
                    center,
                    CONTROL_BOX_SIZE * 0.56,
                    p.press_overlay.gamma_multiply(press_t),
                );
            }

            Self::paint_only(
                ui,
                response.id.with("twoui_radio"),
                center,
                self.selected,
                is_enabled,
                press_t,
            );
            if is_enabled && response.has_focus() {
                let focus_r = Rect::from_center_size(center, vec2(20.0, 20.0));
                paint_focus_ring(ui, focus_r, egui::CornerRadius::same(10), p);
            }
            paint_control_label(ui, rect, text_galley, is_enabled, p);
        }

        let acc_label = self.label.as_deref().unwrap_or("RadioButton");
        response.widget_info(|| {
            WidgetInfo::selected(Role::RadioButton, is_enabled, self.selected, acc_label)
        });
        response
    }
}
