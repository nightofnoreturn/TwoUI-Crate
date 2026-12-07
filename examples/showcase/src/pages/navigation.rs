//! SubTabBar, MainTabBar, BottomNavBar, and DividerButtonLayout showcase page.

use egui::{vec2, Margin, Ui};
use egui_twoui::prelude::*;

use crate::app::ShowcaseApp;

impl ShowcaseApp {
    pub(crate) fn render_navigation_page(&mut self, ui: &mut Ui) {
        SectionHeader::new("ViewPagerAppBar & SuggestAppBar").show(ui);
        let hero_slides = [
            SuggestAppBarModel::new("Wide Desktop Panes")
                .subtitle("Resizable master-detail splitters with spring transitions")
                .icon(TwoUiIcon::Apps)
                .primary_action("Open SideSheet")
                .secondary_action("Floating Pane")
                .dismissible(false),
            SuggestAppBarModel::new("Borderless Frosted Glass")
                .subtitle("Backdrop blur on floating capsules, rails, and overlay panels")
                .icon(TwoUiIcon::Palette)
                .primary_action("Inspect Themes")
                .dismissible(false),
            SuggestAppBarModel::new("Keyboard & Mouse First")
                .subtitle("Arrow navigation, Esc dismiss, smooth wheel scroll & cursors")
                .icon(TwoUiIcon::Settings)
                .primary_action("Launch Pane")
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

        SectionHeader::new("NavigationRail, ResponsivePane & FloatingToolbar").show(ui);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 8.0);
            ui.twoui_checkbox(&mut self.rail_expanded, "Expand NavigationRail");
            if ui.add(TwoUiButton::primary("Open SideSheet")).clicked() {
                self.side_sheet_open = true;
            }
            if ui.add(TwoUiButton::new("Toggle FloatingPane")).clicked() {
                self.floating_pane.open = !self.floating_pane.open;
                self.floating_pane.minimized = false;
            }
        });
        ui.add_space(8.0);

        ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let rail_items = [
                NavRailItem::new("Overview", TwoUiIcon::Apps),
                NavRailItem::new("Alerts", TwoUiIcon::Bell).badge("3"),
                NavRailItem::new("Settings", TwoUiIcon::Settings),
            ];
            TwoUiNavigationRail::new("nav_demo_rail", &rail_items, &mut self.rail_idx)
                .expanded(self.rail_expanded)
                .show(ui);

            let current_pane_selected = self.pane_selected;
            let mut next_pane_selected = current_pane_selected;
            ResponsivePaneLayout::new("nav_resp_pane", &mut self.pane_split)
                .height(230.0)
                .collapse_breakpoint(460.0)
                .show(
                    ui,
                    |ui| {
                        let topics = [
                            ("Split View", "Drag splitter divider horizontally"),
                            ("Dockable Pane", "Floating, Side, or Bottom modes"),
                            ("Side Sheet", "Modal or standard frosted side sheet"),
                        ];
                        for (idx, (title, sub)) in topics.iter().enumerate() {
                            if ui
                                .add(
                                    RadioItem::new(current_pane_selected == idx, *title)
                                        .summary(*sub)
                                        .top_divider(idx > 0),
                                )
                                .clicked()
                            {
                                next_pane_selected = idx;
                            }
                        }
                    },
                    |ui| {
                        let titles = [
                            "Master-Detail Responsive Pane",
                            "Dockable FloatingPane Workspace",
                            "Frosted Modal SideSheet",
                        ];
                        let body = [
                            "Drag the center handle to resize panes or double-click to reset to 35%.",
                            "Drag the FloatingPane header near the right or bottom edge to preview docking.",
                            "Press Esc or click outside the frosted sheet to dismiss smoothly.",
                        ];
                        let sel = current_pane_selected.min(2);
                        ui.add(
                            OnboardingTipsItem::new(titles[sel])
                                .icon(rail_items[self.rail_idx.min(2)].icon)
                                .summary(body[sel]),
                        );
                        ui.add_space(8.0);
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
                            self.toast.show_message(
                                ui.ctx(),
                                format!("FloatingToolbar: {}", tb_items[tb_idx].tooltip),
                                1.5,
                            );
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

        SectionHeader::new("BottomNavBar (Icon + Label + Overflow)").show(ui);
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

        SectionHeader::new("BottomNavBar (Icon Only)").show(ui);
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
