//! Icons, Contacts, and AppPicker RecyclerViews showcase page.

use egui::{
    pos2, vec2, Align, Align2, Area, Color32, CornerRadius, FontFamily, FontId, Id, Layout,
    Order, RichText, Sense, Ui,
};
use egui_twoui::{
    feedback::{interaction_factors, paint_state_overlay, recoil_rect},
    prelude::*,
};

use crate::{app::ShowcaseApp, data::CONTACTS};

impl ShowcaseApp {
    pub(crate) fn render_recyclerview_page(&mut self, ui: &mut Ui) {
        SubTabBar::new("rv_subtabs", &["Icons", "Contacts", "Apps"], &mut self.rv_tab_idx).show(ui);
        ui.add_space(10.0);

        match self.rv_tab_idx {
            0 => self.render_rv_icons_tab(ui),
            1 => self.render_rv_contacts_tab(ui),
            _ => self.render_rv_apps_tab(ui),
        }
    }

    fn render_rv_icons_tab(&mut self, ui: &mut Ui) {
        let had_query = !self.icon_search.is_empty();
        let (_, back) = TwoUiSearchBar::new(&mut self.icon_search)
            .hint(format!("Search {} icons...", TwoUiIcon::ALL.len()))
            .show_back_button(had_query)
            .show(ui);
        if back {
            self.icon_search.clear();
        }
        ui.add_space(8.0);

        let q = self.icon_search.trim().to_ascii_lowercase();
        let mut pairs: Vec<(usize, &'static str, TwoUiIcon)> = TwoUiIcon::ALL
            .iter()
            .enumerate()
            .map(|(idx, ic)| (idx, ic.name(), *ic))
            .filter(|(_, name, _)| q.is_empty() || name.to_ascii_lowercase().contains(&q))
            .collect();
        pairs.sort_by_key(|(_, name, _)| *name);

        let letters: Vec<char> = ('A'..='Z').collect();
        let view_rect = ui.clip_rect();
        let sticky_id = Id::unique("icons_az_jump_pending");
        let mut jump_letter = ui
            .ctx()
            .data(|d| d.get_temp::<Option<char>>(sticky_id))
            .flatten();

        let list_w = (ui.available_width() - 48.0).max(180.0);
        let mut list_right = view_rect.right() - 56.0;
        let mut clear_icon_search = false;
        ui.vertical(|ui| {
            ui.set_width(list_w);
            CardSection::new().show(ui, |ui| {
                let theme = theme_from_ui(ui);
                if pairs.is_empty() {
                    ui.add_space(16.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("No matching icons")
                                .size(14.0)
                                .color(theme.palette.text_muted),
                        );
                        ui.add_space(8.0);
                        if ui.add(TwoUiButton::outline("Clear search")).clicked() {
                            clear_icon_search = true;
                        }
                    });
                    ui.add_space(16.0);
                    return;
                }
                let target_row_idx = jump_letter.and_then(|ch| {
                    if pairs.is_empty() {
                        None
                    } else {
                        Some(
                            pairs
                                .iter()
                                .position(|(_, name, _)| {
                                    name.chars().next().map(|c| c.to_ascii_uppercase()) >= Some(ch)
                                })
                                .unwrap_or(pairs.len() - 1),
                        )
                    }
                });
                for (row_idx, (orig_idx, name, icon)) in pairs.iter().enumerate() {
                    if row_idx > 0 {
                        paint_divider(ui, DividerInset::WithLeading);
                    }
                    let is_sel = self.icon_selected[*orig_idx];
                    let is_jump_match = self.active_index_letter.is_some_and(|ch| {
                        name.chars().next().map(|c| c.to_ascii_uppercase()) == Some(ch)
                    });
                    let row_resp = ui
                        .horizontal(|ui| {
                            ui.add_space(16.0);
                            icon.show(ui, 24.0, theme.palette.primary_high);
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new(*name)
                                    .size(15.0)
                                    .color(if is_jump_match {
                                        theme.palette.primary_high
                                    } else {
                                        theme.palette.text_primary
                                    }),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add_space(12.0);
                                let mut checked = is_sel;
                                if ui.add(TwoUiCheckBox::new(&mut checked)).changed() {
                                    self.icon_selected[*orig_idx] = checked;
                                }
                            });
                        })
                        .response;
                    if target_row_idx == Some(row_idx) {
                        row_resp.scroll_to_me(Some(Align::Center));
                    }
                }
                if jump_letter.is_some() {
                    jump_letter = None;
                }
            });
            list_right = ui.min_rect().right();
        });
        ui.ctx().data_mut(|d| d.insert_temp(sticky_id, jump_letter));
        if clear_icon_search {
            self.icon_search.clear();
        }

        let rail_top = view_rect.top() + 68.0;
        let rail_bot = (view_rect.bottom() - 88.0).max(rail_top + 160.0);
        let rail_h = (rail_bot - rail_top).clamp(160.0, 440.0);
        let rail_x = (list_right + 10.0)
            .min(view_rect.right() - 56.0)
            .max(view_rect.left() + 120.0);
        let rail_pos = pos2(rail_x, (rail_top + rail_bot - rail_h) * 0.5);
        Area::new(Id::unique("icons_az_sticky_rail"))
            .fixed_pos(rail_pos)
            .movable(false)
            .constrain(false)
            .order(Order::Middle)
            .show(ui.ctx(), |ui| {
                ui.set_height(rail_h);
                if let Some(ch) = TwoUiIndexScroll::new("icons_az_rail", &letters)
                    .active_letter(self.active_index_letter)
                    .show(ui)
                {
                    let changed = self.active_index_letter != Some(ch);
                    self.active_index_letter = Some(ch);
                    ui.ctx().data_mut(|d| d.insert_temp(sticky_id, Some(ch)));
                    if changed {
                        self.toast
                            .show_message(ui.ctx(), format!("Index -> {ch}"), 1.1);
                    }
                }
            });
        ui.add_space(72.0);
    }

    fn render_rv_contacts_tab(&mut self, ui: &mut Ui) {
        let now = ui.input(|i| i.time);
        let refreshing = self.contacts_refresh_until.is_some_and(|t| now < t);
        if refreshing {
            ui.ctx().request_repaint();
        } else {
            self.contacts_refresh_until = None;
        }

        ui.horizontal(|ui| {
            if ui.add(TwoUiButton::new("Simulate Refresh")).clicked() {
                self.contacts_refresh_until = Some(now + 1.6);
            }
            if refreshing {
                ui.add_space(12.0);
                ui.add(TwoUiSpinner::indeterminate(SpinnerSize::Small));
                ui.label("Refreshing sample contacts...");
            }
        });
        ui.add_space(10.0);

        SectionHeader::new("Sample Contacts").show(ui);
        CardSection::new().show(ui, |ui| {
            let p = theme_from_ui(ui).palette;
            let row_w = ui.available_width().max(160.0);
            for (idx, c) in CONTACTS.iter().enumerate() {
                if idx > 0 {
                    paint_divider(ui, DividerInset::WithLeading);
                }
                let (row_r, resp) = ui.allocate_exact_size(vec2(row_w, 60.0), Sense::click());
                let resp = apply_interactive_cursor(resp, true);
                if ui.is_rect_visible(row_r) {
                    let (press_t, hover_t) = interaction_factors(ui, &resp);
                    let paint_r = recoil_rect(row_r, press_t, 1.0);
                    let row_ov_r = CornerRadius::same(20);
                    let row_ov_rect = paint_r.shrink2(vec2(6.0, 2.0));
                    paint_state_overlay(
                        ui,
                        row_ov_rect,
                        row_ov_r,
                        &p,
                        hover_t,
                        press_t,
                    );
                    if resp.has_focus() {
                        paint_focus_ring(ui, row_ov_rect, row_ov_r, &p);
                    }

                    let av_center = pos2(paint_r.left() + 38.0, paint_r.center().y);
                    ui.painter().circle_filled(av_center, 18.0, c.color);
                    let initial = c
                        .name
                        .chars()
                        .next()
                        .unwrap_or('?')
                        .to_ascii_uppercase()
                        .to_string();
                    ui.painter().text(
                        av_center,
                        Align2::CENTER_CENTER,
                        initial,
                        FontId::new(15.0, FontFamily::Proportional),
                        contrast_foreground(c.color),
                    );

                    let name_g = ui.painter().layout_no_wrap(
                        c.name.to_owned(),
                        FontId::new(15.5, FontFamily::Proportional),
                        p.text_primary,
                    );
                    let sub_g = ui.painter().layout_no_wrap(
                        c.subtitle.to_owned(),
                        FontId::new(12.5, FontFamily::Proportional),
                        p.text_secondary,
                    );
                    let text_x = av_center.x + 18.0 + 16.0;
                    let block_h = name_g.size().y + 2.0 + sub_g.size().y;
                    let top_y = paint_r.center().y - block_h * 0.5;
                    let name_h = name_g.size().y;
                    ui.painter()
                        .galley(pos2(text_x, top_y), name_g, p.text_primary);
                    ui.painter()
                        .galley(pos2(text_x, top_y + name_h + 2.0), sub_g, p.text_secondary);
                }
                if resp.clicked() {
                    self.toast
                        .show_message(ui.ctx(), format!("Opened profile: {}", c.name), 2.0);
                }
            }
        });
    }

    fn render_rv_apps_tab(&mut self, ui: &mut Ui) {
        let picker_modes = ["List", "CheckBox", "Switch", "Grid"];
        SubTabBar::new("app_picker_modes", &picker_modes, &mut self.app_picker_mode_idx).show(ui);
        ui.add_space(8.0);

        let had_q = !self.app_search.is_empty();
        let (_, back) = TwoUiSearchBar::new(&mut self.app_search)
            .hint("Filter apps (Ctrl+Click / Shift+Click / Right-Click)...")
            .show_back_button(had_q)
            .show(ui);
        if back {
            self.app_search.clear();
        }
        ui.add_space(8.0);

        let filtered_indices: Vec<usize> = {
            let q = self.app_search.trim().to_ascii_lowercase();
            self.apps
                .iter()
                .enumerate()
                .filter(|(_, a)| q.is_empty() || a.name.to_ascii_lowercase().contains(&q))
                .map(|(i, _)| i)
                .collect()
        };

        let entries: Vec<AppPickerEntry<'_>> = filtered_indices
            .iter()
            .map(|&i| {
                let a = &self.apps[i];
                AppPickerEntry::new(a.name, a.package, a.icon)
            })
            .collect();
        let mut sel_buf: Vec<bool> = filtered_indices
            .iter()
            .map(|&i| self.apps[i].selected)
            .collect();

        let mode = match self.app_picker_mode_idx {
            0 => AppPickerMode::List,
            1 => AppPickerMode::CheckBox,
            2 => AppPickerMode::Switch,
            _ => AppPickerMode::Grid,
        };

        let container_rect = ui.clip_rect();
        let main_w = (ui.available_width() - 32.0).max(180.0);
        ui.vertical(|ui| {
            ui.set_width(main_w);
            let resp = TwoUiAppPicker::new("rv_apps_picker", &entries, &mut sel_buf)
                .mode(mode)
                .selector(&mut self.app_selector)
                .search_query(&self.app_search)
                .show(ui);
            if resp.changed {
                for (local_i, &real_i) in filtered_indices.iter().enumerate() {
                    self.apps[real_i].selected = sel_buf[local_i];
                }
            }
            if let Some((local_i, pos)) = resp.secondary_clicked {
                self.app_ctx_target = filtered_indices.get(local_i).copied();
                self.app_ctx_menu.open_at(pos);
            }
            if filtered_indices.is_empty() && !self.app_search.trim().is_empty() {
                ui.add_space(8.0);
                if ui.add(TwoUiButton::outline("Clear filter")).clicked() {
                    self.app_search.clear();
                }
            }
        });

        let scroller_pos = pos2(
            (container_rect.right() - 30.0).max(container_rect.left() + 120.0),
            container_rect.top() + 92.0,
        );
        let section_hint = format!(
            "{} / {} selected",
            MultiSelector::selected_count(&sel_buf),
            entries.len()
        );
        Area::new(Id::unique("rv_apps_fast_scroller_area"))
            .fixed_pos(scroller_pos)
            .movable(false)
            .constrain(false)
            .order(Order::Middle)
            .show(ui.ctx(), |ui| {
                TwoUiFastScroller::new("rv_apps_fs", &mut self.fast_scroll_frac)
                    .visible_ratio(0.32)
                    .height(220.0)
                    .section_label(section_hint)
                    .show(ui);
            });

        let selected_all_flag = MultiSelector::all_selected(&sel_buf);
        let ctx_items = [
            PopupMenuEntry::action("toggle_sel", "Toggle Selection")
                .icon(TwoUiIcon::Check)
                .shortcut("Space"),
            PopupMenuEntry::action("sel_all", "Select All")
                .icon(TwoUiIcon::Apps)
                .checked(selected_all_flag),
            PopupMenuEntry::divider(),
            PopupMenuEntry::action("clear_sel", "Clear All")
                .icon(TwoUiIcon::Close)
                .destructive(true),
        ];
        if let Some(cmd) =
            TwoUiPopupMenu::new("rv_app_ctx", &ctx_items).show(ui.ctx(), &mut self.app_ctx_menu)
        {
            match cmd.as_str() {
                "toggle_sel" => {
                    if let Some(idx) = self.app_ctx_target {
                        self.apps[idx].selected = !self.apps[idx].selected;
                    }
                }
                "sel_all" => {
                    for &idx in &filtered_indices {
                        self.apps[idx].selected = true;
                    }
                }
                "clear_sel" => {
                    for app in &mut self.apps {
                        app.selected = false;
                    }
                }
                _ => {}
            }
        }

        if TwoUiGoToTopButton::new("rv_apps_top", self.show_go_top && entries.len() >= 4)
            .bottom_offset(78.0)
            .right_offset(36.0)
            .show(ui.ctx(), container_rect)
        {
            self.fast_scroll_frac = 0.0;
            self.toast
                .show_message(ui.ctx(), "Scrolled to top", 1.3);
        }

        ui.add_space(72.0);
    }
}
