# Changelog

All notable changes to `TwoUI-Crate` are documented here.

## [0.1.4] - 2026-12-27

### Added
- **Opt-in Drawer Backdrop & Card Fill**: Added `TwoUiDrawer::transparent_backdrop(bool)` (default `false`) and `TwoUiDrawer::card_fill(Color32)` (default `None`) so fullscreen ambient backgrounds flow seamlessly behind the `10dp` inset and `22dp` rounded drawer card with optional translucent surface tinting.

## [0.1.3] - 2026-12-27

### Fixed
- **Floating Title Pill Deadlock**: Fixed a re-entrant `Context` `RwLock` deadlock in `TwoUiScaffold` when clicking the floating title pill by reading `ui.input(|i| i.time)` before acquiring `ui.ctx().data_mut(...)`.

## [0.1.2] - 2026-12-27

### Added
- **Opt-in Floating Pill Header Mode**: Added `ScaffoldHeaderStyle` (`Standard` default, `FloatingPills` opt-in) to `TwoUiScaffold` along with `.header_style(...)`, `.title_pill_tooltip(...)`, `.scroll_to_top_on_title_click(...)`, and `ScaffoldResponse::title_clicked`. `FloatingPills` keeps `header_bar_vis` at `0.0` at all scroll positions so full-page ambient backgrounds stay unobstructed, renders an interactive frosted title pill next to the nav button once scrolled, and smoothly scrolls back to `y = 0.0` when clicked (cancelling immediately on manual scroll input or forced scrollbar drag).
- **Standalone Windows Release Binary**: Updated `.github/workflows/release.yml` to attach `twoui-showcase-windows-x86_64.exe` directly without wrapping it in a `.zip` archive.

## [0.1.1] - 2026-12-27

### Added
- **Fullscreen & Borderless Ambient API**: Added `AmbientBackdrop::to_shapes`, `paint_background`, `paint_fullscreen`, `paint_fullscreen_rect`, plus `AmbientPlayer::paint_background` and `paint_fullscreen` for painting ambient lighting across cards or the full viewport background layer with zero border outline. CPU radial mesh fallback now clips triangles directly against `rect`.
- **`AmbientPlayer` Transitions & Hold Controls**: Added `AmbientPlaybackMode`, `AmbientClip::idle`, `AmbientClip::sample_unwrapped`, `AmbientPlayer::is_animating`, `crossfade_to`, `crossfade_to_idle`, `play_to_time`, `play_to_keyframe`, `reverse_to_keyframe`, `hold_at_keyframe`, `play_two_phase_loop`, `play_two_phase_ping_pong`, `step_dt`, `advance_ctx`, and `sample_current`.
- **Ambient `CardSection`**: Added `CardSection::ambient` and `CardSection::show_with_ambient` with zero border outline by default.
- **Native Gradient Text**: Added `gradient_text` module (`GradientStop`, `TextGradient`, `TextShadow`, `TwoUiGradientText`, `apply_gradient_to_galley`, `paint_gradient_galley`, `paint_gradient_text`) coloring laid-out glyph vertices directly without custom shaders.
- **Documentation**: Added `docs/ambient-motion.md` covering the `AmbientClip` JSON schema, fullscreen/card rendering, player transitions, and gradient text.

### Changed
- Changed default `specular_sheen` from non-zero values to `0.0` across `AmbientBackdrop::from_palette`, `AmbientBackdrop::from_orbs`, all built-in `AmbientClip` presets, and omitted fields in `AmbientClip::from_json`.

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
