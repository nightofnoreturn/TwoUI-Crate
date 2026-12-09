use egui::{
    pos2, vec2, CornerRadius, Key, Rect, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_toggle, apply_interactive_cursor, ease_release, font_id, interaction_factors,
    paint_focus_ring, paint_state_overlay, paint_touch_ripple, recoil_rect, theme_from_ui,
    TwoUiFontWeight,
};

use crate::controls::TwoUiRadioButton;

/// Single choice entry for [`HorizontalRadioGroup`].
#[derive(Clone, Copy)]
pub struct HorizontalRadioItem<'a> {
    pub label: &'a str,
    pub subtitle: Option<&'a str>,
    pub icon: Option<TwoUiIcon>,
    pub enabled: bool,
}

impl<'a> HorizontalRadioItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            subtitle: None,
            icon: None,
            enabled: true,
        }
    }

    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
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

/// Horizontal visual radio option group (up to 4 equal-width columns) with optional icons,
/// subtitles, hairline separators, and keyboard arrow selection.
pub struct HorizontalRadioGroup<'a> {
    id_salt: &'a str,
    items: &'a [HorizontalRadioItem<'a>],
    selected: &'a mut usize,
    show_dividers: bool,
    enabled: bool,
}

impl<'a> HorizontalRadioGroup<'a> {
    pub fn new(
        id_salt: &'a str,
        items: &'a [HorizontalRadioItem<'a>],
        selected: &'a mut usize,
    ) -> Self {
        Self {
            id_salt,
            items,
            selected,
            show_dividers: true,
            enabled: true,
        }
    }

    pub fn show_dividers(mut self, show: bool) -> Self {
        self.show_dividers = show;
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
                let (_, r) = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
                return r;
            }
            *self.selected = (*self.selected).min(count - 1);

            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let group_enabled = self.enabled && ui.is_enabled();
            let has_icons = self.items.iter().any(|it| it.icon.is_some());
            let has_sub = self.items.iter().any(|it| it.subtitle.is_some());
            let tile_h = if has_icons {
                104.0
            } else if has_sub {
                82.0
            } else {
                68.0
            };

            let gap = if self.show_dividers { 9.0 } else { 6.0 };
            let avail_w = ui.available_width().max(180.0);
            let tile_w = ((avail_w - gap * (count.saturating_sub(1)) as f32) / count as f32)
                .max(64.0);

            let mut changed = false;
            let mut combined: Option<Response> = None;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (idx, item) in self.items.iter().enumerate() {
                    if idx > 0 {
                        if self.show_dividers {
                            let (dr, _) = ui.allocate_exact_size(vec2(gap, tile_h), Sense::hover());
                            if ui.is_rect_visible(dr) {
                                ui.painter().line_segment(
                                    [
                                        pos2(dr.center().x, dr.top() + 14.0),
                                        pos2(dr.center().x, dr.bottom() - 14.0),
                                    ],
                                    Stroke::new(1.0, p.divider),
                                );
                            }
                        } else {
                            ui.add_space(gap);
                        }
                    }

                    let item_enabled = group_enabled && item.enabled;
                    let is_sel = *self.selected == idx;
                    let sense = if item_enabled {
                        Sense::click()
                    } else {
                        Sense::hover()
                    };
                    let (rect, resp) = ui.allocate_exact_size(vec2(tile_w, tile_h), sense);
                    let resp = apply_interactive_cursor(resp, item_enabled);

                    if item_enabled && resp.clicked() && *self.selected != idx {
                        *self.selected = idx;
                        changed = true;
                    }

                    if ui.is_rect_visible(rect) {
                        let (pt, ht) = if item_enabled {
                            interaction_factors(ui, &resp)
                        } else {
                            (0.0, 0.0)
                        };
                        let sel_t = animate_toggle(
                            ui,
                            resp.id.with("hr_sel"),
                            is_sel,
                            0.16,
                            ease_release,
                        );
                        let paint_r = recoil_rect(rect, pt, 0.8);
                        let rr = CornerRadius::same(18);
                        if sel_t > 0.01 {
                            ui.painter().rect_filled(
                                paint_r,
                                rr,
                                p.primary.gamma_multiply(0.11 * sel_t),
                            );
                        }
                        if item_enabled {
                            paint_state_overlay(ui, paint_r, rr, p, ht, 0.0);
                            paint_touch_ripple(ui, paint_r, rr, p, &resp);
                            if resp.has_focus() {
                                paint_focus_ring(ui, paint_r, rr, p);
                            }
                        }

                        let alpha = if item_enabled { 1.0 } else { 0.42 };
                        let title_col = p
                            .text_primary
                            .lerp_to_gamma(p.primary_high, sel_t)
                            .gamma_multiply(alpha);

                        let mut y = paint_r.top() + 12.0;
                        if let Some(icon) = item.icon {
                            let ic_rect = Rect::from_center_size(
                                pos2(paint_r.center().x, y + 13.0),
                                Vec2::splat(24.0),
                            );
                            let icon_active = is_sel
                                || (item_enabled
                                    && (resp.hovered() || resp.is_pointer_button_down_on()));
                            icon.paint_for_state(ui, resp.id, ic_rect, title_col, icon_active);
                            y += 32.0;
                        }

                        let lg = ui.painter().layout_no_wrap(
                            item.label.to_owned(),
                            font_id(
                                ui,
                                13.5,
                                if is_sel {
                                    TwoUiFontWeight::SemiBold
                                } else {
                                    TwoUiFontWeight::Medium
                                },
                            ),
                            title_col,
                        );
                        ui.painter().galley(
                            pos2(paint_r.center().x - lg.size().x * 0.5, y),
                            lg,
                            title_col,
                        );
                        y += 18.0;

                        if let Some(sub) = item.subtitle {
                            let sub_col = p.text_muted.gamma_multiply(alpha);
                            let sg = ui.painter().layout_no_wrap(
                                sub.to_owned(),
                                font_id(ui, 11.5, TwoUiFontWeight::Regular),
                                sub_col,
                            );
                            ui.painter().galley(
                                pos2(paint_r.center().x - sg.size().x * 0.5, y),
                                sg,
                                sub_col,
                            );
                        }

                        TwoUiRadioButton::paint_only(
                            ui,
                            resp.id.with("hr_radio"),
                            pos2(paint_r.center().x, paint_r.bottom() - 16.0),
                            is_sel,
                            item_enabled,
                            pt,
                        );
                    }

                    resp.widget_info(|| {
                        WidgetInfo::selected(Role::RadioButton, item_enabled, is_sel, item.label)
                    });
                    combined = Some(match combined.take() {
                        Some(prev) => prev.union(resp),
                        None => resp,
                    });
                }
            });

            let mut out = combined.expect("non-empty horizontal radio group");
            if group_enabled && (out.hovered() || out.has_focus()) {
                if ui.input(|i| i.key_pressed(Key::ArrowRight)) && *self.selected + 1 < count {
                    let next = *self.selected + 1;
                    if self.items[next].enabled {
                        *self.selected = next;
                        changed = true;
                    }
                } else if ui.input(|i| i.key_pressed(Key::ArrowLeft)) && *self.selected > 0 {
                    let prev = *self.selected - 1;
                    if self.items[prev].enabled {
                        *self.selected = prev;
                        changed = true;
                    }
                }
            }
            if changed {
                out.mark_changed();
            }
            out
        })
        .inner
    }
}
