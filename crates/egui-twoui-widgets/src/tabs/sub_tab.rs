use egui::{
    pos2, scroll_area::ScrollBarVisibility, vec2, CornerRadius, CursorIcon, Id, Key, Rect,
    Response, Role, ScrollArea, Sense, Ui, WidgetInfo,
};
use egui_twoui_tokens::{
    animate_toggle, ease_release, ease_sine_out_80, font_id, paint_focus_ring, paint_touch_ripple,
    theme_from_ui, tokens::dimens, TwoUiFontWeight, TwoUiPalette,
};

use super::paint_sliding_indicator;

/// Visual indicator style for [`SubTabBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SubTabStyle {
    /// Gliding filled capsule pill indicator (`40dp` bar, `20dp` radius).
    #[default]
    Pill,
    /// Compact horizontal dot-line underline indicator below the selected tab label.
    DotLine,
}

/// Horizontal sub-tab pill bar (`40dp` height, `20dp` radius, elastic gliding indicator,
/// and horizontal scroll when labels exceed width).
pub struct SubTabBar<'a> {
    id_salt: &'a str,
    tabs: &'a [&'a str],
    selected: &'a mut usize,
    style: SubTabStyle,
}

impl<'a> SubTabBar<'a> {
    pub fn new(id_salt: &'a str, tabs: &'a [&'a str], selected: &'a mut usize) -> Self {
        Self {
            id_salt,
            tabs,
            selected,
            style: SubTabStyle::Pill,
        }
    }

    /// Selects between [`SubTabStyle::Pill`] and [`SubTabStyle::DotLine`].
    pub fn style(mut self, style: SubTabStyle) -> Self {
        self.style = style;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let count = self.tabs.len().max(1);
        *self.selected = (*self.selected).min(count - 1);

        let avail_w = ui.available_width().max(140.0);
        let height = dimens::SUBTAB_HEIGHT;
        let gap = 2.0;
        // Measure with SemiBold so switching selection never shifts tab slot widths.
        let measure_font = font_id(ui, 14.0, TwoUiFontWeight::SemiBold);

        let mut tab_widths = Vec::with_capacity(count);
        let mut sum_w = 0.0_f32;
        for (i, label) in self.tabs.iter().enumerate() {
            let g =
                ui.painter()
                    .layout_no_wrap((*label).to_owned(), measure_font.clone(), p.text_primary);
            let w = (g.size().x + 28.0).max(62.0);
            if i > 0 {
                sum_w += gap;
            }
            sum_w += w;
            tab_widths.push(w);
        }

        if sum_w + 8.0 > avail_w {
            let out = ScrollArea::horizontal()
                .id_salt((self.id_salt, "twoui_sub_scroll"))
                .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
                .max_width(avail_w)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    paint_sub_strip(
                        ui,
                        self.id_salt,
                        self.tabs,
                        self.selected,
                        sum_w + 8.0,
                        sum_w,
                        &tab_widths,
                        gap,
                        height,
                        self.style,
                        p,
                    )
                });
            out.inner
        } else {
            paint_sub_strip(
                ui,
                self.id_salt,
                self.tabs,
                self.selected,
                avail_w,
                sum_w,
                &tab_widths,
                gap,
                height,
                self.style,
                p,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_sub_strip(
    ui: &mut Ui,
    id_salt: &str,
    tabs: &[&str],
    selected: &mut usize,
    total_w: f32,
    sum_w: f32,
    tab_widths: &[f32],
    gap: f32,
    height: f32,
    style: SubTabStyle,
    p: &TwoUiPalette,
) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(total_w, height), Sense::hover());
    let mut x = rect.left() + ((total_w - sum_w) * 0.5).max(4.0);
    let base_r = dimens::SUBTAB_RADIUS;

    let mut pill_rects = Vec::with_capacity(tabs.len());
    for w in tab_widths {
        pill_rects.push(Rect::from_min_size(pos2(x, rect.top()), vec2(*w, height)));
        x += *w + gap;
    }

    let slide_pill = theme_from_ui(ui).effects.expressive_motion;
    if slide_pill && !pill_rects.is_empty() && ui.is_rect_visible(rect) {
        let sel_r = pill_rects[(*selected).min(pill_rects.len() - 1)];
        match style {
            SubTabStyle::Pill => {
                paint_sliding_indicator(
                    ui,
                    id_salt,
                    sel_r,
                    CornerRadius::same(base_r),
                    p.surface_container,
                );
            }
            SubTabStyle::DotLine => {
                let line_r = Rect::from_min_max(
                    pos2(sel_r.left() + 12.0, sel_r.bottom() - 4.0),
                    pos2(sel_r.right() - 12.0, sel_r.bottom() - 1.5),
                );
                paint_sliding_indicator(ui, id_salt, line_r, CornerRadius::same(2), p.primary_high);
            }
        }
    }

    for (i, label) in tabs.iter().enumerate() {
        let pill_rect = pill_rects[i];
        let item_resp = ui
            .interact(
                pill_rect,
                Id::unique((id_salt, "twoui_sub", i)),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        if item_resp.clicked() && *selected != i {
            *selected = i;
            response.mark_changed();
        }
        if item_resp.has_focus() {
            if ui.input(|inp| inp.key_pressed(Key::ArrowRight)) && *selected + 1 < tabs.len() {
                *selected += 1;
                response.mark_changed();
            } else if ui.input(|inp| inp.key_pressed(Key::ArrowLeft)) && *selected > 0 {
                *selected -= 1;
                response.mark_changed();
            }
        }
        let is_sel = *selected == i;
        item_resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, is_sel, *label));

        if ui.is_rect_visible(pill_rect) {
            let pressed = item_resp.is_pointer_button_down_on();
            let scale_t = animate_toggle(
                ui,
                Id::unique((id_salt, "sub_pill_s", i)),
                pressed,
                if pressed { 0.22 } else { 0.30 },
                ease_release,
            );
            let scale = 1.0 - 0.04 * scale_t;
            let hover_t = animate_toggle(
                ui,
                Id::unique((id_salt, "sub_hover", i)),
                item_resp.hovered() && !pressed,
                0.15,
                ease_sine_out_80,
            );
            let sel_t = animate_toggle(
                ui,
                Id::unique((id_salt, "sub_sel_c", i)),
                is_sel,
                0.15,
                ease_release,
            );
            let ind_rect = Rect::from_center_size(pill_rect.center(), pill_rect.size() * scale);
            let scaled_r =
                CornerRadius::same(((f32::from(base_r) * scale).round() as u8).max(1));

            if !slide_pill && sel_t > 0.001 {
                match style {
                    SubTabStyle::Pill => {
                        ui.painter().rect_filled(
                            ind_rect,
                            scaled_r,
                            p.surface_container.gamma_multiply(sel_t),
                        );
                    }
                    SubTabStyle::DotLine => {
                        let line_r = Rect::from_min_max(
                            pos2(ind_rect.left() + 12.0, ind_rect.bottom() - 4.0),
                            pos2(ind_rect.right() - 12.0, ind_rect.bottom() - 1.5),
                        );
                        ui.painter().rect_filled(
                            line_r,
                            CornerRadius::same(2),
                            p.primary_high.gamma_multiply(sel_t),
                        );
                    }
                }
            }

            if hover_t > 0.001 && !is_sel {
                ui.painter().rect_filled(
                    ind_rect,
                    scaled_r,
                    p.hover_overlay.gamma_multiply(hover_t),
                );
            }
            paint_touch_ripple(ui, ind_rect, scaled_r, p, &item_resp);
            if item_resp.has_focus() {
                paint_focus_ring(ui, ind_rect, scaled_r, p);
            }

            let target_sel_col = match style {
                SubTabStyle::Pill => p.text_primary,
                SubTabStyle::DotLine => p.primary_high,
            };
            let text_col = p
                .text_muted
                .lerp_to_gamma(p.text_primary, hover_t * 0.45 * (1.0 - sel_t))
                .lerp_to_gamma(target_sel_col, sel_t);
            let label_font = font_id(
                ui,
                14.0,
                if is_sel {
                    TwoUiFontWeight::SemiBold
                } else {
                    TwoUiFontWeight::Medium
                },
            );
            let g = ui
                .painter()
                .layout_no_wrap((*label).to_owned(), label_font, text_col);
            ui.painter().galley(
                pos2(
                    ind_rect.center().x - g.size().x * 0.5,
                    ind_rect.center().y - g.size().y * 0.5,
                ),
                g,
                text_col,
            );
        }
    }

    response
}
