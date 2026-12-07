use egui::{vec2, Align, CornerRadius, Frame, Layout, Margin, Rect, Ui, Vec2};
use egui_twoui_icons::TwoUiIcon;
use egui_twoui_tokens::{font_id_for, theme_from_ui, TwoUiFontWeight};
use egui_twoui_widgets::{
    button::{TwoUiButton, TwoUiButtonStyle, TwoUiIconButton},
    progress::{clamp_page_index, TwoUiPageIndicator},
};

/// Suggestion content model rendered inside [`SuggestAppBar`] or [`ViewPagerAppBar`].
#[derive(Clone, Copy)]
pub struct SuggestAppBarModel<'a> {
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub icon: Option<TwoUiIcon>,
    pub primary_action: Option<&'a str>,
    pub secondary_action: Option<&'a str>,
    pub dismissible: bool,
}

impl<'a> SuggestAppBarModel<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            subtitle: None,
            icon: None,
            primary_action: None,
            secondary_action: None,
            dismissible: true,
        }
    }

    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    pub fn icon(mut self, icon: TwoUiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn primary_action(mut self, label: &'a str) -> Self {
        self.primary_action = Some(label);
        self
    }

    pub fn secondary_action(mut self, label: &'a str) -> Self {
        self.secondary_action = Some(label);
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }
}

/// Interaction result returned by [`SuggestAppBar::show`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SuggestAppBarResponse {
    /// `Some(0)` when primary action clicked, `Some(1)` when secondary action clicked.
    pub action_clicked: Option<usize>,
    /// `true` when the optional dismiss button was clicked.
    pub dismissed: bool,
}

/// Spacious hero suggestion card header with optional top icon badge, centered headline,
/// subtitle, dismiss trigger, and rounded CTA pill buttons.
pub struct SuggestAppBar<'a> {
    model: SuggestAppBarModel<'a>,
}

impl<'a> SuggestAppBar<'a> {
    pub fn new(model: SuggestAppBarModel<'a>) -> Self {
        Self { model }
    }

    pub fn show(self, ui: &mut Ui) -> SuggestAppBarResponse {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let mut out = SuggestAppBarResponse::default();

        Frame::NONE
            .fill(p.surface)
            .corner_radius(CornerRadius::same(26))
            .inner_margin(Margin::symmetric(24, 18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if self.model.dismissible {
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        if ui
                            .add(
                                TwoUiIconButton::new(TwoUiIcon::Close)
                                    .size(30.0)
                                    .icon_size(14.0)
                                    .tint(p.text_muted)
                                    .tooltip("Dismiss"),
                            )
                            .clicked()
                        {
                            out.dismissed = true;
                        }
                    });
                }

                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    if let Some(ic) = self.model.icon {
                        let (r, _) =
                            ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                        ui.painter()
                            .circle_filled(r.center(), 22.0, p.primary.gamma_multiply(0.14));
                        ic.paint(
                            ui,
                            Rect::from_center_size(r.center(), Vec2::splat(24.0)),
                            p.primary_high,
                        );
                    }

                    ui.label(
                        egui::RichText::new(self.model.title)
                            .font(font_id_for(ui.ctx(), 21.0, TwoUiFontWeight::SemiBold))
                            .color(p.text_primary),
                    );
                    if let Some(sub) = self.model.subtitle {
                        ui.label(
                            egui::RichText::new(sub)
                                .font(font_id_for(ui.ctx(), 14.0, TwoUiFontWeight::Regular))
                                .color(p.text_secondary),
                        );
                    }

                    if self.model.primary_action.is_some() || self.model.secondary_action.is_some() {
                        ui.add_space(4.0);
                        let btn_font = font_id_for(ui.ctx(), 14.5, TwoUiFontWeight::SemiBold);
                        let sec_w = self.model.secondary_action.map_or(0.0, |s| {
                            (ui.painter()
                                .layout_no_wrap(s.to_owned(), btn_font.clone(), p.text_primary)
                                .size()
                                .x
                                + 36.0)
                                .max(104.0)
                        });
                        let pri_w = self.model.primary_action.map_or(0.0, |s| {
                            (ui.painter()
                                .layout_no_wrap(s.to_owned(), btn_font, p.text_primary)
                                .size()
                                .x
                                + 36.0)
                                .max(116.0)
                        });
                        let gap_w = if self.model.secondary_action.is_some()
                            && self.model.primary_action.is_some()
                        {
                            10.0
                        } else {
                            0.0
                        };
                        let total_btn_w = sec_w + pri_w + gap_w;
                        ui.horizontal(|ui| {
                            let pad = ((ui.available_width() - total_btn_w) * 0.5).max(0.0);
                            ui.add_space(pad);
                            ui.spacing_mut().item_spacing.x = 10.0;
                            if let Some(sec) = self.model.secondary_action {
                                if ui
                                    .add(
                                        TwoUiButton::new(sec)
                                            .style(TwoUiButtonStyle::Default)
                                            .min_size(vec2(sec_w, 38.0)),
                                    )
                                    .clicked()
                                {
                                    out.action_clicked = Some(1);
                                }
                            }
                            if let Some(pri) = self.model.primary_action {
                                if ui
                                    .add(TwoUiButton::primary(pri).min_size(vec2(pri_w, 38.0)))
                                    .clicked()
                                {
                                    out.action_clicked = Some(0);
                                }
                            }
                        });
                    }
                });
            });

        out
    }
}

/// Interaction result returned by [`ViewPagerAppBar::show`].
#[derive(Debug, Clone, Copy, Default)]
pub struct ViewPagerAppBarResponse {
    /// `Some((page_idx, action_idx))` when a slide's CTA button was clicked.
    pub action_clicked: Option<(usize, usize)>,
    /// Index of the slide dismissed this frame, if any.
    pub dismissed_page: Option<usize>,
}

/// Multi-page hero AppBar carousel combining [`SuggestAppBar`], clickable [`TwoUiPageIndicator`],
/// prev/next stepper buttons, and keyboard Left/Right switching.
pub struct ViewPagerAppBar<'a> {
    id_salt: &'a str,
    pages: &'a [SuggestAppBarModel<'a>],
    current_page: &'a mut usize,
}

impl<'a> ViewPagerAppBar<'a> {
    pub fn new(
        id_salt: &'a str,
        pages: &'a [SuggestAppBarModel<'a>],
        current_page: &'a mut usize,
    ) -> Self {
        Self {
            id_salt,
            pages,
            current_page,
        }
    }

    pub fn show(self, ui: &mut Ui) -> ViewPagerAppBarResponse {
        if self.pages.is_empty() {
            return ViewPagerAppBarResponse::default();
        }
        *self.current_page = clamp_page_index(*self.current_page, self.pages.len());
        let idx = *self.current_page;
        let mut out = ViewPagerAppBarResponse::default();

        ui.push_id(self.id_salt, |ui| {
            let slide = SuggestAppBar::new(self.pages[idx]).show(ui);
            if let Some(act) = slide.action_clicked {
                out.action_clicked = Some((idx, act));
            }
            if slide.dismissed {
                out.dismissed_page = Some(idx);
            }

            if self.pages.len() > 1 {
                ui.add_space(6.0);
                let n = self.pages.len();
                let dots_w = (n.saturating_sub(1) as f32) * 18.0 + 24.0;
                let row_w = 28.0 + 12.0 + dots_w + 12.0 + 28.0;
                let pager_resp = ui
                    .horizontal(|ui| {
                        let pad = ((ui.available_width() - row_w) * 0.5).max(0.0);
                        ui.add_space(pad);
                        ui.spacing_mut().item_spacing.x = 12.0;
                        if ui
                            .add_enabled(
                                *self.current_page > 0,
                                TwoUiIconButton::new(TwoUiIcon::Back)
                                    .size(28.0)
                                    .icon_size(14.0)
                                    .tooltip("Previous"),
                            )
                            .clicked()
                        {
                            *self.current_page = self.current_page.saturating_sub(1);
                        }

                        TwoUiPageIndicator::new(
                            "vp_appbar_dots",
                            self.pages.len(),
                            self.current_page,
                        )
                        .show(ui);

                        if ui
                            .add_enabled(
                                *self.current_page + 1 < self.pages.len(),
                                TwoUiIconButton::new(TwoUiIcon::ChevronRight)
                                    .size(28.0)
                                    .icon_size(14.0)
                                    .tooltip("Next"),
                            )
                            .clicked()
                        {
                            *self.current_page = (*self.current_page + 1).min(self.pages.len() - 1);
                        }
                    })
                    .response;

                if pager_resp.hovered() {
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowLeft)) && *self.current_page > 0
                    {
                        *self.current_page -= 1;
                    } else if ui.input(|i| i.key_pressed(egui::Key::ArrowRight))
                        && *self.current_page + 1 < self.pages.len()
                    {
                        *self.current_page += 1;
                    }
                }
            }
        });

        out
    }
}
