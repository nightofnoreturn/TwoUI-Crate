use egui::{
    pos2, vec2, Area, Color32, CornerRadius, CursorIcon, Id, Key, Margin, Order, Rect, Response,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_presence_ctx, font_id, interaction_factors, interactive_fill, paint_touch_ripple,
    recoil_rect, show_frosted_frame, theme_from_ui, ElevationTier, TwoUiFontWeight,
};

use super::{SearchHighlighter, TwoUiTextField};

/// Response returned by [`TwoUiAutoComplete::show`].
pub struct TwoUiAutoCompleteResponse {
    /// Text field response.
    pub response: Response,
    /// Newly chosen suggestion item this frame, if any.
    pub picked: Option<String>,
    /// `true` when multi-token tags changed (added or removed).
    pub tokens_changed: bool,
}

#[derive(Clone, Copy, Default)]
struct AutoCompleteMem {
    open: bool,
    highlighted: usize,
}

/// Filters `suggestions` case-insensitively by `query`, excluding items already present in
/// `excluded` (case-insensitive).
pub fn filter_suggestions<'a>(
    suggestions: &[&'a str],
    query: &str,
    excluded: &[String],
) -> Vec<&'a str> {
    let trimmed = query.trim();
    suggestions
        .iter()
        .copied()
        .filter(|item| {
            let already_taken = excluded
                .iter()
                .any(|ex| ex.eq_ignore_ascii_case(item) || ex.to_lowercase() == item.to_lowercase());
            if already_taken {
                return false;
            }
            if trimmed.is_empty() {
                return true;
            }
            !SearchHighlighter::match_ranges(item, trimmed).is_empty()
        })
        .collect()
}

/// Searchable autocomplete field with frosted suggestion dropdown, accent substring highlighting,
/// keyboard `ArrowUp`/`ArrowDown`/`Enter`/`Esc` navigation, and optional multi-token chips.
pub struct TwoUiAutoComplete<'a> {
    id_salt: &'a str,
    query: &'a mut String,
    suggestions: &'a [&'a str],
    label: Option<String>,
    placeholder: String,
    tokens: Option<&'a mut Vec<String>>,
    max_visible: usize,
    min_chars: usize,
    enabled: bool,
}

impl<'a> TwoUiAutoComplete<'a> {
    pub fn new(id_salt: &'a str, query: &'a mut String, suggestions: &'a [&'a str]) -> Self {
        Self {
            id_salt,
            query,
            suggestions,
            label: None,
            placeholder: "Type to filter...".to_owned(),
            tokens: None,
            max_visible: 6,
            min_chars: 0,
            enabled: true,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Enables multi-token tag chips backed by `tokens`.
    pub fn tokens(mut self, tokens: &'a mut Vec<String>) -> Self {
        self.tokens = Some(tokens);
        self
    }

    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible.clamp(2, 12);
        self
    }

    pub fn min_chars(mut self, min_chars: usize) -> Self {
        self.min_chars = min_chars;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> TwoUiAutoCompleteResponse {
        ui.push_id(self.id_salt, |ui| {
            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let dark = theme.mode.is_dark();
            let is_enabled = self.enabled && ui.is_enabled();

            let mut tokens_changed = false;
            if let Some(tokens) = self.tokens.as_deref_mut() {
                if !tokens.is_empty() {
                    let mut remove_idx = None;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        for (idx, tok) in tokens.iter().enumerate() {
                            let font = font_id(ui, 13.0, TwoUiFontWeight::Medium);
                            let tg = ui
                                .painter()
                                .layout_no_wrap(tok.clone(), font, p.primary_high);
                            let pill_w = tg.size().x + 34.0;
                            let pill_h = 28.0;
                            let (r, resp) =
                                ui.allocate_exact_size(vec2(pill_w, pill_h), Sense::click());
                            let resp = if is_enabled {
                                resp.on_hover_cursor(CursorIcon::PointingHand)
                            } else {
                                resp
                            };
                            if ui.is_rect_visible(r) {
                                let (pt, ht) = if is_enabled {
                                    interaction_factors(ui, &resp)
                                } else {
                                    (0.0, 0.0)
                                };
                                let fill = interactive_fill(
                                    p.primary.gamma_multiply(0.16),
                                    p,
                                    ht,
                                    pt,
                                );
                                let pr = CornerRadius::same(14);
                                ui.painter().rect(
                                    recoil_rect(r, pt, 0.5),
                                    pr,
                                    fill,
                                    Stroke::new(0.8, p.primary.gamma_multiply(0.45)),
                                    StrokeKind::Inside,
                                );
                                ui.painter().galley(
                                    pos2(r.left() + 11.0, r.center().y - tg.size().y * 0.5),
                                    tg,
                                    p.primary_high,
                                );
                                let close_rect = Rect::from_center_size(
                                    pos2(r.right() - 12.0, r.center().y),
                                    Vec2::splat(11.0),
                                );
                                TwoUiIcon::Close.paint(ui, close_rect, p.primary_high);
                            }
                            if is_enabled && resp.clicked() {
                                remove_idx = Some(idx);
                            }
                        }
                    });
                    if let Some(idx) = remove_idx {
                        tokens.remove(idx);
                        tokens_changed = true;
                    }
                    ui.add_space(6.0);
                }
            }

            let mut tf = TwoUiTextField::new("ac_tf", &mut *self.query)
                .placeholder(self.placeholder)
                .leading_icon(TwoUiIcon::Search)
                .clearable(true)
                .enabled(is_enabled);
            if let Some(lbl) = self.label {
                tf = tf.label(lbl);
            }
            let tf_resp = tf.show(ui);
            let input_rect = tf_resp.field_rect;
            let is_focused = tf_resp.focused;

            if is_enabled
                && is_focused
                && self.query.is_empty()
                && ui.input(|i| i.key_pressed(Key::Backspace))
            {
                if let Some(tokens) = self.tokens.as_deref_mut() {
                    if !tokens.is_empty() {
                        tokens.pop();
                        tokens_changed = true;
                    }
                }
            }

            let excluded: &[String] = match self.tokens.as_deref() {
                Some(v) => v.as_slice(),
                None => &[],
            };
            let filtered = filter_suggestions(self.suggestions, self.query, excluded);
            let enough_chars = self.query.chars().count() >= self.min_chars;

            let mem_id = Id::unique((self.id_salt, "ac_mem"));
            let mut mem = ui
                .ctx()
                .data(|d| d.get_temp::<AutoCompleteMem>(mem_id))
                .unwrap_or_default();

            if is_enabled && (tf_resp.gained_focus || tf_resp.response.changed()) {
                mem.open = enough_chars && !filtered.is_empty();
                mem.highlighted = 0;
            }
            if !is_enabled || filtered.is_empty() || !enough_chars {
                mem.open = false;
            } else {
                mem.highlighted = mem.highlighted.min(filtered.len() - 1);
            }

            let mut picked_idx: Option<usize> = None;
            if is_enabled && mem.open && !filtered.is_empty() {
                if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
                    mem.highlighted = (mem.highlighted + 1) % filtered.len();
                } else if ui.input(|i| i.key_pressed(Key::ArrowUp)) {
                    mem.highlighted = mem
                        .highlighted
                        .checked_sub(1)
                        .unwrap_or(filtered.len() - 1);
                } else if tf_resp.submitted || (is_focused && ui.input(|i| i.key_pressed(Key::Enter)))
                {
                    picked_idx = Some(mem.highlighted);
                } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                    mem.open = false;
                }
            }

            let pres_id = Id::unique((self.id_salt, "ac_pres"));
            let presence = animate_presence_ctx(ui.ctx(), pres_id, mem.open, 0.14, 0.12);
            let mut popup_rect = Rect::NOTHING;

            if presence.visible && !filtered.is_empty() {
                let slide_offset = (1.0 - presence.slide_t()) * 6.0;
                let alpha_t = presence.alpha_t();
                let popup_w = input_rect.width().max(220.0);
                let popup_pos = pos2(input_rect.left(), input_rect.bottom() + 6.0 - slide_offset);
                let highlighter = SearchHighlighter::new();
                let query_copy = self.query.clone();

                let area_resp = Area::new(Id::unique((self.id_salt, "ac_popup")))
                    .order(Order::Foreground)
                    .fixed_pos(popup_pos)
                    .interactable(mem.open)
                    .show(ui.ctx(), |ui| {
                        ui.multiply_opacity(alpha_t);
                        ui.set_min_width(popup_w);
                        ui.set_max_width(popup_w);
                        show_frosted_frame(
                            ui,
                            CornerRadius::same(20),
                            p.floating_surface,
                            Margin::symmetric(6, 6),
                            ElevationTier::Md,
                            dark,
                            |ui| {
                                let max_h = (self.max_visible as f32) * 40.0;
                                ScrollArea::vertical()
                                    .max_height(max_h)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        for (idx, item) in filtered.iter().enumerate() {
                                            let is_hi = mem.highlighted == idx;
                                            let row_w = ui.available_width().max(popup_w - 12.0);
                                            let (row_r, row_resp) = ui.allocate_exact_size(
                                                vec2(row_w, 38.0),
                                                Sense::click(),
                                            );
                                            let row_resp = row_resp
                                                .on_hover_cursor(CursorIcon::PointingHand);
                                            if row_resp.hovered() {
                                                mem.highlighted = idx;
                                            }
                                            if ui.is_rect_visible(row_r) {
                                                let (pt, ht) = interaction_factors(ui, &row_resp);
                                                let bg = if is_hi {
                                                    interactive_fill(p.selected_bg, p, ht, pt)
                                                } else if ht > 0.001 || pt > 0.001 {
                                                    p.hover_overlay
                                                        .gamma_multiply(ht)
                                                        .blend(p.press_overlay.gamma_multiply(pt))
                                                } else {
                                                    Color32::TRANSPARENT
                                                };
                                                let rr = CornerRadius::same(14);
                                                let draw_r = recoil_rect(row_r, pt, 0.7);
                                                if bg != Color32::TRANSPARENT {
                                                    ui.painter().rect_filled(draw_r, rr, bg);
                                                }
                                                paint_touch_ripple(ui, draw_r, rr, p, &row_resp);

                                                let text_col = if is_hi {
                                                    p.text_primary
                                                } else {
                                                    p.text_secondary
                                                };
                                                let job = highlighter.layout_job(
                                                    ui,
                                                    item,
                                                    &query_copy,
                                                    15.0,
                                                    text_col,
                                                );
                                                let galley = ui.painter().layout_job(job);
                                                ui.painter().galley(
                                                    pos2(
                                                        draw_r.left() + 12.0,
                                                        draw_r.center().y - galley.size().y * 0.5,
                                                    ),
                                                    galley,
                                                    text_col,
                                                );
                                            }
                                            if row_resp.clicked() {
                                                picked_idx = Some(idx);
                                            }
                                        }
                                    });
                            },
                        );
                    });
                popup_rect = area_resp.response.rect;
            }

            if mem.open && ui.input(|i| i.pointer.any_pressed()) {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    if !input_rect.contains(pos) && !popup_rect.contains(pos) {
                        mem.open = false;
                    }
                }
            }

            let mut picked = None;
            if let Some(idx) = picked_idx {
                if let Some(&chosen) = filtered.get(idx) {
                    let chosen_string = chosen.to_owned();
                    picked = Some(chosen_string.clone());
                    if let Some(tokens) = self.tokens {
                        if !tokens
                            .iter()
                            .any(|t| t.eq_ignore_ascii_case(&chosen_string))
                        {
                            tokens.push(chosen_string);
                            tokens_changed = true;
                        }
                        self.query.clear();
                        mem.highlighted = 0;
                    } else {
                        *self.query = chosen_string;
                        mem.open = false;
                    }
                }
            }

            ui.ctx().data_mut(|d| d.insert_temp(mem_id, mem));

            TwoUiAutoCompleteResponse {
                response: tf_resp.response,
                picked,
                tokens_changed,
            }
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::filter_suggestions;

    #[test]
    fn filters_by_tokens_and_skips_taken() {
        let all = ["Accent Blue", "Dark Mode", "Desktop Layout", "Floating Bar"];
        let taken = vec!["Dark Mode".to_owned()];

        let empty_q = filter_suggestions(&all, "", &taken);
        assert_eq!(empty_q, vec!["Accent Blue", "Desktop Layout", "Floating Bar"]);

        let q = filter_suggestions(&all, "desk lay", &taken);
        assert_eq!(q, vec!["Desktop Layout"]);
    }
}
