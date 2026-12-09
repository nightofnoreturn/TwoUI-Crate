//! Color extraction, smooth cross-fades, and ambient wash derivation.

use egui::{Color32, ColorImage, Context, Id};

use crate::motion::ease_sine_out_80;
use crate::palette::{harmonize_primary_color, hsb_to_rgb, rgb_to_hsb};
use crate::tokens::colors;

/// Three-color atmospheric lighting palette (all keys harmonized into the calibrated HSB gamut).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AmbientPalette {
    pub primary: Color32,
    pub secondary: Color32,
    pub accent: Color32,
}

impl Default for AmbientPalette {
    fn default() -> Self {
        Self::from_seed(colors::PRIMARY_BLUE)
    }
}

impl AmbientPalette {
    /// Builds a balanced three-stop palette from a single key color.
    pub fn from_seed(seed: Color32) -> Self {
        let primary = harmonize_primary_color(seed);
        let (h, s, b) = rgb_to_hsb(primary);
        let secondary = harmonize_primary_color(hsb_to_rgb(
            h + 28.0,
            (s * 0.92).clamp(0.55, 0.96),
            (b * 0.90).clamp(0.58, 0.95),
            255,
        ));
        let accent = harmonize_primary_color(hsb_to_rgb(
            h - 24.0,
            s.clamp(0.58, 0.98),
            b.clamp(0.65, 1.0),
            255,
        ));
        Self {
            primary,
            secondary,
            accent,
        }
    }

    /// Builds a three-stop palette from explicit `primary` and `secondary` colors.
    pub fn from_colors(primary: Color32, secondary: Color32) -> Self {
        let primary = harmonize_primary_color(primary);
        let secondary = harmonize_primary_color(secondary);
        let (h1, s1, b1) = rgb_to_hsb(primary);
        let (h2, s2, b2) = rgb_to_hsb(secondary);
        let dh = shortest_hue_delta(h1, h2);
        let accent = harmonize_primary_color(hsb_to_rgb(
            h1 + dh * 0.5,
            ((s1 + s2) * 0.5).clamp(0.55, 0.96),
            ((b1 + b2) * 0.5).clamp(0.65, 1.0),
            255,
        ));
        Self {
            primary,
            secondary,
            accent,
        }
    }

    /// Extracts dominant and complementary harmonized ambient colors from an `egui::ColorImage`.
    pub fn from_image(image: &ColorImage) -> Self {
        let [w, h] = image.size;
        if w == 0 || h == 0 || image.pixels.is_empty() {
            return Self::default();
        }

        const BINS: usize = 24;
        let mut weights = [0.0_f32; BINS];
        let mut r_sum = [0.0_f32; BINS];
        let mut g_sum = [0.0_f32; BINS];
        let mut b_sum = [0.0_f32; BINS];

        let step_x = (w / 24).max(1);
        let step_y = (h / 24).max(1);

        let mut total_w = 0.0_f32;
        let mut avg_r = 0.0_f32;
        let mut avg_g = 0.0_f32;
        let mut avg_b = 0.0_f32;

        for y in (0..h).step_by(step_y) {
            let row = y * w;
            for x in (0..w).step_by(step_x) {
                let px = image.pixels[row + x];
                if px.a() < 64 {
                    continue;
                }
                avg_r += f32::from(px.r());
                avg_g += f32::from(px.g());
                avg_b += f32::from(px.b());
                total_w += 1.0;

                let (hue, sat, bri) = rgb_to_hsb(px);
                if sat < 0.12 || bri < 0.08 {
                    continue;
                }
                let weight = sat * sat * (1.0 - (bri - 0.55).abs()).max(0.15);
                let bin = ((hue / 15.0).floor() as usize).min(BINS - 1);
                weights[bin] += weight;
                r_sum[bin] += f32::from(px.r()) * weight;
                g_sum[bin] += f32::from(px.g()) * weight;
                b_sum[bin] += f32::from(px.b()) * weight;
            }
        }

        let Some((best_idx, &best_w)) = weights
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.total_cmp(b))
        else {
            return Self::default();
        };

        if best_w <= 1e-4 {
            if total_w > 0.5 {
                let fallback = Color32::from_rgb(
                    (avg_r / total_w).round() as u8,
                    (avg_g / total_w).round() as u8,
                    (avg_b / total_w).round() as u8,
                );
                return Self::from_seed(fallback);
            }
            return Self::default();
        }

        let bin_color = |idx: usize| -> Color32 {
            let wt = weights[idx].max(1e-5);
            Color32::from_rgb(
                (r_sum[idx] / wt).round().clamp(0.0, 255.0) as u8,
                (g_sum[idx] / wt).round().clamp(0.0, 255.0) as u8,
                (b_sum[idx] / wt).round().clamp(0.0, 255.0) as u8,
            )
        };

        let primary = harmonize_primary_color(bin_color(best_idx));
        let (h1, _, _) = rgb_to_hsb(primary);

        let sec_idx = weights
            .iter()
            .enumerate()
            .filter(|&(idx, &wt)| {
                if wt <= best_w * 0.08 {
                    return false;
                }
                let bin_h = (idx as f32 + 0.5) * 15.0;
                shortest_hue_delta(h1, bin_h).abs() >= 35.0
            })
            .max_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(idx, _)| idx);

        match sec_idx {
            Some(idx) => Self::from_colors(primary, bin_color(idx)),
            None => Self::from_seed(primary),
        }
    }

    /// Smoothly cross-fades toward `target` across palette changes without repainting while idle.
    pub fn animate(ctx: &Context, id: Id, target: Self, duration_secs: f32) -> Self {
        #[derive(Clone, Copy)]
        struct PaletteAnimMem {
            from: AmbientPalette,
            cur: AmbientPalette,
            to: AmbientPalette,
            start_time: f64,
            duration: f32,
        }

        let dur = duration_secs.max(0.05);
        let now = ctx.input(|i| i.time);
        let (out, repaint) = ctx.data_mut(|d| {
            let mem = d.get_temp_mut_or_insert_with(id, || PaletteAnimMem {
                from: target,
                cur: target,
                to: target,
                start_time: now - f64::from(dur),
                duration: dur,
            });
            if mem.to != target {
                mem.from = mem.cur;
                mem.to = target;
                mem.start_time = now;
                mem.duration = dur;
            }
            let raw = ((now - mem.start_time) as f32 / mem.duration).clamp(0.0, 1.0);
            let t = ease_sine_out_80(raw);
            let active = raw < 1.0;
            mem.cur = if active {
                Self {
                    primary: mem.from.primary.lerp_to_gamma(mem.to.primary, t),
                    secondary: mem.from.secondary.lerp_to_gamma(mem.to.secondary, t),
                    accent: mem.from.accent.lerp_to_gamma(mem.to.accent, t),
                }
            } else {
                mem.to
            };
            (mem.cur, active)
        });
        if repaint {
            ctx.request_repaint();
        }
        out
    }
}

/// Derives an ambient wash color tuned for dark canvases or high-key light surfaces.
pub fn ambient_wash_color(key: Color32, dark: bool, strength: f32) -> Color32 {
    let harmonized = harmonize_primary_color(key);
    let (h, s, _) = rgb_to_hsb(harmonized);
    let str_c = strength.clamp(0.0, 1.8);
    if dark {
        let sat = s.clamp(0.55, 0.88);
        let bri = (0.28 + 0.16 * sat).clamp(0.24, 0.44);
        let alpha = (155.0 * str_c).round().clamp(0.0, 235.0) as u8;
        hsb_to_rgb(h, sat, bri, alpha)
    } else {
        let sat = (s * 0.42).clamp(0.18, 0.38);
        let bri = 0.96;
        let alpha = (120.0 * str_c).round().clamp(0.0, 195.0) as u8;
        hsb_to_rgb(h, sat, bri, alpha)
    }
}

fn shortest_hue_delta(from: f32, to: f32) -> f32 {
    let mut d = (to - from) % 360.0;
    if d > 180.0 {
        d -= 360.0;
    }
    if d < -180.0 {
        d += 360.0;
    }
    d
}
