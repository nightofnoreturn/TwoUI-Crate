//! Collapsing AppBar scaffold with floating toolbar capsules, CSD window controls, and fast scrollbar.

mod appbar_views;
mod scrollbar;
mod toolbar;
mod window_controls;

pub use appbar_views::{
    SuggestAppBar, SuggestAppBarModel, SuggestAppBarResponse, ViewPagerAppBar,
    ViewPagerAppBarResponse,
};
pub use window_controls::apply_borderless_window_resize;

use egui::{
    pos2, scroll_area::ScrollBarVisibility, vec2, Align, Align2, Area, Id, Layout, Order, Rect,
    ScrollArea, Sense, Ui,
};
use egui_twoui_tokens::{
    animate_toggle, dimens, ease_sine_out_80, font_id, theme_from_ui, TwoUiFontWeight,
};

/// Leading navigation button rendered on the left of the compact toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScaffoldNavButton {
    #[default]
    None,
    Back,
    DrawerMenu,
}

/// Header transition style for [`TwoUiScaffold`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScaffoldHeaderStyle {
    /// Default 3-phase collapsing AppBar (Expanded -> solid bar -> floating action pills).
    #[default]
    Standard,
    /// 2-phase borderless mode: skips the solid top bar and transitions directly into
    /// synchronized frosted pills (nav + interactive title pill + trailing actions/controls).
    FloatingPills,
}

/// Output returned by [`TwoUiScaffold::show`].
pub struct ScaffoldResponse {
    pub nav_clicked: bool,
    pub title_clicked: bool,
}

#[derive(Debug, Clone, Copy)]
struct ScrollToTopAnim {
    start_y: f32,
    elapsed_s: f32,
    duration_s: f32,
    last_time: Option<f64>,
}

impl ScrollToTopAnim {
    const DURATION_S: f32 = 0.28;

    fn step_dt(
        &mut self,
        dt: f32,
        manual_scroll_delta_y: f32,
        forced_scroll_override: bool,
    ) -> Option<(f32, bool)> {
        if forced_scroll_override || manual_scroll_delta_y.abs() > 0.1 {
            return None;
        }
        self.elapsed_s += dt.clamp(0.0, 0.1);
        let raw_t = (self.elapsed_s / self.duration_s.max(1e-4)).clamp(0.0, 1.0);
        let next_y = self.start_y * (1.0 - ease_sine_out_80(raw_t));
        if raw_t >= 1.0 || next_y <= 0.5 {
            Some((0.0, true))
        } else {
            Some((next_y, false))
        }
    }
}

fn start_scroll_to_top(ui: &Ui, scroll_top_id: Id, start_y: f32) {
    let now = ui.input(|i| i.time);
    ui.ctx().data_mut(|d| {
        d.insert_temp(
            scroll_top_id,
            Some(ScrollToTopAnim {
                start_y,
                elapsed_s: 0.0,
                duration_s: ScrollToTopAnim::DURATION_S,
                last_time: Some(now),
            }),
        );
    });
    ui.ctx().request_repaint();
}

/// Collapsing AppBar scaffold with floating toolbar pills, centered body column, and optional window controls.
pub struct TwoUiScaffold<'a> {
    id_salt: &'a str,
    title: &'a str,
    subtitle: Option<&'a str>,
    nav_button: ScaffoldNavButton,
    header_style: ScaffoldHeaderStyle,
    title_pill_tooltip: Option<&'a str>,
    scroll_to_top_on_title_click: bool,
    max_content_width: Option<f32>,
    extended_height: f32,
    show_window_controls: bool,
}

impl<'a> TwoUiScaffold<'a> {
    pub fn new(id_salt: &'a str, title: &'a str) -> Self {
        Self {
            id_salt,
            title,
            subtitle: None,
            nav_button: ScaffoldNavButton::None,
            header_style: ScaffoldHeaderStyle::Standard,
            title_pill_tooltip: None,
            scroll_to_top_on_title_click: true,
            max_content_width: Some(840.0),
            extended_height: dimens::EXTENDED_APPBAR_EXTRA_HEIGHT,
            show_window_controls: false,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<Option<&'a str>>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn nav_button(mut self, nav: ScaffoldNavButton) -> Self {
        self.nav_button = nav;
        self
    }

    /// Selects between the default 3-phase solid header and borderless 2-phase floating pills.
    pub fn header_style(mut self, style: ScaffoldHeaderStyle) -> Self {
        self.header_style = style;
        self
    }

    /// Sets an optional hover tooltip for the floating title pill in [`ScaffoldHeaderStyle::FloatingPills`].
    pub fn title_pill_tooltip(mut self, tooltip: impl Into<Option<&'a str>>) -> Self {
        self.title_pill_tooltip = tooltip.into();
        self
    }

    /// Controls whether clicking the floating title pill smoothly scrolls back to `y = 0.0` (default `true`).
    pub fn scroll_to_top_on_title_click(mut self, enabled: bool) -> Self {
        self.scroll_to_top_on_title_click = enabled;
        self
    }

    /// Sets max column width for content cards inside wide desktop windows (`None` = full width).
    pub fn max_content_width(mut self, max_width: Option<f32>) -> Self {
        self.max_content_width = max_width;
        self
    }

    pub fn extended_height(mut self, height: f32) -> Self {
        self.extended_height = height.clamp(0.0, 260.0);
        self
    }

    /// Integrates borderless desktop window dragging, double-click maximize/restore,
    /// and Minimize / Maximize-Restore / Close buttons inside the trailing toolbar capsule.
    pub fn window_controls(mut self, enabled: bool) -> Self {
        self.show_window_controls = enabled;
        self
    }

    /// Renders the scrollable centered scaffold with three-phase AppBar transitions
    /// (`Expanded` -> `Collapsed` -> floating toolbar pills).
    pub fn show(
        self,
        ui: &mut Ui,
        toolbar_actions: impl FnOnce(&mut Ui),
        body: impl FnOnce(&mut Ui),
    ) -> ScaffoldResponse {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let dark = theme.mode.is_dark();

        let scroll_mem_id = Id::unique((self.id_salt, "twoui_appbar_scroll"));
        let force_scroll_id = Id::unique((self.id_salt, "twoui_force_scroll_y"));
        let scroll_top_id = Id::unique((self.id_salt, "twoui_scroll_to_top"));
        let forced_scroll_y: Option<f32> = ui
            .ctx()
            .data_mut(|d| d.get_temp::<Option<f32>>(force_scroll_id))
            .flatten();
        if forced_scroll_y.is_some() {
            ui.ctx()
                .data_mut(|d| d.insert_temp::<Option<f32>>(force_scroll_id, None));
        }

        let mut anim_scroll_y: Option<f32> = None;
        let active_anim: Option<ScrollToTopAnim> = ui
            .ctx()
            .data(|d| d.get_temp::<Option<ScrollToTopAnim>>(scroll_top_id))
            .flatten();
        if let Some(mut anim) = active_anim {
            let now = ui.input(|i| i.time);
            let dt = anim
                .last_time
                .map(|prev| (now - prev).clamp(0.0, 0.1) as f32)
                .unwrap_or(0.0);
            anim.last_time = Some(now);
            let manual_dy = ui.input(|i| {
                let raw_y: f32 = i
                    .raw
                    .events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::MouseWheel { delta, .. } => Some(delta.y),
                        _ => None,
                    })
                    .sum();
                raw_y + i.smooth_scroll_delta.y
            });
            match anim.step_dt(dt, manual_dy, forced_scroll_y.is_some()) {
                Some((y, true)) => {
                    anim_scroll_y = Some(y);
                    ui.ctx()
                        .data_mut(|d| d.insert_temp::<Option<ScrollToTopAnim>>(scroll_top_id, None));
                }
                Some((y, false)) => {
                    anim_scroll_y = Some(y);
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(scroll_top_id, Some(anim)));
                    ui.ctx().request_repaint();
                }
                None => {
                    ui.ctx()
                        .data_mut(|d| d.insert_temp::<Option<ScrollToTopAnim>>(scroll_top_id, None));
                }
            }
        }

        let effective_forced_y = forced_scroll_y.or(anim_scroll_y);
        let prev_scroll_y: f32 = effective_forced_y.unwrap_or_else(|| {
            ui.ctx()
                .data(|d| d.get_temp::<f32>(scroll_mem_id))
                .unwrap_or(0.0)
        });

        let header_h = dimens::TOOLBAR_HEIGHT;
        let top_inset = dimens::TOOLBAR_TOP_INSET;
        let row_h = dimens::TOOLBAR_ROW_HEIGHT;
        let ext_h = self.extended_height;

        let collapse_t = if ext_h <= 1.0 {
            1.0
        } else {
            (prev_scroll_y / ext_h).clamp(0.0, 1.0)
        };
        let (projection_t, header_bar_vis, compact_title_alpha) = match self.header_style {
            ScaffoldHeaderStyle::Standard => {
                let hide_threshold = if ext_h > 1.0 { ext_h + 28.0 } else { 44.0 };
                let appbar_hidden = prev_scroll_y >= hide_threshold;
                let proj = animate_toggle(
                    ui,
                    Id::unique((self.id_salt, "twoui_proj_alpha")),
                    appbar_hidden,
                    0.18,
                    ease_sine_out_80,
                );
                let bar_vis = animate_toggle(
                    ui,
                    Id::unique((self.id_salt, "twoui_hdr_bar_vis")),
                    collapse_t > 0.72 && !appbar_hidden,
                    0.16,
                    ease_sine_out_80,
                );
                let title_alpha = if ext_h <= 1.0 {
                    if appbar_hidden { 0.0 } else { 1.0 }
                } else {
                    ((collapse_t - 0.62) / 0.34).clamp(0.0, 1.0) * (1.0 - proj)
                };
                (proj, bar_vis, title_alpha)
            }
            ScaffoldHeaderStyle::FloatingPills => {
                let pills_threshold = if ext_h > 1.0 {
                    (ext_h * 0.42).max(48.0)
                } else {
                    24.0
                };
                let pills_active = prev_scroll_y >= pills_threshold;
                let proj = animate_toggle(
                    ui,
                    Id::unique((self.id_salt, "twoui_proj_alpha")),
                    pills_active,
                    0.18,
                    ease_sine_out_80,
                );
                (proj, 0.0, 0.0)
            }
        };
        if matches!(self.nav_button, ScaffoldNavButton::DrawerMenu) {
            let sync_id = crate::toolbar_projection_state_id();
            let prev_sync: f32 = ui.ctx().data(|d| d.get_temp::<f32>(sync_id)).unwrap_or(0.0);
            if (prev_sync - projection_t).abs() > 0.0005 {
                ui.ctx().request_repaint();
            }
            ui.ctx().data_mut(|d| d.insert_temp(sync_id, projection_t));
        }

        let avail = ui.available_rect_before_wrap();
        let header_rect = Rect::from_min_size(avail.min, vec2(avail.width().max(160.0), header_h));

        let max_w = self.max_content_width;
        let title_str = self.title;
        let sub_str = self.subtitle;
        let rail_inset = if matches!(self.nav_button, ScaffoldNavButton::DrawerMenu) {
            ui.ctx()
                .data(|d| d.get_temp::<f32>(crate::compact_rail_inset_id()))
                .unwrap_or(0.0)
                .clamp(0.0, 120.0)
        } else {
            0.0
        };

        let mut scroll_area = ScrollArea::vertical()
            .id_salt((self.id_salt, "twoui_body_scroll"))
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, false]);
        if let Some(target_y) = effective_forced_y {
            scroll_area = scroll_area.vertical_scroll_offset(target_y);
        }
        let scroll_out = scroll_area.show(ui, |ui| {
            let full_w = ui.available_width().max(120.0);
            let margin = dimens::SECTION_HORIZONTAL_MARGIN;
            let left_guard = margin.max(rail_inset);
            let max_span_w = (full_w - left_guard - margin).max(120.0);
            let col_w = match max_w {
                Some(mw) => max_span_w.min(mw),
                None => max_span_w,
            };
            let col_left = ((full_w - col_w) * 0.5).max(left_guard);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                if col_left > 0.5 {
                    ui.add_space(col_left);
                }
                ui.allocate_ui_with_layout(
                    vec2(col_w, 0.0),
                    Layout::top_down(Align::Center),
                    |ui| {
                        ui.set_width(col_w);
                        ui.add_space(top_inset + row_h + 6.0);

                        if ext_h > 1.0 {
                            let header_alpha = (1.0 - collapse_t * 1.45).clamp(0.0, 1.0);
                            let (ext_rect, _) =
                                ui.allocate_exact_size(vec2(col_w, ext_h), Sense::hover());
                            if ui.is_rect_visible(ext_rect) && header_alpha > 0.01 {
                                let t_col = p.text_primary.gamma_multiply(header_alpha);
                                let tg = ui.painter().layout(
                                    title_str.to_owned(),
                                    font_id(
                                        ui,
                                        dimens::TEXT_EXTENDED_TITLE,
                                        TwoUiFontWeight::Display,
                                    ),
                                    t_col,
                                    col_w - 32.0,
                                );
                                let sub_g = sub_str.map(|s| {
                                    let s_col = p.text_muted.gamma_multiply(header_alpha);
                                    (
                                        ui.painter().layout(
                                            s.to_owned(),
                                            font_id(ui, 15.0, TwoUiFontWeight::Regular),
                                            s_col,
                                            col_w - 32.0,
                                        ),
                                        s_col,
                                    )
                                });
                                let sub_h =
                                    sub_g.as_ref().map_or(0.0, |(g, _)| g.size().y + 8.0);
                                let total_h = tg.size().y + sub_h;
                                let base_y = ext_rect.center().y - total_h * 0.5;
                                let tg_h = tg.size().y;
                                ui.painter().galley(
                                    pos2(ext_rect.center().x - tg.size().x * 0.5, base_y),
                                    tg,
                                    t_col,
                                );
                                if let Some((sg, sc)) = sub_g {
                                    ui.painter().galley(
                                        pos2(
                                            ext_rect.center().x - sg.size().x * 0.5,
                                            base_y + tg_h + 8.0,
                                        ),
                                        sg,
                                        sc,
                                    );
                                }
                            }
                        }

                        body(ui);
                        ui.add_space(28.0);
                    },
                );
            });
        });

        let current_scroll_y = scroll_out.state.clamped_offset().y;
        let max_scroll = (scroll_out.content_size.y - scroll_out.inner_rect.height()).max(0.0);
        ui.ctx()
            .data_mut(|d| d.insert_temp(scroll_mem_id, current_scroll_y));

        scrollbar::paint_twoui_fast_scrollbar(
            ui,
            self.id_salt,
            avail,
            header_h,
            scroll_out.content_size.y,
            scroll_out.inner_rect.height(),
            current_scroll_y,
            max_scroll,
            prev_scroll_y,
            force_scroll_id,
            scroll_mem_id,
            p,
            dark,
        );

        let (nav_clicked, title_clicked) = toolbar::render_sticky_toolbar(
            ui,
            self.id_salt,
            title_str,
            self.nav_button,
            self.header_style,
            self.title_pill_tooltip,
            self.show_window_controls,
            header_rect,
            top_inset,
            row_h,
            projection_t,
            header_bar_vis,
            compact_title_alpha,
            p,
            dark,
            toolbar_actions,
        );

        if title_clicked && self.scroll_to_top_on_title_click && current_scroll_y > 1.0 {
            start_scroll_to_top(ui, scroll_top_id, current_scroll_y);
        }

        ScaffoldResponse {
            nav_clicked,
            title_clicked,
        }
    }
}

/// Positions a floating bottom container (e.g.
/// [`egui_twoui_widgets::TwoUiDividerButtonLayout`],
/// [`egui_twoui_widgets::BottomNavBar`], [`egui_twoui_widgets::MainTabBar`],
/// or floating search pill) centered above the bottom edge of `ui`.
pub fn show_bottom_floating_bar(
    ui: &Ui,
    bottom_offset: f32,
    id: Id,
    add_contents: impl FnOnce(&mut Ui),
) {
    let host_rect = ui.max_rect();
    let rail_inset = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(crate::compact_rail_inset_id()))
        .unwrap_or(0.0)
        .clamp(0.0, 120.0);
    let max_bar_w = (host_rect.width() - rail_inset.max(16.0) - 16.0).max(200.0);
    let expected_w = max_bar_w.min(dimens::FLOATING_NAV_MAX_WIDTH);
    let sym_left = host_rect.center().x - expected_w * 0.5;
    let guard_shift = (host_rect.left() + rail_inset - sym_left).max(0.0);
    let pane_offset_x = host_rect.center().x + guard_shift - ui.ctx().content_rect().center().x;
    Area::new(id)
        .order(Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, vec2(pane_offset_x, -bottom_offset))
        .pivot(Align2::CENTER_BOTTOM)
        .show(ui.ctx(), |ui| {
            ui.set_max_width(max_bar_w);
            add_contents(ui);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_style_defaults_to_standard() {
        assert_eq!(ScaffoldHeaderStyle::default(), ScaffoldHeaderStyle::Standard);
        let s = TwoUiScaffold::new("test", "Title");
        assert_eq!(s.header_style, ScaffoldHeaderStyle::Standard);
        assert!(s.scroll_to_top_on_title_click);
    }

    #[test]
    fn scroll_to_top_converges_to_zero_and_cancels_on_manual_input() {
        let mut anim = ScrollToTopAnim {
            start_y: 480.0,
            elapsed_s: 0.0,
            duration_s: ScrollToTopAnim::DURATION_S,
            last_time: None,
        };
        let mut last_y = anim.start_y;
        let mut finished = false;
        for _ in 0..20 {
            match anim.step_dt(0.025, 0.0, false) {
                Some((y, done)) => {
                    assert!(y <= last_y + 1e-4);
                    last_y = y;
                    if done {
                        finished = true;
                        break;
                    }
                }
                None => panic!("expected animation to continue"),
            }
        }
        assert!(finished);
        assert_eq!(last_y, 0.0);

        // Cancels immediately on manual wheel delta or forced scrollbar jump.
        let mut wheel_anim = ScrollToTopAnim {
            start_y: 300.0,
            elapsed_s: 0.0,
            duration_s: ScrollToTopAnim::DURATION_S,
            last_time: None,
        };
        assert_eq!(wheel_anim.step_dt(0.016, -12.0, false), None);
        assert_eq!(wheel_anim.step_dt(0.016, 0.0, true), None);
    }

    #[test]
    fn title_pill_width_clamps_for_narrow_and_wide_viewports() {
        assert_eq!(toolbar::compute_title_pill_width(80.0, 36.0), None);
        assert_eq!(toolbar::compute_title_pill_width(80.0, 42.0), Some(42.0));
        assert_eq!(toolbar::compute_title_pill_width(6.0, 240.0), Some(48.0));
        assert_eq!(toolbar::compute_title_pill_width(100.0, 240.0), Some(132.0));
        assert_eq!(toolbar::compute_title_pill_width(400.0, 180.0), Some(180.0));
    }

    #[test]
    fn start_scroll_to_top_does_not_deadlock_ctx_locks() {
        let ctx = egui::Context::default();
        let id = Id::unique("scroll_to_top_lock_test");
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            start_scroll_to_top(ui, id, 240.0);
        });
        output.textures_delta.clear();
        let stored = ctx
            .data(|d| d.get_temp::<Option<ScrollToTopAnim>>(id))
            .flatten();
        assert_eq!(stored.map(|a| a.start_y), Some(240.0));
    }
}
