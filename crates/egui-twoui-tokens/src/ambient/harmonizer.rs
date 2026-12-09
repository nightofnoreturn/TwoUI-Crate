//! Perceptual HSB color harmonization and light/dark polarity derivation.
//!
//! Keeps vivid accents legible and cohesive against both near-black dark surfaces
//! and high-key light surfaces without washed pastels or harsh neon spikes.

use egui::Color32;

/// Normalized Hue-Saturation-Brightness triplet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HsbColor {
    /// Hue in degrees `[0.0, 360.0)`.
    pub h: f32,
    /// Saturation in `[0.0, 1.0]`.
    pub s: f32,
    /// Brightness in `[0.0, 1.0]`.
    pub b: f32,
}

impl HsbColor {
    /// Creates a normalized HSB triplet, wrapping hue into `[0.0, 360.0)`.
    #[must_use]
    pub fn new(h: f32, s: f32, b: f32) -> Self {
        Self {
            h: h.rem_euclid(360.0),
            s: s.clamp(0.0, 1.0),
            b: b.clamp(0.0, 1.0),
        }
    }

    /// Converts this HSB color back into an opaque or alpha-tagged `Color32`.
    #[must_use]
    pub fn to_color32(self, alpha: u8) -> Color32 {
        hsb_to_color32(self.h, self.s, self.b, alpha)
    }
}

/// Polarity-adapted color set derived from a harmonized seed color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolarityTone {
    /// Harmonized base color.
    pub base: Color32,
    /// Lifted primary tone tuned for dark surfaces.
    pub primary_dark: Color32,
    /// Deepened primary tone tuned for light surfaces.
    pub primary_light: Color32,
    /// Moody low-luminance ambient wash for dark surfaces.
    pub deep_wash_dark: Color32,
    /// Soft high-key ambient wash for light surfaces.
    pub soft_wash_light: Color32,
    /// Subtle surface accent tint for dark cards.
    pub tint_surface_dark: Color32,
    /// Subtle surface accent tint for light cards.
    pub tint_surface_light: Color32,
}

/// Converts normalized linear-range RGB channels (`0.0..=1.0`) to `(h, s, b)`.
#[must_use]
pub fn rgb_to_hsb(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let r = r.clamp(0.0, 1.0);
    let g = g.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };

    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), max.clamp(0.0, 1.0))
}

/// Converts `(h, s, b)` with `h` in `[0.0, 360.0)` and `s, b` in `[0.0, 1.0]` to RGB `(r, g, b)`.
#[must_use]
pub fn hsb_to_rgb(h: f32, s: f32, b: f32) -> (f32, f32, f32) {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    if s <= 1e-6 {
        return (b, b, b);
    }

    let sector = h / 60.0;
    let i = sector.floor() as i32;
    let f = sector - i as f32;
    let p = b * (1.0 - s);
    let q = b * (1.0 - s * f);
    let t = b * (1.0 - s * (1.0 - f));

    match i.rem_euclid(6) {
        0 => (b, t, p),
        1 => (q, b, p),
        2 => (p, b, t),
        3 => (p, q, b),
        4 => (t, p, b),
        _ => (b, p, q),
    }
}

/// Converts a `Color32` to `(h, s, b)`.
#[must_use]
pub fn color32_to_hsb(color: Color32) -> (f32, f32, f32) {
    rgb_to_hsb(
        f32::from(color.r()) / 255.0,
        f32::from(color.g()) / 255.0,
        f32::from(color.b()) / 255.0,
    )
}

/// Converts `(h, s, b)` and an alpha byte into `Color32`.
#[must_use]
pub fn hsb_to_color32(h: f32, s: f32, b: f32, alpha: u8) -> Color32 {
    let (r, g, b_ch) = hsb_to_rgb(h, s, b);
    Color32::from_rgba_unmultiplied(
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (b_ch * 255.0).round().clamp(0.0, 255.0) as u8,
        alpha,
    )
}

/// Harmonizes a raw seed color into the balanced perceptual HSB envelope.
///
/// Shifts yellow hues `[41, 65]` toward warm amber (`<= 40`) or crisp olive (`>= 66`),
/// forbids washed pastels and muddy dark values (`s < 0.50` or `b < 0.50`), caps green
/// brightness, and slightly softens deep blue/violet saturation for calm OLED legibility.
#[must_use]
pub fn harmonize_accent(color: Color32) -> Color32 {
    let (mut h, mut s, mut b) = color32_to_hsb(color);

    // Near-neutral seeds get a crisp royal-blue chromatic anchor rather than muddy gray.
    if s < 0.08 {
        return Color32::from_rgba_unmultiplied(56, 122, 255, color.a());
    }

    // Shift out of the yellow glare band [41, 65].
    if (41.0..=65.0).contains(&h) {
        h = if h < 53.0 {
            let t = ((h - 41.0) / 12.0).clamp(0.0, 1.0);
            36.0 + 4.0 * (1.0 - t)
        } else {
            let t = ((h - 53.0) / 12.0).clamp(0.0, 1.0);
            66.0 + 6.0 * t
        };
    }

    // Baseline envelope excluding washed pastel and muddy low-value bands.
    s = s.clamp(0.50, 0.96);
    b = b.clamp(0.50, 0.98);

    if h <= 40.0 {
        // Red / Coral / Amber
        s = s.clamp(0.76, 0.96);
        b = b.clamp(0.76, 0.98);
    } else if h < 175.0 {
        // Olive / Emerald / Teal: cap brightness to prevent neon spikes.
        s = s.clamp(0.68, 0.92);
        b = b.clamp(0.56, 0.82);
    } else if h < 225.0 {
        // Cyan / Sky / Cobalt
        s = s.clamp(0.70, 0.94);
        b = b.clamp(0.64, 0.92);
    } else if h <= 290.0 {
        // Blue / Indigo / Violet: calmer saturation at higher luminance.
        s = s.clamp(0.58, 0.88);
        b = b.clamp(0.78, 0.98);
    } else {
        // Magenta / Rose / Crimson
        s = s.clamp(0.72, 0.95);
        b = b.clamp(0.68, 0.95);
    }

    hsb_to_color32(h, s, b, color.a())
}

/// Derives light and dark polarity tones from any seed color.
#[must_use]
pub fn derive_polarity_tone(seed: Color32) -> PolarityTone {
    let base = harmonize_accent(seed);
    let (h, s, b) = color32_to_hsb(base);

    // Dark primary: lifted brightness with slightly moderated saturation for contrast on near-black.
    let primary_dark = hsb_to_color32(h, (s * 0.86).clamp(0.46, 0.86), b.max(0.88).clamp(0.88, 1.0), 255);

    // Light primary: deepened brightness with solid saturation for white/light-gray legibility.
    let primary_light = hsb_to_color32(h, (s * 1.04).clamp(0.58, 0.94), (b * 0.82).clamp(0.54, 0.86), 255);

    let deep_wash_dark = hsb_to_color32(h, (s * 0.72).clamp(0.32, 0.78), 0.14, 255);
    let soft_wash_light = Color32::from_rgb(243, 243, 245).lerp_to_gamma(primary_light, 0.14);

    let tint_surface_dark = Color32::from_rgb(23, 23, 26).lerp_to_gamma(base, 0.12);
    let tint_surface_light = Color32::from_rgb(252, 252, 255).lerp_to_gamma(primary_light, 0.08);

    PolarityTone {
        base,
        primary_dark,
        primary_light,
        deep_wash_dark,
        soft_wash_light,
        tint_surface_dark,
        tint_surface_light,
    }
}
