//! Global modal dialogs, bottom sheets, tip popup, snackbar, and toast rendering.

use egui::Ui;
use egui_twoui::prelude::*;

use crate::app::ShowcaseApp;

impl ShowcaseApp {
    pub(crate) fn render_dialogs(&mut self, ui: &Ui, theme: &TwoUiTheme) {
        let ctx = ui.ctx();

        if let Some(chosen) = show_color_picker_dialog(
            ctx,
            "accent_color_dlg",
            &mut self.color_dialog_open,
            &mut self.custom_accent,
            &mut self.color_dialog_draft,
        ) {
            self.custom_accent = chosen;
            self.sync_theme(ctx);
        }

        let mut picked_date = TwoUiDate::new(self.date_year, self.date_month, self.date_day);
        if show_date_picker_dialog(
            ctx,
            "date_picker_dlg",
            &mut self.date_dialog_open,
            &mut picked_date,
            DatePickerMode::Calendar,
        ) {
            self.date_year = picked_date.year;
            self.date_month = picked_date.month;
            self.date_day = picked_date.day;
            self.toast
                .show_message(ctx, format!("Date set to {picked_date}"), 1.8);
        }

        if show_time_picker_dialog(
            ctx,
            "time_picker_dlg",
            &mut self.time_dialog_open,
            &mut self.time_hour,
            &mut self.time_min,
            self.time_24h,
        ) {
            self.toast.show_message(
                ctx,
                format!("Time set to {:02}:{:02}", self.time_hour, self.time_min),
                1.8,
            );
        }

        if show_sleep_picker_dialog(
            ctx,
            "sleep_picker_dlg",
            &mut self.sleep_dialog_open,
            &mut self.bedtime_min,
            &mut self.wakeup_min,
            self.time_24h,
        ) {
            self.toast.show_message(
                ctx,
                format!(
                    "Schedule {} - {}",
                    format_minutes_of_day(self.bedtime_min, self.time_24h),
                    format_minutes_of_day(self.wakeup_min, self.time_24h)
                ),
                1.8,
            );
        }

        if let Some((s_min, e_min)) = TwoUiStartEndTimeDialog::new("start_end_time_dlg")
            .is_24_hour(self.time_24h)
            .show(
                ctx,
                &mut self.start_end_dlg_open,
                &mut self.start_min,
                &mut self.end_min,
            )
        {
            self.toast.show_message(
                ctx,
                format!(
                    "Range: {} -> {}",
                    format_minutes_of_day(s_min, self.time_24h),
                    format_minutes_of_day(e_min, self.time_24h)
                ),
                1.8,
            );
        }

        let grid_items = [
            GridMenuItem::new("Share", TwoUiIcon::Share).tooltip("Share workspace"),
            GridMenuItem::new("Edit", TwoUiIcon::Edit).badge("N"),
            GridMenuItem::new("Filter", TwoUiIcon::Filter),
            GridMenuItem::new("Star", TwoUiIcon::Star),
            GridMenuItem::new("QR Code", TwoUiIcon::QrCode),
            GridMenuItem::new("Settings", TwoUiIcon::Settings),
        ];
        if let Some(gm_idx) = TwoUiGridMenuDialog::new("demo_grid_menu", &grid_items)
            .title("Quick Actions")
            .show(ctx, &mut self.grid_menu_open)
        {
            self.toast.show_message(
                ctx,
                format!("GridMenu: {}", grid_items[gm_idx].label),
                1.8,
            );
        }

        if let Some(until) = self.progress_dlg_until {
            let now = ctx.input(|i| i.time);
            if now >= until {
                self.progress_dlg_open = false;
                self.progress_dlg_until = None;
            } else {
                ctx.request_repaint();
            }
        }
        let prog_frac = self.progress_dlg_until.map(|until| {
            let now = ctx.input(|i| i.time);
            (1.0 - ((until - now) / 2.5)).clamp(0.0, 1.0) as f32
        });
        if TwoUiProgressDialog::new("demo_progress_dlg", "Syncing workspace preferences...")
            .title("Please wait")
            .style(ProgressDialogStyle::Horizontal)
            .progress(prog_frac)
            .count_label("2 / 3 steps")
            .cancel_label("Cancel")
            .show(ctx, &mut self.progress_dlg_open)
        {
            self.progress_dlg_until = None;
            self.toast.show_message(ctx, "Sync cancelled", 1.6);
        }

        TwoUiPopOver::new("demo_popover")
            .position(PopOverPosition::BottomCenter)
            .show(ctx, self.popover_anchor, &mut self.popover_open, |ui| {
                ui.label("Anchored borderless frosted PopOver!");
                ui.add_space(6.0);
                ui.add(CardItem::new("Desktop Settings").icon(TwoUiIcon::Settings));
            });

        let ctx_entries = [
            PopupMenuEntry::action("copy", "Copy Link")
                .icon(TwoUiIcon::Copy)
                .shortcut("Ctrl+C"),
            PopupMenuEntry::action("edit", "Rename")
                .icon(TwoUiIcon::Edit)
                .shortcut("F2"),
            PopupMenuEntry::submenu(
                "Export As",
                vec![
                    PopupMenuEntry::action("exp_svg", "Vector SVG"),
                    PopupMenuEntry::action("exp_png", "Raster PNG"),
                    PopupMenuEntry::action("exp_json", "Theme JSON"),
                ],
            )
            .icon(TwoUiIcon::Share),
            PopupMenuEntry::divider(),
            PopupMenuEntry::action("delete", "Delete")
                .icon(TwoUiIcon::Delete)
                .shortcut("Del")
                .destructive(true),
        ];
        if let Some(cmd) = TwoUiPopupMenu::new("widgets_ctx_menu", &ctx_entries).show(ctx, &mut self.ctx_menu) {
            self.toast.show_message(ctx, format!("Menu action: {cmd}"), 1.8);
        }

        if let Some(action_idx) = TwoUiDialog::new("demo_dialog", "Reset Settings?")
            .body("Modal dialog with rounded corners, pill buttons, and optional checkbox.")
            .single_choice_option(&mut self.dialog_dont_show_again, "Don't ask again")
            .action(DialogAction::cancel("Cancel"))
            .action(DialogAction::destructive("Reset"))
            .action(DialogAction::primary("Confirm"))
            .show(ctx, &mut self.dialog_open, |_ui| {})
        {
            let label = ["Cancel", "Reset", "Confirm"][action_idx];
            self.toast.show_message(ctx, format!("Dialog: {label}"), 1.8);
        }

        if let Some(action_idx) = TwoUiSuggestiveDialog::new(
            "demo_suggestive_dlg",
            "Floating Navigation",
            "Enable floating capsules and translucent toolbar pills across pages.",
        )
        .icon(TwoUiIcon::Star)
        .action(DialogAction::cancel("Not now"))
        .action(DialogAction::primary("Turn on"))
        .show(ctx, &mut self.suggestive_dialog_open)
        {
            let label = ["Not now", "Turn on"][action_idx];
            self.toast
                .show_message(ctx, format!("SuggestiveDialog: {label}"), 1.8);
        }

        TwoUiBottomSheet::new("demo_bottom_sheet", "Bottom Sheet").show(
            ctx,
            &mut self.bottom_sheet_open,
            |ui| {
                ui.label("Anchored bottom sheet with top rounded corners and drag handle.");
                ui.add_space(12.0);
                CardSection::new()
                    .fill(theme.palette.surface_container)
                    .show(ui, |ui| {
                        ui.add(CardItem::new("Share QR").icon(TwoUiIcon::Share));
                        ui.add(CardItem::new("Download").icon(TwoUiIcon::Download).top_divider(true));
                    });
            },
        );

        TwoUiBottomSheet::new("licenses_sheet", "Open Source Licenses").show(
            ctx,
            &mut self.licenses_sheet_open,
            |ui| {
                CardSection::new()
                    .fill(theme.palette.surface_container)
                    .show(ui, |ui| {
                        ui.add(CardItem::new("egui & eframe 0.37.0").summary("MIT / Apache-2.0"));
                        ui.add(CardItem::new("resvg 0.50.0").summary("MPL-2.0").top_divider(true));
                        ui.add(CardItem::new("qrcode 0.14.1").summary("MIT / Apache-2.0").top_divider(true));
                        ui.add(CardItem::new("Roboto Flex").summary("SIL OFL 1.1").top_divider(true));
                        ui.add(CardItem::new("Vector Icons").summary("MIT").top_divider(true));
                    });
            },
        );

        if TwoUiTipPopup::new("demo_tip_popup", "TipPopup floats with an action button!")
            .action("OK")
            .show(ctx, self.tip_anchor, &mut self.tip_popup_open)
        {
            self.toast.show_message(ctx, "TipPopup acknowledged!", 1.8);
        }

        if self.snackbar.render(ctx, ctx.content_rect()) {
            self.toast.show_message(ctx, "Action undone!", 1.8);
        }

        let content_bounds = ctx.content_rect();
        TwoUiSideSheet::new("demo_side_sheet", "Inspector SideSheet")
            .edge(SideSheetEdge::Right)
            .width(340.0)
            .show(ctx, &mut self.side_sheet_open, |ui| {
                ui.add(
                    OnboardingTipsItem::new("Desktop SideSheet")
                        .icon(TwoUiIcon::Apps)
                        .summary("Frosted right-edge panel with smooth slide enter/exit, backdrop scrim, and Esc dismiss."),
                );
                ui.add_space(8.0);
                CardSection::new()
                    .fill(theme.palette.surface_container)
                    .show(ui, |ui| {
                        SwitchItem::new(&mut self.dark_mode, "Dark Theme").show(ui);
                        ui.add(CheckBoxItem::new(&mut self.card_check_val, "Pin Inspector").top_divider(true));
                    });
            });

        FloatingPaneLayout::new("demo_floating_pane", &mut self.floating_pane)
            .title("Floating Pane")
            .show(ctx, content_bounds, |ui| {
                ui.label("Switch between Floating, Side, or Bottom modes — or drag near right/bottom edges to dock.");
                ui.add_space(8.0);
                CardSection::new()
                    .fill(theme.palette.surface_container)
                    .show(ui, |ui| {
                        ui.add(CardItem::new("Floating Mode").icon(TwoUiIcon::Apps));
                        ui.add(
                            CardItem::new("Resize Corner")
                                .summary("Drag bottom-right grip when floating")
                                .top_divider(true),
                        );
                    });
            });

        self.toast.ui(ui);
    }
}
