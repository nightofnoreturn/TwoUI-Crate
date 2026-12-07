use egui::{
    pos2, vec2, Color32, CornerRadius, CursorIcon, Frame, Margin, Rect, Response, Sense,
    TextFormat, Ui, Vec2, Widget,
};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{
    font_id, interaction_factors, paint_touch_ripple, theme_from_ui, TwoUiFontWeight,
};

/// Feature walkthrough row with optional leading tonal icon badge, SemiBold title, and wrapped
/// summary body for onboarding and help cards.
pub struct OnboardingTipsItem {
    title: String,
    summary: Option<String>,
    icon: Option<TwoUiIcon>,
    icon_tint: Option<Color32>,
}

impl OnboardingTipsItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            summary: None,
            icon: None,
            icon_tint: None,
        }
    }

    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn icon_tint(mut self, color: Color32) -> Self {
        self.icon_tint = Some(color);
        self
    }
}

impl Widget for OnboardingTipsItem {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let h_pad = if self.icon.is_some() { 20.0 } else { 28.0 };
        let v_pad = 14.0;
        let width = ui.available_width().max(160.0);
        let icon_slot = if self.icon.is_some() { 52.0 } else { 0.0 };
        let text_w = (width - h_pad * 2.0 - icon_slot).max(60.0);

        let title_g = ui.painter().layout(
            self.title,
            font_id(ui, 15.5, TwoUiFontWeight::SemiBold),
            p.text_primary,
            text_w,
        );
        let summary_g = self.summary.map(|s| {
            ui.painter().layout(
                s,
                font_id(ui, 14.0, TwoUiFontWeight::Regular),
                p.text_secondary,
                text_w,
            )
        });
        let text_h =
            title_g.size().y + summary_g.as_ref().map_or(0.0, |g| 4.0 + g.size().y);
        let row_h = (text_h + v_pad * 2.0).max(if self.icon.is_some() { 64.0 } else { 52.0 });

        let (rect, response) = ui.allocate_exact_size(vec2(width, row_h), Sense::hover());
        if ui.is_rect_visible(rect) {
            let mut tx = rect.left() + h_pad;
            if let Some(ic) = self.icon {
                let badge_c = pos2(tx + 20.0, rect.center().y);
                let tint = self.icon_tint.unwrap_or(p.primary_high);
                ui.painter()
                    .circle_filled(badge_c, 20.0, tint.gamma_multiply(0.14));
                ic.paint(
                    ui,
                    Rect::from_center_size(badge_c, Vec2::splat(22.0)),
                    tint,
                );
                tx += icon_slot;
            }
            let top_y = rect.center().y - text_h * 0.5;
            let th = title_g.size().y;
            ui.painter()
                .galley(pos2(tx, top_y), title_g, p.text_primary);
            if let Some(sg) = summary_g {
                ui.painter()
                    .galley(pos2(tx, top_y + th + 4.0), sg, p.text_secondary);
            }
        }
        response
    }
}

/// Rounded bottom-of-page tip banner with optional title, body text, and underlined action link.
pub struct BottomTipView {
    title: Option<String>,
    summary: String,
    link_text: Option<String>,
}

impl BottomTipView {
    pub fn new(summary: impl Into<String>) -> Self {
        Self {
            title: None,
            summary: summary.into(),
            link_text: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn link(mut self, link_text: impl Into<String>) -> Self {
        self.link_text = Some(link_text.into());
        self
    }

    /// Shows the banner and returns `true` when the optional footer link is clicked.
    pub fn show(self, ui: &mut Ui) -> bool {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let mut link_clicked = false;

        Frame::NONE
            .fill(p.surface_container)
            .corner_radius(CornerRadius::same(22))
            .inner_margin(Margin::symmetric(20, 16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;

                if let Some(title) = self.title {
                    ui.label(
                        egui::RichText::new(title)
                            .font(font_id(ui, 15.0, TwoUiFontWeight::SemiBold))
                            .color(p.text_primary),
                    );
                }
                ui.label(
                    egui::RichText::new(self.summary)
                        .font(font_id(ui, 13.5, TwoUiFontWeight::Regular))
                        .color(p.text_secondary),
                );
                if let Some(link) = self.link_text {
                    let mut job = egui::text::LayoutJob::default();
                    job.append(
                        &link,
                        0.0,
                        TextFormat {
                            font_id: font_id(ui, 13.5, TwoUiFontWeight::SemiBold),
                            color: p.primary_high,
                            underline: egui::Stroke::new(1.0, p.primary_high),
                            ..Default::default()
                        },
                    );
                    let galley = ui.painter().layout_job(job);
                    let size = galley.size() + vec2(12.0, 6.0);
                    let (lr, resp) = ui.allocate_exact_size(size, Sense::click());
                    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                    if ui.is_rect_visible(lr) {
                        let (_, ht) = interaction_factors(ui, &resp);
                        let rr = CornerRadius::same(10);
                        if ht > 0.01 {
                            ui.painter()
                                .rect_filled(lr, rr, p.hover_overlay.gamma_multiply(ht));
                        }
                        paint_touch_ripple(ui, lr, rr, p, &resp);
                        ui.painter().galley(
                            pos2(lr.left() + 6.0, lr.center().y - galley.size().y * 0.5),
                            galley,
                            p.primary_high,
                        );
                    }
                    if resp.clicked() {
                        link_clicked = true;
                    }
                }
            });

        link_clicked
    }
}
