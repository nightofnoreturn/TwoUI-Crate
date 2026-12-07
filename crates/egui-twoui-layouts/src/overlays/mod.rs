//! Modal dialogs, context menus, anchored popovers, hover tooltips, bottom sheets, and toast
//! overlays.

mod bottom_sheet;
mod dialog;
mod extra_dialogs;
mod picker_dialog;
mod popover_tooltip;
mod popup_menu;
mod preference_items;
mod suggestive_dialog;
mod tip_toast;

pub use bottom_sheet::TwoUiBottomSheet;
pub use dialog::TwoUiDialog;
pub use extra_dialogs::{
    GridMenuItem, ProgressDialogStyle, TwoUiGridMenuDialog, TwoUiProgressDialog,
};
pub use picker_dialog::{
    format_minutes_of_day, show_color_picker_dialog, show_date_picker_dialog,
    show_sleep_picker_dialog, show_time_picker_dialog, TwoUiStartEndTimeDialog,
};
pub use popover_tooltip::{compute_popover_pos, PopOverPosition, TwoUiPopOver, TwoUiTooltip};
pub use popup_menu::{clamp_popup_pos, PopupMenuEntry, TwoUiContextMenuState, TwoUiPopupMenu};
pub use preference_items::{
    summarize_multi_select, ColorPickerItem, EditTextItem, ListPreferenceItem, MultiSelectItem,
    SeekBarItem,
};
pub use suggestive_dialog::TwoUiSuggestiveDialog;
pub use tip_toast::{TwoUiTipPopup, TwoUiToastState};

/// Action button specification for [`TwoUiDialog`] and [`TwoUiSuggestiveDialog`].
#[derive(Debug, Clone)]
pub struct DialogAction<'a> {
    pub label: &'a str,
    pub destructive: bool,
    pub primary: bool,
}

impl<'a> DialogAction<'a> {
    pub fn cancel(label: &'a str) -> Self {
        Self {
            label,
            destructive: false,
            primary: false,
        }
    }

    pub fn primary(label: &'a str) -> Self {
        Self {
            label,
            destructive: false,
            primary: true,
        }
    }

    pub fn destructive(label: &'a str) -> Self {
        Self {
            label,
            destructive: true,
            primary: false,
        }
    }
}
