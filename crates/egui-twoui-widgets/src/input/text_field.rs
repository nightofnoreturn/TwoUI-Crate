use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Key, Layout, Margin,
    Rect, Response, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_toggle, ease_sine_out_80, font_id, interaction_factors, theme_from_ui,
    TwoUiFontWeight,
};

use crate::button::TwoUiIconButton;

/// Response returned by [`TwoUiTextField::show`].
pub struct TwoUiTextFieldResponse {
    /// Text input interaction response.
    pub response: Response,
    /// Outer field container rectangle in screen coordinates.
    pub field_rect: Rect,
    /// `true` while the inner text editor holds keyboard focus.
    pub focused: bool,
    /// `true` when the inner text editor gained focus this frame.
    pub gained_focus: bool,
    /// `true` when the user clicked the inline clear button this frame.
    pub cleared: bool,
    /// `true` when the user pressed `Enter` in singleline mode while focused.
    pub submitted: bool,
}

/// Animated form text input with floating label, helper/error message, optional clear & password
/// toggles, leading icon, and character counter.
pub struct TwoUiTextField<'a> {
    id_salt: &'a str,
    text: &'a mut String,
    label: Option<String>,
    placeholder: Option<String>,
    helper_text: Option<String>,
    error_text: Option<String>,
    leading_icon: Option<TwoUiIcon>,
    clearable: bool,
    password: bool,
    max_chars: Option<usize>,
    multiline_rows: Option<usize>,
    outlined: bool,
    enabled: bool,
    desired_width: Option<f32>,
}

impl<'a> TwoUiTextField<'a> {
    pub fn new(id_salt: &'a str, text: &'a mut String) -> Self {
        Self {
            id_salt,
            text,
            label: None,
            placeholder: None,
            helper_text: None,
            error_text: None,
            leading_icon: None,
            clearable: false,
            password: false,
            max_chars: None,
            multiline_rows: None,
            outlined: false,
            enabled: true,
            desired_width: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn helper_text(mut self, helper: impl Into<String>) -> Self {
        self.helper_text = Some(helper.into());
        self
    }

    pub fn error_text(mut self, error: impl Into<String>) -> Self {
        self.error_text = Some(error.into());
        self
    }

    /// Sets or clears `error_text` conditionally.
    pub fn error_if(mut self, error: Option<String>) -> Self {
        self.error_text = error;
        self
    }

    pub fn leading_icon(mut self, icon: TwoUiIcon) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    pub fn max_chars(mut self, max_chars: usize) -> Self {
        self.max_chars = Some(max_chars.max(1));
        self
    }

    /// Switches from singleline (`54dp`) to a multiline input with `rows` visible rows.
    pub fn multiline_rows(mut self, rows: usize) -> Self {
        self.multiline_rows = Some(rows.max(2));
        self
    }

    /// Uses surface fill + persistent outline stroke instead of tonal filled container.
    pub fn outlined(mut self, outlined: bool) -> Self {
        self.outlined = outlined;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn desired_width(mut self, width: f32) -> Self {
        self.desired_width = Some(width.max(120.0));
        self
    }

    pub fn show(self, ui: &mut Ui) -> TwoUiTextFieldResponse {
        ui.push_id(self.id_salt, |ui| {
            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let is_enabled = self.enabled && ui.is_enabled();
            let has_error = self.error_text.is_some();

            let edit_id = ui.make_persistent_id("tf_edit");
            let reveal_id = edit_id.with("pw_reveal");
            let mut reveal_pw = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(reveal_id))
                .unwrap_or(false);

            let has_focus = is_enabled && ui.memory(|m| m.has_focus(edit_id));
            let focus_t = animate_toggle(
                ui,
                edit_id.with("focus_t"),
                has_focus,
                0.16,
                ease_sine_out_80,
            );
            let should_float = has_focus || !self.text.is_empty();
            let float_t = animate_toggle(
                ui,
                edit_id.with("float_t"),
                should_float,
                0.16,
                ease_sine_out_80,
            );

            let width = self
                .desired_width
                .unwrap_or_else(|| ui.available_width().max(160.0));
            let multiline = self.multiline_rows.unwrap_or(1);
            let has_label = self.label.is_some();
            let box_height = if self.multiline_rows.is_some() {
                (multiline as f32 * 22.0 + if has_label { 34.0 } else { 22.0 }).max(78.0)
            } else {
                54.0
            };

            let (box_rect, box_resp) =
                ui.allocate_exact_size(vec2(width, box_height), Sense::click());
            let box_resp = if is_enabled {
                box_resp.on_hover_cursor(CursorIcon::Text)
            } else {
                box_resp
            };

            let (_, hover_t) = if is_enabled {
                interaction_factors(ui, &box_resp)
            } else {
                (0.0, 0.0)
            };

            let radius = CornerRadius::same(16);
            let base_fill = if self.outlined {
                p.surface
            } else if hover_t > 0.001 && !has_focus {
                p.surface_container.blend(p.hover_overlay.gamma_multiply(hover_t * 0.6))
            } else {
                p.surface_container
            };
            let fill = if is_enabled {
                base_fill
            } else {
                base_fill.gamma_multiply(0.55)
            };

            let active_border_col = if has_error {
                p.functional_red
            } else if has_focus {
                p.primary
            } else {
                p.outline
            };
            let border = if !is_enabled {
                if self.outlined {
                    Stroke::new(1.0, p.divider)
                } else {
                    Stroke::NONE
                }
            } else if has_error {
                Stroke::new(1.65, active_border_col)
            } else if self.outlined {
                let w = 1.0 + 0.8 * focus_t;
                let col = p.outline.lerp_to_gamma(p.primary, focus_t);
                Stroke::new(w, col)
            } else if focus_t > 0.02 {
                Stroke::new(1.65, p.primary.gamma_multiply(focus_t))
            } else {
                Stroke::NONE
            };

            ui.painter()
                .rect(box_rect, radius, fill, border, StrokeKind::Inside);

            let left_pad = 14.0;
            let right_pad = 12.0;
            let icon_slot = if self.leading_icon.is_some() { 32.0 } else { 0.0 };
            if let Some(icon) = self.leading_icon {
                let icon_col = if !is_enabled {
                    p.text_disabled
                } else if has_error {
                    p.functional_red
                } else if has_focus {
                    p.primary_high
                } else {
                    p.text_muted
                };
                let ic_rect = Rect::from_center_size(
                    pos2(
                        box_rect.left() + left_pad + 10.0,
                        if self.multiline_rows.is_some() {
                            box_rect.top() + 26.0
                        } else {
                            box_rect.center().y
                        },
                    ),
                    Vec2::splat(20.0),
                );
                icon.paint_for_state(ui, edit_id.with("lead_ic"), ic_rect, icon_col, has_focus);
            }

            let show_clear = self.clearable && is_enabled && !self.text.is_empty();
            let trailing_slots =
                (if show_clear { 28.0 } else { 0.0 }) + (if self.password { 30.0 } else { 0.0 });

            let text_left = box_rect.left() + left_pad + icon_slot;
            let text_right = (box_rect.right() - right_pad - trailing_slots).max(text_left + 40.0);
            let text_w = (text_right - text_left).max(40.0);

            if let Some(label) = &self.label {
                let label_size = egui::lerp(15.0..=11.5, float_t);
                let label_col = if !is_enabled {
                    p.text_disabled
                } else if has_error {
                    p.functional_red
                } else if has_focus {
                    p.primary_high
                } else {
                    p.text_muted
                };
                let label_font = font_id(
                    ui,
                    label_size,
                    if float_t > 0.5 {
                        TwoUiFontWeight::Medium
                    } else {
                        TwoUiFontWeight::Regular
                    },
                );
                let lg = ui
                    .painter()
                    .layout_no_wrap(label.clone(), label_font, label_col);
                let rest_y = if self.multiline_rows.is_some() {
                    box_rect.top() + 18.0
                } else {
                    box_rect.center().y - lg.size().y * 0.5
                };
                let top_y = box_rect.top() + 6.5;
                let label_y = egui::lerp(rest_y..=top_y, float_t);
                ui.painter()
                    .galley(pos2(text_left, label_y), lg, label_col);
            }

            let edit_top = if has_label {
                box_rect.top() + if self.multiline_rows.is_some() { 23.0 } else { 20.0 }
            } else {
                box_rect.top() + 8.0
            };
            let edit_bottom = (box_rect.bottom() - 6.0).max(edit_top + 20.0);
            let edit_rect = Rect::from_min_max(
                pos2(text_left, edit_top),
                pos2(text_right, edit_bottom),
            );

            let hint_visible = !has_label || float_t > 0.65;
            let hint_str = if hint_visible {
                self.placeholder.as_deref().unwrap_or("")
            } else {
                ""
            };
            let text_col = if is_enabled {
                p.text_primary
            } else {
                p.text_disabled
            };

            let mut edit = if self.multiline_rows.is_some() {
                TextEdit::multiline(self.text)
                    .desired_rows(multiline)
            } else {
                TextEdit::singleline(self.text)
                    .align(Align2::LEFT_CENTER)
            };
            edit = edit
                .id(edit_id)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .desired_width(text_w)
                .font(font_id(ui, 15.0, TwoUiFontWeight::Regular))
                .text_color(text_col)
                .interactive(is_enabled)
                .password(self.password && !reveal_pw)
                .hint_text(
                    egui::RichText::new(hint_str)
                        .size(14.5)
                        .color(p.text_muted),
                );
            if let Some(max_c) = self.max_chars {
                edit = edit.char_limit(max_c);
            }

            let mut edit_resp = ui
                .scope_builder(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(edit)).inner
                })
                .inner;

            let mut cleared = false;
            if show_clear || self.password {
                let trailing_rect = Rect::from_min_max(
                    pos2(text_right + 2.0, box_rect.top()),
                    pos2(box_rect.right() - 8.0, box_rect.bottom()),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(trailing_rect), |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if self.password {
                            let eye_icon = if reveal_pw {
                                TwoUiIcon::PasswordHide
                            } else {
                                TwoUiIcon::PasswordShow
                            };
                            if ui
                                .add(
                                    TwoUiIconButton::new(eye_icon)
                                        .size(26.0)
                                        .icon_size(16.0)
                                        .selected(reveal_pw)
                                        .tint(p.text_muted)
                                        .tooltip(if reveal_pw {
                                            "Hide password"
                                        } else {
                                            "Show password"
                                        }),
                                )
                                .clicked()
                            {
                                reveal_pw = !reveal_pw;
                                ui.ctx().data_mut(|d| d.insert_temp(reveal_id, reveal_pw));
                            }
                        }
                        if show_clear
                            && ui
                                .add(
                                    TwoUiIconButton::new(TwoUiIcon::Close)
                                        .size(24.0)
                                        .icon_size(12.0)
                                        .fill(p.text_muted.gamma_multiply(0.22))
                                        .tint(p.text_primary)
                                        .tooltip("Clear text"),
                                )
                                .clicked()
                        {
                            self.text.clear();
                            cleared = true;
                            edit_resp.mark_changed();
                            ui.memory_mut(|m| m.request_focus(edit_id));
                        }
                    });
                });
            }

            if is_enabled && box_resp.clicked() {
                ui.memory_mut(|m| m.request_focus(edit_id));
            }

            let mut submitted = false;
            if has_focus {
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    ui.memory_mut(|m| m.surrender_focus(edit_id));
                } else if self.multiline_rows.is_none()
                    && ui.input(|i| i.key_pressed(Key::Enter))
                {
                    submitted = true;
                }
            }

            let sub_text = self.error_text.as_deref().or(self.helper_text.as_deref());
            if sub_text.is_some() || self.max_chars.is_some() {
                ui.add_space(4.0);
                let char_count = self.text.chars().count();
                let counter_col = match self.max_chars {
                    Some(max_c) if char_count >= max_c => p.functional_red,
                    _ => p.text_muted,
                };
                let (sub_rect, _) =
                    ui.allocate_exact_size(vec2(width, 16.0), Sense::hover());
                if let Some(msg) = sub_text {
                    let msg_col = if has_error {
                        p.functional_red
                    } else {
                        p.text_muted
                    };
                    let mg = ui.painter().layout_no_wrap(
                        msg.to_owned(),
                        font_id(ui, 12.0, TwoUiFontWeight::Regular),
                        msg_col,
                    );
                    ui.painter()
                        .galley(pos2(sub_rect.left() + 10.0, sub_rect.top()), mg, msg_col);
                }
                if let Some(max_c) = self.max_chars {
                    let cg = ui.painter().layout_no_wrap(
                        format!("{char_count}/{max_c}"),
                        font_id(ui, 12.0, TwoUiFontWeight::Regular),
                        counter_col,
                    );
                    ui.painter().galley(
                        pos2(sub_rect.right() - cg.size().x - 10.0, sub_rect.top()),
                        cg,
                        counter_col,
                    );
                }
            }

            let gained_focus = edit_resp.gained_focus();
            let now_focused = edit_resp.has_focus();
            TwoUiTextFieldResponse {
                response: edit_resp.union(box_resp),
                field_rect: box_rect,
                focused: now_focused,
                gained_focus,
                cleared,
                submitted,
            }
        })
        .inner
    }
}
