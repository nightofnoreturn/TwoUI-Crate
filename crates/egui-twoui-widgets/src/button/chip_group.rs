use egui::{
    vec2, Align, Color32, CornerRadius, Frame, Key, Layout, Margin, Popup, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    font_id, show_frosted_frame, theme_from_ui, ElevationTier, TwoUiFontWeight,
};

use super::{show_action_menu_item, TwoUiButton, TwoUiButtonStyle, TwoUiChip, TwoUiIconButton};

/// Item definition for [`TwoUiChipGroup`].
#[derive(Clone, Copy)]
pub struct ChipGroupItem<'a> {
    pub label: &'a str,
    pub icon: Option<TwoUiIcon>,
}

impl<'a> ChipGroupItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label, icon: None }
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Response returned by [`TwoUiChipGroup::show`].
pub struct ChipGroupResponse {
    /// `true` if the chip selection state changed this frame.
    pub changed: bool,
    /// Index of the clicked chip this frame, if any.
    pub clicked_index: Option<usize>,
}

enum ChipGroupMode<'a> {
    Single(&'a mut Option<usize>),
    Multi(&'a mut [bool]),
}

/// Wrapping chip group supporting single-selection and multi-selection modes.
pub struct TwoUiChipGroup<'a> {
    items: &'a [ChipGroupItem<'a>],
    mode: ChipGroupMode<'a>,
    selection_required: bool,
    spacing: Vec2,
    enabled: bool,
}

impl<'a> TwoUiChipGroup<'a> {
    pub fn single(items: &'a [ChipGroupItem<'a>], selected: &'a mut Option<usize>) -> Self {
        Self {
            items,
            mode: ChipGroupMode::Single(selected),
            selection_required: false,
            spacing: vec2(8.0, 8.0),
            enabled: true,
        }
    }

    pub fn multi(items: &'a [ChipGroupItem<'a>], selected: &'a mut [bool]) -> Self {
        Self {
            items,
            mode: ChipGroupMode::Multi(selected),
            selection_required: false,
            spacing: vec2(8.0, 8.0),
            enabled: true,
        }
    }

    pub fn selection_required(mut self, required: bool) -> Self {
        self.selection_required = required;
        self
    }

    pub fn spacing(mut self, spacing: Vec2) -> Self {
        self.spacing = spacing;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> ChipGroupResponse {
        let is_enabled = self.enabled && ui.is_enabled();
        let mut changed = false;
        let mut clicked_index = None;
        let mut mode = self.mode;
        let selection_required = self.selection_required;

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = self.spacing;
            for (idx, item) in self.items.iter().enumerate() {
                let selected = match &mode {
                    ChipGroupMode::Single(sel) => **sel == Some(idx),
                    ChipGroupMode::Multi(flags) => flags.get(idx).copied().unwrap_or(false),
                };
                let mut chip = TwoUiChip::new(item.label)
                    .selected(selected)
                    .enabled(is_enabled);
                if let Some(icon) = item.icon {
                    chip = chip.icon(icon);
                }
                if ui.add(chip).clicked() && is_enabled {
                    clicked_index = Some(idx);
                    match &mut mode {
                        ChipGroupMode::Single(sel) => {
                            if **sel == Some(idx) {
                                if !selection_required {
                                    **sel = None;
                                    changed = true;
                                }
                            } else {
                                **sel = Some(idx);
                                changed = true;
                            }
                        }
                        ChipGroupMode::Multi(flags) => {
                            if let Some(slot) = flags.get_mut(idx) {
                                let active_count = flags.iter().filter(|&&v| v).count();
                                if !(*slot && selection_required && active_count <= 1) {
                                    *slot = !*slot;
                                    changed = true;
                                }
                            }
                        }
                    }
                }
            }
        });

        ChipGroupResponse {
            changed,
            clicked_index,
        }
    }
}

/// Action definition for [`TwoUiOverflowRow`].
#[derive(Clone, Copy)]
pub struct OverflowActionItem<'a> {
    pub label: &'a str,
    pub icon: Option<TwoUiIcon>,
    pub enabled: bool,
}

impl<'a> OverflowActionItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            enabled: true,
        }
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

/// Computes how many prefix items fit within `available_width`; when not all items fit, reserves
/// `overflow_btn_width + spacing` for the trailing overflow menu trigger.
pub fn compute_visible_count(
    item_widths: &[f32],
    available_width: f32,
    spacing: f32,
    overflow_btn_width: f32,
) -> usize {
    if item_widths.is_empty() {
        return 0;
    }
    let total: f32 = item_widths.iter().sum::<f32>()
        + spacing * (item_widths.len().saturating_sub(1)) as f32;
    if total <= available_width + 0.5 {
        return item_widths.len();
    }

    let budget = (available_width - overflow_btn_width - spacing).max(0.0);
    let mut used = 0.0_f32;
    let mut count = 0usize;
    for (idx, &w) in item_widths.iter().enumerate() {
        let step = if idx == 0 { w } else { spacing + w };
        if used + step <= budget + 0.5 {
            used += step;
            count += 1;
        } else {
            break;
        }
    }
    count
}

/// Single-line action row that automatically moves overflowing items into a trailing frosted
/// `MoreVert` popup menu.
pub struct TwoUiOverflowRow<'a> {
    id_salt: &'a str,
    items: &'a [OverflowActionItem<'a>],
    spacing: f32,
    style: TwoUiButtonStyle,
}

impl<'a> TwoUiOverflowRow<'a> {
    pub fn new(id_salt: &'a str, items: &'a [OverflowActionItem<'a>]) -> Self {
        Self {
            id_salt,
            items,
            spacing: 6.0,
            style: TwoUiButtonStyle::Default,
        }
    }

    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(2.0);
        self
    }

    pub fn style(mut self, style: TwoUiButtonStyle) -> Self {
        self.style = style;
        self
    }

    /// Shows the action strip and returns the clicked item index, if any.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        ui.push_id(self.id_salt, |ui| {
            if self.items.is_empty() {
                return None;
            }
            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let dark = theme.mode.is_dark();

            let font = font_id(ui, 14.0, TwoUiFontWeight::Medium);
            let widths: Vec<f32> = self
                .items
                .iter()
                .map(|it| {
                    let lg = ui
                        .painter()
                        .layout_no_wrap(it.label.to_owned(), font.clone(), Color32::WHITE);
                    let icon_w = if it.icon.is_some() { 18.0 } else { 0.0 };
                    let icon_gap = if it.icon.is_some() && !it.label.is_empty() {
                        8.0
                    } else {
                        0.0
                    };
                    (lg.size().x + icon_w + icon_gap + 36.0).max(72.0)
                })
                .collect();

            let avail = ui.available_width();
            let visible = compute_visible_count(&widths, avail, self.spacing, 38.0);
            let mut clicked: Option<usize> = None;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = self.spacing;
                for (idx, item) in self.items.iter().take(visible).enumerate() {
                    let mut btn = TwoUiButton::new(item.label)
                        .style(self.style)
                        .enabled(item.enabled);
                    if let Some(icon) = item.icon {
                        btn = btn.icon(icon);
                    }
                    if ui.add(btn).clicked() {
                        clicked = Some(idx);
                    }
                }

                if visible < self.items.len() {
                    let more_resp = ui.add(
                        TwoUiIconButton::new(TwoUiIcon::MoreVert)
                            .size(38.0)
                            .icon_size(20.0)
                            .fill(p.surface_container)
                            .tooltip("More actions"),
                    );
                    Popup::menu(&more_resp)
                        .frame(Frame::NONE)
                        .width(196.0)
                        .show(|ui| {
                            show_frosted_frame(
                                ui,
                                CornerRadius::same(22),
                                p.floating_surface,
                                Margin::symmetric(6, 6),
                                ElevationTier::Md,
                                dark,
                                |ui| {
                                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                                        ui.close();
                                    }
                                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        for (offset, item) in
                                            self.items[visible..].iter().enumerate()
                                        {
                                            let real_idx = visible + offset;
                                            let row_resp = show_action_menu_item(
                                                ui,
                                                item.label,
                                                item.icon,
                                                item.enabled,
                                                p,
                                            );
                                            if item.enabled && row_resp.clicked() {
                                                clicked = Some(real_idx);
                                                ui.close();
                                            }
                                        }
                                    });
                                },
                            );
                        });
                }
            });

            clicked
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::compute_visible_count;

    #[test]
    fn overflow_count_fits_or_reserves_trigger() {
        let widths = [80.0, 90.0, 85.0, 75.0];
        assert_eq!(compute_visible_count(&widths, 400.0, 6.0, 38.0), 4);
        // 80 + 6 + 90 = 176 fits inside 260 - 38 - 6 = 216; adding 85 exceeds 216
        assert_eq!(compute_visible_count(&widths, 260.0, 6.0, 38.0), 2);
        assert_eq!(compute_visible_count(&widths, 30.0, 6.0, 38.0), 0);
    }
}
