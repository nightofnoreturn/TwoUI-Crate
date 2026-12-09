//! Full-surface atmospheric radial orbs and mood-wash backdrop renderer.

use std::f32::consts::TAU;

use egui::epaint::Mesh;
use egui::{pos2, vec2, Color32, CornerRadius, Pos2, Rect, Shape, Ui, Vec2};

use super::is_ambient_shader_enabled;
use super::palette_extract::{ambient_wash_color, AmbientPalette};
use crate::theme::theme_from_ui;

const MAX_RENDER_ORBS: usize = 6;

/// Single atmospheric light source inside [`AmbientBackdrop`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmbientOrb {
    /// Normalized anchor `(x, y)` within `0.0..=1.0` inside the target rectangle.
    pub pos: Vec2,
    /// Radius multiplier relative to `rect.size().max_elem()`.
    pub radius: f32,
    /// Key color mapped into light/dark ambient wash luminance at draw time.
    pub color: Color32,
    /// Relative glow strength (`0.0..=1.8`).
    pub intensity: f32,
    /// Gaussian falloff steepness (`1.8` broad wash .. `4.0` tight orb).
    pub falloff: f32,
    /// Optional normalized drift amplitude (default `Vec2::ZERO` — static).
    pub drift_amp: Vec2,
    /// Optional drift speed in radians per second (default `0.0` — static).
    pub drift_speed: f32,
    /// Initial phase offset in radians.
    pub phase: f32,
}

impl AmbientOrb {
    /// Creates a static ambient orb anchored at normalized `(pos.x, pos.y)` with relative `radius`.
    pub fn new(pos: Vec2, radius: f32, color: Color32) -> Self {
        Self {
            pos,
            radius: radius.max(0.05),
            color,
            intensity: 1.0,
            falloff: 2.6,
            drift_amp: Vec2::ZERO,
            drift_speed: 0.0,
            phase: 0.0,
        }
    }

    pub fn intensity(mut self, intensity: f32) -> Self {
        self.intensity = intensity.max(0.0);
        self
    }

    pub fn falloff(mut self, falloff: f32) -> Self {
        self.falloff = falloff.max(0.5);
        self
    }
}

/// Atmospheric multi-orb and mood-wash backdrop canvas (static by default; opt-in drift).
#[derive(Debug, Clone)]
pub struct AmbientBackdrop {
    orbs: Vec<AmbientOrb>,
    intensity: f32,
    corner_radius: CornerRadius,
    drift_speed: f32,
    drift_amplitude: f32,
}

impl AmbientBackdrop {
    /// Stacked vertical deep orbs suited for timer and focus canvases (static by default).
    pub fn orbs(palette: AmbientPalette) -> Self {
        Self {
            orbs: vec![
                AmbientOrb::new(vec2(0.50, 0.28), 0.56, palette.secondary)
                    .intensity(0.70)
                    .falloff(2.8),
                AmbientOrb::new(vec2(0.50, 0.70), 0.64, palette.primary)
                    .intensity(1.05)
                    .falloff(2.4),
                AmbientOrb::new(vec2(0.54, 0.86), 0.44, palette.accent)
                    .intensity(0.65)
                    .falloff(2.9),
            ],
            intensity: 1.0,
            corner_radius: CornerRadius::ZERO,
            drift_speed: 0.0,
            drift_amplitude: 0.0,
        }
    }

    /// Top-edge asymmetric mood wash paired with a subtle lower counterpoint (static by default).
    pub fn top_wash(palette: AmbientPalette) -> Self {
        Self {
            orbs: vec![
                AmbientOrb::new(vec2(0.28, 0.06), 0.72, palette.primary)
                    .intensity(0.95)
                    .falloff(2.2),
                AmbientOrb::new(vec2(0.76, 0.14), 0.62, palette.secondary)
                    .intensity(0.72)
                    .falloff(2.5),
                AmbientOrb::new(vec2(0.50, 0.92), 0.68, palette.accent)
                    .intensity(0.55)
                    .falloff(2.7),
            ],
            intensity: 1.0,
            corner_radius: CornerRadius::ZERO,
            drift_speed: 0.0,
            drift_amplitude: 0.0,
        }
    }

    /// Broad media-backdrop wash tuned for extracted image colors (static by default).
    pub fn artwork(palette: AmbientPalette) -> Self {
        Self {
            orbs: vec![
                AmbientOrb::new(vec2(0.38, 0.24), 0.78, palette.primary)
                    .intensity(1.05)
                    .falloff(2.1),
                AmbientOrb::new(vec2(0.66, 0.36), 0.72, palette.secondary)
                    .intensity(0.85)
                    .falloff(2.3),
                AmbientOrb::new(vec2(0.48, 0.78), 0.82, palette.accent)
                    .intensity(0.75)
                    .falloff(2.2),
            ],
            intensity: 1.0,
            corner_radius: CornerRadius::ZERO,
            drift_speed: 0.0,
            drift_amplitude: 0.0,
        }
    }

    /// Creates a custom multi-orb backdrop.
    pub fn custom(orbs: Vec<AmbientOrb>) -> Self {
        Self {
            orbs,
            intensity: 1.0,
            corner_radius: CornerRadius::ZERO,
            drift_speed: 0.0,
            drift_amplitude: 0.0,
        }
    }

    pub fn intensity(mut self, intensity: f32) -> Self {
        self.intensity = intensity.clamp(0.0, 2.0);
        self
    }

    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.corner_radius = corner_radius;
        self
    }

    /// Enables optional slow organic drift (`speed = 0.0` remains static and uses zero idle repaints).
    pub fn drift(mut self, speed: f32, amplitude: f32) -> Self {
        self.drift_speed = speed.max(0.0);
        self.drift_amplitude = amplitude.clamp(0.0, 0.25);
        self
    }

    /// Returns the global drift speed (`0.0` by default).
    pub fn drift_speed(&self) -> f32 {
        self.drift_speed
    }

    /// Paints the ambient backdrop clipped to `rect`.
    pub fn paint(&self, ui: &Ui, rect: Rect) {
        if self.intensity <= 0.001
            || self.orbs.is_empty()
            || rect.width() <= 2.0
            || rect.height() <= 2.0
            || !ui.is_rect_visible(rect)
        {
            return;
        }

        let theme = theme_from_ui(ui);
        let dark = theme.mode.is_dark();
        let max_dim = rect.width().max(rect.height());

        let has_motion = self.drift_speed > 0.0 && self.drift_amplitude > 0.0
            || self
                .orbs
                .iter()
                .any(|o| o.drift_speed > 0.0 && o.drift_amp.length_sq() > 0.0);
        let now = if has_motion {
            ui.input(|i| i.time) as f32
        } else {
            0.0
        };
        if has_motion && ui.input(|i| i.focused) {
            ui.ctx().request_repaint();
        }

        let count = self.orbs.len().min(MAX_RENDER_ORBS);
        let mut evaluated = [(Pos2::ZERO, 0.0_f32, 0.0_f32, Color32::TRANSPARENT); MAX_RENDER_ORBS];
        for (i, orb) in self.orbs.iter().take(count).enumerate() {
            let mut nx = orb.pos.x;
            let mut ny = orb.pos.y;
            let spd = if orb.drift_speed > 0.0 {
                orb.drift_speed
            } else {
                self.drift_speed
            };
            let amp = if orb.drift_amp.length_sq() > 0.0 {
                orb.drift_amp
            } else {
                Vec2::splat(self.drift_amplitude)
            };
            if spd > 0.0 && amp.length_sq() > 0.0 {
                let ph = now * spd + orb.phase + (i as f32) * 2.1;
                nx += ph.sin() * amp.x;
                ny += (ph * 0.77 + 1.1).cos() * amp.y;
            }
            let cx = rect.left() + nx * rect.width();
            let cy = rect.top() + ny * rect.height();
            let rad_px = (orb.radius * max_dim).max(8.0);
            let col = ambient_wash_color(orb.color, dark, orb.intensity * self.intensity);
            evaluated[i] = (pos2(cx, cy), rad_px, orb.falloff, col);
        }

        #[cfg(all(feature = "blur", not(target_arch = "wasm32")))]
        if is_ambient_shader_enabled(ui.ctx()) {
            let mut orb_pos_rad = [[0.0_f32; 4]; super::shader::MAX_AMBIENT_ORBS];
            let mut orb_col = [[0.0_f32; 4]; super::shader::MAX_AMBIENT_ORBS];
            for i in 0..count {
                let (center, rad_px, falloff, col) = evaluated[i];
                orb_pos_rad[i] = [center.x, center.y, rad_px, falloff];
                orb_col[i] = [
                    f32::from(col.r()) / 255.0,
                    f32::from(col.g()) / 255.0,
                    f32::from(col.b()) / 255.0,
                    f32::from(col.a()) / 255.0,
                ];
            }
            let shape = super::shader::make_ambient_backdrop_shape(
                ui.ctx(),
                super::shader::AmbientShaderParams {
                    rect,
                    corner_radius: self.corner_radius,
                    orb_pos_rad,
                    orb_col,
                },
            );
            ui.painter().add(shape);
            return;
        }

        #[cfg(not(all(feature = "blur", not(target_arch = "wasm32"))))]
        let _ = is_ambient_shader_enabled(ui.ctx());

        let painter = ui.painter().with_clip_rect(rect);
        for &(center, rad_px, falloff, col) in evaluated.iter().take(count) {
            if col.a() == 0 {
                continue;
            }
            painter.add(build_radial_orb_mesh(center, rad_px, falloff, col));
        }
    }
}

pub(crate) fn build_radial_orb_mesh(
    center: Pos2,
    radius: f32,
    falloff: f32,
    color: Color32,
) -> Shape {
    const SEGMENTS: usize = 24;
    const RINGS: usize = 5;
    let ring_radii = [0.18_f32, 0.36, 0.56, 0.78, 1.0];

    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);

    let zero_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);
    for (r_idx, &frac) in ring_radii.iter().enumerate() {
        let r_col = if r_idx == RINGS - 1 {
            zero_col
        } else {
            let fade = (1.0 - (frac - 0.68).max(0.0) / 0.32).clamp(0.0, 1.0);
            let w = (-falloff * frac * frac).exp() * fade;
            color.gamma_multiply(w)
        };
        let rad = radius * frac;
        for s in 0..SEGMENTS {
            let a = (s as f32 / SEGMENTS as f32) * TAU;
            mesh.colored_vertex(center + vec2(a.cos(), a.sin()) * rad, r_col);
        }
    }

    for s in 0..SEGMENTS {
        let next = (s + 1) % SEGMENTS;
        mesh.add_triangle(0, 1 + s as u32, 1 + next as u32);
    }

    for r_idx in 0..(RINGS - 1) {
        let inner_base = 1 + r_idx * SEGMENTS;
        let outer_base = 1 + (r_idx + 1) * SEGMENTS;
        for s in 0..SEGMENTS {
            let next = (s + 1) % SEGMENTS;
            let i0 = (inner_base + s) as u32;
            let i1 = (inner_base + next) as u32;
            let o0 = (outer_base + s) as u32;
            let o1 = (outer_base + next) as u32;
            mesh.add_triangle(i0, o0, o1);
            mesh.add_triangle(i0, o1, i1);
        }
    }

    Shape::mesh(mesh)
}
