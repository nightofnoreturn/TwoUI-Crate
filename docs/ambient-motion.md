# Ambient Motion, JSON Clips, Cards & Gradient Text

`egui-twoui` includes a zero-dependency keyframe ambient lighting engine (`AmbientClip`, `AmbientPlayer`), borderless ambient containers (`CardSection::ambient` and `paint_fullscreen`), and native per-vertex gradient text (`TwoUiGradientText`).

All ambient fields render with **zero border outline** (`specular_sheen = 0.0`) by default.

## `AmbientClip` JSON Schema

```json
{
  "name": "Focus Pulse",
  "duration_s": 2.4,
  "loop_mode": "loop",
  "keyframes": [
    {
      "time_s": 0.0,
      "easing": "sine_in_out",
      "specular_sheen": 0.0,
      "orbs": [
        { "x": 0.25, "y": 0.40, "radius": 0.58, "intensity": 0.45, "color": "primary" },
        { "x": 0.75, "y": 0.60, "radius": 0.52, "intensity": 0.38, "color": "secondary" }
      ]
    },
    {
      "time_s": 1.2,
      "easing": "fast_out_slow_in",
      "orbs": [
        { "x": 0.72, "y": 0.35, "radius": 0.68, "intensity": 0.55, "color": "primary" },
        { "x": 0.28, "y": 0.65, "radius": 0.60, "intensity": 0.42, "color": "#4F8CFF" }
      ]
    },
    {
      "time_s": 2.4,
      "easing": "sine_in_out",
      "orbs": [
        { "x": 0.25, "y": 0.40, "radius": 0.58, "intensity": 0.45, "color": "primary" },
        { "x": 0.75, "y": 0.60, "radius": 0.52, "intensity": 0.38, "color": "secondary" }
      ]
    }
  ]
}
```

### Root Fields

| Field | Type | Required | Description |
| :--- | :--- | :---: | :--- |
| `name` | `string` | Yes | Human-readable clip label |
| `duration_s` | `number` | Yes | Total duration in seconds (`>= 0.1`) |
| `loop_mode` | `string` | Yes | `"once"`, `"loop"`, or `"ping_pong"` |
| `keyframes` | `array` | Yes | At least 1 keyframe (automatically sorted by `time_s`) |

### Keyframe Fields

| Field | Type | Required | Default | Description |
| :--- | :--- | :---: | :---: | :--- |
| `time_s` | `number` | Yes | N/A | Keyframe timestamp in `0.0..=duration_s` |
| `easing` | `string` | Yes | N/A | Curve to the next keyframe: `"linear"`, `"sine_out"`, `"sine_in_out"`, `"fast_out_slow_in"`, `"elastic"` |
| `specular_sheen` | `number` | No | `0.0` | Optional rim outline strength (`0.0..=1.0`). Keep `0.0` for borderless rendering |
| `orbs` | `array` | Yes | N/A | Up to 4 orb emitters (extras are truncated) |

### Orb Fields

| Field | Type | Required | Range / Values | Description |
| :--- | :--- | :---: | :--- | :--- |
| `x`, `y` | `number` | Yes | `-0.35..=1.35` | Normalized position (`0.0` = left/top, `1.0` = right/bottom) |
| `radius` | `number` | Yes | `0.08..=1.8` | Radius relative to `rect.width().max(rect.height())` |
| `intensity` | `number` | Yes | `0.0..=1.0` | Orb peak opacity |
| `color` | `string` | Yes | `"primary"`, `"secondary"`, `"tertiary"`, or `"#RRGGBB"` | Semantic palette role or fixed hex color |

The built-in parser has zero external dependencies and expects strict JSON (no trailing commas, no comments, and no `\uXXXX` escapes).

## Authoring Visually in Motion Studio

Run `cargo run -p twoui-showcase`, open **Motion Studio**, pause to drag orbs directly on the stage, adjust keyframes/easings on the timeline, then click **Copy JSON** or **Copy Rust**.

## Fullscreen Background Rendering

Paint ambient lighting across the entire viewport background layer without any rounded card clipping or outline:

```rust
use egui_twoui::prelude::*;

let dark_mode = ui.style().visuals.dark_mode;
let palette = AmbientPalette::from_seed(theme_from_ui(ui).palette.primary);

// Static backdrop:
AmbientBackdrop::from_palette(&palette, AmbientPreset::DualOrbs, dark_mode)
    .paint_fullscreen(ui.ctx());

// Animated clip player:
player.paint_fullscreen(ui.ctx(), &palette, dark_mode);
```

To target a specific sub-region with zero border outline, use `backdrop.paint_background(ui, rect, rounding)` or `player.paint_background(ui, rect, rounding, &palette, dark_mode)`.

## Borderless Ambient Cards

`CardSection` renders with zero border outline by default and accepts either a static backdrop or a live `AmbientPlayer`:

```rust
use egui::Color32;
use egui_twoui::prelude::*;

// Animated ambient card with default card surface fill:
CardSection::new().show_with_ambient(ui, &mut player, &palette, |ui| {
    ui.label("Live ambient card");
});

// Static ambient card with transparent fill:
let backdrop = AmbientBackdrop::from_palette(&palette, AmbientPreset::CardAura, dark_mode);
CardSection::new()
    .fill(Color32::TRANSPARENT)
    .ambient(backdrop)
    .show(ui, |ui| {
        ui.label("Borderless glassless aura");
    });
```

## `AmbientPlayer` Crossfade, Hold & Two-Phase Loops

`AmbientPlayer` preserves the visual frame when transitioning between clips or states:

```rust
use egui_twoui::prelude::*;

let idle_clip = AmbientClip::from_json(include_str!("idle.json")).unwrap();
let active_clip = AmbientClip::from_json(include_str!("active.json")).unwrap();
let mut player = AmbientPlayer::new(idle_clip);

// Smooth crossfade to a new clip (never snaps):
player.crossfade_to(active_clip, 0.28);

// Smooth fade out to an empty field (stops repainting once complete):
player.crossfade_to_idle(0.32);

// Hover ignition: play smoothly to keyframe 1 and stop holding there:
player.play_to_keyframe(1);

// Hover cancelled mid-way: reverse smoothly back to keyframe 0:
player.reverse_to_keyframe(0);

// Jump immediately and hold paused at keyframe 2:
player.hold_at_keyframe(2);

// Two-phase playback: play intro (0 -> 1), then loop segment (1..=2):
player.play_two_phase_loop(1, 2);

// Two-phase playback with ping-pong segment:
player.play_two_phase_ping_pong(1, 2);
```

Check `player.is_animating()` to know whether playback or a crossfade is active.

## Native Per-Vertex Gradient Text

`TwoUiGradientText` colors laid-out glyph vertices directly inside `egui::Galley`, supporting vertical, horizontal, and diagonal multi-stop gradients with no custom shaders:

```rust
use egui::Color32;
use egui_twoui::prelude::*;

ui.add(
    TwoUiGradientText::new("Headline")
        .size(34.0)
        .weight(TwoUiFontWeight::Display)
        .gradient(TextGradient::vertical(
            Color32::from_rgb(0x6C, 0xA8, 0xFF),
            Color32::from_rgb(0xB4, 0x86, 0xFF),
        ))
        .subtle_shadow(true),
);
```

Lower-level helpers are also available for custom layouts: `TextGradient::horizontal`, `TextGradient::diagonal`, `TextGradient::linear(angle_deg, &[...])`, `TextGradient::from_stops`, `apply_gradient_to_galley`, `paint_gradient_galley`, and `paint_gradient_text`.
