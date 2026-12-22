# Components

API catalog across `TwoUI-Crate` workspace crates (available directly via `egui_twoui::prelude::*`).

## Tokens, Ambient & Theming (`egui-twoui-tokens`)

- **Palette & Modes:** `TwoUiMode`, `TwoUiPalette`, `TwoUiEffects`, `detect_system_mode`
- **Themes:** `TwoUiTheme`, `apply_theme`, `install_themes`, `install_themes_with_preference`, `set_effects`, `theme_from_ctx`, `theme_from_ui`
- **Typography:** `TwoUiTypography`, `TwoUiFontWeight`, `install_typography`, `install_custom_font`, `install_custom_variable_font`, `reset_default_fonts`, `has_twoui_fonts`, `font_id`, `font_id_for`
- **Ambient, Harmonizer & Timeline:** `AmbientBackdrop`, `AmbientOrb`, `AmbientPalette`, `AmbientPreset`, `PolarityTone`, `AmbientClip`, `AmbientKeyframe`, `AmbientOrbTrackPoint`, `AmbientEasing`, `AmbientLoopMode`, `AmbientColorRole`, `AmbientPlayer`, `harmonize_accent`, `derive_polarity_tone`, `paint_card_aura`, `paint_reactive_halo`, `paint_ambient_orbs`
- **Motion, Surfaces & Accessibility:** `ElevationTier`, `elevation_shadow`, `concentric_radius`, `paint_floating_capsule`, `paint_frosted_surface`, `show_frosted_frame`, `paint_focus_ring`, `apply_interactive_cursor`, `contrast_foreground`, `enable_backdrop_blur`, `set_backdrop_blur_enabled`, `is_backdrop_blur_enabled`, `cubic_bezier`, `ease_fast_out_slow_in`, `ease_sine_out_70`, `ease_sine_out_80`, `ease_sine_in_out_80`, `ease_release`, `animate_toggle`, `animate_toggle_ctx`

## Icons (`egui-twoui-icons`)

- `TwoUiIcon`: resolution-independent SVG icon enum rasterized on demand via `resvg` with `outlined()`, `filled()`, `for_state()`, and `paint_for_state()`

## Widgets (`egui-twoui-widgets`)

- **Buttons & Capsules:** `TwoUiButton`, `TwoUiButtonStyle`, `TwoUiIconButton`, `TwoUiChip`, `TwoUiChipGroup`, `TwoUiButtonToggleGroup`, `TwoUiSplitButton`, `TwoUiToggleButton`, `TwoUiSwitchBar`, `TwoUiDividerButtonLayout`, `DividerButtonItem`, `TwoUiOverflowRow`
- **Cards & Lists:** `SectionHeader`, `CardSection`, `CardItem`, `SwitchItem`, `CheckBoxItem`, `RadioItem`, `HorizontalRadioGroup`, `ExpandableCard`, `SuggestionCard`, `TipsCard`, `RelativeLinksCard`, `TwoUiPreferenceCaption`, `paint_divider`, `DividerInset`
- **Selection Controls:** `TwoUiSwitch`, `TwoUiCheckBox`, `TwoUiRadioButton`, `TwoUiRatingBar`, `paint_badge`
- **Inputs & Search:** `TwoUiSearchBar`, `TwoUiTextField`, `TwoUiAutoComplete`, `TwoUiDropdown`, `SearchHighlighter`
- **SeekBars & Progress:** `TwoUiSeekBar`, `TwoUiSeekBarPlus`, `TwoUiSeekBarPro`, `TwoUiRangeSlider`, `SeekBarMode`, `TwoUiProgressBar`, `TwoUiSpinner`, `TwoUiLoadingIndicator`, `SpinnerSize`
- **Pickers & QR:** `TwoUiDatePicker`, `DatePickerMode`, `TwoUiDateRangePicker`, `TwoUiTimePicker`, `TwoUiSleepTimePicker`, `TwoUiNumberPicker`, `TwoUiColorPicker`, `TwoUiQrCode` (requires `qrcode` feature)
- **Tabs & Extras:** `SubTabBar`, `MainTabBar`, `BottomNavBar`, `BottomNavItem`, `BottomNavOverflowItem`, `TwoUiActionModeBar`, `TwoUiAppPicker`, `MultiSelector`, `TwoUiIndexScroll`, `TwoUiFastScroller`, `TwoUiGoToTopButton`, `TwoUiPageIndicator`, `TwoUiSnackBarState`

## Layouts & Overlays (`egui-twoui-layouts`)

- **Scaffold & Navigation:** `TwoUiScaffold`, `ScaffoldNavButton`, `ScaffoldResponse`, `TwoUiDrawer`, `DrawerEntry`, `TwoUiNavigationRail`, `ResponsivePaneLayout`, `FloatingPaneLayout`, `TwoUiFloatingToolbar`, `show_bottom_floating_bar`, `apply_borderless_window_resize`
- **Dialogs, Popovers & Sheets:** `TwoUiDialog`, `TwoUiSuggestiveDialog`, `TwoUiGridMenuDialog`, `TwoUiProgressDialog`, `TwoUiBottomSheet`, `TwoUiSideSheet`, `TwoUiPopOver`, `TwoUiPopupMenu`, `TwoUiContextMenuState`, `TwoUiTipPopup`, `TwoUiTooltip`, `TwoUiToastState`, `DialogAction`, `ViewPagerAppBar`, `show_color_picker_dialog`
- **Preferences & App Info:** `ListPreferenceItem`, `MultiSelectItem`, `EditTextItem`, `SeekBarItem`, `ColorPickerItem`, `AppInfoView`, `AppUpdateState`
