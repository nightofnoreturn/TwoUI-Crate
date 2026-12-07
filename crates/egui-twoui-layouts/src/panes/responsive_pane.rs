use egui::{
    pos2, vec2, Align, CornerRadius, CursorIcon, Frame, Layout, Margin, Rect, Response,
    ScrollArea, Sense, Ui, UiBuilder,
};
use egui_twoui_tokens::{interaction_factors, theme_from_ui};

/// Computes `(master_width, detail_width)` from `total_w` and `fraction`, honoring `min_master`,
/// `max_master`, `min_detail`, and `divider_w`.
pub fn compute_pane_widths(
    total_w: f32,
    fraction: f32,
    min_master: f32,
    max_master: f32,
    min_detail: f32,
    divider_w: f32,
) -> (f32, f32) {
    let usable = (total_w - divider_w).max(2.0);
    let max_allowed_master = (usable - min_detail).max(min_master.min(usable * 0.5));
    let upper = max_master.min(max_allowed_master).max(1.0);
    let lower = min_master.min(upper);
    let master_w = (usable * fraction.clamp(0.1, 0.8)).clamp(lower, upper);
    let detail_w = (usable - master_w).max(1.0);
    (master_w, detail_w)
}

/// Adaptive two-pane master-detail desktop container with a draggable splitter divider (`ResizeHorizontal`)
/// that automatically collapses to a single pane below `collapse_breakpoint`.
pub struct ResponsivePaneLayout<'a> {
    id_salt: &'a str,
    split_fraction: &'a mut f32,
    min_master_width: f32,
    max_master_width: f32,
    min_detail_width: f32,
    collapse_breakpoint: f32,
    height: Option<f32>,
    resizable: bool,
    show_detail_when_collapsed: bool,
}

impl<'a> ResponsivePaneLayout<'a> {
    pub fn new(id_salt: &'a str, split_fraction: &'a mut f32) -> Self {
        Self {
            id_salt,
            split_fraction,
            min_master_width: 220.0,
            max_master_width: 440.0,
            min_detail_width: 280.0,
            collapse_breakpoint: 620.0,
            height: None,
            resizable: true,
            show_detail_when_collapsed: false,
        }
    }

    pub fn min_master_width(mut self, width: f32) -> Self {
        self.min_master_width = width.max(120.0);
        self
    }

    pub fn max_master_width(mut self, width: f32) -> Self {
        self.max_master_width = width.max(180.0);
        self
    }

    pub fn min_detail_width(mut self, width: f32) -> Self {
        self.min_detail_width = width.max(140.0);
        self
    }

    pub fn collapse_breakpoint(mut self, breakpoint: f32) -> Self {
        self.collapse_breakpoint = breakpoint.max(320.0);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(140.0));
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Selects which pane stays visible when width drops below `collapse_breakpoint`.
    pub fn show_detail_when_collapsed(mut self, show_detail: bool) -> Self {
        self.show_detail_when_collapsed = show_detail;
        self
    }

    /// Renders `master` and `detail` side by side on wide windows or single-pane on narrow windows.
    pub fn show(
        self,
        ui: &mut Ui,
        master: impl FnOnce(&mut Ui),
        detail: impl FnOnce(&mut Ui),
    ) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let avail_w = ui.available_width().max(180.0);
        let pane_h = self
            .height
            .unwrap_or_else(|| ui.available_height().clamp(220.0, 560.0));

        if avail_w < self.collapse_breakpoint {
            return Frame::NONE
                .fill(p.surface)
                .corner_radius(CornerRadius::same(22))
                .inner_margin(Margin::symmetric(14, 14))
                .show(ui, |ui| {
                    ui.set_width((avail_w - 28.0).max(120.0));
                    ui.set_min_height(pane_h.min(260.0));
                    if self.show_detail_when_collapsed {
                        detail(ui);
                    } else {
                        master(ui);
                    }
                })
                .response;
        }

        let divider_w = 12.0_f32;
        let (master_w, detail_w) = compute_pane_widths(
            avail_w,
            *self.split_fraction,
            self.min_master_width,
            self.max_master_width,
            self.min_detail_width,
            divider_w,
        );

        let (outer_rect, mut resp) =
            ui.allocate_exact_size(vec2(avail_w, pane_h), Sense::hover());

        let master_rect = Rect::from_min_size(outer_rect.min, vec2(master_w, pane_h));
        let div_rect = Rect::from_min_size(
            pos2(master_rect.right(), outer_rect.top()),
            vec2(divider_w, pane_h),
        );
        let detail_rect = Rect::from_min_size(
            pos2(div_rect.right(), outer_rect.top()),
            vec2(detail_w, pane_h),
        );

        ui.painter()
            .rect_filled(master_rect, CornerRadius::same(22), p.surface);
        ui.painter()
            .rect_filled(detail_rect, CornerRadius::same(22), p.surface);

        let mut master_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(master_rect.shrink2(vec2(12.0, 12.0)))
                .layout(Layout::top_down(Align::LEFT)),
        );
        master_ui.set_clip_rect(master_rect.shrink2(vec2(6.0, 6.0)));
        ScrollArea::vertical()
            .id_salt((self.id_salt, "master_scroll"))
            .auto_shrink([false, false])
            .show(&mut master_ui, |ui| {
                master(ui);
            });

        let mut detail_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(detail_rect.shrink2(vec2(14.0, 12.0)))
                .layout(Layout::top_down(Align::LEFT)),
        );
        detail_ui.set_clip_rect(detail_rect.shrink2(vec2(6.0, 6.0)));
        ScrollArea::vertical()
            .id_salt((self.id_salt, "detail_scroll"))
            .auto_shrink([false, false])
            .show(&mut detail_ui, |ui| {
                detail(ui);
            });

        if self.resizable {
            let split_id = egui::Id::unique((self.id_salt, "resp_pane_split"));
            let mut split_resp =
                ui.interact(div_rect, split_id, Sense::click_and_drag());
            split_resp = split_resp.on_hover_cursor(CursorIcon::ResizeHorizontal);
            let (pt, ht) = interaction_factors(ui, &split_resp);

            if split_resp.double_clicked() {
                *self.split_fraction = 0.35;
                resp.mark_changed();
            } else if split_resp.dragged() {
                if let Some(pos) = split_resp.interact_pointer_pos() {
                    let usable = (avail_w - divider_w).max(1.0);
                    let next_frac = ((pos.x - outer_rect.left()) / usable).clamp(0.15, 0.75);
                    if (next_frac - *self.split_fraction).abs() > 1e-4 {
                        *self.split_fraction = next_frac;
                        resp.mark_changed();
                    }
                }
            }

            if ui.is_rect_visible(div_rect) {
                let active_t = (ht.max(pt)).clamp(0.0, 1.0);
                let pill_w = egui::lerp(3.0..=5.0, active_t);
                let pill_h = egui::lerp(36.0..=54.0, active_t);
                let pill_col = p.divider.lerp_to_gamma(p.primary, active_t);
                ui.painter().rect_filled(
                    Rect::from_center_size(div_rect.center(), vec2(pill_w, pill_h)),
                    CornerRadius::same(3),
                    pill_col,
                );
            }
            resp = resp.union(split_resp);
        }

        resp
    }
}

trait UiByRef {
    fn by_ref(&mut self) -> &mut Ui;
}

impl UiByRef for Ui {
    fn by_ref(&mut self) -> &mut Ui {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::compute_pane_widths;

    #[test]
    fn computes_bounded_pane_widths() {
        let (m, d) = compute_pane_widths(900.0, 0.35, 220.0, 420.0, 300.0, 12.0);
        assert!((m + d + 12.0 - 900.0).abs() < 1e-3);
        assert!((220.0..=420.0).contains(&m));
        assert!(d >= 300.0);

        let (m2, d2) = compute_pane_widths(700.0, 0.90, 220.0, 500.0, 320.0, 12.0);
        assert!(d2 >= 320.0 - 1e-3);
        assert!((m2 + d2 + 12.0 - 700.0).abs() < 1e-3);
    }
}
