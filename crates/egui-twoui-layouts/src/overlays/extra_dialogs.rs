use egui::{
    pos2, vec2, Align, Align2, Area, Context, CornerRadius, CursorIcon, Frame, Id, Key, Layout,
    Margin, Modal, Order, RichText, Sense, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_presence_ctx, dimens, font_id_for, interaction_factors, paint_touch_ripple,
    recoil_rect, show_frosted_frame, theme_from_ctx, ElevationTier, TwoUiFontWeight,
};
use egui_twoui_widgets::{
    button::{TwoUiButton, TwoUiButtonStyle},
    controls::paint_badge,
    progress::{SpinnerSize, TwoUiLoadingIndicator, TwoUiProgressBar, TwoUiSpinner},
};

use super::TwoUiTooltip;

/// Tile item definition for [`TwoUiGridMenuDialog`].
#[derive(Clone, Copy)]
pub struct GridMenuItem<'a> {
    pub label: &'a str,
    pub icon: TwoUiIcon,
    pub badge: Option<&'a str>,
    pub enabled: bool,
    pub tooltip: Option<&'a str>,
}

impl<'a> GridMenuItem<'a> {
    pub fn new(label: &'a str, icon: TwoUiIcon) -> Self {
        Self {
            label,
            icon,
            badge: None,
            enabled: true,
            tooltip: None,
        }
    }

    pub fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn tooltip(mut self, tooltip: &'a str) -> Self {
        self.tooltip = Some(tooltip);
        self
    }
}

/// Modal dialog presenting a responsive icon grid of quick actions.
pub struct TwoUiGridMenuDialog<'a> {
    id_salt: &'a str,
    items: &'a [GridMenuItem<'a>],
    title: Option<&'a str>,
    message: Option<&'a str>,
    columns: usize,
    width: f32,
}

impl<'a> TwoUiGridMenuDialog<'a> {
    pub fn new(id_salt: &'a str, items: &'a [GridMenuItem<'a>]) -> Self {
        Self {
            id_salt,
            items,
            title: None,
            message: None,
            columns: 3,
            width: 360.0,
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn message(mut self, message: &'a str) -> Self {
        self.message = Some(message);
        self
    }

    pub fn columns(mut self, cols: usize) -> Self {
        self.columns = cols.clamp(2, 4);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.clamp(280.0, 520.0);
        self
    }

    /// Shows the grid menu modal while `*open` is `true`. Returns the clicked item index, if any.
    pub fn show(self, ctx: &Context, open: &mut bool) -> Option<usize> {
        let pres_id = Id::unique((self.id_salt, "twoui_gm_pres"));
        let presence = animate_presence_ctx(ctx, pres_id, *open, 0.20, 0.15);
        if !presence.visible {
            return None;
        }

        let is_open = *open;
        let alpha_t = presence.alpha_t();
        let slide_t = presence.slide_t();
        let theme = theme_from_ctx(ctx);
        let dark = theme.mode.is_dark();
        let p = &theme.palette;

        let tier = if alpha_t > 0.3 {
            ElevationTier::Lg
        } else {
            ElevationTier::Zero
        };
        let area = Area::new(Id::unique((self.id_salt, "twoui_gm_area")))
            .anchor(Align2::CENTER_CENTER, vec2(0.0, (1.0 - slide_t) * 14.0))
            .order(Order::Foreground);

        let mut clicked_idx: Option<usize> = None;
        let modal_resp = Modal::new(Id::unique(self.id_salt))
            .area(area)
            .backdrop_color(p.backdrop.gamma_multiply(alpha_t))
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                show_frosted_frame(
                    ui,
                    CornerRadius::same(dimens::DIALOG_CORNER_RADIUS),
                    p.floating_surface.gamma_multiply(alpha_t),
                    Margin::symmetric(20, 20),
                    tier,
                    dark,
                    |ui| {
                        ui.multiply_opacity(alpha_t);
                        if !is_open {
                            ui.disable();
                        }
                        ui.set_width(self.width);
                        ui.spacing_mut().item_spacing.y = 10.0;

                        if let Some(title) = self.title {
                            ui.label(
                                RichText::new(title)
                                    .font(font_id_for(
                                        ui.ctx(),
                                        dimens::TEXT_DIALOG_TITLE,
                                        TwoUiFontWeight::SemiBold,
                                    ))
                                    .color(p.text_primary),
                            );
                        }
                        if let Some(msg) = self.message {
                            ui.label(
                                RichText::new(msg)
                                    .size(dimens::TEXT_BODY)
                                    .color(p.text_secondary),
                            );
                        }

                        if !self.items.is_empty() {
                            let cols = self.columns.clamp(2, 4).min(self.items.len());
                            let gap = 8.0_f32;
                            let tile_w = ((self.width - (cols.saturating_sub(1)) as f32 * gap)
                                / cols as f32)
                                .max(68.0);
                            let tile_h = 84.0_f32;

                            for (row_idx, chunk) in self.items.chunks(cols).enumerate() {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = gap;
                                    for (col_idx, item) in chunk.iter().enumerate() {
                                        let global_idx = row_idx * cols + col_idx;
                                        let sense = if item.enabled {
                                            Sense::click()
                                        } else {
                                            Sense::hover()
                                        };
                                        let (tr, mut resp) = ui
                                            .allocate_exact_size(vec2(tile_w, tile_h), sense);
                                        if item.enabled {
                                            resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                                        }

                                        if ui.is_rect_visible(tr) {
                                            let (pt, ht) = if item.enabled {
                                                interaction_factors(ui, &resp)
                                            } else {
                                                (0.0, 0.0)
                                            };
                                            let paint_r = recoil_rect(tr, pt, 0.8);
                                            let r_rad = CornerRadius::same(18);
                                            let bg = if ht > 0.001 || pt > 0.001 {
                                                p.surface_container.blend(
                                                    p.hover_overlay
                                                        .gamma_multiply(ht)
                                                        .blend(p.press_overlay.gamma_multiply(pt)),
                                                )
                                            } else {
                                                p.surface_container.gamma_multiply(0.45)
                                            };
                                            ui.painter().rect_filled(paint_r, r_rad, bg);
                                            if item.enabled {
                                                paint_touch_ripple(ui, paint_r, r_rad, p, &resp);
                                            }

                                            let fg = if item.enabled {
                                                p.text_primary
                                            } else {
                                                p.text_disabled
                                            };
                                            let ic_center =
                                                pos2(paint_r.center().x, paint_r.top() + 28.0);
                                            let ic_rect = egui::Rect::from_center_size(
                                                ic_center,
                                                Vec2::splat(26.0),
                                            );
                                            let active = item.enabled
                                                && (resp.hovered()
                                                    || resp.is_pointer_button_down_on());
                                            item.icon.paint_for_state(
                                                ui, resp.id, ic_rect, fg, active,
                                            );
                                            if let Some(badge) = item.badge {
                                                paint_badge(
                                                    ui,
                                                    pos2(ic_rect.right() + 3.0, ic_rect.top() + 2.0),
                                                    badge,
                                                );
                                            }

                                            let label_g = ui.painter().layout(
                                                item.label.to_owned(),
                                                font_id_for(
                                                    ui.ctx(),
                                                    13.0,
                                                    TwoUiFontWeight::Medium,
                                                ),
                                                fg,
                                                tile_w - 10.0,
                                            );
                                            ui.painter().galley(
                                                pos2(
                                                    paint_r.center().x - label_g.size().x * 0.5,
                                                    paint_r.top() + 48.0,
                                                ),
                                                label_g,
                                                fg,
                                            );
                                        }

                                        if let Some(tip) = item.tooltip {
                                            TwoUiTooltip::new(tip).show_for(ui, &resp);
                                        }

                                        if item.enabled && resp.clicked() {
                                            clicked_idx = Some(global_idx);
                                        }
                                    }
                                });
                            }
                        }
                    },
                );
            });

        if is_open
            && (modal_resp.backdrop_response.clicked()
                || ctx.input(|i| i.key_pressed(Key::Escape)))
        {
            *open = false;
        }
        if clicked_idx.is_some() {
            *open = false;
        }

        clicked_idx
    }
}

/// Visual layout style for [`TwoUiProgressDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressDialogStyle {
    /// Horizontal spinner + message row.
    #[default]
    Spinner,
    /// Horizontal linear bar with optional progress percent & item count.
    Horizontal,
    /// Compact centered morphing circle loader card.
    Circle,
}

/// Modal progress dialog supporting indeterminate/determinate horizontal, spinner, and compact
/// circle modes with optional cancel action.
pub struct TwoUiProgressDialog<'a> {
    id_salt: &'a str,
    message: &'a str,
    title: Option<&'a str>,
    style: ProgressDialogStyle,
    progress: Option<f32>,
    count_label: Option<&'a str>,
    cancel_label: Option<&'a str>,
    width: f32,
}

impl<'a> TwoUiProgressDialog<'a> {
    pub fn new(id_salt: &'a str, message: &'a str) -> Self {
        Self {
            id_salt,
            message,
            title: None,
            style: ProgressDialogStyle::Spinner,
            progress: None,
            count_label: None,
            cancel_label: None,
            width: 340.0,
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn style(mut self, style: ProgressDialogStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets determinate fraction (`0.0..=1.0`), or `None` for indeterminate mode.
    pub fn progress(mut self, fraction: Option<f32>) -> Self {
        self.progress = fraction.map(|f| f.clamp(0.0, 1.0));
        self
    }

    pub fn count_label(mut self, label: &'a str) -> Self {
        self.count_label = Some(label);
        self
    }

    pub fn cancel_label(mut self, label: &'a str) -> Self {
        self.cancel_label = Some(label);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.clamp(240.0, 480.0);
        self
    }

    /// Shows the modal progress dialog while `*open` is `true`. Returns `true` if cancelled.
    pub fn show(self, ctx: &Context, open: &mut bool) -> bool {
        let pres_id = Id::unique((self.id_salt, "twoui_pd_pres"));
        let presence = animate_presence_ctx(ctx, pres_id, *open, 0.20, 0.15);
        if !presence.visible {
            return false;
        }

        let is_open = *open;
        let alpha_t = presence.alpha_t();
        let slide_t = presence.slide_t();
        let theme = theme_from_ctx(ctx);
        let dark = theme.mode.is_dark();
        let p = &theme.palette;

        let tier = if alpha_t > 0.3 {
            ElevationTier::Lg
        } else {
            ElevationTier::Zero
        };
        let area = Area::new(Id::unique((self.id_salt, "twoui_pd_area")))
            .anchor(Align2::CENTER_CENTER, vec2(0.0, (1.0 - slide_t) * 14.0))
            .order(Order::Foreground);

        let mut cancelled = false;
        let card_w = match self.style {
            ProgressDialogStyle::Circle => 176.0,
            _ => self.width,
        };

        let modal_resp = Modal::new(Id::unique(self.id_salt))
            .area(area)
            .backdrop_color(p.backdrop.gamma_multiply(alpha_t))
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                show_frosted_frame(
                    ui,
                    CornerRadius::same(dimens::DIALOG_CORNER_RADIUS),
                    p.floating_surface.gamma_multiply(alpha_t),
                    Margin::symmetric(24, 22),
                    tier,
                    dark,
                    |ui| {
                        ui.multiply_opacity(alpha_t);
                        if !is_open {
                            ui.disable();
                        }
                        ui.set_width(card_w);
                        ui.spacing_mut().item_spacing.y = 12.0;

                        if !matches!(self.style, ProgressDialogStyle::Circle) {
                            if let Some(title) = self.title {
                                ui.label(
                                    RichText::new(title)
                                        .font(font_id_for(
                                            ui.ctx(),
                                            dimens::TEXT_DIALOG_TITLE,
                                            TwoUiFontWeight::SemiBold,
                                        ))
                                        .color(p.text_primary),
                                );
                            }
                        }

                        match self.style {
                            ProgressDialogStyle::Spinner => {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 14.0;
                                    match self.progress {
                                        Some(v) => ui.add(TwoUiSpinner::determinate(
                                            SpinnerSize::Medium,
                                            v,
                                        )),
                                        None => {
                                            ui.add(TwoUiSpinner::indeterminate(SpinnerSize::Medium))
                                        }
                                    };
                                    ui.label(
                                        RichText::new(self.message)
                                            .size(dimens::TEXT_BODY)
                                            .color(p.text_secondary),
                                    );
                                });
                            }
                            ProgressDialogStyle::Horizontal => {
                                ui.label(
                                    RichText::new(self.message)
                                        .size(dimens::TEXT_BODY)
                                        .color(p.text_secondary),
                                );
                                match self.progress {
                                    Some(v) => ui.add(TwoUiProgressBar::determinate(v)),
                                    None => ui.add(TwoUiProgressBar::indeterminate()),
                                };
                                if self.count_label.is_some() || self.progress.is_some() {
                                    ui.horizontal(|ui| {
                                        if let Some(cnt) = self.count_label {
                                            ui.label(
                                                RichText::new(cnt).size(12.5).color(p.text_muted),
                                            );
                                        }
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if let Some(v) = self.progress {
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{:.0}%",
                                                            v * 100.0
                                                        ))
                                                        .size(12.5)
                                                        .color(p.text_muted),
                                                    );
                                                }
                                            },
                                        );
                                    });
                                }
                            }
                            ProgressDialogStyle::Circle => {
                                ui.vertical_centered(|ui| {
                                    ui.add(TwoUiLoadingIndicator::new().size(54.0).contained(true));
                                    ui.label(
                                        RichText::new(self.message)
                                            .size(14.0)
                                            .color(p.text_secondary),
                                    );
                                });
                            }
                        }

                        if let Some(cancel_lbl) = self.cancel_label {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        TwoUiButton::transparent(cancel_lbl)
                                            .text_color(p.primary_high)
                                            .corner_radius(dimens::DIALOG_BUTTON_CORNER_RADIUS),
                                    )
                                    .clicked()
                                {
                                    cancelled = true;
                                }
                            });
                        }
                    },
                );
            });

        if is_open
            && self.cancel_label.is_some()
            && (modal_resp.backdrop_response.clicked()
                || ctx.input(|i| i.key_pressed(Key::Escape)))
        {
            cancelled = true;
        }
        if cancelled {
            *open = false;
        }

        cancelled
    }
}
