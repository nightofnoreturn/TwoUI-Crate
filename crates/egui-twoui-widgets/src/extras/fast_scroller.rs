use egui::{
    pos2, vec2, Area, Context, CornerRadius, CursorIcon, Id, Margin, Order, Rect, Response,
    RichText, Sense, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_presence_ctx, animate_toggle, ease_sine_out_80, font_id, interaction_factors,
    paint_touch_ripple, recoil_rect, show_frosted_frame, theme_from_ui, ElevationTier,
    TwoUiFontWeight,
};

/// Computes `(thumb_top, thumb_height)` clamped inside `[track_top, track_top + track_h]` for a
/// normalized `scroll_fraction` in `0.0..=1.0` and `visible_ratio` in `0.0..=1.0`.
pub fn thumb_geometry(
    track_top: f32,
    track_h: f32,
    visible_ratio: f32,
    scroll_fraction: f32,
) -> (f32, f32) {
    let track_h = track_h.max(1.0);
    let min_thumb = 32.0_f32.min(track_h);
    let thumb_h = (track_h * visible_ratio.clamp(0.08, 1.0)).clamp(min_thumb, track_h);
    let travel = (track_h - thumb_h).max(0.0);
    let thumb_top = track_top + travel * scroll_fraction.clamp(0.0, 1.0);
    (thumb_top, thumb_h)
}

/// Interactive desktop fast-scrollbar rail with smooth hover thumb expansion and a floating
/// borderless frosted section preview bubble during drag scrubbing.
pub struct TwoUiFastScroller<'a> {
    id_salt: &'a str,
    scroll_fraction: &'a mut f32,
    visible_ratio: f32,
    section_label: Option<String>,
    height: Option<f32>,
}

impl<'a> TwoUiFastScroller<'a> {
    pub fn new(id_salt: &'a str, scroll_fraction: &'a mut f32) -> Self {
        Self {
            id_salt,
            scroll_fraction,
            visible_ratio: 0.25,
            section_label: None,
            height: None,
        }
    }

    pub fn visible_ratio(mut self, ratio: f32) -> Self {
        self.visible_ratio = ratio.clamp(0.05, 1.0);
        self
    }

    pub fn section_label(mut self, label: impl Into<String>) -> Self {
        self.section_label = Some(label.into());
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(80.0));
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let dark = theme.mode.is_dark();

        let track_h = self
            .height
            .unwrap_or_else(|| ui.available_height().clamp(140.0, 480.0));
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(22.0, track_h), Sense::click_and_drag());

        let dragging = response.dragged() || response.is_pointer_button_down_on();
        response = response.on_hover_cursor(if dragging {
            CursorIcon::Grabbing
        } else {
            CursorIcon::Grab
        });

        let pad_v = 6.0;
        let inner_top = rect.top() + pad_v;
        let inner_h = (rect.height() - pad_v * 2.0).max(16.0);
        let (_, thumb_h) = thumb_geometry(inner_top, inner_h, self.visible_ratio, *self.scroll_fraction);
        let travel = (inner_h - thumb_h).max(1.0);

        if (dragging || response.clicked()) && response.interact_pointer_pos().is_some() {
            if let Some(pos) = response.interact_pointer_pos() {
                let frac = ((pos.y - (inner_top + thumb_h * 0.5)) / travel).clamp(0.0, 1.0);
                if (frac - *self.scroll_fraction).abs() > 1e-4 {
                    *self.scroll_fraction = frac;
                    response.mark_changed();
                }
            }
        }

        let (thumb_top, thumb_h) =
            thumb_geometry(inner_top, inner_h, self.visible_ratio, *self.scroll_fraction);

        if ui.is_rect_visible(rect) {
            let expand_t = animate_toggle(
                ui,
                Id::unique((self.id_salt, "fs_expand")),
                response.hovered() || dragging,
                0.14,
                ease_sine_out_80,
            );

            let track_w = 3.0;
            ui.painter().rect_filled(
                Rect::from_center_size(rect.center(), vec2(track_w, inner_h)),
                CornerRadius::same(2),
                p.divider.gamma_multiply(0.55),
            );

            let thumb_w = egui::lerp(4.5..=8.5, expand_t);
            let thumb_col = if dragging {
                p.primary
            } else if response.hovered() {
                p.text_secondary
            } else {
                p.text_muted.gamma_multiply(0.75)
            };
            let thumb_r = Rect::from_min_size(
                pos2(rect.center().x - thumb_w * 0.5, thumb_top),
                vec2(thumb_w, thumb_h),
            );
            ui.painter()
                .rect_filled(thumb_r, CornerRadius::same(5), thumb_col);

            let bubble_pres = animate_presence_ctx(
                ui.ctx(),
                Id::unique((self.id_salt, "fs_bubble_pres")),
                dragging && self.section_label.is_some(),
                0.12,
                0.14,
            );
            if bubble_pres.visible {
                if let Some(sec) = &self.section_label {
                    let alpha_t = bubble_pres.alpha_t();
                    let cy = thumb_top + thumb_h * 0.5;
                    let b_pos = pos2((rect.left() - 140.0).max(12.0), (cy - 20.0).max(12.0));
                    Area::new(Id::unique((self.id_salt, "fs_bubble_area")))
                        .order(Order::Tooltip)
                        .interactable(false)
                        .fixed_pos(b_pos)
                        .show(ui.ctx(), |ui| {
                            ui.multiply_opacity(alpha_t);
                            show_frosted_frame(
                                ui,
                                CornerRadius::same(18),
                                p.floating_surface.gamma_multiply(alpha_t),
                                Margin::symmetric(14, 8),
                                ElevationTier::Md,
                                dark,
                                |ui| {
                                    ui.label(
                                        RichText::new(sec)
                                            .font(font_id(ui, 15.0, TwoUiFontWeight::SemiBold))
                                            .color(p.primary_high),
                                    );
                                },
                            );
                        });
                }
            }
        }

        response
    }
}

/// Optional floating circular scroll-to-top button rendered inside a viewport corner with
/// borderless frosted glass and smooth enter/exit presence.
pub struct TwoUiGoToTopButton<'a> {
    id_salt: &'a str,
    visible: bool,
    bottom_offset: f32,
    right_offset: f32,
}

impl<'a> TwoUiGoToTopButton<'a> {
    pub fn new(id_salt: &'a str, visible: bool) -> Self {
        Self {
            id_salt,
            visible,
            bottom_offset: 24.0,
            right_offset: 24.0,
        }
    }

    pub fn bottom_offset(mut self, offset: f32) -> Self {
        self.bottom_offset = offset.max(8.0);
        self
    }

    pub fn right_offset(mut self, offset: f32) -> Self {
        self.right_offset = offset.max(8.0);
        self
    }

    /// Shows the button near the bottom-right corner of `container_rect` and returns `true` if
    /// clicked.
    pub fn show(self, ctx: &Context, container_rect: Rect) -> bool {
        let pres = animate_presence_ctx(
            ctx,
            Id::unique((self.id_salt, "gototop_pres")),
            self.visible,
            0.18,
            0.14,
        );
        if !pres.visible {
            return false;
        }

        let alpha_t = pres.alpha_t();
        let slide_y = (1.0 - pres.slide_t()) * 10.0;
        let theme = egui_twoui_tokens::theme_from_ctx(ctx);
        let p = &theme.palette;
        let dark = theme.mode.is_dark();

        let btn_sz = 44.0_f32;
        let pos = pos2(
            (container_rect.right() - self.right_offset - btn_sz).max(container_rect.left() + 8.0),
            (container_rect.bottom() - self.bottom_offset - btn_sz + slide_y)
                .max(container_rect.top() + 8.0),
        );
        let mut clicked = false;

        Area::new(Id::unique((self.id_salt, "gototop_area")))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .interactable(self.visible)
            .show(ctx, |ui| {
                ui.multiply_opacity(alpha_t);
                show_frosted_frame(
                    ui,
                    CornerRadius::same(22),
                    p.floating_surface.gamma_multiply(alpha_t),
                    Margin::ZERO,
                    if alpha_t > 0.3 {
                        ElevationTier::Md
                    } else {
                        ElevationTier::Zero
                    },
                    dark,
                    |ui| {
                        let (br, mut resp) =
                            ui.allocate_exact_size(Vec2::splat(btn_sz), Sense::click());
                        resp = resp
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text("Scroll to top");
                        if ui.is_rect_visible(br) {
                            let (pt, ht) = interaction_factors(ui, &resp);
                            let draw_r = recoil_rect(br, pt, 0.9);
                            if ht > 0.001 || pt > 0.001 {
                                let ov = p
                                    .hover_overlay
                                    .gamma_multiply(ht)
                                    .blend(p.press_overlay.gamma_multiply(pt));
                                ui.painter().circle_filled(draw_r.center(), btn_sz * 0.5, ov);
                            }
                            paint_touch_ripple(ui, draw_r, CornerRadius::same(22), p, &resp);
                            TwoUiIcon::ChevronUp.paint_for_state(
                                ui,
                                resp.id,
                                Rect::from_center_size(draw_r.center(), Vec2::splat(20.0)),
                                p.text_primary,
                                resp.hovered() || resp.is_pointer_button_down_on(),
                            );
                        }
                        if resp.clicked() {
                            clicked = true;
                        }
                    },
                );
            });

        clicked
    }
}

#[cfg(test)]
mod tests {
    use super::thumb_geometry;

    #[test]
    fn fast_scroller_thumb_stays_bounded() {
        let (top0, h0) = thumb_geometry(10.0, 200.0, 0.25, 0.0);
        assert!((top0 - 10.0).abs() < 1e-4);
        assert!((h0 - 50.0).abs() < 1e-4);

        let (top1, h1) = thumb_geometry(10.0, 200.0, 0.25, 1.0);
        assert!((top1 + h1 - 210.0).abs() < 1e-4);
    }
}
