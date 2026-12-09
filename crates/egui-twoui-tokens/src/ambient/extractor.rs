//! Pure-Rust image and seed color extractor for ambient fields and dynamic theming.

use egui::{Color32, ColorImage};

use super::harmonizer::{
    PolarityTone, color32_to_hsb, derive_polarity_tone, harmonize_accent, hsb_to_color32,
};

const HUE_BINS: usize = 24;

/// Extracted ambient color palette with raw swatches, harmonized swatches,
/// and light/dark polarity tones.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbientPalette {
    /// Primary seed color prior to harmonization.
    pub seed: Color32,
    /// Harmonized primary accent.
    pub primary: Color32,
    /// Harmonized secondary ambient color.
    pub secondary: Color32,
    /// Harmonized tertiary ambient color.
    pub tertiary: Color32,
    /// Raw representative swatches extracted from the source.
    pub raw_swatches: Vec<Color32>,
    /// Perceptually harmonized counterparts of `raw_swatches`.
    pub harmonized_swatches: Vec<Color32>,
    /// Polarity-derived tones anchored on `primary`.
    pub tone: PolarityTone,
}

impl Default for AmbientPalette {
    fn default() -> Self {
        Self::from_seed(Color32::from_rgb(56, 122, 255))
    }
}

impl AmbientPalette {
    /// Builds a harmonized ambient palette from a single seed color.
    #[must_use]
    pub fn from_seed(seed: Color32) -> Self {
        let primary = harmonize_accent(seed);
        let (h, s, b) = color32_to_hsb(primary);
        let secondary = harmonize_accent(hsb_to_color32(h + 34.0, (s * 0.92).max(0.55), b, 255));
        let tertiary = harmonize_accent(hsb_to_color32(h - 38.0, (s * 0.88).max(0.52), b, 255));

        let raw_secondary = hsb_to_color32(color32_to_hsb(seed).0 + 34.0, color32_to_hsb(seed).1, color32_to_hsb(seed).2, 255);
        let raw_tertiary = hsb_to_color32(color32_to_hsb(seed).0 - 38.0, color32_to_hsb(seed).1, color32_to_hsb(seed).2, 255);

        Self {
            seed,
            primary,
            secondary,
            tertiary,
            raw_swatches: vec![seed, raw_secondary, raw_tertiary],
            harmonized_swatches: vec![primary, secondary, tertiary],
            tone: derive_polarity_tone(primary),
        }
    }

    /// Alias for [`Self::from_seed`].
    #[must_use]
    pub fn from_accent(accent: Color32) -> Self {
        Self::from_seed(accent)
    }

    /// Extracts an ambient palette directly from an `egui::ColorImage`.
    #[must_use]
    pub fn from_image(image: &ColorImage) -> Self {
        let [w, h] = image.size;
        if w == 0 || h == 0 || image.pixels.is_empty() {
            return Self::default();
        }
        let step_x = (w / 64).max(1);
        let step_y = (h / 64).max(1);

        let mut sampled = Vec::with_capacity(64 * 64 * 4);
        let mut out_w = 0usize;
        let mut out_h = 0usize;
        for y in (0..h).step_by(step_y) {
            out_h += 1;
            let row_start = y * w;
            let mut row_count = 0usize;
            for x in (0..w).step_by(step_x) {
                let c = image.pixels[row_start + x];
                sampled.extend_from_slice(&[c.r(), c.g(), c.b(), c.a()]);
                row_count += 1;
            }
            if out_w == 0 {
                out_w = row_count;
            }
        }
        Self::from_rgba(out_w.max(1), out_h.max(1), &sampled)
    }

    /// Extracts an ambient palette from raw straight RGBA bytes (`rgba.len() >= width * height * 4`).
    #[must_use]
    pub fn from_rgba(width: usize, height: usize, rgba: &[u8]) -> Self {
        if width == 0 || height == 0 || rgba.len() < width * height * 4 {
            return Self::default();
        }

        let step_x = (width / 64).max(1);
        let step_y = (height / 64).max(1);

        let mut bin_weights = [0.0f32; HUE_BINS];
        let mut bin_r = [0.0f32; HUE_BINS];
        let mut bin_g = [0.0f32; HUE_BINS];
        let mut bin_b = [0.0f32; HUE_BINS];

        let mut fallback_weight = 0.0f32;
        let mut fallback_rgb = [0.0f32; 3];

        for y in (0..height).step_by(step_y) {
            for x in (0..width).step_by(step_x) {
                let idx = (y * width + x) * 4;
                let a = rgba[idx + 3];
                if a < 96 {
                    continue;
                }
                let r = f32::from(rgba[idx]) / 255.0;
                let g = f32::from(rgba[idx + 1]) / 255.0;
                let b = f32::from(rgba[idx + 2]) / 255.0;

                fallback_weight += 1.0;
                fallback_rgb[0] += r;
                fallback_rgb[1] += g;
                fallback_rgb[2] += b;

                let (hue, sat, bri) = super::harmonizer::rgb_to_hsb(r, g, b);
                if sat < 0.14 || bri < 0.08 {
                    continue;
                }

                // Weight vivid mid-high pixels while avoiding pure black/white domination.
                let w = sat.powf(1.25) * (0.30 + 0.70 * bri) * (f32::from(a) / 255.0);
                let bin = ((hue / 360.0) * HUE_BINS as f32).floor() as usize % HUE_BINS;
                bin_weights[bin] += w;
                bin_r[bin] += r * w;
                bin_g[bin] += g * w;
                bin_b[bin] += b * w;
            }
        }

        let mut ranked_bins: Vec<(usize, f32)> = bin_weights
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, w)| w > 1e-4)
            .collect();
        ranked_bins.sort_by(|a, b| b.1.total_cmp(&a.1));

        let mut raw_swatches: Vec<Color32> = Vec::with_capacity(4);
        let mut chosen_hues: Vec<f32> = Vec::with_capacity(4);

        for (bin, _) in &ranked_bins {
            let bin_hue = (*bin as f32 + 0.5) * (360.0 / HUE_BINS as f32);
            let too_close = chosen_hues.iter().any(|&h| angular_distance(h, bin_hue) < 32.0);
            if too_close {
                continue;
            }
            let w = bin_weights[*bin].max(1e-5);
            let c = Color32::from_rgb(
                ((bin_r[*bin] / w) * 255.0).round().clamp(0.0, 255.0) as u8,
                ((bin_g[*bin] / w) * 255.0).round().clamp(0.0, 255.0) as u8,
                ((bin_b[*bin] / w) * 255.0).round().clamp(0.0, 255.0) as u8,
            );
            raw_swatches.push(c);
            chosen_hues.push(bin_hue);
            if raw_swatches.len() >= 4 {
                break;
            }
        }

        if raw_swatches.is_empty() {
            if fallback_weight > 0.0 {
                let avg = Color32::from_rgb(
                    ((fallback_rgb[0] / fallback_weight) * 255.0).round().clamp(0.0, 255.0) as u8,
                    ((fallback_rgb[1] / fallback_weight) * 255.0).round().clamp(0.0, 255.0) as u8,
                    ((fallback_rgb[2] / fallback_weight) * 255.0).round().clamp(0.0, 255.0) as u8,
                );
                return Self::from_seed(avg);
            }
            return Self::default();
        }

        let harmonized_swatches: Vec<Color32> =
            raw_swatches.iter().copied().map(harmonize_accent).collect();
        let seed = raw_swatches[0];
        let primary = harmonized_swatches[0];
        let (ph, ps, pb) = color32_to_hsb(primary);

        let secondary = harmonized_swatches
            .get(1)
            .copied()
            .unwrap_or_else(|| harmonize_accent(hsb_to_color32(ph + 34.0, (ps * 0.90).max(0.55), pb, 255)));
        let tertiary = harmonized_swatches
            .get(2)
            .copied()
            .unwrap_or_else(|| harmonize_accent(hsb_to_color32(ph - 38.0, (ps * 0.86).max(0.52), pb, 255)));

        Self {
            seed,
            primary,
            secondary,
            tertiary,
            raw_swatches,
            harmonized_swatches,
            tone: derive_polarity_tone(primary),
        }
    }

    /// Returns the polarity-adapted primary accent for dark or light mode.
    #[must_use]
    pub fn accent_color(&self, dark_mode: bool) -> Color32 {
        if dark_mode {
            self.tone.primary_dark
        } else {
            self.tone.primary_light
        }
    }

    /// Returns three harmonious orb/wash colors tuned for dark or light polarity.
    #[must_use]
    pub fn wash_colors(&self, dark_mode: bool) -> [Color32; 3] {
        let tune = |c: Color32, is_dark: bool| -> Color32 {
            let t = derive_polarity_tone(c);
            if is_dark {
                t.primary_dark
            } else {
                t.primary_light
            }
        };
        [
            tune(self.primary, dark_mode),
            tune(self.secondary, dark_mode),
            tune(self.tertiary, dark_mode),
        ]
    }

    /// Returns the default interactive halo rim color for the active polarity.
    #[must_use]
    pub fn halo_color(&self, dark_mode: bool) -> Color32 {
        self.accent_color(dark_mode)
    }
}

fn angular_distance(a: f32, b: f32) -> f32 {
    let diff = (a - b).abs().rem_euclid(360.0);
    diff.min(360.0 - diff)
}
