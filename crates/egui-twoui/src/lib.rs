//! Modular UI component library for `egui`.
//!
//! Combines the workspace crates behind feature flags:
//! - `egui-twoui-tokens` (`tokens`, `theme`, `palette`, `system_mode`, `feedback`, `typography`)
//! - `egui-twoui-icons` (`icons`, `TwoUiIcon`, behind feature `icons`)
//! - `egui-twoui-widgets` (`widgets`, `ext`, behind feature `widgets` + `qrcode`)
//! - `egui-twoui-layouts` (`layouts`, behind feature `layouts`)

#[cfg(feature = "widgets")]
pub mod ext;

pub use egui_twoui_tokens::{
    ambient, backdrop_blur, feedback, gradient_text, motion, palette, system_mode, tokens,
    typography,
};

/// Merged theme, palette, and system dark/light detection exports.
pub mod theme {
    pub use egui_twoui_tokens::palette::*;
    pub use egui_twoui_tokens::system_mode::*;
    pub use egui_twoui_tokens::theme::*;
}

#[cfg(feature = "icons")]
pub use egui_twoui_icons as icons;

#[cfg(feature = "widgets")]
pub use egui_twoui_widgets as widgets;

#[cfg(feature = "layouts")]
pub use egui_twoui_layouts as layouts;
#[cfg(feature = "layouts")]
pub use egui_twoui_layouts::ScaffoldHeaderStyle;

#[cfg(feature = "widgets")]
pub use ext::TwoUiExt;

#[cfg(feature = "icons")]
pub use egui_twoui_icons::TwoUiIcon;

pub use egui_twoui_tokens::{
    animate_presence, animate_presence_ctx, animate_spring, animate_spring_2d,
    animate_spring_2d_ctx, animate_spring_ctx, animate_toggle, animate_toggle_ctx,
    apply_gradient_to_galley, apply_interactive_cursor, apply_theme, color32_to_hsb,
    concentric_radius, contrast_foreground, cubic_bezier, derive_polarity_tone, detect_system_mode,
    ease_elastic, ease_elastic_40, ease_elastic_50, ease_fast_out_slow_in, ease_release,
    ease_sine_in_out_70, ease_sine_in_out_80, ease_sine_in_out_90, ease_sine_out_33,
    ease_sine_out_70, ease_sine_out_80, elevation_shadow, enable_backdrop_blur, font_id,
    font_id_for, harmonize_accent, has_twoui_fonts, hsb_to_color32, hsb_to_rgb,
    install_custom_font, install_custom_variable_font, install_themes,
    install_themes_with_preference, is_backdrop_blur_enabled, paint_ambient_orbs,
    paint_card_aura, paint_floating_capsule, paint_focus_ring, paint_frosted_surface,
    paint_frosted_surface_elevated, paint_gradient_galley, paint_gradient_text,
    paint_optional_frosted_surface, paint_reactive_halo, paint_touch_ripple, reset_default_fonts,
    rgb_to_hsb, set_backdrop_blur_enabled, set_effects, set_show_button_shapes,
    show_frosted_frame, show_optional_frosted_frame, theme_from_ctx, theme_from_ui,
    AmbientBackdrop, AmbientClip, AmbientColorRole, AmbientEasing, AmbientKeyframe,
    AmbientLoopMode, AmbientOrb, AmbientOrbTrackPoint, AmbientPalette, AmbientPlaybackMode,
    AmbientPlayer, AmbientPreset, ElevationTier, GradientStop, HsbColor, PolarityTone,
    PresenceState, Spring1D, Spring2D, SpringConfig, TextGradient, TextShadow, TwoUiEffects,
    TwoUiFontWeight, TwoUiGradientText, TwoUiMode, TwoUiPalette, TwoUiTheme, TwoUiTypography,
};
#[cfg(feature = "font")]
pub use egui_twoui_tokens::install_typography;

/// Convenient re-exports for applications using `egui-twoui`.
pub mod prelude {
    pub use crate::ambient::{
        color32_to_hsb, derive_polarity_tone, harmonize_accent, hsb_to_color32, hsb_to_rgb,
        paint_ambient_orbs, paint_card_aura, paint_reactive_halo, rgb_to_hsb, AmbientBackdrop,
        AmbientClip, AmbientColorRole, AmbientEasing, AmbientKeyframe, AmbientLoopMode, AmbientOrb,
        AmbientOrbTrackPoint, AmbientPalette, AmbientPlaybackMode, AmbientPlayer, AmbientPreset,
        HsbColor, PolarityTone,
    };
    pub use crate::gradient_text::{
        apply_gradient_to_galley, paint_gradient_galley, paint_gradient_text, GradientStop,
        TextGradient, TextShadow, TwoUiGradientText,
    };
    pub use crate::backdrop_blur::{
        enable_backdrop_blur, is_backdrop_blur_enabled, set_backdrop_blur_enabled,
    };
    pub use crate::feedback::{
        apply_interactive_cursor, concentric_radius, contrast_foreground, elevation_shadow,
        paint_floating_capsule, paint_focus_ring, paint_frosted_surface,
        paint_frosted_surface_elevated, paint_optional_frosted_surface, paint_touch_ripple,
        show_frosted_frame, show_optional_frosted_frame, ElevationTier,
    };
    pub use crate::motion::{
        animate_presence, animate_presence_ctx, animate_spring, animate_spring_2d,
        animate_spring_2d_ctx, animate_spring_ctx, animate_toggle, animate_toggle_ctx,
        cubic_bezier, ease_elastic, ease_elastic_40, ease_elastic_50, ease_fast_out_slow_in,
        ease_release, ease_sine_in_out_70, ease_sine_in_out_80, ease_sine_in_out_90,
        ease_sine_out_33, ease_sine_out_70, ease_sine_out_80, PresenceState, Spring1D, Spring2D,
        SpringConfig,
    };
    pub use crate::theme::{
        apply_theme, detect_system_mode, install_themes, install_themes_with_preference,
        set_effects, set_show_button_shapes, theme_from_ctx, theme_from_ui, TwoUiEffects,
        TwoUiMode, TwoUiPalette, TwoUiTheme,
    };
    pub use crate::typography::{
        font_id, font_id_for, has_twoui_fonts, install_custom_font, install_custom_variable_font,
        reset_default_fonts, TwoUiFontWeight, TwoUiTypography,
    };
    #[cfg(feature = "font")]
    pub use crate::typography::install_typography;
    #[cfg(feature = "icons")]
    pub use crate::icons::TwoUiIcon;
    #[cfg(feature = "widgets")]
    pub use crate::ext::TwoUiExt;
    #[cfg(feature = "widgets")]
    pub use crate::widgets::{
        apply_range_click, clamp_page_index, clamp_range_values, color32_to_hsva,
        compute_visible_count, days_in_month, filter_suggestions, hsva_to_color32, is_leap_year,
        morph_radius_at, paint_badge, paint_divider, snap_rating, thumb_geometry,
        weekday_sunday0, AppPickerEntry, AppPickerMode, AppPickerResponse, BottomNavBar,
        BottomNavItem, BottomNavOverflowItem, BottomTipView, CardItem, CardSection, CheckBoxItem,
        ChipGroupItem, ChipGroupResponse, DatePickerMode, DividerButtonItem, DividerInset,
        ExpandableCard, HorizontalRadioGroup, HorizontalRadioItem, MainTabBar, MultiSelector,
        OnboardingTipsItem, OverflowActionItem, PageIndicatorSize, RadioItem, RelativeLinksCard,
        SearchHighlighter, SectionHeader, SeekBarMode, SpinnerSize, SplitMenuItem, SubTabBar,
        SubTabStyle, SuggestionCard, SwitchItem, TipsCard, ToggleGroupItem, TwoUiActionModeBar,
        TwoUiAppPicker, TwoUiAutoComplete, TwoUiAutoCompleteResponse, TwoUiButton,
        TwoUiButtonStyle, TwoUiButtonToggleGroup, TwoUiCheckBox, TwoUiChip, TwoUiChipGroup,
        TwoUiColorPicker, TwoUiDate, TwoUiDatePicker, TwoUiDateRangePicker,
        TwoUiDividerButtonLayout, TwoUiDropdown, TwoUiFastScroller, TwoUiGoToTopButton,
        TwoUiIconButton, TwoUiIndexScroll, TwoUiLoadingIndicator, TwoUiNumberPicker,
        TwoUiOverflowRow, TwoUiPageIndicator, TwoUiPreferenceCaption, TwoUiProgressBar,
        TwoUiRadioButton, TwoUiRangeSlider, TwoUiRatingBar, TwoUiSearchBar, TwoUiSeekBar,
        TwoUiSeekBarPlus, TwoUiSeekBarPro, TwoUiSleepTimePicker, TwoUiSnackBarState,
        TwoUiSpinner, TwoUiSplitButton, TwoUiSplitButtonResponse, TwoUiSwitch, TwoUiSwitchBar,
        TwoUiTextField, TwoUiTextFieldResponse, TwoUiTimePicker, TwoUiToggleButton,
    };
    #[cfg(all(feature = "widgets", feature = "qrcode"))]
    pub use crate::widgets::TwoUiQrCode;
    #[cfg(feature = "layouts")]
    pub use crate::layouts::{
        apply_borderless_window_resize, clamp_popup_pos, compute_pane_widths,
        compute_popover_pos, detect_predock_zone, format_minutes_of_day, show_bottom_floating_bar,
        show_color_picker_dialog, show_date_picker_dialog, show_sleep_picker_dialog,
        show_time_picker_dialog, summarize_multi_select, AppInfoView, AppUpdateState,
        ColorPickerItem, DialogAction, DrawerEntry, EditTextItem, FloatingPaneLayout,
        FloatingPaneMode, FloatingPaneState, FloatingToolbarItem, GridMenuItem, ListPreferenceItem,
        MultiSelectItem, NavRailItem, PopOverPosition, PopupMenuEntry, ProgressDialogStyle,
        ResponsivePaneLayout, ScaffoldHeaderStyle, ScaffoldNavButton, ScaffoldResponse,
        SeekBarItem, SideSheetEdge,
        SuggestAppBar, SuggestAppBarModel, SuggestAppBarResponse, TwoUiBottomSheet,
        TwoUiContextMenuState, TwoUiDialog, TwoUiDrawer, TwoUiFloatingToolbar, TwoUiGridMenuDialog,
        TwoUiNavigationRail, TwoUiPopOver, TwoUiPopupMenu, TwoUiProgressDialog, TwoUiScaffold,
        TwoUiSideSheet, TwoUiStartEndTimeDialog, TwoUiSuggestiveDialog, TwoUiTipPopup,
        TwoUiToastState, TwoUiTooltip, ViewPagerAppBar, ViewPagerAppBarResponse,
    };
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use egui::{Color32, Context};

    #[test]
    fn facade_prelude_installs_themes_without_optional_features() {
        let ctx = Context::default();
        let custom = Color32::from_rgb(0x11, 0xA8, 0x5F);

        install_themes(&ctx, Some(custom), TwoUiMode::Dark);
        let dark = theme_from_ctx(&ctx);
        assert!(dark.mode.is_dark());
        assert_eq!(dark.palette.primary, custom);
    }
}
