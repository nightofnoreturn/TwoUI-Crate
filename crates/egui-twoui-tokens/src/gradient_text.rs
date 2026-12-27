//! Native per-vertex gradient text and drop-shadow helpers for `egui`.
//!
//! Colors glyph vertices directly inside [`Galley`] meshes so vertical, horizontal,
//! and diagonal multi-stop gradients render smoothly across HiDPI scaling, CPU
//! fallbacks, OpenGL, WGPU, and WASM without custom shaders.

use std::sync::Arc;

use egui::epaint::TextShape;
use egui::{vec2, Color32, FontId, Galley, Painter, Pos2, Rect, Response, Sense, Ui, Vec2, Widget};

use crate::{font_id, TwoUiFontWeight};

/// A single color stop along a [`TextGradient`] (`0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GradientStop {
    /// Normalized position along the gradient axis (`0.0..=1.0`).
    pub pos: f32,
    /// Target color at this stop.
    pub color: Color32,
}

impl GradientStop {
    /// Creates a clamped gradient stop.
    #[must_use]
    pub fn new(pos: f32, color: Color32) -> Self {
        Self {
            pos: pos.clamp(0.0, 1.0),
            color,
        }
    }
}

/// Multi-stop linear gradient applied across laid-out glyph vertices.
#[derive(Debug, Clone, PartialEq)]
pub struct TextGradient {
    /// Direction angle in degrees (`0.0` = left-to-right, `90.0` = top-to-bottom).
    pub angle_deg: f32,
    /// Sorted color stops spanning `0.0..=1.0`.
    pub stops: Vec<GradientStop>,
}

impl Default for TextGradient {
    fn default() -> Self {
        Self::vertical(
            Color32::from_rgb(0x5E, 0x9E, 0xFF),
            Color32::from_rgb(0xA8, 0x7F, 0xFF),
        )
    }
}

impl TextGradient {
    /// Two-stop vertical gradient running from `top` to `bottom`.
    #[must_use]
    pub fn vertical(top: Color32, bottom: Color32) -> Self {
        Self::linear(90.0, &[top, bottom])
    }

    /// Two-stop horizontal gradient running from `left` to `right`.
    #[must_use]
    pub fn horizontal(left: Color32, right: Color32) -> Self {
        Self::linear(0.0, &[left, right])
    }

    /// Two-stop diagonal gradient running from top-left to bottom-right.
    #[must_use]
    pub fn diagonal(top_left: Color32, bottom_right: Color32) -> Self {
        Self::linear(45.0, &[top_left, bottom_right])
    }

    /// Evenly spaced multi-stop linear gradient at `angle_deg`.
    #[must_use]
    pub fn linear(angle_deg: f32, colors: &[Color32]) -> Self {
        if colors.is_empty() {
            return Self {
                angle_deg,
                stops: vec![GradientStop::new(0.0, Color32::WHITE)],
            };
        }
        if colors.len() == 1 {
            return Self {
                angle_deg,
                stops: vec![
                    GradientStop::new(0.0, colors[0]),
                    GradientStop::new(1.0, colors[0]),
                ],
            };
        }
        let denom = (colors.len() - 1) as f32;
        let stops = colors
            .iter()
            .enumerate()
            .map(|(i, &c)| GradientStop::new(i as f32 / denom, c))
            .collect();
        Self { angle_deg, stops }
    }

    /// Creates a linear gradient from explicit stops (automatically clamped and sorted).
    #[must_use]
    pub fn from_stops(angle_deg: f32, mut stops: Vec<GradientStop>) -> Self {
        for stop in &mut stops {
            stop.pos = stop.pos.clamp(0.0, 1.0);
        }
        stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
        if stops.is_empty() {
            stops.push(GradientStop::new(0.0, Color32::WHITE));
        }
        Self { angle_deg, stops }
    }

    /// Samples the gradient color at normalized position `t` (`0.0..=1.0`).
    #[must_use]
    pub fn sample(&self, t: f32) -> Color32 {
        let t = t.clamp(0.0, 1.0);
        let Some(first) = self.stops.first() else {
            return Color32::WHITE;
        };
        let Some(last) = self.stops.last() else {
            return Color32::WHITE;
        };
        if t <= first.pos || self.stops.len() == 1 {
            return first.color;
        }
        if t >= last.pos {
            return last.color;
        }
        for pair in self.stops.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if t >= a.pos && t <= b.pos {
                let span = (b.pos - a.pos).max(1e-5);
                let local = ((t - a.pos) / span).clamp(0.0, 1.0);
                return a.color.lerp_to_gamma(b.color, local);
            }
        }
        last.color
    }
}

/// Optional offset drop shadow painted beneath gradient text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextShadow {
    /// Screen-space offset in logical points.
    pub offset: Vec2,
    /// Shadow tint color.
    pub color: Color32,
}

impl TextShadow {
    /// Creates a custom text shadow.
    #[must_use]
    pub const fn new(offset: Vec2, color: Color32) -> Self {
        Self { offset, color }
    }

    /// Subtle `(0.0, 1.5)` drop shadow tuned for light or dark polarity.
    #[must_use]
    pub const fn subtle(dark_mode: bool) -> Self {
        let alpha = if dark_mode { 110 } else { 48 };
        Self {
            offset: vec2(0.0, 1.5),
            color: Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
        }
    }
}

/// Clones `galley` and applies `gradient` across every glyph vertex.
///
/// The returned galley can be painted directly with `TextShape::new(pos, galley, Color32::WHITE)`
/// (keeping `override_text_color` as `None`) so per-vertex colors interpolate smoothly
/// across each character.
#[must_use]
pub fn apply_gradient_to_galley(galley: &Arc<Galley>, gradient: &TextGradient) -> Arc<Galley> {
    let mut out = (**galley).clone();
    let bounds = if out.mesh_bounds.is_positive() {
        out.mesh_bounds
    } else {
        out.rect
    };

    let angle_rad = gradient.angle_deg.to_radians();
    let dir = vec2(angle_rad.cos(), angle_rad.sin());

    let corners = [
        bounds.left_top(),
        bounds.right_top(),
        bounds.left_bottom(),
        bounds.right_bottom(),
    ];
    let mut proj_min = f32::INFINITY;
    let mut proj_max = f32::NEG_INFINITY;
    for corner in corners {
        let p = corner.to_vec2().dot(dir);
        proj_min = proj_min.min(p);
        proj_max = proj_max.max(p);
    }
    let span = (proj_max - proj_min).max(1e-5);

    for placed in &mut out.rows {
        let row_offset = placed.pos.to_vec2();
        let row = Arc::make_mut(&mut placed.row);
        let range = row.visuals.glyph_vertex_range.clone();
        let max_len = row.visuals.mesh.vertices.len();
        let start = range.start.min(max_len);
        let end = range.end.min(max_len);
        for vertex in &mut row.visuals.mesh.vertices[start..end] {
            let world_pos = vertex.pos.to_vec2() + row_offset;
            let t = ((world_pos.dot(dir) - proj_min) / span).clamp(0.0, 1.0);
            let target = gradient.sample(t);
            let orig_a = vertex.color.a();
            vertex.color = if orig_a < 255 {
                target.gamma_multiply(f32::from(orig_a) / 255.0)
            } else {
                target
            };
        }
    }

    Arc::new(out)
}

/// Paints a laid-out `galley` with a native linear `gradient` and optional `shadow`.
pub fn paint_gradient_galley(
    painter: &Painter,
    pos: Pos2,
    galley: &Arc<Galley>,
    gradient: &TextGradient,
    shadow: Option<TextShadow>,
) {
    if let Some(sh) = shadow {
        let mut sh_shape = TextShape::new(pos + sh.offset, Arc::clone(galley), sh.color);
        sh_shape.override_text_color = Some(sh.color);
        painter.add(sh_shape);
    }
    let colored = apply_gradient_to_galley(galley, gradient);
    let shape = TextShape::new(pos, colored, Color32::WHITE);
    painter.add(shape);
}

/// Layouts and paints gradient text at `pos`, returning its bounding rectangle.
pub fn paint_gradient_text(
    painter: &Painter,
    pos: Pos2,
    text: impl Into<String>,
    font_id: FontId,
    gradient: &TextGradient,
    shadow: Option<TextShadow>,
    wrap_width: f32,
) -> Rect {
    let galley = painter.layout(text.into(), font_id, Color32::WHITE, wrap_width);
    let size = galley.size();
    paint_gradient_galley(painter, pos, &galley, gradient, shadow);
    Rect::from_min_size(pos, size)
}

/// Display text widget painted with a native per-vertex [`TextGradient`].
pub struct TwoUiGradientText {
    text: String,
    gradient: TextGradient,
    size: f32,
    weight: TwoUiFontWeight,
    explicit_font: Option<FontId>,
    shadow: Option<TextShadow>,
    use_subtle_shadow: bool,
    wrap: bool,
}

impl TwoUiGradientText {
    /// Creates a gradient text widget using display SemiBold sizing (`28pt`) by default.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            gradient: TextGradient::default(),
            size: 28.0,
            weight: TwoUiFontWeight::SemiBold,
            explicit_font: None,
            shadow: None,
            use_subtle_shadow: false,
            wrap: true,
        }
    }

    /// Sets the linear gradient applied across glyph vertices.
    #[must_use]
    pub fn gradient(mut self, gradient: TextGradient) -> Self {
        self.gradient = gradient;
        self
    }

    /// Sets font size in logical points.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(1.0);
        self
    }

    /// Sets the semantic font weight role.
    #[must_use]
    pub fn weight(mut self, weight: TwoUiFontWeight) -> Self {
        self.weight = weight;
        self
    }

    /// Overrides the font family and size directly.
    #[must_use]
    pub fn font(mut self, font: FontId) -> Self {
        self.explicit_font = Some(font);
        self
    }

    /// Applies an explicit drop shadow behind the gradient text.
    #[must_use]
    pub fn shadow(mut self, shadow: TextShadow) -> Self {
        self.shadow = Some(shadow);
        self.use_subtle_shadow = false;
        self
    }

    /// Enables or disables the default subtle `(0.0, 1.5)` drop shadow tuned for light/dark mode.
    #[must_use]
    pub fn subtle_shadow(mut self, enabled: bool) -> Self {
        self.use_subtle_shadow = enabled;
        if enabled {
            self.shadow = None;
        }
        self
    }

    /// Controls whether text wraps to `ui.available_width()`.
    #[must_use]
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
}

impl Widget for TwoUiGradientText {
    fn ui(self, ui: &mut Ui) -> Response {
        let fid = self
            .explicit_font
            .unwrap_or_else(|| font_id(ui, self.size, self.weight));
        let wrap_width = if self.wrap {
            ui.available_width().max(1.0)
        } else {
            f32::INFINITY
        };
        let galley = ui
            .painter()
            .layout(self.text, fid, Color32::WHITE, wrap_width);
        let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
        if ui.is_rect_visible(rect) {
            let shadow = if self.use_subtle_shadow {
                Some(TextShadow::subtle(ui.style().visuals.dark_mode))
            } else {
                self.shadow
            };
            paint_gradient_galley(ui.painter(), rect.min, &galley, &self.gradient, shadow);
        }
        response
    }
}
