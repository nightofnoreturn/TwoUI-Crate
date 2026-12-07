use egui::{
    pos2, vec2, Area, Context, CornerRadius, Id, Key, Margin, Order, Pos2, Rect, Response, RichText,
    Ui, Vec2,
};
use egui_twoui_tokens::{
    animate_presence_ctx, font_id_for, show_frosted_frame, show_optional_frosted_frame,
    theme_from_ctx, ElevationTier, TwoUiFontWeight,
};

/// Anchor alignment options for [`TwoUiPopOver`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopOverPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    #[default]
    BottomCenter,
    BottomRight,
    CenterLeft,
    CenterRight,
    Center,
}

/// Computes the clamped top-left position for a popover of `size` relative to `anchor`.
pub fn compute_popover_pos(
    anchor: Rect,
    size: Vec2,
    position: PopOverPosition,
    gap: f32,
    viewport: Rect,
) -> Pos2 {
    let raw = match position {
        PopOverPosition::TopLeft => pos2(anchor.left(), anchor.top() - gap - size.y),
        PopOverPosition::TopCenter => {
            pos2(anchor.center().x - size.x * 0.5, anchor.top() - gap - size.y)
        }
        PopOverPosition::TopRight => pos2(anchor.right() - size.x, anchor.top() - gap - size.y),
        PopOverPosition::BottomLeft => pos2(anchor.left(), anchor.bottom() + gap),
        PopOverPosition::BottomCenter => {
            pos2(anchor.center().x - size.x * 0.5, anchor.bottom() + gap)
        }
        PopOverPosition::BottomRight => pos2(anchor.right() - size.x, anchor.bottom() + gap),
        PopOverPosition::CenterLeft => {
            pos2(anchor.left() - gap - size.x, anchor.center().y - size.y * 0.5)
        }
        PopOverPosition::CenterRight => {
            pos2(anchor.right() + gap, anchor.center().y - size.y * 0.5)
        }
        PopOverPosition::Center => pos2(
            anchor.center().x - size.x * 0.5,
            anchor.center().y - size.y * 0.5,
        ),
    };
    let margin = 10.0;
    let min_x = viewport.left() + margin;
    let min_y = viewport.top() + margin;
    let max_x = (viewport.right() - margin - size.x).max(min_x);
    let max_y = (viewport.bottom() - margin - size.y).max(min_y);
    pos2(raw.x.clamp(min_x, max_x), raw.y.clamp(min_y, max_y))
}

/// Anchored borderless frosted popover container with smooth enter/exit transitions and
/// outside-click / `Esc` dismissal.
pub struct TwoUiPopOver<'a> {
    id_salt: &'a str,
    position: PopOverPosition,
    width: f32,
    gap: f32,
}

impl<'a> TwoUiPopOver<'a> {
    pub fn new(id_salt: &'a str) -> Self {
        Self {
            id_salt,
            position: PopOverPosition::BottomCenter,
            width: 300.0,
            gap: 8.0,
        }
    }

    pub fn position(mut self, position: PopOverPosition) -> Self {
        self.position = position;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.clamp(180.0, 520.0);
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Shows the anchored popover while `*open` is `true` (animating enter & exit).
    pub fn show(
        self,
        ctx: &Context,
        anchor: Rect,
        open: &mut bool,
        add_contents: impl FnOnce(&mut Ui),
    ) {
        let pres_id = Id::unique((self.id_salt, "twoui_popover_pres"));
        let presence = animate_presence_ctx(ctx, pres_id, *open, 0.18, 0.14);
        if !presence.visible {
            return;
        }

        let is_open = *open;
        let alpha_t = presence.alpha_t();
        let slide_y = (1.0 - presence.slide_t()) * 6.0;
        let theme = theme_from_ctx(ctx);
        let dark = theme.mode.is_dark();
        let p = &theme.palette;

        let sz_id = Id::unique((self.id_salt, "twoui_popover_sz"));
        let est_sz = ctx
            .data(|d| d.get_temp::<Vec2>(sz_id))
            .unwrap_or_else(|| vec2(self.width, 160.0));
        let pos = compute_popover_pos(anchor, est_sz, self.position, self.gap, ctx.content_rect());
        let animated_pos = pos2(pos.x, pos.y - slide_y);

        let tier = if alpha_t > 0.3 {
            ElevationTier::Lg
        } else {
            ElevationTier::Zero
        };

        let area_resp = Area::new(Id::unique((self.id_salt, "twoui_popover_area")))
            .order(Order::Foreground)
            .fixed_pos(animated_pos)
            .interactable(is_open)
            .show(ctx, |ui| {
                ui.multiply_opacity(alpha_t);
                if !is_open {
                    ui.disable();
                }
                ui.set_min_width(self.width);
                ui.set_max_width(self.width);
                show_frosted_frame(
                    ui,
                    CornerRadius::same(24),
                    p.floating_surface.gamma_multiply(alpha_t),
                    Margin::symmetric(18, 16),
                    tier,
                    dark,
                    add_contents,
                );
            });

        let pop_rect = area_resp.response.rect;
        ctx.data_mut(|d| d.insert_temp(sz_id, pop_rect.size()));

        if is_open {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                *open = false;
            } else if ctx.input(|i| i.pointer.primary_pressed()) {
                if let Some(ptr) = ctx.input(|i| i.pointer.interact_pos()) {
                    if !pop_rect.contains(ptr) && !anchor.contains(ptr) {
                        *open = false;
                    }
                }
            }
        }
    }
}

/// Borderless frosted hover tooltip with configurable hover delay, optional title, and keyboard
/// shortcut hint.
pub struct TwoUiTooltip {
    text: String,
    title: Option<String>,
    shortcut: Option<String>,
    delay: f32,
    max_width: f32,
}

impl TwoUiTooltip {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            title: None,
            shortcut: None,
            delay: 0.35,
            max_width: 260.0,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Hover delay in seconds before showing the tooltip (`0.35s` by default).
    pub fn delay(mut self, seconds: f32) -> Self {
        self.delay = seconds.max(0.0);
        self
    }

    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = max_width.clamp(120.0, 420.0);
        self
    }

    /// Displays this tooltip cleanly near `response` while the pointer hovers `response`.
    pub fn show_for(self, ui: &Ui, response: &Response) {
        let ctx = ui.ctx();
        let now = ctx.input(|i| i.time);
        let hover_key = response.id.with("twoui_tip_hover_t");
        let sz_key = response.id.with("twoui_tip_sz");
        let pres_id = response.id.with("twoui_tip_pres");

        let hovered = response.hovered() && !response.is_pointer_button_down_on();
        let start_t = ctx.data(|d| d.get_temp::<Option<f64>>(hover_key)).flatten();
        let should_show = if hovered {
            let st = start_t.unwrap_or(now);
            if start_t.is_none() {
                ctx.data_mut(|d| d.insert_temp(hover_key, Some(st)));
            }
            let elapsed = (now - st) as f32;
            if elapsed < self.delay {
                ctx.request_repaint();
                false
            } else {
                true
            }
        } else {
            if start_t.is_some() {
                ctx.data_mut(|d| d.insert_temp(hover_key, Option::<f64>::None));
            }
            false
        };

        let presence = animate_presence_ctx(ctx, pres_id, should_show, 0.14, 0.10);
        if !presence.visible {
            return;
        }

        let alpha_t = presence.alpha_t();
        let slide_y = (1.0 - presence.slide_t()) * 4.0;
        let theme = theme_from_ctx(ctx);
        let dark = theme.mode.is_dark();
        let p = &theme.palette;

        let est_sz = ctx
            .data(|d| d.get_temp::<Vec2>(sz_key))
            .unwrap_or_else(|| vec2(180.0, 38.0));
        let viewport = ctx.content_rect();
        let align = if response.rect.top() - est_sz.y - 16.0 >= viewport.top() {
            PopOverPosition::TopCenter
        } else {
            PopOverPosition::BottomCenter
        };
        let base_pos = compute_popover_pos(response.rect, est_sz, align, 8.0, viewport);
        let draw_pos = pos2(base_pos.x, base_pos.y + slide_y);

        let area_resp = Area::new(response.id.with("twoui_tip_area"))
            .order(Order::Tooltip)
            .interactable(false)
            .fixed_pos(draw_pos)
            .show(ctx, |ui| {
                ui.multiply_opacity(alpha_t);
                ui.set_max_width(self.max_width);
                show_optional_frosted_frame(
                    ui,
                    CornerRadius::same(14),
                    p.surface_elevated.gamma_multiply(alpha_t),
                    p.floating_surface.gamma_multiply(alpha_t),
                    Margin::symmetric(12, 8),
                    if alpha_t > 0.3 {
                        ElevationTier::Sm
                    } else {
                        ElevationTier::Zero
                    },
                    dark,
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        if self.title.is_some() || self.shortcut.is_some() {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if let Some(t) = &self.title {
                                    ui.label(
                                        RichText::new(t)
                                            .font(font_id_for(
                                                ui.ctx(),
                                                13.0,
                                                TwoUiFontWeight::SemiBold,
                                            ))
                                            .color(p.text_primary),
                                    );
                                }
                                if let Some(sc) = &self.shortcut {
                                    ui.label(
                                        RichText::new(sc)
                                            .font(font_id_for(
                                                ui.ctx(),
                                                11.5,
                                                TwoUiFontWeight::Medium,
                                            ))
                                            .color(p.text_muted),
                                    );
                                }
                            });
                        }
                        ui.label(
                            RichText::new(&self.text)
                                .font(font_id_for(ui.ctx(), 12.5, TwoUiFontWeight::Regular))
                                .color(p.text_secondary),
                        );
                    },
                );
            });

        ctx.data_mut(|d| d.insert_temp(sz_key, area_resp.response.rect.size()));
    }
}

#[cfg(test)]
mod tests {
    use egui::{pos2, vec2, Rect};

    use super::{compute_popover_pos, PopOverPosition};

    #[test]
    fn computes_aligned_popover_and_clamps_to_viewport() {
        let vp = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
        let anchor = Rect::from_min_size(pos2(360.0, 280.0), vec2(80.0, 40.0));
        let sz = vec2(200.0, 120.0);

        let below = compute_popover_pos(anchor, sz, PopOverPosition::BottomCenter, 8.0, vp);
        assert_eq!(below, pos2(300.0, 328.0));

        let edge_anchor = Rect::from_min_size(pos2(2.0, 2.0), vec2(40.0, 30.0));
        let clamped = compute_popover_pos(edge_anchor, sz, PopOverPosition::TopLeft, 8.0, vp);
        assert_eq!(clamped, pos2(10.0, 10.0));
    }
}
