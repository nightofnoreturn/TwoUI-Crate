use egui::{
    pos2, vec2, Align, CornerRadius, Frame, Id, Layout, Margin, Rect, Response, Role, Sense, Ui,
    UiBuilder, Vec2, WidgetInfo,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_spring, apply_interactive_cursor, interaction_factors, paint_focus_ring,
    paint_state_overlay, paint_touch_ripple, recoil_rect, theme_from_ui, tokens::dimens,
    SpringConfig,
};

use crate::controls::paint_badge;

use super::{layout_row_galleys, paint_divider, DividerInset};

/// Collapsible accordion preference/section row with spring-animated height & opacity reveal.
pub struct ExpandableCard<'a> {
    id_salt: &'a str,
    title: String,
    subtitle: Option<String>,
    leading_icon: Option<TwoUiIcon>,
    badge: Option<String>,
    expanded: &'a mut bool,
    top_divider: bool,
    enabled: bool,
}

impl<'a> ExpandableCard<'a> {
    pub fn new(id_salt: &'a str, title: impl Into<String>, expanded: &'a mut bool) -> Self {
        Self {
            id_salt,
            title: title.into(),
            subtitle: None,
            leading_icon: None,
            badge: None,
            expanded,
            top_divider: false,
            enabled: true,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn top_divider(mut self, show: bool) -> Self {
        self.top_divider = show;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui, add_body: impl FnOnce(&mut Ui)) -> Response {
        ui.push_id(self.id_salt, |ui| {
            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let is_enabled = self.enabled && ui.is_enabled();

            if self.top_divider {
                let inset = if self.leading_icon.is_some() {
                    DividerInset::WithLeading
                } else {
                    DividerInset::Standard
                };
                paint_divider(ui, inset);
            }

            let width = ui.available_width().max(140.0);
            let left_pad = dimens::LIST_HORIZONTAL_PADDING;
            let right_pad = 16.0;
            let icon_slot = if self.leading_icon.is_some() { 40.0 } else { 0.0 };
            let text_avail = (width - left_pad - right_pad - icon_slot - 34.0).max(60.0);

            let title_col = if is_enabled {
                p.text_primary
            } else {
                p.text_disabled
            };
            let sub_col = if is_enabled {
                p.text_muted
            } else {
                p.text_disabled
            };
            let row_text = layout_row_galleys(
                ui,
                &self.title,
                title_col,
                self.subtitle.as_deref(),
                sub_col,
                text_avail,
            );
            let header_h = (row_text.block_height + 24.0).max(dimens::LIST_ITEM_MIN_HEIGHT);

            let sense = if is_enabled {
                Sense::click()
            } else {
                Sense::hover()
            };
            let (rect, header_resp) = ui.allocate_exact_size(vec2(width, header_h), sense);
            let mut header_resp = apply_interactive_cursor(header_resp, is_enabled);

            if is_enabled && header_resp.clicked() {
                *self.expanded = !*self.expanded;
                header_resp.mark_changed();
            }

            if ui.is_rect_visible(rect) {
                let (pt, ht) = if is_enabled {
                    interaction_factors(ui, &header_resp)
                } else {
                    (0.0, 0.0)
                };
                let paint_r = recoil_rect(rect, pt, 0.9);
                let ov_r = CornerRadius::same(20);
                paint_state_overlay(ui, paint_r.shrink2(vec2(6.0, 2.0)), ov_r, p, ht, 0.0);
                if is_enabled {
                    paint_touch_ripple(ui, paint_r.shrink2(vec2(6.0, 2.0)), ov_r, p, &header_resp);
                    if header_resp.has_focus() {
                        paint_focus_ring(ui, paint_r.shrink2(vec2(6.0, 2.0)), ov_r, p);
                    }
                }

                let mut cx = paint_r.left() + left_pad;
                if let Some(ic) = self.leading_icon {
                    let ic_col = if is_enabled {
                        if *self.expanded {
                            p.primary_high
                        } else {
                            p.text_primary
                        }
                    } else {
                        p.text_disabled
                    };
                    let active = *self.expanded
                        || (is_enabled
                            && (header_resp.hovered() || header_resp.is_pointer_button_down_on()));
                    ic.paint_for_state(
                        ui,
                        header_resp.id,
                        Rect::from_center_size(pos2(cx + 12.0, paint_r.center().y), Vec2::splat(22.0)),
                        ic_col,
                        active,
                    );
                    cx += icon_slot;
                }

                let text_top = paint_r.center().y - row_text.block_height * 0.5;
                let title_size = row_text.title.size();
                ui.painter()
                    .galley(pos2(cx, text_top), row_text.title, title_col);

                if let Some(badge) = &self.badge {
                    let bx = (cx + title_size.x + 14.0).min(paint_r.right() - 46.0);
                    paint_badge(ui, pos2(bx, text_top + title_size.y * 0.45), badge);
                }

                if let Some(sg) = row_text.summary {
                    ui.painter()
                        .galley(pos2(cx, text_top + title_size.y + 3.0), sg, sub_col);
                }

                let chev = if *self.expanded {
                    TwoUiIcon::ChevronUp
                } else {
                    TwoUiIcon::ChevronDown
                };
                chev.paint(
                    ui,
                    Rect::from_center_size(
                        pos2(paint_r.right() - right_pad - 10.0, paint_r.center().y),
                        Vec2::splat(16.0),
                    ),
                    if is_enabled {
                        p.text_muted
                    } else {
                        p.text_disabled
                    },
                );
            }

            let open_t = animate_spring(
                ui,
                Id::unique((self.id_salt, "exp_spring")),
                if *self.expanded { 1.0 } else { 0.0 },
                SpringConfig::SNAPPY,
            )
            .clamp(0.0, 1.0);

            if open_t > 0.01 {
                let h_key = Id::unique((self.id_salt, "exp_body_h"));
                let cached_h = ui
                    .ctx()
                    .data(|d| d.get_temp::<f32>(h_key))
                    .unwrap_or(64.0)
                    .max(12.0);
                let visible_h = if *self.expanded && open_t > 0.985 {
                    None
                } else {
                    Some((cached_h * open_t).max(1.0))
                };

                if let Some(vh) = visible_h {
                    let (clip_r, _) = ui.allocate_exact_size(vec2(width, vh), Sense::hover());
                    let mut child = ui.new_child(
                        UiBuilder::new()
                            .max_rect(Rect::from_min_size(clip_r.min, vec2(width, cached_h)))
                            .layout(Layout::top_down(Align::LEFT)),
                    );
                    child.set_clip_rect(clip_r);
                    child.multiply_opacity(open_t);
                    paint_divider(&mut child, DividerInset::Standard);
                    Frame::NONE
                        .inner_margin(Margin::symmetric(20, 12))
                        .show(&mut child, |ui| add_body(ui));
                } else {
                    let body_resp = ui
                        .vertical(|ui| {
                            paint_divider(ui, DividerInset::Standard);
                            Frame::NONE
                                .inner_margin(Margin::symmetric(20, 12))
                                .show(ui, |ui| add_body(ui));
                        })
                        .response;
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(h_key, body_resp.rect.height()));
                }
            }

            let is_open = *self.expanded;
            header_resp.widget_info(|| {
                WidgetInfo::selected(Role::Button, is_enabled, is_open, &self.title)
            });
            header_resp
        })
        .inner
    }
}
