//! Dialog-backed desktop preference items (`ColorPickerItem`, `EditTextItem`,
//! `ListPreferenceItem`, `MultiSelectItem`, and `SeekBarItem`).

use std::ops::RangeInclusive;

use egui::{
    pos2, vec2, Color32, CornerRadius, CursorIcon, Id, Rect, Response, Sense, Stroke, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    font_id, interaction_factors, paint_state_overlay, paint_touch_ripple, recoil_rect,
    theme_from_ui, tokens::dimens, TwoUiFontWeight, TwoUiPalette,
};
use egui_twoui_widgets::{
    card::{paint_divider, CheckBoxItem, DividerInset, RadioItem},
    input::TwoUiTextField,
    seekbar::{SeekBarMode, TwoUiSeekBar},
};

use super::{show_color_picker_dialog, DialogAction, TwoUiDialog};

/// Formats currently enabled options as a concise comma-separated summary, or `empty_label` when
/// none are checked.
pub fn summarize_multi_select(
    options: &[&str],
    selected: &[bool],
    empty_label: &str,
) -> String {
    let chosen: Vec<&str> = options
        .iter()
        .zip(selected.iter())
        .filter_map(|(&opt, &is_sel)| is_sel.then_some(opt))
        .collect();
    if chosen.is_empty() {
        empty_label.to_owned()
    } else {
        chosen.join(", ")
    }
}

struct PrefRowSpec<'a> {
    title: &'a str,
    summary: Option<&'a str>,
    summary_accent: bool,
    icon: Option<TwoUiIcon>,
    top_divider: bool,
    enabled: bool,
    trailing_slot: f32,
}

fn show_pref_row_chrome(
    ui: &mut Ui,
    spec: PrefRowSpec<'_>,
    paint_trailing: impl FnOnce(&Ui, Rect, bool, &TwoUiPalette),
) -> Response {
    let theme = theme_from_ui(ui);
    let p = &theme.palette;
    let is_enabled = spec.enabled && ui.is_enabled();

    if spec.top_divider {
        let inset = if spec.icon.is_some() {
            DividerInset::WithLeading
        } else {
            DividerInset::Standard
        };
        paint_divider(ui, inset);
    }

    let width = ui.available_width().max(140.0);
    let left_pad = dimens::LIST_HORIZONTAL_PADDING;
    let right_pad = dimens::LIST_HORIZONTAL_PADDING;
    let icon_slot = if spec.icon.is_some() { 40.0 } else { 0.0 };
    let text_avail = (width - left_pad - right_pad - icon_slot - spec.trailing_slot).max(60.0);

    let title_col = if is_enabled {
        p.text_primary
    } else {
        p.text_disabled
    };
    let sum_col = if !is_enabled {
        p.text_disabled
    } else if spec.summary_accent {
        p.primary_high
    } else {
        p.text_muted
    };

    let title_g = ui.painter().layout(
        spec.title.to_owned(),
        font_id(ui, dimens::TEXT_LIST_PRIMARY, TwoUiFontWeight::Regular),
        title_col,
        text_avail,
    );
    let sum_g = spec.summary.map(|s| {
        ui.painter().layout(
            s.to_owned(),
            font_id(ui, dimens::TEXT_LIST_SECONDARY, TwoUiFontWeight::Regular),
            sum_col,
            text_avail,
        )
    });
    let block_h = title_g.size().y + sum_g.as_ref().map_or(0.0, |g| 3.0 + g.size().y);
    let height = (block_h + 24.0).max(dimens::LIST_ITEM_MIN_HEIGHT);

    let sense = if is_enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut resp) = ui.allocate_exact_size(vec2(width, height), sense);
    if is_enabled {
        resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(rect) {
        let (pt, ht) = if is_enabled {
            interaction_factors(ui, &resp)
        } else {
            (0.0, 0.0)
        };
        let paint_r = recoil_rect(rect, pt, 1.0);
        let ov_r = CornerRadius::same(20);
        if is_enabled {
            paint_state_overlay(ui, paint_r.shrink2(vec2(6.0, 2.0)), ov_r, p, ht, 0.0);
            paint_touch_ripple(ui, paint_r.shrink2(vec2(6.0, 2.0)), ov_r, p, &resp);
        }

        let mut cx = paint_r.left() + left_pad;
        if let Some(ic) = spec.icon {
            let ic_col = if is_enabled {
                p.text_primary
            } else {
                p.text_disabled
            };
            let active = is_enabled && (resp.hovered() || resp.is_pointer_button_down_on());
            ic.paint_for_state(
                ui,
                resp.id,
                Rect::from_center_size(pos2(cx + 12.0, paint_r.center().y), Vec2::splat(22.0)),
                ic_col,
                active,
            );
            cx += icon_slot;
        }

        let top_y = paint_r.center().y - block_h * 0.5;
        let th = title_g.size().y;
        ui.painter().galley(pos2(cx, top_y), title_g, title_col);
        if let Some(sg) = sum_g {
            ui.painter()
                .galley(pos2(cx, top_y + th + 3.0), sg, sum_col);
        }
        paint_trailing(ui, paint_r, is_enabled, p);
    }

    resp
}

/// Preference row with a circular color swatch that opens [`show_color_picker_dialog`] on click.
pub struct ColorPickerItem<'a> {
    id_salt: &'a str,
    color: &'a mut Color32,
    title: &'a str,
    summary: Option<&'a str>,
    icon: Option<TwoUiIcon>,
    top_divider: bool,
    enabled: bool,
}

impl<'a> ColorPickerItem<'a> {
    pub fn new(id_salt: &'a str, color: &'a mut Color32, title: &'a str) -> Self {
        Self {
            id_salt,
            color,
            title,
            summary: None,
            icon: None,
            top_divider: false,
            enabled: true,
        }
    }

    pub fn summary(mut self, summary: &'a str) -> Self {
        self.summary = Some(summary);
        self
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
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

    /// Shows the preference row and modal color picker; returns `true` when color changed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let open_id = Id::unique((self.id_salt, "cpi_open"));
        let draft_id = Id::unique((self.id_salt, "cpi_draft"));
        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        let mut draft = ui
            .ctx()
            .data(|d| d.get_temp::<Color32>(draft_id))
            .unwrap_or(*self.color);

        let cur_hex = format!(
            "#{:02X}{:02X}{:02X}",
            self.color.r(),
            self.color.g(),
            self.color.b()
        );
        let sum_text = self.summary.unwrap_or(cur_hex.as_str());
        let swatch_col = *self.color;

        let resp = show_pref_row_chrome(
            ui,
            PrefRowSpec {
                title: self.title,
                summary: Some(sum_text),
                summary_accent: true,
                icon: self.icon,
                top_divider: self.top_divider,
                enabled: self.enabled,
                trailing_slot: 42.0,
            },
            |ui, paint_r, is_enabled, p| {
                let c = pos2(paint_r.right() - 28.0, paint_r.center().y);
                let fill = if is_enabled {
                    swatch_col
                } else {
                    swatch_col.gamma_multiply(0.45)
                };
                ui.painter().circle_filled(c, 13.0, fill);
                ui.painter()
                    .circle_stroke(c, 13.0, Stroke::new(1.0, p.divider));
            },
        );

        if self.enabled && ui.is_enabled() && resp.clicked() {
            open = true;
            draft = *self.color;
        }

        let mut changed = false;
        if let Some(chosen) =
            show_color_picker_dialog(ui.ctx(), self.id_salt, &mut open, self.color, &mut draft)
        {
            *self.color = chosen;
            changed = true;
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(open_id, open);
            d.insert_temp(draft_id, draft);
        });
        changed
    }
}

/// Preference row backed by a modal text edit dialog (`TwoUiTextField`).
pub struct EditTextItem<'a> {
    id_salt: &'a str,
    value: &'a mut String,
    title: &'a str,
    placeholder: &'a str,
    dialog_title: Option<&'a str>,
    icon: Option<TwoUiIcon>,
    top_divider: bool,
    enabled: bool,
}

impl<'a> EditTextItem<'a> {
    pub fn new(id_salt: &'a str, value: &'a mut String, title: &'a str) -> Self {
        Self {
            id_salt,
            value,
            title,
            placeholder: "Enter value...",
            dialog_title: None,
            icon: None,
            top_divider: false,
            enabled: true,
        }
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn dialog_title(mut self, title: &'a str) -> Self {
        self.dialog_title = Some(title);
        self
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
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

    pub fn show(self, ui: &mut Ui) -> bool {
        let open_id = Id::unique((self.id_salt, "eti_open"));
        let draft_id = Id::unique((self.id_salt, "eti_draft"));
        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        let mut draft = ui
            .ctx()
            .data(|d| d.get_temp::<String>(draft_id))
            .unwrap_or_else(|| self.value.clone());

        let summary_str = if self.value.is_empty() {
            "Not set"
        } else {
            self.value.as_str()
        };
        let resp = show_pref_row_chrome(
            ui,
            PrefRowSpec {
                title: self.title,
                summary: Some(summary_str),
                summary_accent: !self.value.is_empty(),
                icon: self.icon,
                top_divider: self.top_divider,
                enabled: self.enabled,
                trailing_slot: 8.0,
            },
            |_, _, _, _| {},
        );

        if self.enabled && ui.is_enabled() && resp.clicked() {
            open = true;
            draft = self.value.clone();
        }

        let mut submitted = false;
        let clicked = TwoUiDialog::new(self.id_salt, self.dialog_title.unwrap_or(self.title))
            .action(DialogAction::cancel("Cancel"))
            .action(DialogAction::primary("Done"))
            .show(ui.ctx(), &mut open, |ui| {
                let tf_resp = TwoUiTextField::new("eti_tf", &mut draft)
                    .placeholder(self.placeholder)
                    .clearable(true)
                    .show(ui);
                if tf_resp.submitted {
                    submitted = true;
                }
            });

        let mut changed = false;
        if clicked == Some(1) || submitted {
            if *self.value != draft {
                *self.value = draft.clone();
                changed = true;
            }
            open = false;
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(open_id, open);
            d.insert_temp(draft_id, draft);
        });
        changed
    }
}

/// Preference row backed by a single-choice radio dialog (`RadioItem`).
pub struct ListPreferenceItem<'a> {
    id_salt: &'a str,
    options: &'a [&'a str],
    selected: &'a mut usize,
    title: &'a str,
    icon: Option<TwoUiIcon>,
    top_divider: bool,
    enabled: bool,
}

impl<'a> ListPreferenceItem<'a> {
    pub fn new(
        id_salt: &'a str,
        options: &'a [&'a str],
        selected: &'a mut usize,
        title: &'a str,
    ) -> Self {
        Self {
            id_salt,
            options,
            selected,
            title,
            icon: None,
            top_divider: false,
            enabled: true,
        }
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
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

    pub fn show(self, ui: &mut Ui) -> bool {
        if self.options.is_empty() {
            return false;
        }
        *self.selected = (*self.selected).min(self.options.len() - 1);

        let open_id = Id::unique((self.id_salt, "lpi_open"));
        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);

        let cur_label = self.options[*self.selected];
        let resp = show_pref_row_chrome(
            ui,
            PrefRowSpec {
                title: self.title,
                summary: Some(cur_label),
                summary_accent: true,
                icon: self.icon,
                top_divider: self.top_divider,
                enabled: self.enabled,
                trailing_slot: 8.0,
            },
            |_, _, _, _| {},
        );

        if self.enabled && ui.is_enabled() && resp.clicked() {
            open = true;
        }

        let mut changed = false;
        let mut picked: Option<usize> = None;
        TwoUiDialog::new(self.id_salt, self.title)
            .action(DialogAction::cancel("Cancel"))
            .show(ui.ctx(), &mut open, |ui| {
                for (i, &opt) in self.options.iter().enumerate() {
                    if ui
                        .add(RadioItem::new(*self.selected == i, opt).top_divider(i > 0))
                        .clicked()
                    {
                        picked = Some(i);
                    }
                }
            });

        if let Some(idx) = picked {
            if *self.selected != idx {
                *self.selected = idx;
                changed = true;
            }
            open = false;
        }

        ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
        changed
    }
}

/// Preference row backed by a multi-select checkbox dialog (`CheckBoxItem`).
pub struct MultiSelectItem<'a> {
    id_salt: &'a str,
    options: &'a [&'a str],
    selected: &'a mut [bool],
    title: &'a str,
    empty_label: &'a str,
    icon: Option<TwoUiIcon>,
    top_divider: bool,
    enabled: bool,
}

impl<'a> MultiSelectItem<'a> {
    pub fn new(
        id_salt: &'a str,
        options: &'a [&'a str],
        selected: &'a mut [bool],
        title: &'a str,
    ) -> Self {
        Self {
            id_salt,
            options,
            selected,
            title,
            empty_label: "None",
            icon: None,
            top_divider: false,
            enabled: true,
        }
    }

    pub fn empty_label(mut self, label: &'a str) -> Self {
        self.empty_label = label;
        self
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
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

    pub fn show(self, ui: &mut Ui) -> bool {
        let open_id = Id::unique((self.id_salt, "msi_open"));
        let draft_id = Id::unique((self.id_salt, "msi_draft"));
        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        let count = self.options.len().min(self.selected.len());
        let mut draft = ui
            .ctx()
            .data(|d| d.get_temp::<Vec<bool>>(draft_id))
            .unwrap_or_else(|| self.selected[..count].to_vec());
        if draft.len() != count {
            draft = self.selected[..count].to_vec();
        }

        let summary_str = summarize_multi_select(
            &self.options[..count],
            &self.selected[..count],
            self.empty_label,
        );
        let resp = show_pref_row_chrome(
            ui,
            PrefRowSpec {
                title: self.title,
                summary: Some(&summary_str),
                summary_accent: self.selected[..count].iter().any(|&v| v),
                icon: self.icon,
                top_divider: self.top_divider,
                enabled: self.enabled,
                trailing_slot: 8.0,
            },
            |_, _, _, _| {},
        );

        if self.enabled && ui.is_enabled() && resp.clicked() {
            open = true;
            draft = self.selected[..count].to_vec();
        }

        let clicked = TwoUiDialog::new(self.id_salt, self.title)
            .action(DialogAction::cancel("Cancel"))
            .action(DialogAction::primary("Done"))
            .show(ui.ctx(), &mut open, |ui| {
                for (i, &opt) in self.options.iter().take(count).enumerate() {
                    ui.add(CheckBoxItem::new(&mut draft[i], opt).top_divider(i > 0));
                }
            });

        let mut changed = false;
        if clicked == Some(1) && self.selected[..count] != draft[..count] {
            self.selected[..count].copy_from_slice(&draft[..count]);
            changed = true;
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(open_id, open);
            d.insert_temp(draft_id, draft);
        });
        changed
    }
}

/// Preference row that opens a modal dialog containing [`TwoUiSeekBar`].
pub struct SeekBarItem<'a> {
    id_salt: &'a str,
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    title: &'a str,
    unit: &'a str,
    step: Option<f32>,
    icon: Option<TwoUiIcon>,
    top_divider: bool,
    enabled: bool,
}

impl<'a> SeekBarItem<'a> {
    pub fn new(
        id_salt: &'a str,
        value: &'a mut f32,
        range: RangeInclusive<f32>,
        title: &'a str,
    ) -> Self {
        Self {
            id_salt,
            value,
            range,
            title,
            unit: "",
            step: None,
            icon: None,
            top_divider: false,
            enabled: true,
        }
    }

    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step.max(1e-4));
        self
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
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

    pub fn show(self, ui: &mut Ui) -> bool {
        let open_id = Id::unique((self.id_salt, "sbi_open"));
        let draft_id = Id::unique((self.id_salt, "sbi_draft"));
        let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
        let mut draft = ui
            .ctx()
            .data(|d| d.get_temp::<f32>(draft_id))
            .unwrap_or(*self.value);

        let val_str = if (*self.value - self.value.round()).abs() < 0.05 {
            format!("{:.0}{}", self.value.round(), self.unit)
        } else {
            format!("{:.1}{}", *self.value, self.unit)
        };

        let resp = show_pref_row_chrome(
            ui,
            PrefRowSpec {
                title: self.title,
                summary: Some(&val_str),
                summary_accent: true,
                icon: self.icon,
                top_divider: self.top_divider,
                enabled: self.enabled,
                trailing_slot: 8.0,
            },
            |_, _, _, _| {},
        );

        if self.enabled && ui.is_enabled() && resp.clicked() {
            open = true;
            draft = *self.value;
        }

        let range = self.range.clone();
        let (lo, hi) = (*range.start(), *range.end());
        let step = self.step;
        let unit = self.unit;
        let clicked = TwoUiDialog::new(self.id_salt, self.title)
            .action(DialogAction::cancel("Cancel"))
            .action(DialogAction::primary("Done"))
            .show(ui.ctx(), &mut open, |ui| {
                let d_txt = if (draft - draft.round()).abs() < 0.05 {
                    format!("{:.0}{unit}", draft.round())
                } else {
                    format!("{draft:.1}{unit}")
                };
                ui.label(
                    egui::RichText::new(d_txt)
                        .font(font_id(ui, 16.0, TwoUiFontWeight::SemiBold))
                        .color(theme_from_ui(ui).palette.primary_high),
                );
                ui.add_space(6.0);
                let sb = TwoUiSeekBar::new(&mut draft, range).mode(SeekBarMode::Expand);
                ui.add(sb);
                if let Some(s) = step {
                    draft = lo + ((draft - lo) / s).round() * s;
                    draft = draft.clamp(lo, hi);
                }
            });

        let mut changed = false;
        if clicked == Some(1) && (draft - *self.value).abs() > 1e-4 {
            *self.value = draft;
            changed = true;
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(open_id, open);
            d.insert_temp(draft_id, draft);
        });
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::summarize_multi_select;

    #[test]
    fn summarizes_multi_select_labels() {
        let opts = ["Wi-Fi", "Bluetooth", "NFC", "Location"];
        assert_eq!(
            summarize_multi_select(&opts, &[true, false, true, false], "Off"),
            "Wi-Fi, NFC"
        );
        assert_eq!(
            summarize_multi_select(&opts, &[false, false, false, false], "None selected"),
            "None selected"
        );
    }
}
