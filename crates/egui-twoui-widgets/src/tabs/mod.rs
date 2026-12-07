//! Navigation and tab components (`SubTabBar`, `MainTabBar`, `BottomNavBar`).

mod bottom_nav;
mod main_tab;
mod sub_tab;

pub use bottom_nav::{BottomNavBar, BottomNavItem, BottomNavOverflowItem};
pub use main_tab::MainTabBar;
pub use sub_tab::{SubTabBar, SubTabStyle};

use egui::{pos2, Color32, CornerRadius, Id, Rect, Ui, Vec2};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_spring, font_id, SpringConfig, TwoUiFontWeight, TwoUiPalette,
};

use crate::controls::paint_badge;

#[derive(Clone, Copy)]
struct SlideDirMem {
    prev_left: f32,
    moving_right: bool,
}

/// Paints an elastically gliding selection indicator whose leading edge outpaces the trailing edge.
pub(crate) fn paint_sliding_indicator(
    ui: &Ui,
    id_salt: &str,
    target: Rect,
    corner_radius: CornerRadius,
    fill: Color32,
) {
    if target.width() <= 1.0 || target.height() <= 1.0 || fill.a() == 0 {
        return;
    }
    let dir_id = Id::unique((id_salt, "twoui_slide_dir"));
    let moving_right = ui.ctx().data_mut(|d| {
        let mem = d.get_temp_mut_or_insert_with(dir_id, || SlideDirMem {
            prev_left: target.left(),
            moving_right: true,
        });
        if target.left() - mem.prev_left > 0.5 {
            mem.moving_right = true;
            mem.prev_left = target.left();
        } else if target.left() - mem.prev_left < -0.5 {
            mem.moving_right = false;
            mem.prev_left = target.left();
        }
        mem.moving_right
    });

    let expressive = egui_twoui_tokens::theme_from_ui(ui)
        .effects
        .expressive_motion;
    let (left_cfg, right_cfg) = if expressive {
        let lead_cfg = SpringConfig {
            stiffness: 1450.0,
            damping_ratio: 0.92,
        };
        let trail_cfg = SpringConfig {
            stiffness: 700.0,
            damping_ratio: 0.88,
        };
        if moving_right {
            (trail_cfg, lead_cfg)
        } else {
            (lead_cfg, trail_cfg)
        }
    } else {
        (SpringConfig::SNAPPY, SpringConfig::SNAPPY)
    };

    let cur_l = animate_spring(ui, Id::unique((id_salt, "twoui_slide_l")), target.left(), left_cfg);
    let cur_r = animate_spring(
        ui,
        Id::unique((id_salt, "twoui_slide_r")),
        target.right(),
        right_cfg,
    );
    let draw_l = cur_l.min(cur_r - 6.0);
    let draw_r = cur_r.max(cur_l + 6.0);
    ui.painter().rect_filled(
        Rect::from_min_max(pos2(draw_l, target.top()), pos2(draw_r, target.bottom())),
        corner_radius,
        fill,
    );
}

pub(crate) fn floating_capsule_colors(p: &TwoUiPalette, dark: bool) -> (Color32, Color32, Color32) {
    let sel_pill_fill = if dark {
        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x1F)
    } else {
        Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x10)
    };
    let active_fg = if dark {
        p.primary_high.lerp_to_gamma(Color32::WHITE, 0.36)
    } else {
        p.primary_high
    };
    (sel_pill_fill, active_fg, p.text_secondary)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_nav_slot_contents(
    ui: &Ui,
    slot_id: Id,
    paint_r: Rect,
    icon: Option<TwoUiIcon>,
    label: Option<&str>,
    badge: Option<&str>,
    fg: Color32,
    selected: bool,
    icon_active: bool,
) {
    let weight = if selected {
        TwoUiFontWeight::SemiBold
    } else {
        TwoUiFontWeight::Medium
    };
    match (icon, label) {
        (Some(ic), Some(lbl)) => {
            let icon_center = pos2(paint_r.center().x, paint_r.center().y - 9.0);
            ic.paint_for_state(
                ui,
                slot_id,
                Rect::from_center_size(icon_center, Vec2::splat(22.0)),
                fg,
                icon_active,
            );
            let g = ui
                .painter()
                .layout_no_wrap(lbl.to_owned(), font_id(ui, 12.0, weight), fg);
            ui.painter().galley(
                pos2(
                    paint_r.center().x - g.size().x * 0.5,
                    paint_r.center().y + 12.0 - g.size().y * 0.5,
                ),
                g,
                fg,
            );
            if let Some(b) = badge {
                paint_badge(ui, pos2(icon_center.x + 13.0, icon_center.y - 8.0), b);
            }
        }
        (Some(ic), None) => {
            ic.paint_for_state(
                ui,
                slot_id,
                Rect::from_center_size(paint_r.center(), Vec2::splat(21.0)),
                fg,
                icon_active,
            );
            if let Some(b) = badge {
                paint_badge(
                    ui,
                    pos2(paint_r.center().x + 12.0, paint_r.center().y - 8.0),
                    b,
                );
            }
        }
        (None, Some(lbl)) => {
            let g = ui
                .painter()
                .layout_no_wrap(lbl.to_owned(), font_id(ui, 14.5, weight), fg);
            ui.painter().galley(
                pos2(
                    paint_r.center().x - g.size().x * 0.5,
                    paint_r.center().y - g.size().y * 0.5,
                ),
                g,
                fg,
            );
            if let Some(b) = badge {
                paint_badge(ui, pos2(paint_r.right() - 12.0, paint_r.top() + 10.0), b);
            }
        }
        (None, None) => {}
    }
}
