# Changelog

All notable changes to `TwoUI-Crate` are documented here.

## [0.1.0] - 2026-12-24

Initial tagged release targeting `egui 0.38` for direct git dependency consumption and desktop showcase binaries.

### Added
- **`egui-twoui-tokens`**: Light and dark semantic palettes (`TwoUiPalette`, `TwoUiMode`, `TwoUiEffects`), variable typography (`RobotoFlex`), easing/spring motion curves, GPU backdrop blur (`blur` feature), accessibility/contrast helpers (`paint_focus_ring`, `apply_interactive_cursor`, `contrast_foreground`), perceptual HSB color harmonizer (`harmonize_accent`, `derive_polarity_tone`), pure-Rust image palette extractor (`AmbientPalette`), opt-in ambient renderer (`AmbientBackdrop`, `paint_card_aura`, `paint_reactive_halo`), and zero-dependency keyframe timeline engine (`AmbientClip`, `AmbientKeyframe`, `AmbientPlayer`, JSON import/export, and Rust snippet generation).
- **`egui-twoui-icons`**: Bundled SVG vector icon catalog (`TwoUiIcon`) rasterized on demand via `resvg` with paired outlined/filled state variants (`for_state`, `paint_for_state`).
- **`egui-twoui-widgets`**: Pill/icon/split/toggle buttons, chips and chip groups, cards and list rows, switches/checkboxes/radios, ratings, text fields, autocomplete, dropdowns, search bars, standard/plus/pro seekbars, range sliders, progress indicators, date/time/sleep/number/color pickers, QR code widget (`qrcode` feature), tabs, bottom navigation capsule, app picker, fast scroller, and index scroller.
- **`egui-twoui-layouts`**: Collapsing AppBar scaffold, adaptive drawer (`TwoUiDrawer`), navigation rail, responsive split pane, floating pane, floating toolbar, side sheet, bottom sheet, dialogs, popovers, context menus, tooltips, toasts, preference rows, and AppInfo view.
- **`egui-twoui`**: Facade crate re-exporting all workspace modules behind feature flags plus `egui_twoui::prelude::*`.
- **`twoui-showcase`**: Interactive desktop showcase including **Ambient Engine** (procedural wallpapers, drag-and-drop image extraction, raw vs harmonized swatches, draggable orbs, reactive keypad) and **Motion Studio** (preset animations, timeline scrubber, keyframe/orb inspector, Copy JSON / Copy Rust, and live JSON import).

### Changed
- Upgraded workspace dependencies from `egui 0.37.0` to `egui 0.38` (`egui`, `eframe`, `egui_glow`) and updated `ColorImage` reads to use public accessor methods (`width()`, `height()`, `as_raw()`).
