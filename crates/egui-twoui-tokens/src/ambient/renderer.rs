//! Opt-in Ambient Lighting Engine renderers (GPU GLSL + CPU radial mesh fallback)
//! and reactive touch/pointer halo synthesis.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use egui::{
    Color32, Context, CornerRadius, Id, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui,
    epaint::Vertex,
};

use super::extractor::AmbientPalette;
use super::harmonizer::{color32_to_hsb, hsb_to_color32};
use crate::backdrop_blur::is_backdrop_blur_enabled;
use crate::motion::ease_sine_out_33;

const MAX_ORBS: usize = 4;

/// A single radial ambient light emitter positioned in normalized surface coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbientOrb {
    /// Normalized `(x, y)` center inside the target rect (`0.0..=1.0`).
    pub center: Pos2,
    /// Radius expressed as a fraction of `rect.width().max(rect.height())`.
    pub radius: f32,
    /// Emitter color (RGB).
    pub color: Color32,
    /// Peak opacity / intensity (`0.0..=1.0`).
    pub intensity: f32,
}

impl AmbientOrb {
    /// Creates a normalized ambient orb.
    #[must_use]
    pub fn new(center: Pos2, radius: f32, color: Color32, intensity: f32) -> Self {
        Self {
            center: Pos2::new(center.x.clamp(-0.35, 1.35), center.y.clamp(-0.35, 1.35)),
            radius: radius.clamp(0.08, 1.8),
            color: Color32::from_rgb(color.r(), color.g(), color.b()),
            intensity: intensity.clamp(0.0, 1.0),
        }
    }

    fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            center: a.center.lerp(b.center, t),
            radius: a.radius + (b.radius - a.radius) * t,
            color: a.color.lerp_to_gamma(b.color, t),
            intensity: a.intensity + (b.intensity - a.intensity) * t,
        }
    }
}

/// Built-in spatial presets for opt-in ambient fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AmbientPreset {
    /// Top header radial bloom concentrated along upper edges.
    TopWash,
    /// Balanced dual-orb atmospheric wash across diagonal quadrants.
    #[default]
    DualOrbs,
    /// Layered three-point wash using primary, secondary, and tertiary colors.
    TriadOrbs,
    /// Focused hero card aura paired with a crisp top specular rim.
    CardAura,
}

impl AmbientPreset {
    /// Short display title for UI selectors.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TopWash => "Top Wash",
            Self::DualOrbs => "Dual Orbs",
            Self::TriadOrbs => "Triad Orbs",
            Self::CardAura => "Card Aura",
        }
    }

    /// All available preset variants in menu order.
    pub const ALL: [Self; 4] = [
        Self::DualOrbs,
        Self::TopWash,
        Self::TriadOrbs,
        Self::CardAura,
    ];
}

/// Configured static multi-orb ambient backdrop field.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbientBackdrop {
    /// Active light orbs (up to 4 rendered).
    pub orbs: Vec<AmbientOrb>,
    /// Global intensity scalar (`0.0..=1.5`).
    pub base_intensity: f32,
    /// Subtle hairline top/rim specular sheen opacity (`0.0..=1.0`).
    pub specular_sheen: f32,
    /// Interleaved gradient noise dither strength (`0.0..=2.0`, default `1.0`).
    pub dither_strength: f32,
}

impl Default for AmbientBackdrop {
    fn default() -> Self {
        Self::from_palette(&AmbientPalette::default(), AmbientPreset::DualOrbs, true)
    }
}

impl AmbientBackdrop {
    /// Constructs a static ambient backdrop tuned for the chosen preset and polarity.
    #[must_use]
    pub fn from_palette(
        palette: &AmbientPalette,
        preset: AmbientPreset,
        dark_mode: bool,
    ) -> Self {
        let [c1, c2, c3] = palette.wash_colors(dark_mode);
        let gain = if dark_mode { 1.0 } else { 0.72 };

        let orbs = match preset {
            AmbientPreset::TopWash => vec![
                AmbientOrb::new(Pos2::new(0.28, 0.08), 0.78, c1, 0.42 * gain),
                AmbientOrb::new(Pos2::new(0.76, 0.14), 0.68, c2, 0.34 * gain),
            ],
            AmbientPreset::DualOrbs => vec![
                AmbientOrb::new(Pos2::new(0.24, 0.28), 0.66, c1, 0.46 * gain),
                AmbientOrb::new(Pos2::new(0.78, 0.72), 0.72, c2, 0.40 * gain),
            ],
            AmbientPreset::TriadOrbs => vec![
                AmbientOrb::new(Pos2::new(0.22, 0.24), 0.60, c1, 0.44 * gain),
                AmbientOrb::new(Pos2::new(0.78, 0.30), 0.56, c2, 0.36 * gain),
                AmbientOrb::new(Pos2::new(0.50, 0.80), 0.68, c3, 0.34 * gain),
            ],
            AmbientPreset::CardAura => vec![
                AmbientOrb::new(Pos2::new(0.50, 0.32), 0.74, c1, 0.48 * gain),
                AmbientOrb::new(Pos2::new(0.22, 0.78), 0.58, c2, 0.28 * gain),
            ],
        };

        Self {
            orbs,
            base_intensity: 1.0,
            specular_sheen: 0.0,
            dither_strength: 1.0,
        }
    }

    /// Creates an ambient backdrop directly from custom orbs with zero outline by default.
    #[must_use]
    pub fn from_orbs(orbs: Vec<AmbientOrb>) -> Self {
        Self {
            orbs,
            base_intensity: 1.0,
            specular_sheen: 0.0,
            dither_strength: 1.0,
        }
    }

    /// Scales overall ambient emission intensity (`0.0..=1.5`).
    #[must_use]
    pub fn with_intensity(mut self, intensity: f32) -> Self {
        self.base_intensity = intensity.clamp(0.0, 1.5);
        self
    }

    /// Sets the subtle rounded hairline specular sheen (`0.0..=1.0`).
    #[must_use]
    pub fn with_specular_sheen(mut self, sheen: f32) -> Self {
        self.specular_sheen = sheen.clamp(0.0, 1.0);
        self
    }

    /// Linearly interpolates between two ambient fields (used on palette/preset transitions).
    #[must_use]
    pub fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let count = a.orbs.len().max(b.orbs.len()).min(MAX_ORBS);
        let mut orbs = Vec::with_capacity(count);
        for i in 0..count {
            let oa = a.orbs.get(i).cloned().unwrap_or_else(|| {
                let target = &b.orbs[i];
                AmbientOrb::new(target.center, target.radius, target.color, 0.0)
            });
            let ob = b.orbs.get(i).cloned().unwrap_or_else(|| {
                let src = &a.orbs[i];
                AmbientOrb::new(src.center, src.radius, src.color, 0.0)
            });
            orbs.push(AmbientOrb::lerp(&oa, &ob, t));
        }
        Self {
            orbs,
            base_intensity: a.base_intensity + (b.base_intensity - a.base_intensity) * t,
            specular_sheen: a.specular_sheen + (b.specular_sheen - a.specular_sheen) * t,
            dither_strength: a.dither_strength + (b.dither_strength - a.dither_strength) * t,
        }
    }

    fn fingerprint(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.orbs.len().hash(&mut hasher);
        for orb in self.orbs.iter().take(MAX_ORBS) {
            orb.center.x.to_bits().hash(&mut hasher);
            orb.center.y.to_bits().hash(&mut hasher);
            orb.radius.to_bits().hash(&mut hasher);
            orb.intensity.to_bits().hash(&mut hasher);
            orb.color.to_array().hash(&mut hasher);
        }
        self.base_intensity.to_bits().hash(&mut hasher);
        self.specular_sheen.to_bits().hash(&mut hasher);
        hasher.finish()
    }

    /// Builds the renderable shapes for this ambient field inside `rect`.
    ///
    /// Returns an empty `Vec` when the rect is non-positive, there are no orbs, or
    /// `base_intensity <= 0.001`. CPU fallback meshes are mathematically clipped to
    /// `rect` so they can safely be nested inside `Shape::Vec`.
    #[must_use]
    pub fn to_shapes(&self, ctx: &Context, rect: Rect, rounding: CornerRadius) -> Vec<Shape> {
        if !rect.is_positive() || self.orbs.is_empty() || self.base_intensity <= 0.001 {
            return Vec::new();
        }

        let dark_mode = ctx.global_style().visuals.dark_mode;
        let mut shapes = Vec::with_capacity(self.orbs.len() + 1);

        #[cfg(all(feature = "blur", not(target_arch = "wasm32")))]
        if is_backdrop_blur_enabled(ctx) {
            shapes.push(gl_backend::create_ambient_shape(ctx, self, rect, rounding));
            if let Some(rim) =
                specular_sheen_shape(rect, rounding, self.specular_sheen, dark_mode)
            {
                shapes.push(rim);
            }
            return shapes;
        }

        let _ = is_backdrop_blur_enabled(ctx);
        shapes.extend(build_mesh_shapes(ctx, rect, rounding, self));
        if let Some(rim) = specular_sheen_shape(rect, rounding, self.specular_sheen, dark_mode) {
            shapes.push(rim);
        }
        shapes
    }

    /// Paints this static ambient field inside `rect` using GPU GLSL (with IGN dithering)
    /// when `blur` is enabled, or automatically falls back to a smooth CPU radial vertex mesh.
    pub fn paint(&self, ui: &Ui, rect: Rect, rounding: CornerRadius) {
        self.paint_with_painter(ui.painter(), ui.ctx(), rect, rounding);
    }

    /// Paints this static ambient field onto an arbitrary `Painter` and `Context`.
    pub fn paint_with_painter(
        &self,
        painter: &Painter,
        ctx: &Context,
        rect: Rect,
        rounding: CornerRadius,
    ) {
        for shape in self.to_shapes(ctx, rect, rounding) {
            painter.add(shape);
        }
    }

    /// Paints this ambient field onto `ui` with `specular_sheen` forced to `0.0`
    /// so no border outline is ever drawn.
    pub fn paint_background(&self, ui: &Ui, rect: Rect, rounding: CornerRadius) {
        let mut borderless = self.clone();
        borderless.specular_sheen = 0.0;
        borderless.paint(ui, rect, rounding);
    }

    /// Paints this ambient field across the entire viewport background layer with zero
    /// corner rounding and zero border outline.
    pub fn paint_fullscreen(&self, ctx: &Context) {
        self.paint_fullscreen_rect(ctx, ctx.content_rect());
    }

    /// Paints this ambient field across `rect` on the viewport background layer with zero
    /// corner rounding and zero border outline.
    pub fn paint_fullscreen_rect(&self, ctx: &Context, rect: Rect) {
        let mut borderless = self.clone();
        borderless.specular_sheen = 0.0;
        let bg_painter = ctx.layer_painter(egui::LayerId::background());
        borderless.paint_with_painter(&bg_painter, ctx, rect, CornerRadius::ZERO);
    }

    /// Paints this ambient field while smoothly cross-fading (`240ms`) only when
    /// orbs or colors change. Remains completely static with zero repaints at rest.
    pub fn paint_transitioned(&self, ui: &Ui, id: Id, rect: Rect, rounding: CornerRadius) {
        #[derive(Clone)]
        struct TransitionState {
            from: AmbientBackdrop,
            to: AmbientBackdrop,
            to_fp: u64,
            started_at: Option<f64>,
        }

        const DURATION_S: f64 = 0.24;

        let target_fp = self.fingerprint();
        let state_id = id.with("ambient_transition_state");
        let now = ui.input(|i| i.time);

        let (snapshot, animating) = ui.ctx().data_mut(|d| {
            let state = d.get_temp_mut_or_insert_with(state_id, || TransitionState {
                from: self.clone(),
                to: self.clone(),
                to_fp: target_fp,
                started_at: None,
            });

            if state.to_fp != target_fp {
                let cur = if let Some(start) = state.started_at {
                    let raw_t = ((now - start) / DURATION_S).clamp(0.0, 1.0) as f32;
                    Self::lerp(&state.from, &state.to, ease_sine_out_33(raw_t))
                } else {
                    state.to.clone()
                };
                state.from = cur;
                state.to = self.clone();
                state.to_fp = target_fp;
                state.started_at = Some(now);
            }

            if let Some(start) = state.started_at {
                let raw_t = ((now - start) / DURATION_S).clamp(0.0, 1.0) as f32;
                let eased = ease_sine_out_33(raw_t);
                if raw_t >= 1.0 {
                    state.started_at = None;
                    (state.to.clone(), false)
                } else {
                    (Self::lerp(&state.from, &state.to, eased), true)
                }
            } else {
                (state.to.clone(), false)
            }
        });

        if animating {
            ui.ctx().request_repaint();
        }
        snapshot.paint(ui, rect, rounding);
    }
}

/// Paints a list of normalized orbs onto `rect` with specular sheen.
pub fn paint_ambient_orbs(
    ui: &Ui,
    rect: Rect,
    rounding: CornerRadius,
    orbs: &[AmbientOrb],
    specular_sheen: f32,
) {
    AmbientBackdrop::from_orbs(orbs.to_vec())
        .with_specular_sheen(specular_sheen)
        .paint(ui, rect, rounding);
}

/// Paints an opt-in hero card ambient aura + specular edge inside `rect`.
pub fn paint_card_aura(
    painter: &Painter,
    ctx: &Context,
    rect: Rect,
    rounding: CornerRadius,
    palette: &AmbientPalette,
    dark_mode: bool,
    intensity: f32,
) {
    AmbientBackdrop::from_palette(palette, AmbientPreset::CardAura, dark_mode)
        .with_intensity(intensity)
        .paint_with_painter(painter, ctx, rect, rounding);
}

/// Paints a reactive press-and-hover halo behind an interactive surface (such as keypad keys).
///
/// Features crisp press bloom, subtle pointer hover rim, and a `380ms` phosphor afterglow decay
/// on release without idle repaint overhead.
#[allow(clippy::too_many_arguments)]
pub fn paint_reactive_halo(
    painter: &Painter,
    ctx: &Context,
    id: Id,
    rect: Rect,
    rounding: CornerRadius,
    color: Color32,
    hovered: bool,
    pressed: bool,
) {
    if !rect.is_positive() {
        return;
    }

    let press_id = id.with("twoui_halo_afterglow");
    let hover_id = id.with("twoui_halo_hover");

    // Fast press attack (80ms) paired with calm 380ms phosphor decay on release.
    let duration_s = if pressed { 0.08 } else { 0.38 };
    let afterglow = ctx.animate_value_with_time(press_id, if pressed { 1.0 } else { 0.0 }, duration_s);
    let hover_t = ctx.animate_value_with_time(hover_id, if hovered { 1.0 } else { 0.0 }, 0.14);

    let bloom = afterglow.max(hover_t * 0.28);
    if bloom <= 0.005 {
        return;
    }

    let dark_mode = ctx.global_style().visuals.dark_mode;
    let base_alpha = if dark_mode { 1.0 } else { 0.72 };

    // Layered soft outer Gaussian-style bloom rings.
    let layers: [(f32, f32); 4] = [(14.0, 0.045), (9.0, 0.085), (4.5, 0.15), (1.5, 0.24)];
    for (expand, weight) in layers {
        let alpha = ((bloom * weight * base_alpha) * 255.0).round().clamp(0.0, 255.0) as u8;
        if alpha > 0 {
            let expand_u8 = expand.round().clamp(0.0, 48.0) as u8;
            let ring_round = CornerRadius {
                nw: rounding.nw.saturating_add(expand_u8),
                ne: rounding.ne.saturating_add(expand_u8),
                sw: rounding.sw.saturating_add(expand_u8),
                se: rounding.se.saturating_add(expand_u8),
            };
            painter.rect_filled(
                rect.expand(expand),
                ring_round,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
            );
        }
    }

    // Semantic inner rim highlight matching the button glyph/accent role.
    let rim_strength = afterglow.max(hover_t * 0.50);
    let rim_alpha = ((rim_strength * if dark_mode { 0.78 } else { 0.58 }) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    if rim_alpha > 0 {
        painter.rect_stroke(
            rect,
            rounding,
            Stroke::new(
                1.25 + 0.55 * afterglow,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), rim_alpha),
            ),
            StrokeKind::Inside,
        );
    }
}

fn specular_sheen_shape(
    rect: Rect,
    rounding: CornerRadius,
    specular_sheen: f32,
    dark_mode: bool,
) -> Option<Shape> {
    if specular_sheen <= 0.01 {
        return None;
    }
    let alpha = ((specular_sheen * if dark_mode { 0.45 } else { 0.75 }) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    if alpha == 0 {
        return None;
    }
    let rim_color = Color32::from_rgba_unmultiplied(255, 255, 255, alpha);
    Some(Shape::rect_stroke(
        rect,
        rounding,
        Stroke::new(0.85, rim_color),
        StrokeKind::Inside,
    ))
}

fn lerp_vertex(a: Vertex, b: Vertex, t: f32) -> Vertex {
    let t = t.clamp(0.0, 1.0);
    let lerp_u8 = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Vertex {
        pos: a.pos.lerp(b.pos, t),
        uv: Pos2::ZERO,
        color: Color32::from_rgba_premultiplied(
            lerp_u8(a.color.r(), b.color.r()),
            lerp_u8(a.color.g(), b.color.g()),
            lerp_u8(a.color.b(), b.color.b()),
            lerp_u8(a.color.a(), b.color.a()),
        ),
    }
}

fn clip_polygon_edge(
    poly: &[Vertex],
    inside: impl Fn(Pos2) -> bool,
    intersect: impl Fn(Vertex, Vertex) -> Vertex,
) -> Vec<Vertex> {
    if poly.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(poly.len() + 1);
    let mut prev = poly[poly.len() - 1];
    let mut prev_in = inside(prev.pos);
    for &cur in poly {
        let cur_in = inside(cur.pos);
        match (prev_in, cur_in) {
            (true, true) => out.push(cur),
            (true, false) => out.push(intersect(prev, cur)),
            (false, true) => {
                out.push(intersect(prev, cur));
                out.push(cur);
            }
            (false, false) => {}
        }
        prev = cur;
        prev_in = cur_in;
    }
    out
}

fn push_clipped_triangle(out: &mut Mesh, v0: Vertex, v1: Vertex, v2: Vertex, rect: Rect) {
    let mut poly = vec![v0, v1, v2];
    poly = clip_polygon_edge(
        &poly,
        |p| p.x >= rect.min.x,
        |a, b| {
            let denom = b.pos.x - a.pos.x;
            let t = if denom.abs() < 1e-6 {
                0.0
            } else {
                (rect.min.x - a.pos.x) / denom
            };
            let mut v = lerp_vertex(a, b, t);
            v.pos.x = rect.min.x;
            v
        },
    );
    poly = clip_polygon_edge(
        &poly,
        |p| p.x <= rect.max.x,
        |a, b| {
            let denom = b.pos.x - a.pos.x;
            let t = if denom.abs() < 1e-6 {
                0.0
            } else {
                (rect.max.x - a.pos.x) / denom
            };
            let mut v = lerp_vertex(a, b, t);
            v.pos.x = rect.max.x;
            v
        },
    );
    poly = clip_polygon_edge(
        &poly,
        |p| p.y >= rect.min.y,
        |a, b| {
            let denom = b.pos.y - a.pos.y;
            let t = if denom.abs() < 1e-6 {
                0.0
            } else {
                (rect.min.y - a.pos.y) / denom
            };
            let mut v = lerp_vertex(a, b, t);
            v.pos.y = rect.min.y;
            v
        },
    );
    poly = clip_polygon_edge(
        &poly,
        |p| p.y <= rect.max.y,
        |a, b| {
            let denom = b.pos.y - a.pos.y;
            let t = if denom.abs() < 1e-6 {
                0.0
            } else {
                (rect.max.y - a.pos.y) / denom
            };
            let mut v = lerp_vertex(a, b, t);
            v.pos.y = rect.max.y;
            v
        },
    );

    if poly.len() < 3 {
        return;
    }
    let base = out.vertices.len() as u32;
    out.vertices.extend_from_slice(&poly);
    for i in 1..(poly.len() - 1) {
        out.add_triangle(base, base + i as u32, base + (i + 1) as u32);
    }
}

fn build_mesh_shapes(
    ctx: &Context,
    rect: Rect,
    rounding: CornerRadius,
    backdrop: &AmbientBackdrop,
) -> Vec<Shape> {
    let ref_dim = rect.width().max(rect.height()).max(1.0);
    let dark_mode = ctx.global_style().visuals.dark_mode;

    let corner_fade = |pos: Pos2| -> f32 {
        let min_r = f32::from(rounding.nw.max(rounding.ne).max(rounding.sw).max(rounding.se));
        if min_r <= 1.0 {
            return 1.0;
        }
        let d_left = pos.x - rect.min.x;
        let d_right = rect.max.x - pos.x;
        let d_top = pos.y - rect.min.y;
        let d_bottom = rect.max.y - pos.y;
        let cx = if d_left < min_r {
            rect.min.x + min_r
        } else if d_right < min_r {
            rect.max.x - min_r
        } else {
            return 1.0;
        };
        let cy = if d_top < min_r {
            rect.min.y + min_r
        } else if d_bottom < min_r {
            rect.max.y - min_r
        } else {
            return 1.0;
        };
        let dist = pos.distance(Pos2::new(cx, cy));
        (1.0 - ((dist - (min_r - 1.5)) / 2.5).clamp(0.0, 1.0)).clamp(0.0, 1.0)
    };

    const SEGMENTS: usize = 32;
    const RINGS: [(f32, f32); 4] = [(0.24, 0.84), (0.50, 0.52), (0.78, 0.22), (1.06, 0.0)];

    let mut shapes = Vec::with_capacity(backdrop.orbs.len().min(MAX_ORBS));

    for orb in backdrop.orbs.iter().take(MAX_ORBS) {
        let total_alpha = (orb.intensity * backdrop.base_intensity).clamp(0.0, 1.0);
        if total_alpha <= 0.004 {
            continue;
        }

        // Light mode lifts luminance slightly while calming saturation in outer wash.
        let orb_color = if dark_mode {
            orb.color
        } else {
            let (h, s, b) = color32_to_hsb(orb.color);
            hsb_to_color32(h, (s * 0.85).max(0.45), b.max(0.86), 255)
        };

        let center = Pos2::new(
            rect.min.x + orb.center.x * rect.width(),
            rect.min.y + orb.center.y * rect.height(),
        );
        let max_r = (orb.radius * ref_dim).max(8.0);

        let mut raw_verts = Vec::with_capacity(1 + RINGS.len() * SEGMENTS);
        let center_a = ((total_alpha * corner_fade(center)) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8;
        raw_verts.push(Vertex {
            pos: center,
            uv: Pos2::ZERO,
            color: Color32::from_rgba_unmultiplied(
                orb_color.r(),
                orb_color.g(),
                orb_color.b(),
                center_a,
            ),
        });

        for &(r_frac, w_frac) in &RINGS {
            let r = max_r * r_frac;
            for seg in 0..SEGMENTS {
                let angle = (seg as f32 / SEGMENTS as f32) * std::f32::consts::TAU;
                let p = Pos2::new(center.x + r * angle.cos(), center.y + r * angle.sin());
                let a = ((total_alpha * w_frac * corner_fade(p)) * 255.0)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                raw_verts.push(Vertex {
                    pos: p,
                    uv: Pos2::ZERO,
                    color: Color32::from_rgba_unmultiplied(
                        orb_color.r(),
                        orb_color.g(),
                        orb_color.b(),
                        a,
                    ),
                });
            }
        }

        let mut mesh = Mesh::default();

        // Inner fan triangles (center -> ring 0)
        for seg in 0..SEGMENTS {
            let next = (seg + 1) % SEGMENTS;
            push_clipped_triangle(&mut mesh, raw_verts[0], raw_verts[1 + seg], raw_verts[1 + next], rect);
        }

        // Outer concentric quads
        for ring_idx in 0..(RINGS.len() - 1) {
            let base_in = 1 + ring_idx * SEGMENTS;
            let base_out = 1 + (ring_idx + 1) * SEGMENTS;
            for seg in 0..SEGMENTS {
                let next = (seg + 1) % SEGMENTS;
                let i0 = raw_verts[base_in + seg];
                let i1 = raw_verts[base_in + next];
                let o0 = raw_verts[base_out + seg];
                let o1 = raw_verts[base_out + next];
                push_clipped_triangle(&mut mesh, i0, o0, o1, rect);
                push_clipped_triangle(&mut mesh, i0, o1, i1, rect);
            }
        }

        if !mesh.indices.is_empty() {
            shapes.push(Shape::mesh(mesh));
        }
    }

    shapes
}

#[cfg(all(feature = "blur", not(target_arch = "wasm32")))]
mod gl_backend {
    use std::sync::{Arc, Mutex};

    use egui::{Context, CornerRadius, Id, PaintCallback, PaintCallbackInfo, Rect, Shape};
    use egui_glow::CallbackFn;
    use glow::HasContext;

    use super::{AmbientBackdrop, MAX_ORBS};

    struct AmbientDrawParams {
        rect: Rect,
        corner_radius: CornerRadius,
        orb_norm: [[f32; 4]; MAX_ORBS], // (nx, ny, radius_frac, intensity)
        orb_rgb: [[f32; 4]; MAX_ORBS],  // (r, g, b, enabled)
        orb_count: i32,
        dither_strength: f32,
        dark_mode: f32,
    }

    pub(super) fn create_ambient_shape(
        ctx: &Context,
        backdrop: &AmbientBackdrop,
        rect: Rect,
        corner_radius: CornerRadius,
    ) -> Shape {
        let mut orb_norm = [[0.0f32; 4]; MAX_ORBS];
        let mut orb_rgb = [[0.0f32; 4]; MAX_ORBS];
        let count = backdrop.orbs.len().min(MAX_ORBS);

        for (i, orb) in backdrop.orbs.iter().take(MAX_ORBS).enumerate() {
            orb_norm[i] = [
                orb.center.x,
                orb.center.y,
                orb.radius,
                (orb.intensity * backdrop.base_intensity).clamp(0.0, 1.5),
            ];
            orb_rgb[i] = [
                f32::from(orb.color.r()) / 255.0,
                f32::from(orb.color.g()) / 255.0,
                f32::from(orb.color.b()) / 255.0,
                1.0,
            ];
        }

        let params = AmbientDrawParams {
            rect,
            corner_radius,
            orb_norm,
            orb_rgb,
            orb_count: count as i32,
            dither_strength: backdrop.dither_strength,
            dark_mode: if ctx.global_style().visuals.dark_mode { 1.0 } else { 0.0 },
        };

        let engine_id = Id::unique("twoui_ambient_gl_engine");
        let engine = ctx.data_mut(|d| {
            d.get_temp_mut_or_insert_with(engine_id, || Arc::new(Mutex::new(AmbientEngine::default())))
                .clone()
        });

        Shape::Callback(PaintCallback {
            rect,
            callback: Arc::new(CallbackFn::new(move |info, painter| {
                if let Ok(mut guard) = engine.lock() {
                    guard.render(&info, painter, &params);
                }
            })),
        })
    }

    struct AmbientProgram {
        vao: glow::VertexArray,
        program: glow::Program,
        u_rect_center: Option<glow::UniformLocation>,
        u_half_size: Option<glow::UniformLocation>,
        u_radii: Option<glow::UniformLocation>,
        u_orb_geom: Option<glow::UniformLocation>,
        u_orb_color: Option<glow::UniformLocation>,
        u_orb_count: Option<glow::UniformLocation>,
        u_flags: Option<glow::UniformLocation>,
    }

    #[derive(Default)]
    struct AmbientEngine {
        gl: Option<Arc<glow::Context>>,
        pipeline: Option<AmbientProgram>,
        failed: bool,
    }

    impl Drop for AmbientEngine {
        fn drop(&mut self) {
            let Some(gl) = self.gl.take() else {
                return;
            };
            unsafe {
                if let Some(p) = self.pipeline.take() {
                    gl.delete_program(p.program);
                    gl.delete_vertex_array(p.vao);
                }
            }
        }
    }

    impl AmbientEngine {
        fn ensure_pipeline(&mut self, gl: &Arc<glow::Context>) -> bool {
            if self.pipeline.is_some() {
                return true;
            }
            if self.failed {
                return false;
            }
            match create_pipeline(gl) {
                Ok(p) => {
                    self.gl = Some(Arc::clone(gl));
                    self.pipeline = Some(p);
                    true
                }
                Err(_) => {
                    self.failed = true;
                    false
                }
            }
        }

        fn render(
            &mut self,
            info: &PaintCallbackInfo,
            painter: &egui_glow::Painter,
            params: &AmbientDrawParams,
        ) {
            let gl = painter.gl();
            if !self.ensure_pipeline(gl) {
                return;
            }
            let Some(pipe) = self.pipeline.as_ref() else {
                return;
            };

            let ppp = info.pixels_per_point.max(0.5);
            let sw_f = info.screen_size_px[0] as f32;
            let sh_f = info.screen_size_px[1] as f32;
            let sw = info.screen_size_px[0].min(i32::MAX as u32) as i32;
            let sh = info.screen_size_px[1].min(i32::MAX as u32) as i32;
            if sw < 2 || sh < 2 {
                return;
            }

            let rx0 = params.rect.min.x * ppp;
            let rx1 = params.rect.max.x * ppp;
            let ry0 = sh_f - params.rect.max.y * ppp;
            let ry1 = sh_f - params.rect.min.y * ppp;
            let rhw = (rx1 - rx0) * 0.5;
            let rhh = (ry1 - ry0) * 0.5;
            if rhw <= 0.5 || rhh <= 0.5 {
                return;
            }

            let cx0 = (info.clip_rect.min.x * ppp).floor().max(rx0.floor()).clamp(0.0, sw_f) as i32;
            let cx1 = (info.clip_rect.max.x * ppp).ceil().min(rx1.ceil()).clamp(0.0, sw_f) as i32;
            let cy0 = (sh_f - info.clip_rect.max.y * ppp)
                .floor()
                .max(ry0.floor())
                .clamp(0.0, sh_f) as i32;
            let cy1 = (sh_f - info.clip_rect.min.y * ppp)
                .ceil()
                .min(ry1.ceil())
                .clamp(0.0, sh_f) as i32;
            let cw = cx1 - cx0;
            let ch = cy1 - cy0;
            if cw <= 0 || ch <= 0 {
                return;
            }

            let max_r = rhw.min(rhh);
            let rad_px = |v: u8| -> f32 { (f32::from(v) * ppp).min(max_r) };
            let r_ne = rad_px(params.corner_radius.ne);
            let r_se = rad_px(params.corner_radius.se);
            let r_nw = rad_px(params.corner_radius.nw);
            let r_sw = rad_px(params.corner_radius.sw);

            let ref_dim = (rx1 - rx0).max(ry1 - ry0).max(1.0);
            let mut geom_flat = [0.0f32; MAX_ORBS * 4];
            let mut color_flat = [0.0f32; MAX_ORBS * 4];
            for (i, (n, rgb)) in params.orb_norm.iter().zip(params.orb_rgb.iter()).enumerate() {
                let orb_x = rx0 + n[0] * (rx1 - rx0);
                // Invert Y into GL bottom-left fragment space (`ry1` is the UI rect top).
                let orb_y = ry1 - n[1] * (ry1 - ry0);
                geom_flat[i * 4] = orb_x;
                geom_flat[i * 4 + 1] = orb_y;
                geom_flat[i * 4 + 2] = (n[2] * ref_dim).max(4.0);
                geom_flat[i * 4 + 3] = n[3];

                color_flat[i * 4] = rgb[0];
                color_flat[i * 4 + 1] = rgb[1];
                color_flat[i * 4 + 2] = rgb[2];
                color_flat[i * 4 + 3] = rgb[3];
            }

            unsafe {
                gl.bind_framebuffer(glow::FRAMEBUFFER, painter.intermediate_fbo());
                gl.disable(glow::DEPTH_TEST);
                gl.disable(glow::CULL_FACE);
                gl.enable(glow::SCISSOR_TEST);
                gl.scissor(cx0, cy0, cw, ch);
                gl.enable(glow::BLEND);
                gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
                gl.blend_func_separate(
                    glow::ONE,
                    glow::ONE_MINUS_SRC_ALPHA,
                    glow::ONE,
                    glow::ONE_MINUS_SRC_ALPHA,
                );
                gl.viewport(0, 0, sw, sh);

                gl.bind_vertex_array(Some(pipe.vao));
                gl.use_program(Some(pipe.program));

                gl.uniform_2_f32(
                    pipe.u_rect_center.as_ref(),
                    (rx0 + rx1) * 0.5,
                    (ry0 + ry1) * 0.5,
                );
                gl.uniform_2_f32(pipe.u_half_size.as_ref(), rhw, rhh);
                gl.uniform_4_f32(pipe.u_radii.as_ref(), r_ne, r_se, r_nw, r_sw);
                gl.uniform_4_f32_slice(pipe.u_orb_geom.as_ref(), &geom_flat);
                gl.uniform_4_f32_slice(pipe.u_orb_color.as_ref(), &color_flat);
                gl.uniform_1_i32(pipe.u_orb_count.as_ref(), params.orb_count);
                gl.uniform_2_f32(
                    pipe.u_flags.as_ref(),
                    params.dither_strength,
                    params.dark_mode,
                );

                gl.draw_arrays(glow::TRIANGLES, 0, 3);

                gl.bind_vertex_array(None);
                gl.use_program(None);
            }
        }
    }

    fn create_pipeline(gl: &glow::Context) -> Result<AmbientProgram, String> {
        let header = if gl.version().is_embedded {
            "#version 300 es\nprecision highp float;\n"
        } else {
            "#version 330 core\n"
        };

        let vs_body = r#"
const vec2 VERTS[3] = vec2[3](vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
void main() {
    gl_Position = vec4(VERTS[gl_VertexID], 0.0, 1.0);
}
"#;

        let fs_body = r#"
uniform vec2 u_rect_center;
uniform vec2 u_half_size;
uniform vec4 u_radii;
uniform vec4 u_orb_geom[4];
uniform vec4 u_orb_color[4];
uniform int u_orb_count;
uniform vec2 u_flags;

out vec4 frag_color;

float sd_round_rect(vec2 p, vec2 b, vec4 r) {
    vec2 r2 = (p.x > 0.0) ? r.xy : r.zw;
    float rad = (p.y > 0.0) ? r2.x : r2.y;
    vec2 q = abs(p) - b + rad;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - rad;
}

float ign(vec2 p) {
    vec3 magic = vec3(0.06711056, 0.00583715, 52.9829189);
    return fract(magic.z * fract(dot(p, magic.xy)));
}

void main() {
    vec2 p = gl_FragCoord.xy;
    float dist = sd_round_rect(p - u_rect_center, u_half_size, u_radii);
    float mask = 1.0 - smoothstep(-0.75, 0.75, dist);
    if (mask <= 0.001) {
        discard;
    }

    vec3 accum = vec3(0.0);
    float total_alpha = 0.0;

    for (int i = 0; i < 4; ++i) {
        if (i >= u_orb_count) {
            break;
        }
        vec4 geom = u_orb_geom[i];
        vec4 col = u_orb_color[i];
        if (col.a <= 0.5 || geom.w <= 0.001) {
            continue;
        }

        float d = length(p - geom.xy) / max(geom.z, 1.0);
        if (d >= 1.15) {
            continue;
        }

        float w = exp(-2.85 * d * d) * smoothstep(1.15, 0.04, d) * geom.w;
        accum += col.rgb * w;
        total_alpha = total_alpha + w - total_alpha * w;
    }

    // Soft shoulder compression keeps overlapping zones rich without flat white clipping.
    vec3 glow_rgb = accum / (1.0 + accum * 0.25);

    // Subtle lift near core highlights in light mode so daylight washes stay airy.
    if (u_flags.y < 0.5) {
        glow_rgb = mix(glow_rgb, vec3(total_alpha), 0.12 * clamp(total_alpha, 0.0, 1.0));
    }

    float dither = (ign(gl_FragCoord.xy) - 0.5) * (1.25 / 255.0) * u_flags.x * smoothstep(0.0, 0.03, total_alpha);
    float alpha = clamp(total_alpha * mask, 0.0, 1.0);
    vec3 final_rgb = clamp((glow_rgb + vec3(dither)) * mask, vec3(0.0), vec3(alpha));
    frag_color = vec4(final_rgb, alpha);
}
"#;

        let program = compile_program(gl, header, vs_body, fs_body)?;
        let vao = unsafe { gl.create_vertex_array() }?;

        let u_orb_geom = unsafe {
            gl.get_uniform_location(program, "u_orb_geom")
                .or_else(|| gl.get_uniform_location(program, "u_orb_geom[0]"))
        };
        let u_orb_color = unsafe {
            gl.get_uniform_location(program, "u_orb_color")
                .or_else(|| gl.get_uniform_location(program, "u_orb_color[0]"))
        };

        Ok(AmbientProgram {
            vao,
            u_rect_center: unsafe { gl.get_uniform_location(program, "u_rect_center") },
            u_half_size: unsafe { gl.get_uniform_location(program, "u_half_size") },
            u_radii: unsafe { gl.get_uniform_location(program, "u_radii") },
            u_orb_geom,
            u_orb_color,
            u_orb_count: unsafe { gl.get_uniform_location(program, "u_orb_count") },
            u_flags: unsafe { gl.get_uniform_location(program, "u_flags") },
            program,
        })
    }

    fn compile_program(
        gl: &glow::Context,
        header: &str,
        vs_body: &str,
        fs_body: &str,
    ) -> Result<glow::Program, String> {
        let vs = compile_shader(gl, glow::VERTEX_SHADER, &format!("{header}{vs_body}"))?;
        let fs = match compile_shader(gl, glow::FRAGMENT_SHADER, &format!("{header}{fs_body}")) {
            Ok(s) => s,
            Err(err) => {
                unsafe { gl.delete_shader(vs) };
                return Err(err);
            }
        };
        unsafe {
            let prog = gl.create_program()?;
            gl.attach_shader(prog, vs);
            gl.attach_shader(prog, fs);
            gl.link_program(prog);
            let ok = gl.get_program_link_status(prog);
            let log = if ok { String::new() } else { gl.get_program_info_log(prog) };
            gl.detach_shader(prog, vs);
            gl.detach_shader(prog, fs);
            gl.delete_shader(vs);
            gl.delete_shader(fs);
            if !ok {
                gl.delete_program(prog);
                return Err(log);
            }
            Ok(prog)
        }
    }

    fn compile_shader(
        gl: &glow::Context,
        shader_type: u32,
        source: &str,
    ) -> Result<glow::Shader, String> {
        unsafe {
            let shader = gl.create_shader(shader_type)?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                return Err(log);
            }
            Ok(shader)
        }
    }
}
