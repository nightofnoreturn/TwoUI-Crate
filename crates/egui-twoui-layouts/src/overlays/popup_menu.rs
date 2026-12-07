use egui::{
    pos2, vec2, Area, Color32, Context, CornerRadius, CursorIcon, Id, Key, Margin, Order, Pos2,
    Rect, Response, Sense, Stroke, Ui, Vec2,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    animate_presence_ctx, font_id, interaction_factors, interactive_fill, paint_touch_ripple,
    recoil_rect, show_frosted_frame, theme_from_ui, ElevationTier, TwoUiFontWeight,
};

/// Clamps a top-left popup position inside `viewport` (shrunk by `margin`) without clipping
/// off screen edges.
pub fn clamp_popup_pos(anchor: Pos2, size: Vec2, viewport: Rect, margin: f32) -> Pos2 {
    let min_x = viewport.left() + margin;
    let min_y = viewport.top() + margin;
    let max_x = (viewport.right() - margin - size.x).max(min_x);
    let max_y = (viewport.bottom() - margin - size.y).max(min_y);
    let x = if anchor.x > max_x && anchor.x - size.x >= min_x {
        (anchor.x - size.x).clamp(min_x, max_x)
    } else {
        anchor.x.clamp(min_x, max_x)
    };
    let y = if anchor.y > max_y && anchor.y - size.y >= min_y {
        (anchor.y - size.y).clamp(min_y, max_y)
    } else {
        anchor.y.clamp(min_y, max_y)
    };
    pos2(x, y)
}

/// Entry in a [`TwoUiPopupMenu`] or cascading submenu.
#[derive(Debug, Clone)]
pub enum PopupMenuEntry {
    /// Clickable action row with optional icon, shortcut hint, checkmark, and destructive styling.
    Action {
        id: String,
        label: String,
        icon: Option<TwoUiIcon>,
        shortcut: Option<String>,
        enabled: bool,
        destructive: bool,
        checked: Option<bool>,
    },
    /// Hairline horizontal divider.
    Divider,
    /// Nested cascading submenu opened on hover, click, or `ArrowRight`.
    SubMenu {
        label: String,
        icon: Option<TwoUiIcon>,
        enabled: bool,
        children: Vec<PopupMenuEntry>,
    },
}

impl PopupMenuEntry {
    pub fn action(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::Action {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            enabled: true,
            destructive: false,
            checked: None,
        }
    }

    pub fn divider() -> Self {
        Self::Divider
    }

    pub fn submenu(label: impl Into<String>, children: Vec<PopupMenuEntry>) -> Self {
        Self::SubMenu {
            label: label.into(),
            icon: None,
            enabled: true,
            children,
        }
    }

    pub fn icon(mut self, ic: TwoUiIcon) -> Self {
        match &mut self {
            Self::Action { icon, .. } | Self::SubMenu { icon, .. } => *icon = Some(ic),
            Self::Divider => {}
        }
        self
    }

    pub fn shortcut(mut self, hint: impl Into<String>) -> Self {
        if let Self::Action { shortcut, .. } = &mut self {
            *shortcut = Some(hint.into());
        }
        self
    }

    pub fn enabled(mut self, is_enabled: bool) -> Self {
        match &mut self {
            Self::Action { enabled, .. } | Self::SubMenu { enabled, .. } => *enabled = is_enabled,
            Self::Divider => {}
        }
        self
    }

    pub fn destructive(mut self, is_destructive: bool) -> Self {
        if let Self::Action { destructive, .. } = &mut self {
            *destructive = is_destructive;
        }
        self
    }

    pub fn checked(mut self, is_checked: bool) -> Self {
        if let Self::Action { checked, .. } = &mut self {
            *checked = Some(is_checked);
        }
        self
    }

    fn is_interactive(&self) -> bool {
        match self {
            Self::Action { enabled, .. } | Self::SubMenu { enabled, .. } => *enabled,
            Self::Divider => false,
        }
    }
}

/// Persistent open/anchor state for [`TwoUiPopupMenu`].
#[derive(Debug, Clone, Default)]
pub struct TwoUiContextMenuState {
    open: bool,
    anchor: Pos2,
}

impl TwoUiContextMenuState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_at(&mut self, anchor: Pos2) {
        self.open = true;
        self.anchor = anchor;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn anchor(&self) -> Pos2 {
        self.anchor
    }

    /// Attaches right-click (`secondary_clicked`) context menu triggering to `response`.
    pub fn attach_to(&mut self, response: &Response) {
        if response.secondary_clicked() {
            let pos = response
                .interact_pointer_pos()
                .unwrap_or_else(|| response.rect.center());
            self.open_at(pos);
        }
    }
}

#[derive(Clone, Default)]
struct MenuNavMem {
    active_path: Vec<usize>,
    focused_per_level: Vec<Option<usize>>,
    level_sizes: Vec<Vec2>,
}

struct MenuLevelSpec<'a> {
    level: usize,
    entries: &'a [PopupMenuEntry],
    pos: Pos2,
    focused_row: Option<usize>,
    opened_child: Option<usize>,
    min_width: f32,
    alpha_t: f32,
    interactable: bool,
}

struct MenuLevelOutcome {
    menu_rect: Rect,
    menu_size: Vec2,
    clicked_action: Option<String>,
    hovered_row: Option<usize>,
    active_submenu: Option<(usize, Rect)>,
}

fn measure_menu_width(ui: &Ui, entries: &[PopupMenuEntry], min_width: f32) -> f32 {
    let mut w = min_width;
    let label_font = font_id(ui, 14.5, TwoUiFontWeight::Regular);
    let key_font = font_id(ui, 12.0, TwoUiFontWeight::Regular);
    for entry in entries {
        match entry {
            PopupMenuEntry::Divider => {}
            PopupMenuEntry::Action {
                label,
                shortcut,
                checked,
                ..
            } => {
                let lw = ui
                    .painter()
                    .layout_no_wrap(label.clone(), label_font.clone(), Color32::WHITE)
                    .size()
                    .x;
                let sw = shortcut.as_deref().map_or(0.0, |s| {
                    ui.painter()
                        .layout_no_wrap(s.to_owned(), key_font.clone(), Color32::WHITE)
                        .size()
                        .x
                        + 18.0
                });
                let chk_w = if checked.is_some() { 24.0 } else { 0.0 };
                w = w.max(66.0 + lw + sw + chk_w);
            }
            PopupMenuEntry::SubMenu { label, .. } => {
                let lw = ui
                    .painter()
                    .layout_no_wrap(label.clone(), label_font.clone(), Color32::WHITE)
                    .size()
                    .x;
                w = w.max(84.0 + lw);
            }
        }
    }
    w.clamp(min_width, 360.0)
}

fn render_menu_level(
    ctx: &Context,
    area_id: Id,
    spec: &MenuLevelSpec<'_>,
) -> MenuLevelOutcome {
    let theme = theme_from_ui_ctx(ctx);
    let p = &theme.palette;
    let dark = theme.mode.is_dark();

    let mut clicked_action = None;
    let mut hovered_row = None;
    let mut active_submenu = None;

    let area_resp = Area::new(area_id)
        .order(Order::Foreground)
        .fixed_pos(spec.pos)
        .interactable(spec.interactable)
        .show(ctx, |ui| {
            ui.multiply_opacity(spec.alpha_t);
            let width = measure_menu_width(ui, spec.entries, spec.min_width);
            ui.set_min_width(width);
            ui.set_max_width(width);

            show_frosted_frame(
                ui,
                CornerRadius::same(20),
                p.floating_surface.gamma_multiply(spec.alpha_t),
                Margin::symmetric(6, 6),
                if spec.alpha_t > 0.3 {
                    ElevationTier::Md
                } else {
                    ElevationTier::Zero
                },
                dark,
                |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let inner_w = (width - 12.0).max(120.0);

                    for (idx, entry) in spec.entries.iter().enumerate() {
                        match entry {
                            PopupMenuEntry::Divider => {
                                let (dr, _) =
                                    ui.allocate_exact_size(vec2(inner_w, 9.0), Sense::hover());
                                if ui.is_rect_visible(dr) {
                                    ui.painter().line_segment(
                                        [
                                            pos2(dr.left() + 10.0, dr.center().y),
                                            pos2(dr.right() - 10.0, dr.center().y),
                                        ],
                                        Stroke::new(1.0, p.divider),
                                    );
                                }
                            }
                            PopupMenuEntry::Action {
                                id,
                                label,
                                icon,
                                shortcut,
                                enabled,
                                destructive,
                                checked,
                            } => {
                                let sense = if *enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                };
                                let (row_r, mut resp) =
                                    ui.allocate_exact_size(vec2(inner_w, 38.0), sense);
                                if *enabled {
                                    resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                                }
                                if resp.hovered() && *enabled {
                                    hovered_row = Some(idx);
                                }

                                let is_kb_focus = spec.focused_row == Some(idx);
                                if ui.is_rect_visible(row_r) {
                                    let (pt, ht) = if *enabled {
                                        interaction_factors(ui, &resp)
                                    } else {
                                        (0.0, 0.0)
                                    };
                                    let rr = CornerRadius::same(14);
                                    let draw_r = recoil_rect(row_r, pt, 0.7);
                                    let bg = if is_kb_focus {
                                        interactive_fill(p.selected_bg, p, ht, pt)
                                    } else if ht > 0.001 || pt > 0.001 {
                                        p.hover_overlay
                                            .gamma_multiply(ht)
                                            .blend(p.press_overlay.gamma_multiply(pt))
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    if bg != Color32::TRANSPARENT {
                                        ui.painter().rect_filled(draw_r, rr, bg);
                                    }
                                    if *enabled {
                                        paint_touch_ripple(ui, draw_r, rr, p, &resp);
                                    }

                                    let fg = if !*enabled {
                                        p.text_disabled
                                    } else if *destructive {
                                        p.functional_red
                                    } else {
                                        p.text_primary
                                    };

                                    let mut x = draw_r.left() + 12.0;
                                    if let Some(ic) = icon {
                                        let active = *enabled
                                            && (resp.hovered()
                                                || resp.is_pointer_button_down_on()
                                                || checked == &Some(true));
                                        ic.paint_for_state(
                                            ui,
                                            resp.id,
                                            Rect::from_center_size(
                                                pos2(x + 9.0, draw_r.center().y),
                                                Vec2::splat(17.0),
                                            ),
                                            fg,
                                            active,
                                        );
                                        x += 26.0;
                                    } else if let Some(is_chk) = checked {
                                        if *is_chk {
                                            TwoUiIcon::Check.paint(
                                                ui,
                                                Rect::from_center_size(
                                                    pos2(x + 8.0, draw_r.center().y),
                                                    Vec2::splat(15.0),
                                                ),
                                                p.primary_high,
                                            );
                                        }
                                        x += 24.0;
                                    }

                                    let lg = ui.painter().layout_no_wrap(
                                        label.clone(),
                                        font_id(ui, 14.5, TwoUiFontWeight::Regular),
                                        fg,
                                    );
                                    ui.painter().galley(
                                        pos2(x, draw_r.center().y - lg.size().y * 0.5),
                                        lg,
                                        fg,
                                    );

                                    if let Some(sc) = shortcut {
                                        let sc_col = if *enabled {
                                            p.text_muted
                                        } else {
                                            p.text_disabled
                                        };
                                        let sg = ui.painter().layout_no_wrap(
                                            sc.clone(),
                                            font_id(ui, 12.0, TwoUiFontWeight::Medium),
                                            sc_col,
                                        );
                                        ui.painter().galley(
                                            pos2(
                                                draw_r.right() - sg.size().x - 10.0,
                                                draw_r.center().y - sg.size().y * 0.5,
                                            ),
                                            sg,
                                            sc_col,
                                        );
                                    }
                                }

                                if *enabled && resp.clicked() {
                                    clicked_action = Some(id.clone());
                                }
                            }
                            PopupMenuEntry::SubMenu {
                                label,
                                icon,
                                enabled,
                                ..
                            } => {
                                let sense = if *enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                };
                                let (row_r, mut resp) =
                                    ui.allocate_exact_size(vec2(inner_w, 38.0), sense);
                                if *enabled {
                                    resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                                }
                                let is_open_child = spec.opened_child == Some(idx);
                                if resp.hovered() && *enabled {
                                    hovered_row = Some(idx);
                                    active_submenu = Some((idx, row_r));
                                } else if is_open_child {
                                    active_submenu = Some((idx, row_r));
                                }
                                if *enabled && resp.clicked() {
                                    active_submenu = Some((idx, row_r));
                                }

                                if ui.is_rect_visible(row_r) {
                                    let (pt, ht) = if *enabled {
                                        interaction_factors(ui, &resp)
                                    } else {
                                        (0.0, 0.0)
                                    };
                                    let rr = CornerRadius::same(14);
                                    let draw_r = recoil_rect(row_r, pt, 0.7);
                                    let bg = if is_open_child || spec.focused_row == Some(idx) {
                                        interactive_fill(p.selected_bg, p, ht, pt)
                                    } else if ht > 0.001 || pt > 0.001 {
                                        p.hover_overlay
                                            .gamma_multiply(ht)
                                            .blend(p.press_overlay.gamma_multiply(pt))
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    if bg != Color32::TRANSPARENT {
                                        ui.painter().rect_filled(draw_r, rr, bg);
                                    }
                                    if *enabled {
                                        paint_touch_ripple(ui, draw_r, rr, p, &resp);
                                    }
                                    let fg = if *enabled {
                                        p.text_primary
                                    } else {
                                        p.text_disabled
                                    };
                                    let mut x = draw_r.left() + 12.0;
                                    if let Some(ic) = icon {
                                        let active = *enabled
                                            && (is_open_child
                                                || resp.hovered()
                                                || resp.is_pointer_button_down_on());
                                        ic.paint_for_state(
                                            ui,
                                            resp.id,
                                            Rect::from_center_size(
                                                pos2(x + 9.0, draw_r.center().y),
                                                Vec2::splat(17.0),
                                            ),
                                            fg,
                                            active,
                                        );
                                        x += 26.0;
                                    }
                                    let lg = ui.painter().layout_no_wrap(
                                        label.clone(),
                                        font_id(ui, 14.5, TwoUiFontWeight::Regular),
                                        fg,
                                    );
                                    ui.painter().galley(
                                        pos2(x, draw_r.center().y - lg.size().y * 0.5),
                                        lg,
                                        fg,
                                    );
                                    TwoUiIcon::ChevronRight.paint(
                                        ui,
                                        Rect::from_center_size(
                                            pos2(draw_r.right() - 14.0, draw_r.center().y),
                                            Vec2::splat(15.0),
                                        ),
                                        p.text_muted,
                                    );
                                }
                            }
                        }
                    }
                },
            );
        });

    let rect = area_resp.response.rect;
    MenuLevelOutcome {
        menu_rect: rect,
        menu_size: rect.size(),
        clicked_action,
        hovered_row,
        active_submenu,
    }
}

fn theme_from_ui_ctx(ctx: &Context) -> egui_twoui_tokens::TwoUiTheme {
    egui_twoui_tokens::theme_from_ctx(ctx)
}

fn step_interactive_row(entries: &[PopupMenuEntry], cur: Option<usize>, forward: bool) -> Option<usize> {
    let valid: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| e.is_interactive().then_some(i))
        .collect();
    if valid.is_empty() {
        return None;
    }
    match cur.and_then(|c| valid.iter().position(|&v| v == c)) {
        Some(pos) => {
            let next = if forward {
                (pos + 1) % valid.len()
            } else if pos == 0 {
                valid.len() - 1
            } else {
                pos - 1
            };
            Some(valid[next])
        }
        None => Some(if forward {
            valid[0]
        } else {
            valid[valid.len() - 1]
        }),
    }
}

/// Frosted desktop popup / right-click context menu supporting icons, shortcuts, checkable items,
/// dividers, cascading submenus, and keyboard arrow navigation.
pub struct TwoUiPopupMenu<'a> {
    id_salt: &'a str,
    entries: &'a [PopupMenuEntry],
    min_width: f32,
}

impl<'a> TwoUiPopupMenu<'a> {
    pub fn new(id_salt: &'a str, entries: &'a [PopupMenuEntry]) -> Self {
        Self {
            id_salt,
            entries,
            min_width: 214.0,
        }
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width.clamp(150.0, 340.0);
        self
    }

    /// Displays the menu when `state.is_open()` (with smooth enter/exit presence). Returns the
    /// clicked action `id`, if any.
    pub fn show(self, ctx: &Context, state: &mut TwoUiContextMenuState) -> Option<String> {
        let pres_id = Id::unique((self.id_salt, "pm_pres"));
        let mem_id = Id::unique((self.id_salt, "pm_nav"));

        let presence = animate_presence_ctx(ctx, pres_id, state.open, 0.14, 0.11);
        if !presence.visible {
            ctx.data_mut(|d| d.insert_temp(mem_id, MenuNavMem::default()));
            return None;
        }

        let is_open = state.open;
        let alpha_t = presence.alpha_t();
        let slide_y = (1.0 - presence.slide_t()) * 4.0;
        let viewport = ctx.content_rect();

        let mut nav = ctx
            .data(|d| d.get_temp::<MenuNavMem>(mem_id))
            .unwrap_or_default();

        // Build active cascading levels (max depth 4).
        let mut level_entries: Vec<&[PopupMenuEntry]> = vec![self.entries];
        let mut valid_depth = 0usize;
        for &child_idx in &nav.active_path {
            if level_entries.len() >= 4 {
                break;
            }
            if let Some(PopupMenuEntry::SubMenu {
                enabled: true,
                children,
                ..
            }) = level_entries.last().and_then(|s| s.get(child_idx))
            {
                level_entries.push(children.as_slice());
                valid_depth += 1;
            } else {
                break;
            }
        }
        nav.active_path.truncate(valid_depth);

        let mut chosen_id: Option<String> = None;
        let mut menu_rects: Vec<Rect> = Vec::with_capacity(level_entries.len());

        // Keyboard handling when open
        if is_open {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                state.close();
            } else {
                let top_lvl = level_entries.len() - 1;
                let top_entries = level_entries[top_lvl];
                if nav.focused_per_level.len() <= top_lvl {
                    nav.focused_per_level.resize(top_lvl + 1, None);
                }
                if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                    nav.focused_per_level[top_lvl] =
                        step_interactive_row(top_entries, nav.focused_per_level[top_lvl], true);
                } else if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
                    nav.focused_per_level[top_lvl] =
                        step_interactive_row(top_entries, nav.focused_per_level[top_lvl], false);
                } else if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) && !nav.active_path.is_empty()
                {
                    nav.active_path.pop();
                } else if ctx.input(|i| i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::Enter)) {
                    let enter = ctx.input(|i| i.key_pressed(Key::Enter));
                    if let Some(f_idx) = nav.focused_per_level[top_lvl] {
                        match top_entries.get(f_idx) {
                            Some(PopupMenuEntry::SubMenu { enabled: true, .. }) => {
                                nav.active_path.push(f_idx);
                                if nav.focused_per_level.len() <= top_lvl + 1 {
                                    nav.focused_per_level.resize(top_lvl + 2, Some(0));
                                } else {
                                    nav.focused_per_level[top_lvl + 1] = Some(0);
                                }
                            }
                            Some(PopupMenuEntry::Action {
                                id, enabled: true, ..
                            }) if enter => {
                                chosen_id = Some(id.clone());
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        let root_est = nav
            .level_sizes
            .first()
            .copied()
            .unwrap_or_else(|| vec2(self.min_width, (self.entries.len() as f32) * 38.0 + 16.0));
        let mut next_pos = clamp_popup_pos(
            pos2(state.anchor.x, state.anchor.y - slide_y),
            root_est,
            viewport,
            8.0,
        );

        let mut new_active_path = nav.active_path.clone();
        for (lvl, entries) in level_entries.iter().enumerate() {
            let est_sz = nav
                .level_sizes
                .get(lvl)
                .copied()
                .unwrap_or_else(|| vec2(self.min_width, (entries.len() as f32) * 38.0 + 16.0));
            let pos = if lvl == 0 {
                next_pos
            } else {
                clamp_popup_pos(next_pos, est_sz, viewport, 8.0)
            };
            let focused_row = nav.focused_per_level.get(lvl).copied().flatten();
            let opened_child = nav.active_path.get(lvl).copied();

            let outcome = render_menu_level(
                ctx,
                Id::unique((self.id_salt, "pm_lvl", lvl)),
                &MenuLevelSpec {
                    level: lvl,
                    entries,
                    pos,
                    focused_row,
                    opened_child,
                    min_width: self.min_width,
                    alpha_t,
                    interactable: is_open,
                },
            );
            menu_rects.push(outcome.menu_rect);

            if nav.level_sizes.len() <= lvl {
                nav.level_sizes.resize(lvl + 1, outcome.menu_size);
            } else {
                nav.level_sizes[lvl] = outcome.menu_size;
            }

            if let Some(act_id) = outcome.clicked_action {
                chosen_id = Some(act_id);
            }
            if let Some(hov) = outcome.hovered_row {
                if nav.focused_per_level.len() <= lvl {
                    nav.focused_per_level.resize(lvl + 1, None);
                }
                nav.focused_per_level[lvl] = Some(hov);
                if outcome.active_submenu.is_none() {
                    new_active_path.truncate(lvl);
                }
            }
            if let Some((sub_idx, row_r)) = outcome.active_submenu {
                new_active_path.truncate(lvl);
                new_active_path.push(sub_idx);
                let child_est = nav
                    .level_sizes
                    .get(lvl + 1)
                    .copied()
                    .unwrap_or_else(|| vec2(self.min_width, 140.0));
                let child_x = if row_r.right() + child_est.x + 8.0 <= viewport.right() {
                    row_r.right() + 4.0
                } else {
                    (row_r.left() - child_est.x - 4.0).max(viewport.left() + 8.0)
                };
                next_pos = pos2(child_x, row_r.top() - 4.0);
            }
        }
        nav.active_path = new_active_path;

        if chosen_id.is_some() {
            state.close();
        } else if is_open && ctx.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                let inside_any = menu_rects.iter().any(|r| r.contains(pos));
                if !inside_any {
                    state.close();
                }
            }
        }

        ctx.data_mut(|d| d.insert_temp(mem_id, nav));
        chosen_id
    }
}

#[cfg(test)]
mod tests {
    use egui::{pos2, vec2, Rect};

    use super::clamp_popup_pos;

    #[test]
    fn clamps_and_flips_popup_inside_viewport() {
        let vp = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
        let sz = vec2(220.0, 180.0);

        let normal = clamp_popup_pos(pos2(120.0, 100.0), sz, vp, 8.0);
        assert_eq!(normal, pos2(120.0, 100.0));

        let flipped = clamp_popup_pos(pos2(780.0, 560.0), sz, vp, 8.0);
        assert_eq!(flipped, pos2(560.0, 380.0));
    }
}
