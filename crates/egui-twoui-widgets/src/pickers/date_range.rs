use std::fmt;

use egui::{
    pos2, vec2, Align2, CornerRadius, CursorIcon, FontFamily, FontId, Id, Rect, Sense, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{font_id, interaction_factors, theme_from_ui, TwoUiFontWeight};

use super::{centered_column, days_in_month, weekday_sunday0};

/// Validated calendar date (`year`, `month` 1..=12, `day` 1..=31).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TwoUiDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl TwoUiDate {
    /// Creates a normalized [`TwoUiDate`] clamping `month` to `1..=12` and `day` to the valid
    /// day range of `(year, month)`.
    pub fn new(year: i32, month: u8, day: u8) -> Self {
        let month = month.clamp(1, 12);
        let max_d = days_in_month(year, month);
        let day = day.clamp(1, max_d);
        Self { year, month, day }
    }
}

impl fmt::Display for TwoUiDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Applies a calendar date click to a `(start, end)` range pair:
/// - if `end` is already selected, begins a new range at `clicked` (`end = None`)
/// - if `end` is `None`, completes the sorted inclusive range `(min, max)`.
pub fn apply_range_click(start: &mut TwoUiDate, end: &mut Option<TwoUiDate>, clicked: TwoUiDate) {
    if end.is_some() {
        *start = clicked;
        *end = None;
    } else if clicked < *start {
        *end = Some(*start);
        *start = clicked;
    } else {
        *end = Some(clicked);
    }
}

/// Interactive calendar picker for selecting a start-to-end date range with live hover preview.
pub struct TwoUiDateRangePicker<'a> {
    id_salt: &'a str,
    start: &'a mut TwoUiDate,
    end: &'a mut Option<TwoUiDate>,
}

impl<'a> TwoUiDateRangePicker<'a> {
    pub fn new(id_salt: &'a str, start: &'a mut TwoUiDate, end: &'a mut Option<TwoUiDate>) -> Self {
        Self {
            id_salt,
            start,
            end,
        }
    }

    pub fn show(self, ui: &mut Ui) -> bool {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let mut changed = false;

        const MONTHS_LONG: [&str; 12] = [
            "January", "February", "March", "April", "May", "June", "July", "August", "September",
            "October", "November", "December",
        ];

        let view_id = Id::unique((self.id_salt, "drp_view_ym"));
        let (mut view_y, mut view_m) = ui
            .ctx()
            .data(|d| d.get_temp::<(i32, u8)>(view_id))
            .unwrap_or((self.start.year, self.start.month));

        let cal_w = ui.available_width().clamp(250.0, 480.0);

        centered_column(ui, cal_w, |ui| {
            // Start / End summary pills
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let pill_w = ((cal_w - 8.0) * 0.5).max(110.0);
                let start_str = self.start.to_string();
                let end_str = self
                    .end
                    .map_or_else(|| "Select end".to_owned(), |d| d.to_string());
                let selecting_end = self.end.is_none();

                for (title, val, active) in [
                    ("Start date", start_str, !selecting_end),
                    ("End date", end_str, selecting_end),
                ] {
                    let (pr, _) = ui.allocate_exact_size(vec2(pill_w, 46.0), Sense::hover());
                    if ui.is_rect_visible(pr) {
                        let bg = if active {
                            p.primary.gamma_multiply(0.14)
                        } else {
                            p.surface_container
                        };
                        ui.painter().rect_filled(pr, CornerRadius::same(14), bg);
                        let cap = ui.painter().layout_no_wrap(
                            title.to_owned(),
                            font_id(ui, 11.5, TwoUiFontWeight::Medium),
                            if active { p.primary_high } else { p.text_muted },
                        );
                        let val_g = ui.painter().layout_no_wrap(
                            val,
                            font_id(ui, 14.0, TwoUiFontWeight::SemiBold),
                            p.text_primary,
                        );
                        ui.painter().galley(
                            pos2(pr.left() + 12.0, pr.top() + 7.0),
                            cap,
                            if active { p.primary_high } else { p.text_muted },
                        );
                        ui.painter().galley(
                            pos2(pr.left() + 12.0, pr.bottom() - val_g.size().y - 6.0),
                            val_g,
                            p.text_primary,
                        );
                    }
                }
            });

            ui.add_space(10.0);

            // Month header with prev/next arrows
            let (hdr_rect, _) = ui.allocate_exact_size(vec2(cal_w, 34.0), Sense::hover());
            let prev_rect = Rect::from_min_size(hdr_rect.min, vec2(34.0, 34.0));
            let prev_resp = ui
                .interact(prev_rect, Id::unique((self.id_salt, "drp_prev")), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if prev_resp.clicked() {
                if view_m == 1 {
                    view_m = 12;
                    view_y -= 1;
                } else {
                    view_m -= 1;
                }
            }
            if ui.is_rect_visible(prev_rect) {
                let (pt, ht) = interaction_factors(ui, &prev_resp);
                if ht > 0.01 || pt > 0.01 {
                    ui.painter().circle_filled(
                        prev_rect.center(),
                        15.0,
                        p.hover_overlay
                            .gamma_multiply(ht)
                            .blend(p.press_overlay.gamma_multiply(pt)),
                    );
                }
                TwoUiIcon::Back.paint(
                    ui,
                    Rect::from_center_size(prev_rect.center(), Vec2::splat(17.0)),
                    p.text_primary,
                );
            }

            let next_rect = Rect::from_min_size(
                pos2(hdr_rect.right() - 34.0, hdr_rect.top()),
                vec2(34.0, 34.0),
            );
            let next_resp = ui
                .interact(next_rect, Id::unique((self.id_salt, "drp_next")), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if next_resp.clicked() {
                if view_m == 12 {
                    view_m = 1;
                    view_y += 1;
                } else {
                    view_m += 1;
                }
            }
            if ui.is_rect_visible(next_rect) {
                let (pt, ht) = interaction_factors(ui, &next_resp);
                if ht > 0.01 || pt > 0.01 {
                    ui.painter().circle_filled(
                        next_rect.center(),
                        15.0,
                        p.hover_overlay
                            .gamma_multiply(ht)
                            .blend(p.press_overlay.gamma_multiply(pt)),
                    );
                }
                TwoUiIcon::ChevronRight.paint(
                    ui,
                    Rect::from_center_size(next_rect.center(), Vec2::splat(17.0)),
                    p.text_primary,
                );
            }

            let title = format!("{} {}", MONTHS_LONG[(view_m - 1) as usize], view_y);
            let tg = ui.painter().layout_no_wrap(
                title,
                FontId::new(16.5, FontFamily::Proportional),
                p.text_primary,
            );
            ui.painter().galley(
                pos2(
                    hdr_rect.center().x - tg.size().x * 0.5,
                    hdr_rect.center().y - tg.size().y * 0.5,
                ),
                tg,
                p.text_primary,
            );

            ui.add_space(6.0);

            let cell_w = cal_w / 7.0;
            let (dow_rect, _) = ui.allocate_exact_size(vec2(cal_w, 22.0), Sense::hover());
            for (c, lbl) in ["S", "M", "T", "W", "T", "F", "S"].iter().enumerate() {
                let col = if c == 0 { p.functional_red } else { p.text_muted };
                ui.painter().text(
                    pos2(dow_rect.left() + (c as f32 + 0.5) * cell_w, dow_rect.center().y),
                    Align2::CENTER_CENTER,
                    *lbl,
                    FontId::new(12.5, FontFamily::Proportional),
                    col,
                );
            }

            let first_dow = usize::from(weekday_sunday0(view_y, view_m, 1));
            let total_days = days_in_month(view_y, view_m);
            let rows = (first_dow + usize::from(total_days)).div_ceil(7).max(5);
            let row_h = 36.0;
            let (grid_rect, _) =
                ui.allocate_exact_size(vec2(cal_w, rows as f32 * row_h), Sense::hover());

            let mut hovered_day: Option<TwoUiDate> = None;
            for d in 1..=total_days {
                let slot = first_dow + usize::from(d - 1);
                let c = slot % 7;
                let r = slot / 7;
                let cell_rect = Rect::from_min_size(
                    pos2(
                        grid_rect.left() + c as f32 * cell_w,
                        grid_rect.top() + r as f32 * row_h,
                    ),
                    vec2(cell_w, row_h),
                );
                let candidate = TwoUiDate::new(view_y, view_m, d);
                let resp = ui
                    .interact(
                        cell_rect,
                        Id::unique((self.id_salt, "drp_day", view_y, view_m, d)),
                        Sense::click(),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand);
                if resp.hovered() {
                    hovered_day = Some(candidate);
                }
                if resp.clicked() {
                    apply_range_click(self.start, self.end, candidate);
                    changed = true;
                }
            }

            let (band_lo, band_hi, is_preview) = match *self.end {
                Some(e) => (*self.start, e, false),
                None => match hovered_day {
                    Some(h) if h >= *self.start => (*self.start, h, true),
                    Some(h) => (h, *self.start, true),
                    None => (*self.start, *self.start, false),
                },
            };

            for d in 1..=total_days {
                let slot = first_dow + usize::from(d - 1);
                let c = slot % 7;
                let r = slot / 7;
                let cell_rect = Rect::from_min_size(
                    pos2(
                        grid_rect.left() + c as f32 * cell_w,
                        grid_rect.top() + r as f32 * row_h,
                    ),
                    vec2(cell_w, row_h),
                );
                let date = TwoUiDate::new(view_y, view_m, d);
                let in_band = date >= band_lo && date <= band_hi;
                let is_start = date == *self.start;
                let is_end = *self.end == Some(date);
                let is_endpoint = is_start || is_end;

                if in_band && band_lo != band_hi {
                    let band_col = if is_preview {
                        p.primary.gamma_multiply(0.11)
                    } else {
                        p.primary.gamma_multiply(0.18)
                    };
                    let band_l = if date == band_lo {
                        cell_rect.center().x
                    } else {
                        cell_rect.left()
                    };
                    let band_r = if date == band_hi {
                        cell_rect.center().x
                    } else {
                        cell_rect.right()
                    };
                    if band_r > band_l {
                        ui.painter().rect_filled(
                            Rect::from_min_max(
                                pos2(band_l, cell_rect.center().y - 14.0),
                                pos2(band_r, cell_rect.center().y + 14.0),
                            ),
                            CornerRadius::ZERO,
                            band_col,
                        );
                    }
                }

                if is_endpoint {
                    ui.painter()
                        .circle_filled(cell_rect.center(), 15.0, p.primary);
                } else if hovered_day == Some(date) {
                    ui.painter()
                        .circle_filled(cell_rect.center(), 15.0, p.hover_overlay);
                }

                let text_col = if is_endpoint {
                    p.on_primary
                } else if c == 0 {
                    p.functional_red
                } else {
                    p.text_primary
                };
                ui.painter().text(
                    cell_rect.center(),
                    Align2::CENTER_CENTER,
                    d.to_string(),
                    FontId::new(14.0, FontFamily::Proportional),
                    text_col,
                );
            }
        });

        ui.ctx().data_mut(|d| d.insert_temp(view_id, (view_y, view_m)));
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::{apply_range_click, TwoUiDate};

    #[test]
    fn date_clamps_day_and_formats() {
        let leap = TwoUiDate::new(2024, 2, 31);
        assert_eq!(leap.to_string(), "2024-02-29");
        let non_leap = TwoUiDate::new(2025, 13, 31);
        assert_eq!(non_leap.to_string(), "2025-12-31");
    }

    #[test]
    fn range_click_handles_forward_reverse_and_reset() {
        let mut start = TwoUiDate::new(2026, 6, 15);
        let mut end = None;

        apply_range_click(&mut start, &mut end, TwoUiDate::new(2026, 6, 10));
        assert_eq!(start, TwoUiDate::new(2026, 6, 10));
        assert_eq!(end, Some(TwoUiDate::new(2026, 6, 15)));

        apply_range_click(&mut start, &mut end, TwoUiDate::new(2026, 6, 20));
        assert_eq!(start, TwoUiDate::new(2026, 6, 20));
        assert_eq!(end, None);

        apply_range_click(&mut start, &mut end, TwoUiDate::new(2026, 6, 25));
        assert_eq!(start, TwoUiDate::new(2026, 6, 20));
        assert_eq!(end, Some(TwoUiDate::new(2026, 6, 25)));
    }
}
