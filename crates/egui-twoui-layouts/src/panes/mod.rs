//! Wide-screen adaptive pane layouts, dockable floating panes, navigation rail, side sheets, and
//! floating toolbars.

mod floating_pane;
mod navigation_shell;
mod responsive_pane;

pub use floating_pane::{
    detect_predock_zone, FloatingPaneLayout, FloatingPaneMode, FloatingPaneState,
};
pub use navigation_shell::{
    FloatingToolbarItem, NavRailItem, SideSheetEdge, TwoUiFloatingToolbar, TwoUiNavigationRail,
    TwoUiSideSheet,
};
pub use responsive_pane::{compute_pane_widths, ResponsivePaneLayout};