//! Extra utilities: app picker & desktop multi-selection, sticky A–Z index rail, fast scroller,
//! go-to-top button, ActionMode bar, and floating SnackBar.

mod action_mode;
mod app_picker;
mod fast_scroller;
mod index_scroll;
mod snackbar;

pub use action_mode::TwoUiActionModeBar;
pub use app_picker::{
    AppPickerEntry, AppPickerMode, AppPickerResponse, MultiSelector, TwoUiAppPicker,
};
pub use fast_scroller::{thumb_geometry, TwoUiFastScroller, TwoUiGoToTopButton};
pub use index_scroll::TwoUiIndexScroll;
pub use snackbar::TwoUiSnackBarState;
