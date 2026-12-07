//! SubTabBar, MainTabBar, BottomNavBar, and DividerButtonLayout showcase page.

use egui::{Margin, Ui};
use egui_twoui::prelude::*;

use crate::app::ShowcaseApp;

impl ShowcaseApp {
    pub(crate) fn render_navigation_page(&mut self, ui: &mut Ui) {
        SectionHeader::new("AppBar").show(ui);
        let hero_slides = [
            SuggestAppBarModel::new("Split Workspace")
                .icon(TwoUiIcon::Apps)
                .primary_action("Side Sheet")
                .secondary_action("Floating Pane")
                .dismissible(false),
            SuggestAppBarModel::new("Theme & Accent")
                .icon(TwoUiIcon::Palette)
                .primary_action("Preferences")
                .dismissible(false),
            SuggestAppBarModel::new("Floating Pane")
                .icon(TwoUiIcon::PopupPlayer)
                .primary_action("Open")
                .dismissible(false),
        ];
        let vp_resp =
            ViewPagerAppBar::new("nav_hero_vp", &hero_slides, &mut self.appbar_pager_idx).show(ui);
        if let Some((slide_i, act_i)) = vp_resp.action_clicked {
            match (slide_i, act_i) {
                (0, 0) => self.side_sheet_open = true,
                (_, 1) | (2, 0) => {
                    self.floating_pane.open = true;
                    self.floating_pane.minimized = false;
                }
                _ => {
                    self.page_id = crate::data::Page::Preferences.id();
                }
            }
        }

        SectionHeader::new("Workspace").show(ui);
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let rail_items = [
                NavRailItem::new("Overview", TwoUiIcon::Apps),
                NavRailItem::new("Alerts", TwoUiIcon::Bell).badge("3"),
                NavRailItem::new("Settings", TwoUiIcon::Settings),
            ];
            let rail_expanded = self.rail_expanded;
            TwoUiNavigationRail::new("nav_demo_rail", &rail_items, &mut self.rail_idx)
                .expanded(rail_expanded)
                .show_with_header(ui, |ui| {
                    let menu_btn = TwoUiIconButton::new(TwoUiIcon::Menu)
                        .size(36.0)
                        .icon_size(18.0)
                        .tooltip("Menu");
                    if rail_expanded {
                        if ui.add(menu_btn).clicked() {
                            self.rail_expanded = false;
                        }
                    } else {
                        ui.vertical_centered(|ui| {
                            if ui.add(menu_btn).clicked() {
                                self.rail_expanded = true;
                            }
                        });
                    }
                });

            let current_pane_selected = self.pane_selected;
            let mut next_pane_selected = current_pane_selected;
            ResponsivePaneLayout::new("nav_resp_pane", &mut self.pane_split)
                .height(210.0)
                .collapse_breakpoint(460.0)
                .show(
                    ui,
                    |ui| {
                        let topics = ["Split View", "Floating Pane", "Side Sheet"];
                        for (idx, title) in topics.iter().enumerate() {
                            if ui
                                .add(
                                    RadioItem::new(current_pane_selected == idx, *title)
                                        .top_divider(idx > 0),
                                )
                                .clicked()
                            {
                                next_pane_selected = idx;
                            }
                        }
                    },
                    |ui| {
                        let titles = ["Split View", "Floating Pane", "Side Sheet"];
                        let sel = current_pane_selected.min(2);
                        ui.label(
                            egui::RichText::new(titles[sel])
                                .font(font_id(ui, 16.0, TwoUiFontWeight::SemiBold)),
                        );
                        ui.add_space(10.0);
                        match sel {
                            0 => {
                                let tb_items = [
                                    FloatingToolbarItem::new(TwoUiIcon::Edit, "Edit")
                                        .active(self.floating_tb_active == 0),
                                    FloatingToolbarItem::new(TwoUiIcon::Copy, "Copy")
                                        .active(self.floating_tb_active == 1),
                                    FloatingToolbarItem::new(TwoUiIcon::Share, "Share")
                                        .active(self.floating_tb_active == 2),
                                    FloatingToolbarItem::new(TwoUiIcon::Star, "Pin")
                                        .active(self.floating_tb_active == 3),
                                ];
                                if let Some(tb_idx) =
                                    TwoUiFloatingToolbar::new("nav_float_tb", &tb_items).show(ui)
                                {
                                    self.floating_tb_active = tb_idx;
                                    self.toast.show_message(ui.ctx(), tb_items[tb_idx].tooltip, 1.5);
                                }
                            }
                            1 => {
                                if ui.add(TwoUiButton::primary("Open Floating Pane")).clicked() {
                                    self.floating_pane.open = true;
                                    self.floating_pane.minimized = false;
                                }
                            }
                            _ => {
                                if ui.add(TwoUiButton::primary("Open Side Sheet")).clicked() {
                                    self.side_sheet_open = true;
                                }
                            }
                        }
                    },
                );
            self.pane_selected = next_pane_selected;
        });

        SectionHeader::new("SubTabBar").show(ui);
        CardSection::new()
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                SubTabBar::new(
                    "nav_subtabs",
                    &[
                        "Subtab 1", "Subtab 2", "Subtab 3", "Subtab 4", "Subtab 5", "Subtab 6",
                        "Subtab 7", "Subtab 8",
                    ],
                    &mut self.sub_tab_idx,
                )
                .show(ui);
            });

        SectionHeader::new("MainTabBar").show(ui);
        let main_items = [
            BottomNavItem::new("Alerts").icon(TwoUiIcon::Bell).badge("2"),
            BottomNavItem::new("Sync").icon(TwoUiIcon::Refresh),
            BottomNavItem::new("Featured").icon(TwoUiIcon::Star),
        ];
        if MainTabBar::new("nav_maintabs", &main_items, &mut self.main_tab_idx)
            .show(ui)
            .changed()
        {
            self.toast.show_message(
                ui.ctx(),
                format!("MainTab: {}", main_items[self.main_tab_idx].label),
                1.6,
            );
        }

        SectionHeader::new("BottomNavBar").show(ui);
        let nav_items = [
            BottomNavItem::new("Favorites").icon(TwoUiIcon::Favorite),
            BottomNavItem::new("Share").icon(TwoUiIcon::Share),
            BottomNavItem::new("Archive").icon(TwoUiIcon::Delete),
        ];
        let nav_overflow = [
            BottomNavOverflowItem::new("Saved drafts").badge("N"),
            BottomNavOverflowItem::new("Preferences").divider_before(true),
        ];
        let (fl_resp, fl_ov) =
            BottomNavBar::new("bnav_fl", &nav_items, &mut self.bottom_nav_icon_idx)
                .overflow(&nav_overflow)
                .show_with_overflow(ui);
        if let Some(ov_idx) = fl_ov {
            self.toast.show_message(
                ui.ctx(),
                format!("Overflow: {}", nav_overflow[ov_idx].label),
                1.6,
            );
        } else if fl_resp.changed() {
            self.toast.show_message(
                ui.ctx(),
                format!("{} selected", nav_items[self.bottom_nav_icon_idx].label),
                1.6,
            );
        }

        SectionHeader::new("Icon Only").show(ui);
        let icon_only_items = [
            BottomNavItem::new("Home").icon(TwoUiIcon::Apps),
            BottomNavItem::new("Calendar").icon(TwoUiIcon::Calendar),
            BottomNavItem::new("Settings").icon(TwoUiIcon::Settings),
        ];
        BottomNavBar::new(
            "bnav_icon_only",
            &icon_only_items,
            &mut self.bottom_nav_icon_only_idx,
        )
        .icon_only(true)
        .show(ui);

        SectionHeader::new("DividerButtonLayout").show(ui);
        let div_items = [
            DividerButtonItem::new("Cancel"),
            DividerButtonItem::new("Apply"),
            DividerButtonItem::new("Share").icon(TwoUiIcon::Share),
        ];
        ui.vertical_centered(|ui| {
            if let Some(idx) = TwoUiDividerButtonLayout::new("nav_div_btn", &div_items)
                .selected(Some(self.div_btn_selected))
                .show(ui)
            {
                self.div_btn_selected = idx;
                self.toast.show_message(
                    ui.ctx(),
                    format!("DividerButton -> {}", div_items[idx].label),
                    1.6,
                );
            }
        });
        ui.add_space(92.0);
    }
}
