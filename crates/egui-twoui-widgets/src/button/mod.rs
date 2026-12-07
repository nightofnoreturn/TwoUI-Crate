//! Pill buttons, chips, icon buttons, toggle groups, split buttons, overflow rows,
//! split divider bars, and switch bar.

mod chip;
mod chip_group;
mod divider_button;
mod groups;
mod icon_button;
mod pill_button;
mod switch_bar;

pub use chip::TwoUiChip;
pub use chip_group::{
    compute_visible_count, ChipGroupItem, ChipGroupResponse, OverflowActionItem, TwoUiChipGroup,
    TwoUiOverflowRow,
};
pub use divider_button::{DividerButtonItem, TwoUiDividerButtonLayout};
pub use groups::{
    SplitMenuItem, ToggleGroupItem, TwoUiButtonToggleGroup, TwoUiSplitButton,
    TwoUiSplitButtonResponse,
};
pub use icon_button::TwoUiIconButton;
pub use pill_button::{TwoUiButton, TwoUiButtonStyle};
pub use switch_bar::TwoUiSwitchBar;

use egui::{pos2, vec2, CornerRadius, CursorIcon, Rect, Response, Sense, Ui, Vec2};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    font_id, interaction_factors, paint_touch_ripple, recoil_rect, TwoUiFontWeight, TwoUiPalette,
};

pub(crate) fn show_action_menu_item(
    ui: &mut Ui,
    label: &str,
    icon: Option<TwoUiIcon>,
    enabled: bool,
    p: &TwoUiPalette,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let row_w = ui.available_width().max(180.0);
    let (row_r, mut row_resp) = ui.allocate_exact_size(vec2(row_w, 40.0), sense);
    if enabled {
        row_resp = row_resp.on_hover_cursor(CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(row_r) {
        let (pt, ht) = if enabled {
            interaction_factors(ui, &row_resp)
        } else {
            (0.0, 0.0)
        };
        let rr = CornerRadius::same(16);
        let draw_r = recoil_rect(row_r, pt, 0.7);
        if ht > 0.001 || pt > 0.001 {
            let overlay = p
                .hover_overlay
                .gamma_multiply(ht)
                .blend(p.press_overlay.gamma_multiply(pt));
            ui.painter().rect_filled(draw_r, rr, overlay);
        }
        if enabled {
            paint_touch_ripple(ui, draw_r, rr, p, &row_resp);
        }
        let fg = if enabled {
            p.text_primary
        } else {
            p.text_disabled
        };
        let mut x = draw_r.left() + 12.0;
        if let Some(ic) = icon {
            let active =
                enabled && (row_resp.hovered() || row_resp.is_pointer_button_down_on());
            ic.paint_for_state(
                ui,
                row_resp.id,
                Rect::from_center_size(pos2(x + 9.0, draw_r.center().y), Vec2::splat(18.0)),
                fg,
                active,
            );
            x += 28.0;
        }
        let og = ui.painter().layout_no_wrap(
            label.to_owned(),
            font_id(ui, 15.0, TwoUiFontWeight::Regular),
            fg,
        );
        ui.painter()
            .galley(pos2(x, draw_r.center().y - og.size().y * 0.5), og, fg);
    }
    row_resp
}
