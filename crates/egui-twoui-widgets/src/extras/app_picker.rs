use egui::{
    pos2, vec2, Align, CornerRadius, CursorIcon, Id, Layout, Margin, Pos2, Rect, Sense, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    font_id, interaction_factors, paint_state_overlay, paint_touch_ripple, recoil_rect,
    theme_from_ui, tokens::dimens, TwoUiFontWeight,
};

use crate::{
    card::{paint_divider, CardSection, DividerInset},
    controls::{paint_badge, TwoUiCheckBox, TwoUiSwitch},
    input::SearchHighlighter,
};

/// Desktop-ergonomic multi-selection controller supporting plain click, `Ctrl/Cmd+Click` toggle,
/// and `Shift+Click` contiguous range selection.
#[derive(Debug, Clone, Default)]
pub struct MultiSelector {
    anchor: Option<usize>,
    selection_mode: bool,
}

impl MultiSelector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn anchor(&self) -> Option<usize> {
        self.anchor
    }

    pub fn is_selection_mode(&self) -> bool {
        self.selection_mode
    }

    pub fn set_selection_mode(&mut self, active: bool) {
        self.selection_mode = active;
    }

    /// Selects every slot in `selected`.
    pub fn select_all(selected: &mut [bool]) {
        selected.fill(true);
    }

    /// Clears every slot in `selected`.
    pub fn clear(selected: &mut [bool]) {
        selected.fill(false);
    }

    /// Returns how many entries are currently selected.
    pub fn selected_count(selected: &[bool]) -> usize {
        selected.iter().filter(|&&v| v).count()
    }

    /// Returns `true` when `selected` is non-empty and all entries are selected.
    pub fn all_selected(selected: &[bool]) -> bool {
        !selected.is_empty() && selected.iter().all(|&v| v)
    }

    /// Applies a desktop click at `index` with modifier keys `(ctrl_or_cmd, shift)` to
    /// `selected`. Returns `true` if any entry in `selected` changed.
    pub fn apply_desktop_click(
        &mut self,
        selected: &mut [bool],
        index: usize,
        ctrl_or_cmd: bool,
        shift: bool,
    ) -> bool {
        if index >= selected.len() {
            return false;
        }
        let prev = selected.to_vec();

        if shift {
            if let Some(anc) = self.anchor.filter(|&a| a < selected.len()) {
                let lo = anc.min(index);
                let hi = anc.max(index);
                if !ctrl_or_cmd {
                    selected.fill(false);
                }
                for slot in &mut selected[lo..=hi] {
                    *slot = true;
                }
            } else {
                selected[index] = true;
                self.anchor = Some(index);
            }
        } else if ctrl_or_cmd {
            selected[index] = !selected[index];
            self.anchor = Some(index);
        } else if self.selection_mode {
            selected[index] = !selected[index];
            self.anchor = Some(index);
        } else {
            selected.fill(false);
            selected[index] = true;
            self.anchor = Some(index);
        }

        self.selection_mode = selected.iter().any(|&v| v);
        selected != prev.as_slice()
    }
}

/// Presentation layout mode for [`TwoUiAppPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppPickerMode {
    /// Clean rows that reveal checkboxes smoothly on hover or active selection.
    #[default]
    List,
    /// Persistent trailing checkbox per row.
    CheckBox,
    /// Persistent trailing toggle switch per row.
    Switch,
    /// Multi-column icon tile grid with selection badge & hover checkboxes.
    Grid,
}

/// Entry displayed inside a [`TwoUiAppPicker`].
#[derive(Clone, Copy)]
pub struct AppPickerEntry<'a> {
    pub name: &'a str,
    pub subtitle: &'a str,
    pub icon: TwoUiIcon,
    pub badge: Option<&'a str>,
}

impl<'a> AppPickerEntry<'a> {
    pub fn new(name: &'a str, subtitle: &'a str, icon: TwoUiIcon) -> Self {
        Self {
            name,
            subtitle,
            icon,
            badge: None,
        }
    }

    pub fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }
}

/// Outcome returned from [`TwoUiAppPicker::show`].
#[derive(Debug, Clone, Default)]
pub struct AppPickerResponse {
    /// `true` if any item's selection state changed this frame.
    pub changed: bool,
    /// Index of the row or tile clicked (primary button) this frame.
    pub clicked_index: Option<usize>,
    /// `(index, pointer_pos)` when an entry received a secondary (right) click this frame.
    pub secondary_clicked: Option<(usize, Pos2)>,
}

/// Interactive selectable app/item list or grid with `Ctrl+Click`, `Shift+Click` range selection,
/// hover checkboxes, right-click hooks, and search highlighting.
pub struct TwoUiAppPicker<'a> {
    id_salt: &'a str,
    entries: &'a [AppPickerEntry<'a>],
    selected: &'a mut [bool],
    mode: AppPickerMode,
    selector: Option<&'a mut MultiSelector>,
    search_query: Option<&'a str>,
    grid_tile_size: Vec2,
}

impl<'a> TwoUiAppPicker<'a> {
    pub fn new(
        id_salt: &'a str,
        entries: &'a [AppPickerEntry<'a>],
        selected: &'a mut [bool],
    ) -> Self {
        Self {
            id_salt,
            entries,
            selected,
            mode: AppPickerMode::List,
            selector: None,
            search_query: None,
            grid_tile_size: vec2(104.0, 106.0),
        }
    }

    pub fn mode(mut self, mode: AppPickerMode) -> Self {
        self.mode = mode;
        self
    }

    /// Attaches an external [`MultiSelector`] state machine (for external Select All / ActionMode).
    pub fn selector(mut self, selector: &'a mut MultiSelector) -> Self {
        self.selector = Some(selector);
        self
    }

    /// Highlights matching substrings in entry names using `SearchHighlighter`.
    pub fn search_query(mut self, query: &'a str) -> Self {
        self.search_query = Some(query);
        self
    }

    pub fn grid_tile_size(mut self, size: Vec2) -> Self {
        self.grid_tile_size = vec2(size.x.max(76.0), size.y.max(82.0));
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> AppPickerResponse {
        let count = self.entries.len().min(self.selected.len());
        if count == 0 {
            CardSection::new()
                .inner_margin(Margin::symmetric(16, 20))
                .show(ui, |ui| {
                    let p = theme_from_ui(ui).palette;
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("No items found")
                                .font(font_id(ui, 14.0, TwoUiFontWeight::Medium))
                                .color(p.text_muted),
                        );
                    });
                });
            return AppPickerResponse::default();
        }

        let (ctrl, shift) = ui.input(|i| (i.modifiers.command || i.modifiers.ctrl, i.modifiers.shift));
        let sel_mem_id = Id::unique((self.id_salt, "ap_multi_sel"));
        let mut fallback_sel = ui
            .ctx()
            .data(|d| d.get_temp::<MultiSelector>(sel_mem_id))
            .unwrap_or_default();
        let selector = self.selector.as_deref_mut().unwrap_or(&mut fallback_sel);
        selector.set_selection_mode(self.selected[..count].iter().any(|&v| v));

        let mut outcome = AppPickerResponse::default();
        let query = self.search_query.unwrap_or("");
        let highlighter = SearchHighlighter::new();
        let any_selected = selector.is_selection_mode();

        match self.mode {
            AppPickerMode::Grid => {
                let tile_sz = self.grid_tile_size;
                let now = ui.input(|i| i.time);
                CardSection::new()
                    .inner_margin(Margin::symmetric(16, 16))
                    .show(ui, |ui| {
                        let p = theme_from_ui(ui).palette;
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                            for (idx, entry) in self.entries.iter().take(count).enumerate() {
                                let is_sel = self.selected[idx];
                                let (cell_r, resp) =
                                    ui.allocate_exact_size(tile_sz, Sense::click());
                                let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

                                if resp.clicked() {
                                    outcome.clicked_index = Some(idx);
                                    if selector.apply_desktop_click(
                                        &mut self.selected[..count],
                                        idx,
                                        ctrl,
                                        shift,
                                    ) {
                                        outcome.changed = true;
                                    }
                                }
                                if resp.secondary_clicked() {
                                    let pos = resp
                                        .interact_pointer_pos()
                                        .unwrap_or_else(|| cell_r.center());
                                    outcome.secondary_clicked = Some((idx, pos));
                                }

                                if ui.is_rect_visible(cell_r) {
                                    let (pt, ht) = interaction_factors(ui, &resp);
                                    let paint_r = recoil_rect(cell_r, pt, 1.1);
                                    let rr = CornerRadius::same(18);
                                    let bg = if self.selected[idx] {
                                        p.primary.gamma_multiply(0.18)
                                    } else {
                                        p.surface_container
                                    };
                                    ui.painter().rect_filled(paint_r, rr, bg);
                                    paint_state_overlay(ui, paint_r, rr, &p, ht, 0.0);
                                    paint_touch_ripple(ui, paint_r, rr, &p, &resp);

                                    if self.selected[idx] || resp.hovered() || any_selected {
                                        let badge_c =
                                            pos2(paint_r.right() - 14.0, paint_r.top() + 14.0);
                                        if self.selected[idx] {
                                            ui.painter().circle_filled(badge_c, 8.0, p.primary);
                                            TwoUiIcon::Check.paint(
                                                ui,
                                                Rect::from_center_size(badge_c, Vec2::splat(10.0)),
                                                p.on_primary,
                                            );
                                        } else {
                                            ui.painter().circle_stroke(
                                                badge_c,
                                                7.5,
                                                egui::Stroke::new(
                                                    1.4,
                                                    p.text_muted.gamma_multiply(0.75),
                                                ),
                                            );
                                        }
                                    }

                                    let active = is_sel
                                        || resp.hovered()
                                        || resp.is_pointer_button_down_on();
                                    entry.icon.paint_for_state(
                                        ui,
                                        resp.id,
                                        Rect::from_center_size(
                                            paint_r.center() - vec2(0.0, 11.0),
                                            Vec2::splat(32.0),
                                        ),
                                        p.primary_high,
                                        active,
                                    );

                                    let base_clip = Rect::from_min_max(
                                        pos2(cell_r.left() + 8.0, paint_r.bottom() - 28.0),
                                        pos2(cell_r.right() - 8.0, paint_r.bottom() - 7.0),
                                    );
                                    let job = highlighter.layout_job(
                                        ui,
                                        entry.name,
                                        query,
                                        11.5,
                                        p.text_primary,
                                    );
                                    let galley = ui.painter().layout_job(job);
                                    let tw = galley.size().x;
                                    let th = galley.size().y;
                                    let aw = base_clip.width().max(1.0);
                                    let text_x = if tw <= aw {
                                        base_clip.center().x - tw * 0.5
                                    } else {
                                        ui.ctx().request_repaint();
                                        let overflow = tw - aw;
                                        let travel_t = (f64::from(overflow) / 26.0).max(0.1);
                                        let pause_t = 1.0_f64;
                                        let half = pause_t + travel_t + pause_t;
                                        let phase = now % (half * 2.0);
                                        let u = if phase < half {
                                            ((phase - pause_t) / travel_t).clamp(0.0, 1.0)
                                        } else {
                                            (1.0 - (phase - half - pause_t) / travel_t)
                                                .clamp(0.0, 1.0)
                                        };
                                        base_clip.left() - overflow * (u as f32)
                                    };
                                    let clip_r =
                                        base_clip.intersect(paint_r.shrink2(vec2(6.0, 4.0)));
                                    ui.painter().with_clip_rect(clip_r).galley(
                                        pos2(text_x, base_clip.center().y - th * 0.5),
                                        galley,
                                        p.text_primary,
                                    );
                                }
                            }
                        });
                    });
            }
            AppPickerMode::List | AppPickerMode::CheckBox | AppPickerMode::Switch => {
                CardSection::new().show(ui, |ui| {
                    let p = theme_from_ui(ui).palette;
                    let row_w = ui.available_width().max(160.0);
                    let row_h = 62.0;

                    for (idx, entry) in self.entries.iter().take(count).enumerate() {
                        if idx > 0 {
                            paint_divider(ui, DividerInset::WithLeading);
                        }
                        let (row_r, mut resp) =
                            ui.allocate_exact_size(vec2(row_w, row_h), Sense::click());
                        resp = resp.on_hover_cursor(CursorIcon::PointingHand);

                        let trail_w = match self.mode {
                            AppPickerMode::Switch => 62.0,
                            AppPickerMode::CheckBox | AppPickerMode::List => 44.0,
                            AppPickerMode::Grid => 0.0,
                        };
                        let trail_rect = Rect::from_min_max(
                            pos2((row_r.right() - trail_w - 8.0).max(row_r.left()), row_r.top()),
                            row_r.max,
                        );

                        if ui.is_rect_visible(row_r) {
                            let (pt, ht) = interaction_factors(ui, &resp);
                            let paint_r = recoil_rect(row_r, pt, 0.9);
                            let ov_r = CornerRadius::same(20);
                            if self.selected[idx] {
                                ui.painter().rect_filled(
                                    paint_r.shrink2(vec2(6.0, 2.0)),
                                    ov_r,
                                    p.primary.gamma_multiply(0.08),
                                );
                            }
                            paint_state_overlay(
                                ui,
                                paint_r.shrink2(vec2(6.0, 2.0)),
                                ov_r,
                                &p,
                                ht,
                                0.0,
                            );
                            paint_touch_ripple(
                                ui,
                                paint_r.shrink2(vec2(6.0, 2.0)),
                                ov_r,
                                &p,
                                &resp,
                            );

                            let mut cx = paint_r.left() + dimens::LIST_HORIZONTAL_PADDING;
                            let active = self.selected[idx]
                                || resp.hovered()
                                || resp.is_pointer_button_down_on();
                            entry.icon.paint_for_state(
                                ui,
                                resp.id,
                                Rect::from_center_size(
                                    pos2(cx + 14.0, paint_r.center().y),
                                    Vec2::splat(26.0),
                                ),
                                p.primary_high,
                                active,
                            );
                            cx += 42.0;

                            let text_max_w = (trail_rect.left() - cx - 8.0).max(60.0);
                            let title_job = highlighter.layout_job(
                                ui,
                                entry.name,
                                query,
                                15.0,
                                p.text_primary,
                            );
                            let name_g = ui.painter().layout_job(title_job);
                            let sub_g = ui.painter().layout_no_wrap(
                                entry.subtitle.to_owned(),
                                font_id(ui, 12.5, TwoUiFontWeight::Regular),
                                p.text_muted,
                            );
                            let bh = name_g.size().y + 2.0 + sub_g.size().y;
                            let ty = paint_r.center().y - bh * 0.5;
                            let nh = name_g.size().y;
                            let nw = name_g.size().x;
                            let text_clip = Rect::from_min_max(
                                pos2(cx, row_r.top()),
                                pos2(cx + text_max_w, row_r.bottom()),
                            );
                            ui.painter().with_clip_rect(text_clip).galley(
                                pos2(cx, ty),
                                name_g,
                                p.text_primary,
                            );
                            if let Some(badge) = entry.badge {
                                let bx = (cx + nw + 12.0).min(trail_rect.left() - 12.0);
                                paint_badge(ui, pos2(bx, ty + nh * 0.45), badge);
                            }
                            ui.painter().with_clip_rect(text_clip).galley(
                                pos2(cx, ty + nh + 2.0),
                                sub_g,
                                p.text_muted,
                            );
                        }

                        // Trailing selection widget
                        let mut toggled_by_ctrl_widget = false;
                        let show_chk = matches!(self.mode, AppPickerMode::CheckBox)
                            || (matches!(self.mode, AppPickerMode::List)
                                && (self.selected[idx] || resp.hovered() || any_selected));

                        let mut ctrl_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(trail_rect)
                                .layout(Layout::right_to_left(Align::Center)),
                        );
                        ctrl_ui.add_space(12.0);
                        match self.mode {
                            AppPickerMode::Switch => {
                                if ctrl_ui
                                    .add(TwoUiSwitch::new(&mut self.selected[idx]))
                                    .changed()
                                {
                                    toggled_by_ctrl_widget = true;
                                }
                            }
                            AppPickerMode::CheckBox | AppPickerMode::List if show_chk => {
                                if ctrl_ui
                                    .add(TwoUiCheckBox::new(&mut self.selected[idx]))
                                    .changed()
                                {
                                    toggled_by_ctrl_widget = true;
                                }
                            }
                            _ => {}
                        }

                        if toggled_by_ctrl_widget {
                            outcome.changed = true;
                            outcome.clicked_index = Some(idx);
                            selector.set_selection_mode(self.selected[..count].iter().any(|&v| v));
                        } else if resp.clicked() {
                            let in_trail = resp
                                .interact_pointer_pos()
                                .is_some_and(|pt| trail_rect.contains(pt));
                            if !in_trail {
                                outcome.clicked_index = Some(idx);
                                if selector.apply_desktop_click(
                                    &mut self.selected[..count],
                                    idx,
                                    ctrl,
                                    shift,
                                ) {
                                    outcome.changed = true;
                                }
                            }
                        }

                        if resp.secondary_clicked() {
                            let pos = resp
                                .interact_pointer_pos()
                                .unwrap_or_else(|| row_r.center());
                            outcome.secondary_clicked = Some((idx, pos));
                        }
                    }
                });
            }
        }

        if self.selector.is_none() {
            ui.ctx().data_mut(|d| d.insert_temp(sel_mem_id, fallback_sel));
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::MultiSelector;

    #[test]
    fn desktop_click_supports_plain_ctrl_and_shift_range() {
        let mut sel = MultiSelector::new();
        let mut items = vec![false; 6];

        // Plain click selects item 1
        assert!(sel.apply_desktop_click(&mut items, 1, false, false));
        assert_eq!(items, vec![false, true, false, false, false, false]);

        // Shift+Click selects range 1..=4
        assert!(sel.apply_desktop_click(&mut items, 4, false, true));
        assert_eq!(items, vec![false, true, true, true, true, false]);

        // Ctrl+Click toggles item 2 off
        assert!(sel.apply_desktop_click(&mut items, 2, true, false));
        assert_eq!(items, vec![false, true, false, true, true, false]);
        assert_eq!(MultiSelector::selected_count(&items), 3);

        MultiSelector::select_all(&mut items);
        assert!(MultiSelector::all_selected(&items));
        MultiSelector::clear(&mut items);
        assert_eq!(MultiSelector::selected_count(&items), 0);
    }
}
