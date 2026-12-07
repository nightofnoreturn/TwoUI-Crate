use egui::{
    pos2, vec2, Align, Area, Context, CornerRadius, CursorIcon, Frame, Id, Key, Layout, Margin,
    Order, Rect, Response, Role, ScrollArea, Sense, Ui, Vec2, WidgetInfo,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_presence_ctx, animate_spring, animate_toggle, ease_release, font_id, font_id_for,
    interaction_factors, paint_state_overlay, paint_touch_ripple, recoil_rect, show_frosted_frame,
    show_optional_frosted_frame, theme_from_ctx, theme_from_ui, ElevationTier, SpringConfig,
    TwoUiFontWeight,
};
use egui_twoui_widgets::{
    button::TwoUiIconButton,
    card::{paint_divider, DividerInset},
    controls::paint_badge,
};

use crate::overlays::TwoUiTooltip;

/// Navigation destination entry for [`TwoUiNavigationRail`].
#[derive(Clone, Copy)]
pub struct NavRailItem<'a> {
    pub label: &'a str,
    pub icon: TwoUiIcon,
    pub badge: Option<&'a str>,
}

impl<'a> NavRailItem<'a> {
    pub fn new(label: &'a str, icon: TwoUiIcon) -> Self {
        Self {
            label,
            icon,
            badge: None,
        }
    }

    pub fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }
}

/// Vertical desktop navigation rail with animated sliding accent indicator, outline-to-filled icon
/// switching, optional header slot, and compact/expanded modes.
pub struct TwoUiNavigationRail<'a> {
    id_salt: &'a str,
    items: &'a [NavRailItem<'a>],
    selected: &'a mut usize,
    expanded: bool,
}

impl<'a> TwoUiNavigationRail<'a> {
    pub fn new(id_salt: &'a str, items: &'a [NavRailItem<'a>], selected: &'a mut usize) -> Self {
        Self {
            id_salt,
            items,
            selected,
            expanded: false,
        }
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        self.show_with_header(ui, |_| {})
    }

    pub fn show_with_header(self, ui: &mut Ui, header: impl FnOnce(&mut Ui)) -> Response {
        ui.push_id(self.id_salt, |ui| {
            let count = self.items.len();
            if count == 0 {
                let (_, r) = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
                return r;
            }
            *self.selected = (*self.selected).min(count - 1);

            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let rail_w = if self.expanded { 196.0 } else { 80.0 };
            let mut changed = false;
            let mut combined: Option<Response> = None;

            Frame::NONE
                .fill(p.surface)
                .corner_radius(CornerRadius::same(24))
                .inner_margin(Margin::symmetric(8, 12))
                .show(ui, |ui| {
                    ui.set_width(rail_w - 16.0);
                    ui.spacing_mut().item_spacing.y = 6.0;

                    header(ui);

                    let item_w = (rail_w - 16.0).max(56.0);
                    let item_h = if self.expanded { 44.0 } else { 54.0 };
                    let gap = 6.0;

                    let anim_idx = animate_spring(
                        ui,
                        Id::unique((self.id_salt, "rail_slide")),
                        *self.selected as f32,
                        SpringConfig::SNAPPY,
                    );

                    // Paint active sliding pill behind items using previous origin.
                    let list_top_id = Id::unique((self.id_salt, "rail_top_y"));
                    let list_top_y = ui
                        .ctx()
                        .data(|d| d.get_temp::<f32>(list_top_id))
                        .unwrap_or_else(|| ui.cursor().top());
                    let first_top = ui.cursor().top();
                    ui.ctx().data_mut(|d| d.insert_temp(list_top_id, first_top));

                    let pill_y = list_top_y + anim_idx * (item_h + gap);
                    let pill_r = Rect::from_min_size(
                        pos2(ui.min_rect().left(), pill_y),
                        vec2(item_w, item_h),
                    );
                    ui.painter().rect_filled(
                        pill_r,
                        CornerRadius::same(18),
                        p.primary.gamma_multiply(0.14),
                    );

                    for (idx, item) in self.items.iter().enumerate() {
                        let is_sel = *self.selected == idx;
                        let (rect, mut resp) =
                            ui.allocate_exact_size(vec2(item_w, item_h), Sense::click());
                        resp = resp.on_hover_cursor(CursorIcon::PointingHand);

                        if resp.clicked() && *self.selected != idx {
                            *self.selected = idx;
                            changed = true;
                        }

                        if ui.is_rect_visible(rect) {
                            let (pt, ht) = interaction_factors(ui, &resp);
                            let draw_r = recoil_rect(rect, pt, 0.8);
                            let rr = CornerRadius::same(18);
                            if !is_sel {
                                paint_state_overlay(ui, draw_r, rr, p, ht, 0.0);
                            }
                            paint_touch_ripple(ui, draw_r, rr, p, &resp);

                            let sel_t = animate_toggle(
                                ui,
                                resp.id.with("rail_item_sel"),
                                is_sel,
                                0.14,
                                ease_release,
                            );
                            let fg = p.text_secondary.lerp_to_gamma(p.primary_high, sel_t);
                            let ic_active = is_sel
                                || resp.hovered()
                                || resp.is_pointer_button_down_on();

                            if self.expanded {
                                let ic_r = Rect::from_center_size(
                                    pos2(draw_r.left() + 22.0, draw_r.center().y),
                                    Vec2::splat(20.0),
                                );
                                item.icon
                                    .paint_for_state(ui, resp.id, ic_r, fg, ic_active);
                                let lg = ui.painter().layout_no_wrap(
                                    item.label.to_owned(),
                                    font_id(
                                        ui,
                                        14.0,
                                        if is_sel {
                                            TwoUiFontWeight::SemiBold
                                        } else {
                                            TwoUiFontWeight::Medium
                                        },
                                    ),
                                    fg,
                                );
                                ui.painter().galley(
                                    pos2(draw_r.left() + 42.0, draw_r.center().y - lg.size().y * 0.5),
                                    lg,
                                    fg,
                                );
                                if let Some(b) = item.badge {
                                    paint_badge(
                                        ui,
                                        pos2(draw_r.right() - 16.0, draw_r.center().y),
                                        b,
                                    );
                                }
                            } else {
                                let ic_r = Rect::from_center_size(
                                    pos2(draw_r.center().x, draw_r.top() + 19.0),
                                    Vec2::splat(20.0),
                                );
                                item.icon
                                    .paint_for_state(ui, resp.id, ic_r, fg, ic_active);
                                if let Some(b) = item.badge {
                                    paint_badge(
                                        ui,
                                        pos2(ic_r.right() + 4.0, ic_r.top() + 2.0),
                                        b,
                                    );
                                }
                                let lg = ui.painter().layout_no_wrap(
                                    item.label.to_owned(),
                                    font_id(
                                        ui,
                                        11.0,
                                        if is_sel {
                                            TwoUiFontWeight::SemiBold
                                        } else {
                                            TwoUiFontWeight::Medium
                                        },
                                    ),
                                    fg,
                                );
                                ui.painter().galley(
                                    pos2(
                                        draw_r.center().x - lg.size().x * 0.5,
                                        draw_r.bottom() - lg.size().y - 6.0,
                                    ),
                                    lg,
                                    fg,
                                );
                            }
                        }

                        resp.widget_info(|| {
                            WidgetInfo::selected(Role::Tab, true, is_sel, item.label)
                        });
                        combined = Some(match combined.take() {
                            Some(prev) => prev.union(resp),
                            None => resp,
                        });
                    }
                });

            let mut out = combined.expect("non-empty rail");
            if out.hovered() {
                if ui.input(|i| i.key_pressed(Key::ArrowDown)) && *self.selected + 1 < count {
                    *self.selected += 1;
                    changed = true;
                } else if ui.input(|i| i.key_pressed(Key::ArrowUp)) && *self.selected > 0 {
                    *self.selected -= 1;
                    changed = true;
                }
            }
            if changed {
                out.mark_changed();
            }
            out
        })
        .inner
    }
}

/// Edge from which a [`TwoUiSideSheet`] slides in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SideSheetEdge {
    #[default]
    Right,
    Left,
}

/// Sliding desktop side sheet panel with borderless frosted backdrop, optional modal scrim,
/// smooth enter/exit transition, and `Esc`/outside-click dismissal.
pub struct TwoUiSideSheet<'a> {
    id_salt: &'a str,
    title: &'a str,
    edge: SideSheetEdge,
    width: f32,
    modal: bool,
}

impl<'a> TwoUiSideSheet<'a> {
    pub fn new(id_salt: &'a str, title: impl Into<&'a str>) -> Self {
        Self {
            id_salt,
            title: title.into(),
            edge: SideSheetEdge::Right,
            width: 340.0,
            modal: true,
        }
    }

    pub fn edge(mut self, edge: SideSheetEdge) -> Self {
        self.edge = edge;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.clamp(240.0, 520.0);
        self
    }

    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn show(self, ctx: &Context, open: &mut bool, add_contents: impl FnOnce(&mut Ui)) {
        let pres = animate_presence_ctx(
            ctx,
            Id::unique((self.id_salt, "ss_pres")),
            *open,
            0.22,
            0.16,
        );
        if !pres.visible {
            return;
        }

        let is_open = *open;
        let slide_t = pres.slide_t();
        let alpha_t = pres.alpha_t();
        let theme = theme_from_ctx(ctx);
        let p = &theme.palette;
        let dark = theme.mode.is_dark();
        let viewport = ctx.content_rect();
        let sheet_w = self.width.min((viewport.width() - 24.0).max(220.0));
        let margin_v = 14.0;
        let sheet_h = (viewport.height() - margin_v * 2.0).max(200.0);

        if self.modal {
            Area::new(Id::unique((self.id_salt, "ss_scrim")))
                .order(Order::Foreground)
                .fixed_pos(viewport.min)
                .interactable(is_open)
                .show(ctx, |ui| {
                    let (sr, resp) =
                        ui.allocate_exact_size(viewport.size(), Sense::click());
                    ui.painter()
                        .rect_filled(sr, CornerRadius::ZERO, p.backdrop.gamma_multiply(alpha_t));
                    if is_open && resp.clicked() {
                        *open = false;
                    }
                });
        }

        let x = match self.edge {
            SideSheetEdge::Right => {
                let target_x = viewport.right() - sheet_w - 14.0;
                egui::lerp((viewport.right() + 12.0)..=target_x, slide_t)
            }
            SideSheetEdge::Left => {
                let target_x = viewport.left() + 14.0;
                egui::lerp((viewport.left() - sheet_w - 12.0)..=target_x, slide_t)
            }
        };

        Area::new(Id::unique((self.id_salt, "ss_panel")))
            .order(Order::Foreground)
            .fixed_pos(pos2(x, viewport.top() + margin_v))
            .interactable(is_open)
            .show(ctx, |ui| {
                ui.multiply_opacity(alpha_t);
                if !is_open {
                    ui.disable();
                }
                ui.set_min_size(vec2(sheet_w, sheet_h));
                ui.set_max_size(vec2(sheet_w, sheet_h));

                show_optional_frosted_frame(
                    ui,
                    CornerRadius::same(26),
                    p.surface_elevated.gamma_multiply(alpha_t),
                    p.floating_surface.gamma_multiply(alpha_t),
                    Margin::symmetric(20, 18),
                    if alpha_t > 0.3 {
                        ElevationTier::Lg
                    } else {
                        ElevationTier::Zero
                    },
                    dark,
                    |ui| {
                        ui.set_height((sheet_h - 36.0).max(160.0));
                        ui.spacing_mut().item_spacing.y = 10.0;

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(self.title)
                                    .font(font_id_for(ctx, 18.0, TwoUiFontWeight::SemiBold))
                                    .color(p.text_primary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        TwoUiIconButton::new(TwoUiIcon::Close)
                                            .size(32.0)
                                            .icon_size(16.0)
                                            .tooltip("Close"),
                                    )
                                    .clicked()
                                {
                                    *open = false;
                                }
                            });
                        });

                        paint_divider(ui, DividerInset::FullWidth);

                        let body_h = ui.available_height().max(80.0);
                        ScrollArea::vertical()
                            .id_salt((self.id_salt, "ss_scroll"))
                            .max_height(body_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                add_contents(ui);
                            });
                    },
                );
            });

        if is_open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            *open = false;
        }
    }
}

/// Action descriptor for [`TwoUiFloatingToolbar`].
#[derive(Clone, Copy)]
pub struct FloatingToolbarItem<'a> {
    pub icon: TwoUiIcon,
    pub tooltip: &'a str,
    pub active: bool,
    pub enabled: bool,
}

impl<'a> FloatingToolbarItem<'a> {
    pub fn new(icon: TwoUiIcon, tooltip: &'a str) -> Self {
        Self {
            icon,
            tooltip,
            active: false,
            enabled: true,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Compact borderless frosted floating capsule toolbar for horizontal or vertical quick actions.
pub struct TwoUiFloatingToolbar<'a> {
    id_salt: &'a str,
    items: &'a [FloatingToolbarItem<'a>],
    vertical: bool,
}

impl<'a> TwoUiFloatingToolbar<'a> {
    pub fn new(id_salt: &'a str, items: &'a [FloatingToolbarItem<'a>]) -> Self {
        Self {
            id_salt,
            items,
            vertical: false,
        }
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Renders the floating capsule toolbar and returns the clicked item index, if any.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        if self.items.is_empty() {
            return None;
        }
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let dark = theme.mode.is_dark();
        let mut clicked = None;

        ui.push_id(self.id_salt, |ui| {
            show_frosted_frame(
                ui,
                CornerRadius::same(26),
                p.floating_surface,
                Margin::symmetric(8, 6),
                ElevationTier::Md,
                dark,
                |ui| {
                    let render_items = |ui: &mut Ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        for (idx, item) in self.items.iter().enumerate() {
                            let mut btn = TwoUiIconButton::new(item.icon)
                                .size(38.0)
                                .icon_size(19.0)
                                .selected(item.active)
                                .tint(if item.active {
                                    p.primary_high
                                } else {
                                    p.text_primary
                                });
                            if item.active {
                                btn = btn.fill(p.primary.gamma_multiply(0.16));
                            }
                            let resp = ui.add_enabled(item.enabled, btn);
                            if !item.tooltip.is_empty() {
                                TwoUiTooltip::new(item.tooltip).show_for(ui, &resp);
                            }
                            if item.enabled && resp.clicked() {
                                clicked = Some(idx);
                            }
                        }
                    };
                    if self.vertical {
                        ui.vertical(render_items);
                    } else {
                        ui.horizontal(render_items);
                    }
                },
            );
        });

        clicked
    }
}
