use egui::{
    pos2, vec2, Align, Area, Context, CornerRadius, CursorIcon, Id, Key, Layout, Margin, Order,
    Pos2, Rect, ScrollArea, Sense, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_presence_ctx, animate_spring_ctx, font_id_for, interaction_factors, paint_touch_ripple,
    recoil_rect, show_frosted_frame, theme_from_ctx, ElevationTier, SpringConfig, TwoUiFontWeight,
};
use egui_twoui_widgets::{
    button::{TwoUiButton, TwoUiButtonStyle, TwoUiIconButton},
    card::{paint_divider, DividerInset},
};

/// Dock/floating mode for [`FloatingPaneLayout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatingPaneMode {
    /// Freely movable & resizable floating frosted card.
    #[default]
    Floating,
    /// Docked cleanly along the right edge of the container.
    Side,
    /// Docked cleanly along the bottom edge of the container.
    Bottom,
}

/// Persistent state for [`FloatingPaneLayout`].
#[derive(Debug, Clone)]
pub struct FloatingPaneState {
    pub mode: FloatingPaneMode,
    pub open: bool,
    pub minimized: bool,
    pub floating_offset: Vec2,
    pub floating_size: Vec2,
    pub side_width: f32,
    pub bottom_height: f32,
}

impl Default for FloatingPaneState {
    fn default() -> Self {
        Self {
            mode: FloatingPaneMode::Floating,
            open: false,
            minimized: false,
            floating_offset: vec2(48.0, 72.0),
            floating_size: vec2(340.0, 270.0),
            side_width: 320.0,
            bottom_height: 220.0,
        }
    }
}

/// Detects whether a dragged pointer position enters the right (`Side`) or bottom (`Bottom`)
/// pre-docking snap zone within `threshold` points of `bounds`.
pub fn detect_predock_zone(pointer: Pos2, bounds: Rect, threshold: f32) -> Option<FloatingPaneMode> {
    if bounds.right() - pointer.x <= threshold {
        Some(FloatingPaneMode::Side)
    } else if bounds.bottom() - pointer.y <= threshold {
        Some(FloatingPaneMode::Bottom)
    } else {
        None
    }
}

/// Borderless frosted floating/dockable workspace pane supporting `Floating`, `Side`, and `Bottom`
/// modes, drag-to-dock preview, resize handle, and minimized floating pill restore.
pub struct FloatingPaneLayout<'a> {
    id_salt: &'a str,
    state: &'a mut FloatingPaneState,
    title: &'a str,
}

impl<'a> FloatingPaneLayout<'a> {
    pub fn new(id_salt: &'a str, state: &'a mut FloatingPaneState) -> Self {
        Self {
            id_salt,
            state,
            title: "Floating Pane",
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }

    pub fn show(
        self,
        ctx: &Context,
        container_rect: Rect,
        add_contents: impl FnOnce(&mut Ui),
    ) {
        let pres = animate_presence_ctx(
            ctx,
            Id::unique((self.id_salt, "fp_pres")),
            self.state.open,
            0.20,
            0.14,
        );
        if !pres.visible {
            return;
        }

        let is_open = self.state.open;
        let alpha_t = pres.alpha_t();
        let theme = theme_from_ctx(ctx);
        let p = &theme.palette;
        let dark = theme.mode.is_dark();

        if self.state.minimized {
            let pill_pos = pos2(
                (container_rect.right() - 72.0).max(container_rect.left() + 12.0),
                (container_rect.bottom() - 82.0).max(container_rect.top() + 12.0),
            );
            Area::new(Id::unique((self.id_salt, "fp_min_pill")))
                .order(Order::Foreground)
                .fixed_pos(pill_pos)
                .interactable(is_open)
                .show(ctx, |ui| {
                    ui.multiply_opacity(alpha_t);
                    show_frosted_frame(
                        ui,
                        CornerRadius::same(24),
                        p.floating_surface.gamma_multiply(alpha_t),
                        Margin::ZERO,
                        if alpha_t > 0.3 {
                            ElevationTier::Md
                        } else {
                            ElevationTier::Zero
                        },
                        dark,
                        |ui| {
                            let (pr, mut resp) =
                                ui.allocate_exact_size(Vec2::splat(48.0), Sense::click());
                            resp = resp
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text(format!("Restore {}", self.title));
                            if ui.is_rect_visible(pr) {
                                let (pt, ht) = interaction_factors(ui, &resp);
                                let dr = recoil_rect(pr, pt, 0.9);
                                if ht > 0.001 || pt > 0.001 {
                                    ui.painter().circle_filled(
                                        dr.center(),
                                        24.0,
                                        p.hover_overlay
                                            .gamma_multiply(ht)
                                            .blend(p.press_overlay.gamma_multiply(pt)),
                                    );
                                }
                                paint_touch_ripple(ui, dr, CornerRadius::same(24), p, &resp);
                                TwoUiIcon::Apps.paint_for_state(
                                    ui,
                                    resp.id,
                                    Rect::from_center_size(dr.center(), Vec2::splat(22.0)),
                                    p.primary_high,
                                    resp.hovered() || resp.is_pointer_button_down_on(),
                                );
                            }
                            if resp.clicked() {
                                self.state.minimized = false;
                            }
                        },
                    );
                });
            return;
        }

        let inset = 14.0;
        let usable = container_rect.shrink(inset);
        self.state.floating_size.x = self
            .state
            .floating_size
            .x
            .clamp(240.0, usable.width().max(260.0));
        self.state.floating_size.y = self
            .state
            .floating_size
            .y
            .clamp(180.0, usable.height().max(200.0));

        let drag_mem_id = Id::unique((self.id_salt, "fp_dragging"));
        let was_dragging = ctx
            .data(|d| d.get_temp::<bool>(drag_mem_id))
            .unwrap_or(false);

        let target_rect = match self.state.mode {
            FloatingPaneMode::Floating => {
                let max_dx = (usable.width() - self.state.floating_size.x).max(0.0);
                let max_dy = (usable.height() - self.state.floating_size.y).max(0.0);
                self.state.floating_offset.x = self.state.floating_offset.x.clamp(0.0, max_dx);
                self.state.floating_offset.y = self.state.floating_offset.y.clamp(0.0, max_dy);
                Rect::from_min_size(usable.min + self.state.floating_offset, self.state.floating_size)
            }
            FloatingPaneMode::Side => {
                let sw = self.state.side_width.clamp(240.0, (usable.width() * 0.6).max(240.0));
                Rect::from_min_max(pos2(usable.right() - sw, usable.top()), usable.max)
            }
            FloatingPaneMode::Bottom => {
                let bh = self
                    .state
                    .bottom_height
                    .clamp(160.0, (usable.height() * 0.55).max(160.0));
                Rect::from_min_max(pos2(usable.left(), usable.bottom() - bh), usable.max)
            }
        };

        let (draw_x, draw_y, draw_w, draw_h) = if was_dragging {
            (
                target_rect.left(),
                target_rect.top(),
                target_rect.width(),
                target_rect.height(),
            )
        } else {
            (
                animate_spring_ctx(
                    ctx,
                    Id::unique((self.id_salt, "fp_x")),
                    target_rect.left(),
                    SpringConfig::SNAPPY,
                ),
                animate_spring_ctx(
                    ctx,
                    Id::unique((self.id_salt, "fp_y")),
                    target_rect.top(),
                    SpringConfig::SNAPPY,
                ),
                animate_spring_ctx(
                    ctx,
                    Id::unique((self.id_salt, "fp_w")),
                    target_rect.width(),
                    SpringConfig::SNAPPY,
                )
                .max(220.0),
                animate_spring_ctx(
                    ctx,
                    Id::unique((self.id_salt, "fp_h")),
                    target_rect.height(),
                    SpringConfig::SNAPPY,
                )
                .max(150.0),
            )
        };

        let mut now_dragging = false;
        let mut predock_target: Option<FloatingPaneMode> = None;

        Area::new(Id::unique((self.id_salt, "fp_area")))
            .order(Order::Foreground)
            .fixed_pos(pos2(draw_x, draw_y))
            .interactable(is_open)
            .show(ctx, |ui| {
                ui.multiply_opacity(alpha_t);
                if !is_open {
                    ui.disable();
                }
                ui.set_min_size(vec2(draw_w, draw_h));
                ui.set_max_size(vec2(draw_w, draw_h));

                show_frosted_frame(
                    ui,
                    CornerRadius::same(24),
                    p.floating_surface.gamma_multiply(alpha_t),
                    Margin::symmetric(16, 12),
                    if alpha_t > 0.3 {
                        ElevationTier::Lg
                    } else {
                        ElevationTier::Zero
                    },
                    dark,
                    |ui| {
                        ui.set_height((draw_h - 24.0).max(120.0));
                        ui.spacing_mut().item_spacing.y = 8.0;

                        // Header drag handle + mode pills + minimize/close
                        let hdr_w = ui.available_width().max(180.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let drag_w = (hdr_w - 196.0).max(60.0);
                            let (drag_r, mut drag_resp) =
                                ui.allocate_exact_size(vec2(drag_w, 32.0), Sense::click_and_drag());
                            now_dragging = drag_resp.dragged();
                            drag_resp = drag_resp.on_hover_cursor(if now_dragging {
                                CursorIcon::Grabbing
                            } else {
                                CursorIcon::Grab
                            });
                            if now_dragging {
                                if self.state.mode != FloatingPaneMode::Floating {
                                    self.state.mode = FloatingPaneMode::Floating;
                                }
                                self.state.floating_offset += drag_resp.drag_delta();
                                if let Some(ptr) = ctx
                                    .pointer_hover_pos()
                                    .or_else(|| ctx.input(|i| i.pointer.interact_pos()))
                                {
                                    predock_target = detect_predock_zone(ptr, container_rect, 68.0);
                                }
                            } else if was_dragging {
                                if let Some(ptr) = ctx
                                    .pointer_hover_pos()
                                    .or_else(|| ctx.input(|i| i.pointer.interact_pos()))
                                {
                                    if let Some(dock) = detect_predock_zone(ptr, container_rect, 68.0)
                                    {
                                        self.state.mode = dock;
                                    }
                                }
                            }

                            let grip_r =
                                Rect::from_center_size(pos2(drag_r.left() + 12.0, drag_r.center().y), vec2(18.0, 4.0));
                            ui.painter().rect_filled(grip_r, CornerRadius::same(2), p.text_muted);

                            let tg = ui.painter().layout_no_wrap(
                                self.title.to_owned(),
                                font_id_for(ctx, 14.5, TwoUiFontWeight::SemiBold),
                                p.text_primary,
                            );
                            ui.painter().with_clip_rect(drag_r).galley(
                                pos2(drag_r.left() + 28.0, drag_r.center().y - tg.size().y * 0.5),
                                tg,
                                p.text_primary,
                            );

                            for (m, lbl) in [
                                (FloatingPaneMode::Floating, "Float"),
                                (FloatingPaneMode::Side, "Side"),
                                (FloatingPaneMode::Bottom, "Bot"),
                            ] {
                                let act = self.state.mode == m;
                                if ui
                                    .add(
                                        TwoUiButton::new(lbl)
                                            .style(if act {
                                                TwoUiButtonStyle::Primary
                                            } else {
                                                TwoUiButtonStyle::Transparent
                                            })
                                            .min_size(vec2(38.0, 26.0))
                                            .corner_radius(13),
                                    )
                                    .clicked()
                                {
                                    self.state.mode = m;
                                }
                            }

                            if ui
                                .add(
                                    TwoUiIconButton::new(TwoUiIcon::ChevronDown)
                                        .size(28.0)
                                        .icon_size(15.0)
                                        .tooltip("Minimize"),
                                )
                                .clicked()
                            {
                                self.state.minimized = true;
                            }
                            if ui
                                .add(
                                    TwoUiIconButton::new(TwoUiIcon::Close)
                                        .size(28.0)
                                        .icon_size(14.0)
                                        .tooltip("Close"),
                                )
                                .clicked()
                            {
                                self.state.open = false;
                            }
                        });

                        paint_divider(ui, DividerInset::FullWidth);

                        let body_h = (ui.available_height() - 18.0).max(40.0);
                        ScrollArea::vertical()
                            .id_salt((self.id_salt, "fp_body_scroll"))
                            .max_height(body_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                add_contents(ui);
                            });

                        if self.state.mode == FloatingPaneMode::Floating {
                            ui.with_layout(Layout::right_to_left(Align::BOTTOM), |ui| {
                                let (rr, mut r_resp) =
                                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::drag());
                                r_resp = r_resp.on_hover_cursor(CursorIcon::ResizeNwSe);
                                if r_resp.dragged() {
                                    self.state.floating_size += r_resp.drag_delta();
                                }
                                ui.painter().line_segment(
                                    [
                                        pos2(rr.right() - 10.0, rr.bottom() - 2.0),
                                        pos2(rr.right() - 2.0, rr.bottom() - 10.0),
                                    ],
                                    egui::Stroke::new(1.5, p.text_muted),
                                );
                            });
                        }
                    },
                );
            });

        if let Some(dock_mode) = predock_target {
            let preview_r = match dock_mode {
                FloatingPaneMode::Side => Rect::from_min_max(
                    pos2(usable.right() - self.state.side_width.clamp(240.0, 380.0), usable.top()),
                    usable.max,
                ),
                FloatingPaneMode::Bottom => Rect::from_min_max(
                    pos2(usable.left(), usable.bottom() - self.state.bottom_height.clamp(160.0, 260.0)),
                    usable.max,
                ),
                FloatingPaneMode::Floating => Rect::NOTHING,
            };
            if preview_r != Rect::NOTHING {
                ctx.layer_painter(egui::LayerId::new(
                    Order::Middle,
                    Id::unique((self.id_salt, "fp_predock")),
                ))
                .rect_filled(
                    preview_r,
                    CornerRadius::same(24),
                    p.primary.gamma_multiply(0.18),
                );
            }
        }

        if is_open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.state.open = false;
        }
        ctx.data_mut(|d| d.insert_temp(drag_mem_id, now_dragging));
    }
}

#[cfg(test)]
mod tests {
    use egui::{pos2, Rect};

    use super::{detect_predock_zone, FloatingPaneMode};

    #[test]
    fn detects_side_and_bottom_predock_zones() {
        let bounds = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 700.0));
        assert_eq!(
            detect_predock_zone(pos2(960.0, 300.0), bounds, 68.0),
            Some(FloatingPaneMode::Side)
        );
        assert_eq!(
            detect_predock_zone(pos2(400.0, 660.0), bounds, 68.0),
            Some(FloatingPaneMode::Bottom)
        );
        assert_eq!(detect_predock_zone(pos2(400.0, 300.0), bounds, 68.0), None);
    }
}
