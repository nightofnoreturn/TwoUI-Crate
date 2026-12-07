//! Ready-to-use modal picker dialog helpers (`show_color_picker_dialog`, `show_date_picker_dialog`,
//! `show_time_picker_dialog`, `show_sleep_picker_dialog`, and [`TwoUiStartEndTimeDialog`]).

use egui::{pos2, vec2, Color32, Context, CornerRadius, CursorIcon, Id, Sense, Stroke};
use egui_twoui_tokens::{
    animate_spring, animate_toggle, colors, ease_release, font_id, interaction_factors,
    theme_from_ui, SpringConfig, TwoUiFontWeight,
};
use egui_twoui_widgets::{
    button::{TwoUiButton, TwoUiButtonStyle},
    pickers::{
        DatePickerMode, TwoUiColorPicker, TwoUiDate, TwoUiDatePicker, TwoUiSleepTimePicker,
        TwoUiTimePicker,
    },
};

use super::{DialogAction, TwoUiDialog};

/// Presents [`TwoUiColorPicker`] inside a [`TwoUiDialog`]; returns `Some(Color32)` on Apply.
pub fn show_color_picker_dialog(
    ctx: &Context,
    id_salt: &str,
    open: &mut bool,
    color: &mut Color32,
    draft: &mut Color32,
) -> Option<Color32> {
    let clicked = TwoUiDialog::new(id_salt, "Select color")
        .action(DialogAction::cancel("Cancel"))
        .action(DialogAction::primary("Done"))
        .show(ctx, open, |ui| {
            if ui
                .add(TwoUiButton::new("Reset to Default Blue").style(TwoUiButtonStyle::Transparent))
                .clicked()
            {
                *draft = colors::PRIMARY_BLUE;
            }
            ui.add_space(6.0);
            TwoUiColorPicker::new(id_salt, draft).show(ui);
        });
    if clicked == Some(1) {
        *color = *draft;
        Some(*draft)
    } else {
        None
    }
}

/// Formats `minutes` since midnight (`0..1440`) cleanly as `09:05` (24h) or `9:05 AM` (12h).
pub fn format_minutes_of_day(minutes: i32, is_24_hour: bool) -> String {
    let m = minutes.rem_euclid(1440);
    let h24 = m / 60;
    let min = m % 60;
    if is_24_hour {
        format!("{h24:02}:{min:02}")
    } else {
        let suffix = if h24 >= 12 { "PM" } else { "AM" };
        let h12 = match h24 % 12 {
            0 => 12,
            v => v,
        };
        format!("{h12}:{min:02} {suffix}")
    }
}

#[derive(Clone, Copy, Default)]
struct StartEndDraft {
    initialized: bool,
    active_tab: usize,
    start_min: i32,
    end_min: i32,
}

/// Tabbed Start/End modal time picker dialog backed by draft state (applied only on `Done`).
pub struct TwoUiStartEndTimeDialog<'a> {
    id_salt: &'a str,
    title: &'a str,
    start_label: &'a str,
    end_label: &'a str,
    is_24_hour: bool,
}

impl<'a> TwoUiStartEndTimeDialog<'a> {
    pub fn new(id_salt: &'a str) -> Self {
        Self {
            id_salt,
            title: "Select time range",
            start_label: "Start",
            end_label: "End",
            is_24_hour: false,
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }

    pub fn labels(mut self, start_label: &'a str, end_label: &'a str) -> Self {
        self.start_label = start_label;
        self.end_label = end_label;
        self
    }

    pub fn is_24_hour(mut self, enabled: bool) -> Self {
        self.is_24_hour = enabled;
        self
    }

    /// Shows the Start/End time picker dialog while `*open` is `true`. Returns `Some((start, end))`
    /// in minutes from midnight (`0..1440`) when confirmed.
    pub fn show(
        self,
        ctx: &Context,
        open: &mut bool,
        start_min: &mut i32,
        end_min: &mut i32,
    ) -> Option<(i32, i32)> {
        let draft_id = Id::unique((self.id_salt, "se_draft"));
        let mut draft = ctx
            .data(|d| d.get_temp::<StartEndDraft>(draft_id))
            .unwrap_or_default();

        if *open && !draft.initialized {
            draft = StartEndDraft {
                initialized: true,
                active_tab: 0,
                start_min: start_min.rem_euclid(1440),
                end_min: end_min.rem_euclid(1440),
            };
        }

        let is_24h = self.is_24_hour;
        let clicked = TwoUiDialog::new(self.id_salt, self.title)
            .action(DialogAction::cancel("Cancel"))
            .action(DialogAction::primary("Done"))
            .show(ctx, open, |ui| {
                let theme = theme_from_ui(ui);
                let p = &theme.palette;
                let w = ui.available_width().max(240.0);
                let half_w = ((w - 8.0) * 0.5).max(110.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (tab_idx, (lbl, mins)) in [
                        (self.start_label, draft.start_min),
                        (self.end_label, draft.end_min),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let is_act = draft.active_tab == tab_idx;
                        let (tr, mut resp) =
                            ui.allocate_exact_size(vec2(half_w, 54.0), Sense::click());
                        resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                        if resp.clicked() {
                            draft.active_tab = tab_idx;
                        }
                        if ui.is_rect_visible(tr) {
                            let (_, ht) = interaction_factors(ui, &resp);
                            let bg = if is_act {
                                p.primary.gamma_multiply(0.14)
                            } else if ht > 0.01 {
                                p.hover_overlay.gamma_multiply(ht)
                            } else {
                                p.surface_container
                            };
                            ui.painter().rect_filled(tr, CornerRadius::same(16), bg);
                            let cap_col = if is_act { p.primary_high } else { p.text_muted };
                            let cap_g = ui.painter().layout_no_wrap(
                                lbl.to_owned(),
                                font_id(ui, 12.0, TwoUiFontWeight::Medium),
                                cap_col,
                            );
                            let time_g = ui.painter().layout_no_wrap(
                                format_minutes_of_day(mins, is_24h),
                                font_id(ui, 18.0, TwoUiFontWeight::SemiBold),
                                if is_act { p.primary_high } else { p.text_primary },
                            );
                            ui.painter().galley(
                                pos2(tr.center().x - cap_g.size().x * 0.5, tr.top() + 8.0),
                                cap_g,
                                cap_col,
                            );
                            ui.painter().galley(
                                pos2(
                                    tr.center().x - time_g.size().x * 0.5,
                                    tr.bottom() - time_g.size().y - 8.0,
                                ),
                                time_g,
                                if is_act { p.primary_high } else { p.text_primary },
                            );
                        }
                    }
                });

                // Active tab underline (sliding only when expressive_motion is enabled)
                let (ind_r, _) = ui.allocate_exact_size(vec2(w, 4.0), Sense::hover());
                if theme.effects.expressive_motion {
                    let slide_t = animate_spring(
                        ui,
                        Id::unique((self.id_salt, "se_ind_x")),
                        draft.active_tab as f32,
                        SpringConfig::SNAPPY,
                    );
                    let line_left = ind_r.left() + slide_t * (half_w + 8.0) + 12.0;
                    ui.painter().line_segment(
                        [
                            pos2(line_left, ind_r.center().y),
                            pos2(line_left + half_w - 24.0, ind_r.center().y),
                        ],
                        Stroke::new(2.5, p.primary),
                    );
                } else {
                    for idx in 0..2usize {
                        let t = animate_toggle(
                            ui,
                            Id::unique((self.id_salt, "se_ind_fade", idx)),
                            draft.active_tab == idx,
                            0.14,
                            ease_release,
                        );
                        if t > 0.01 {
                            let line_left = ind_r.left() + (idx as f32) * (half_w + 8.0) + 12.0;
                            ui.painter().line_segment(
                                [
                                    pos2(line_left, ind_r.center().y),
                                    pos2(line_left + half_w - 24.0, ind_r.center().y),
                                ],
                                Stroke::new(2.5, p.primary.gamma_multiply(t)),
                            );
                        }
                    }
                }

                ui.add_space(6.0);
                let target_min = if draft.active_tab == 0 {
                    &mut draft.start_min
                } else {
                    &mut draft.end_min
                };
                let mut h = ((*target_min / 60) % 24) as u8;
                let mut m = (*target_min % 60) as u8;
                let tp_salt = if draft.active_tab == 0 {
                    "se_tp_start"
                } else {
                    "se_tp_end"
                };
                if TwoUiTimePicker::new(tp_salt, &mut h, &mut m)
                    .is_24_hour(is_24h)
                    .show(ui)
                {
                    *target_min = i32::from(h) * 60 + i32::from(m);
                }
            });

        if clicked == Some(1) {
            *start_min = draft.start_min;
            *end_min = draft.end_min;
            draft.initialized = false;
            ctx.data_mut(|d| d.insert_temp(draft_id, draft));
            Some((draft.start_min, draft.end_min))
        } else {
            if !*open {
                draft.initialized = false;
            }
            ctx.data_mut(|d| d.insert_temp(draft_id, draft));
            None
        }
    }
}

/// Presents [`TwoUiDatePicker`] inside a [`TwoUiDialog`] with draft editing until `Done`.
/// Returns `true` when the user confirms a date.
pub fn show_date_picker_dialog(
    ctx: &Context,
    id_salt: &str,
    open: &mut bool,
    date: &mut TwoUiDate,
    mode: DatePickerMode,
) -> bool {
    let draft_id = Id::unique((id_salt, "dp_dlg_draft"));
    let mut draft = ctx
        .data(|d| d.get_temp::<Option<TwoUiDate>>(draft_id))
        .flatten();
    if *open && draft.is_none() {
        draft = Some(*date);
    }

    let mut d_val = draft.unwrap_or(*date);
    let clicked = TwoUiDialog::new(id_salt, "Select date")
        .action(DialogAction::cancel("Cancel"))
        .action(DialogAction::primary("Done"))
        .show(ctx, open, |ui| {
            TwoUiDatePicker::new(id_salt, &mut d_val.year, &mut d_val.month, &mut d_val.day)
                .mode(mode)
                .show(ui);
        });

    let committed = clicked == Some(1);
    if committed {
        *date = TwoUiDate::new(d_val.year, d_val.month, d_val.day);
    }
    if !*open || committed {
        ctx.data_mut(|d| d.insert_temp(draft_id, Option::<TwoUiDate>::None));
    } else {
        ctx.data_mut(|d| d.insert_temp(draft_id, Some(d_val)));
    }
    committed
}

/// Presents [`TwoUiTimePicker`] inside a [`TwoUiDialog`] with draft editing until `Done`.
/// Returns `true` when the user confirms.
pub fn show_time_picker_dialog(
    ctx: &Context,
    id_salt: &str,
    open: &mut bool,
    hour_24: &mut u8,
    minute: &mut u8,
    is_24_hour: bool,
) -> bool {
    let draft_id = Id::unique((id_salt, "tp_dlg_draft"));
    let mut draft = ctx
        .data(|d| d.get_temp::<Option<(u8, u8)>>(draft_id))
        .flatten();
    if *open && draft.is_none() {
        draft = Some((*hour_24 % 24, *minute % 60));
    }

    let (mut h, mut m) = draft.unwrap_or((*hour_24 % 24, *minute % 60));
    let clicked = TwoUiDialog::new(id_salt, "Select time")
        .action(DialogAction::cancel("Cancel"))
        .action(DialogAction::primary("Done"))
        .show(ctx, open, |ui| {
            TwoUiTimePicker::new(id_salt, &mut h, &mut m)
                .is_24_hour(is_24_hour)
                .show(ui);
        });

    let committed = clicked == Some(1);
    if committed {
        *hour_24 = h % 24;
        *minute = m % 60;
    }
    if !*open || committed {
        ctx.data_mut(|d| d.insert_temp(draft_id, Option::<(u8, u8)>::None));
    } else {
        ctx.data_mut(|d| d.insert_temp(draft_id, Some((h, m))));
    }
    committed
}

/// Presents [`TwoUiSleepTimePicker`] inside a [`TwoUiDialog`] with draft editing until `Done`.
/// Returns `true` when the user confirms.
pub fn show_sleep_picker_dialog(
    ctx: &Context,
    id_salt: &str,
    open: &mut bool,
    bedtime_min: &mut i32,
    wakeup_min: &mut i32,
    is_24_hour: bool,
) -> bool {
    let draft_id = Id::unique((id_salt, "sleep_dlg_draft"));
    let mut draft = ctx
        .data(|d| d.get_temp::<Option<(i32, i32)>>(draft_id))
        .flatten();
    if *open && draft.is_none() {
        draft = Some((bedtime_min.rem_euclid(1440), wakeup_min.rem_euclid(1440)));
    }

    let (mut bed, mut wake) =
        draft.unwrap_or((bedtime_min.rem_euclid(1440), wakeup_min.rem_euclid(1440)));
    let clicked = TwoUiDialog::new(id_salt, "Sleep Schedule")
        .action(DialogAction::cancel("Cancel"))
        .action(DialogAction::primary("Done"))
        .show(ctx, open, |ui| {
            TwoUiSleepTimePicker::new(id_salt, &mut bed, &mut wake)
                .is_24_hour(is_24_hour)
                .show(ui);
        });

    let committed = clicked == Some(1);
    if committed {
        *bedtime_min = bed.rem_euclid(1440);
        *wakeup_min = wake.rem_euclid(1440);
    }
    if !*open || committed {
        ctx.data_mut(|d| d.insert_temp(draft_id, Option::<(i32, i32)>::None));
    } else {
        ctx.data_mut(|d| d.insert_temp(draft_id, Some((bed, wake))));
    }
    committed
}

#[cfg(test)]
mod tests {
    use super::format_minutes_of_day;

    #[test]
    fn formats_12h_and_24h_times() {
        assert_eq!(format_minutes_of_day(0, true), "00:00");
        assert_eq!(format_minutes_of_day(0, false), "12:00 AM");
        assert_eq!(format_minutes_of_day(13 * 60 + 5, false), "1:05 PM");
        assert_eq!(format_minutes_of_day(23 * 60 + 45, true), "23:45");
    }
}
