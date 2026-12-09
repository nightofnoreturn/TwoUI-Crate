//! Localized hero card aura bleed + specular rim and desktop-adapted 3-tier reactive halo.

use std::f32::consts::{FRAC_PI_2, PI};

use egui::epaint::Mesh;
use egui::{pos2, vec2, Color32, CornerRadius, Pos2, Rect, Response, Shape, Stroke, Ui};

use super::backdrop::build_radial_orb_mesh;
use super::palette_extract::ambient_wash_color;
use crate::motion::{animate_toggle, ease_sine_out_33, ease_sine_out_80};
use crate::palette::{harmonize_primary_color, hsb_to_rgb, rgb_to_hsb};
use crate::theme::theme_from_ui;

/// Localized hero card aura with smooth under-card bleed and a delicate top specular edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardAura {
    color: Color32,
    intensity: f32,
    bleed: f32,
    specular_top: bool,
    icon_center: Option<Pos2>,
}

impl CardAura {
    pub fn new(color: Color32) -> Self {
        Self {
            color: harmonize_primary_color(color),
            intensity: 1.0,
            bleed: 28.0,
            specular_top: true,
            icon_center: None,
        }
    }

    pub fn intensity(mut self, intensity: f32) -> Self {
        self.intensity = intensity.clamp(0.0, 2.0);
        self
    }

    /// Distance in logical points that the lower aura softly bleeds past the card bottom edge.
    pub fn bleed(mut self, bleed_pt: f32) -> Self {
        self.bleed = bleed_pt.max(0.0);
        self
    }

    /// Enables a thin top-edge glass sheen along the card perimeter.
    pub fn specular_top(mut self, enabled: bool) -> Self {
        self.specular_top = enabled;
        self
    }

    /// Optional focal center inside the card where internal ambient radiance peaks.
    pub fn icon_center(mut self, center: Pos2) -> Self {
        self.icon_center = Some(center);
        self
    }

    /// Paints the under-card radiance that softly leaks onto the surrounding canvas.
    pub fn paint_behind(&self, ui: &Ui, rect: Rect, _corner_radius: CornerRadius) {
        if self.intensity <= 0.001 || rect.width() <= 4.0 || rect.height() <= 4.0 {
            return;
        }
        let dark = theme_from_ui(ui).mode.is_dark();
        let center = pos2(rect.center().x, rect.center().y + rect.height() * 0.24);
        let rad = (rect.width() * 0.46 + self.bleed).max(24.0);
        let wash = ambient_wash_color(self.color, dark, 0.72 * self.intensity);
        if wash.a() > 0 {
            ui.painter()
                .add(build_radial_orb_mesh(center, rad, 2.8, wash));
        }
    }

    /// Paints interior focal radiance (clipped inside the card) and the top specular rim highlight.
    pub fn paint_overlay(&self, ui: &Ui, rect: Rect, corner_radius: CornerRadius) {
        if self.intensity <= 0.001 || rect.width() <= 4.0 || rect.height() <= 4.0 {
            return;
        }
        let dark = theme_from_ui(ui).mode.is_dark();
        let inner_center = self
            .icon_center
            .unwrap_or_else(|| pos2(rect.center().x, rect.top() + rect.height() * 0.42));
        let inner_rad = (rect.width().min(rect.height()) * 0.62).max(20.0);
        let inner_col = ambient_wash_color(self.color, dark, 0.92 * self.intensity);
        if inner_col.a() > 0 {
            let clipped = ui.painter().with_clip_rect(rect);
            clipped.add(build_radial_orb_mesh(inner_center, inner_rad, 2.4, inner_col));
        }

        if self.specular_top {
            let sheen_alpha = if dark {
                (38.0 * self.intensity).round().clamp(0.0, 90.0) as u8
            } else {
                (110.0 * self.intensity).round().clamp(0.0, 180.0) as u8
            };
            let sheen_col = Color32::from_white_alpha(sheen_alpha);
            let r_nw = f32::from(corner_radius.nw).min(rect.height() * 0.4);
            let r_ne = f32::from(corner_radius.ne).min(rect.height() * 0.4);
            let left = rect.left() + r_nw.max(10.0);
            let right = (rect.right() - r_ne.max(10.0)).max(left + 4.0);
            let y = rect.top() + 1.0;
            ui.painter()
                .line_segment([pos2(left, y), pos2(right, y)], Stroke::new(1.0, sheen_col));
        }
    }
}

/// Convenience helper painting under-card aura bleed and top specular highlight.
pub fn paint_card_aura(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    color: Color32,
    intensity: f32,
) {
    let aura = CardAura::new(color).intensity(intensity);
    aura.paint_behind(ui, rect, corner_radius);
    aura.paint_overlay(ui, rect, corner_radius);
}

#[derive(Clone, Copy)]
struct HaloDecayMem {
    active: bool,
    was_down: bool,
    start_time: f64,
    release_time: Option<f64>,
}

/// Interactive button/pad bloom combining gentle cursor approach rim, calm dim hover, and bright
/// press bloom with smooth phosphor afterglow decay.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReactiveHalo {
    color: Color32,
    intensity: f32,
    proximity_radius: f32,
    proximity_enabled: bool,
    spread: f32,
}

impl ReactiveHalo {
    pub fn new(color: Color32) -> Self {
        Self {
            color: harmonize_primary_color(color),
            intensity: 1.0,
            proximity_radius: 96.0,
            proximity_enabled: true,
            spread: 14.0,
        }
    }

    pub fn intensity(mut self, intensity: f32) -> Self {
        self.intensity = intensity.clamp(0.0, 2.0);
        self
    }

    /// Distance in logical points around the widget where gentle cursor approach rim starts.
    pub fn proximity_radius(mut self, radius_pt: f32) -> Self {
        self.proximity_radius = radius_pt.max(0.0);
        self
    }

    /// Toggles cursor-approach proximity rim on desktop hover.
    pub fn proximity(mut self, enabled: bool) -> Self {
        self.proximity_enabled = enabled;
        self
    }

    /// Outer bloom spread distance in logical points when pressed.
    pub fn spread(mut self, spread_pt: f32) -> Self {
        self.spread = spread_pt.clamp(2.0, 40.0);
        self
    }

    /// Paints the 3-tier reactive halo (approach -> calm hover -> bright press bloom + decay).
    pub fn paint(
        &self,
        ui: &Ui,
        rect: Rect,
        corner_radius: CornerRadius,
        response: &Response,
    ) {
        if self.intensity <= 0.001 || rect.width() <= 2.0 || rect.height() <= 2.0 {
            return;
        }
        let ctx = ui.ctx();
        let dark = theme_from_ui(ui).mode.is_dark();

        let ptr = ctx.pointer_hover_pos();
        let dist = ptr.map_or(f32::INFINITY, |p| distance_to_rect(p, rect));
        let prox_t = if self.proximity_enabled
            && dist > 0.0
            && dist < self.proximity_radius
            && !response.hovered()
        {
            let norm = (1.0 - dist / self.proximity_radius.max(1.0)).clamp(0.0, 1.0);
            norm * norm
        } else {
            0.0
        };

        let hover_t = animate_toggle(
            ui,
            response.id.with("twoui_halo_hov"),
            response.hovered(),
            0.16,
            ease_sine_out_80,
        );

        let down = response.is_pointer_button_down_on()
            || (response.has_focus() && ui.input(|i| i.key_down(egui::Key::Space)));
        let now = ctx.input(|i| i.time);
        let decay_key = response.id.with("twoui_halo_decay");
        let mem = ctx.data_mut(|d| {
            let st = d.get_temp_mut_or_insert_with(decay_key, || HaloDecayMem {
                active: false,
                was_down: false,
                start_time: now,
                release_time: None,
            });
            if down && !st.was_down {
                st.active = true;
                st.start_time = now;
                st.release_time = None;
            } else if !down && st.was_down && st.active && st.release_time.is_none() {
                st.release_time = Some(now);
            }
            st.was_down = down;
            *st
        });

        let mut press_glow = 0.0_f32;
        if mem.active {
            let enter = ((now - mem.start_time) as f32 / 0.06).clamp(0.0, 1.0);
            let decay = if let Some(rel) = mem.release_time {
                1.0 - ease_sine_out_33(((now - rel) as f32 / 0.34).clamp(0.0, 1.0))
            } else {
                1.0
            };
            press_glow = enter * decay;
            if decay <= 0.001 {
                ctx.data_mut(|d| {
                    d.insert_temp(
                        decay_key,
                        HaloDecayMem {
                            active: false,
                            ..mem
                        },
                    );
                });
                press_glow = 0.0;
            } else if enter < 1.0 || mem.release_time.is_some() {
                ctx.request_repaint();
            }
        }

        if prox_t <= 0.004 && hover_t <= 0.004 && press_glow <= 0.004 {
            return;
        }

        let (h, s, b) = rgb_to_hsb(self.color);
        let rim_rgb = if dark {
            hsb_to_rgb(h, (s * 0.85).clamp(0.45, 0.90), (b + 0.16).clamp(0.75, 1.0), 255)
        } else {
            hsb_to_rgb(h, (s * 0.90).clamp(0.50, 0.92), (b * 0.85).clamp(0.45, 0.85), 255)
        };

        // 1. Directional gentle proximity rim when cursor approaches neighboring keys.
        if prox_t > 0.004 {
            if let Some(pointer) = ptr {
                let prox_alpha = if dark { 0.22 } else { 0.16 } * prox_t * self.intensity;
                paint_directional_rim(
                    ui,
                    rect,
                    corner_radius,
                    pointer,
                    rim_rgb,
                    prox_alpha,
                    1.2,
                );
            }
        }

        // 2 & 3. Outer bloom + calm dim hover vs bright press bloom.
        let halo_alpha = ((0.16 * hover_t) + (0.62 * press_glow)).min(0.78)
            * if dark { 1.0 } else { 0.62 }
            * self.intensity;
        if halo_alpha > 0.004 {
            let spread = self.spread * (0.55 * hover_t + 1.0 * press_glow).clamp(0.35, 1.15);
            ui.painter().add(build_outer_halo_mesh(
                rect,
                corner_radius,
                spread,
                self.color.gamma_multiply(halo_alpha),
            ));
        }

        let fill_alpha = ((0.06 * hover_t) + (0.16 * press_glow)).min(0.24)
            * if dark { 1.0 } else { 0.72 }
            * self.intensity;
        if fill_alpha > 0.004 {
            ui.painter()
                .rect_filled(rect, corner_radius, self.color.gamma_multiply(fill_alpha));
        }

        let rim_alpha = ((0.24 * hover_t) + (0.78 * press_glow)).min(0.90)
            * if dark { 1.0 } else { 0.75 }
            * self.intensity;
        if rim_alpha > 0.004 {
            let stroke_w = 1.0 + 0.55 * press_glow;
            ui.painter().rect_stroke(
                rect,
                corner_radius,
                Stroke::new(stroke_w, rim_rgb.gamma_multiply(rim_alpha)),
                egui::StrokeKind::Inside,
            );
        }
    }
}

/// Convenience helper painting the 3-tier [`ReactiveHalo`] around a button/pad.
pub fn paint_reactive_halo(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    color: Color32,
    response: &Response,
) {
    ReactiveHalo::new(color).paint(ui, rect, corner_radius, response);
}

fn distance_to_rect(p: Pos2, rect: Rect) -> f32 {
    let dx = (rect.left() - p.x).max(0.0).max(p.x - rect.right());
    let dy = (rect.top() - p.y).max(0.0).max(p.y - rect.bottom());
    (dx * dx + dy * dy).sqrt()
}

fn rounded_perimeter(rect: Rect, corner_radius: CornerRadius) -> Vec<Pos2> {
    let half_min = (rect.width() * 0.5).min(rect.height() * 0.5);
    let r_ne = f32::from(corner_radius.ne).min(half_min);
    let r_se = f32::from(corner_radius.se).min(half_min);
    let r_sw = f32::from(corner_radius.sw).min(half_min);
    let r_nw = f32::from(corner_radius.nw).min(half_min);

    let mut perim = Vec::with_capacity(32);
    let corners = [
        (pos2(rect.right() - r_ne, rect.top() + r_ne), r_ne, -FRAC_PI_2, 0.0),
        (pos2(rect.right() - r_se, rect.bottom() - r_se), r_se, 0.0, FRAC_PI_2),
        (pos2(rect.left() + r_sw, rect.bottom() - r_sw), r_sw, FRAC_PI_2, PI),
        (pos2(rect.left() + r_nw, rect.top() + r_nw), r_nw, PI, 1.5 * PI),
    ];
    for (center, rad, a0, a1) in corners {
        if rad <= 0.25 {
            perim.push(center);
        } else {
            let steps = 7usize;
            for s in 0..=steps {
                let a = egui::lerp(a0..=a1, s as f32 / steps as f32);
                perim.push(center + vec2(a.cos(), a.sin()) * rad);
            }
        }
    }
    perim
}

fn paint_directional_rim(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    pointer: Pos2,
    rim_rgb: Color32,
    peak_alpha: f32,
    stroke_w: f32,
) {
    let perim = rounded_perimeter(rect, corner_radius);
    let n = perim.len();
    if n < 3 {
        return;
    }
    let falloff_dist = (rect.width().max(rect.height()) * 0.95).max(32.0);
    for i in 0..n {
        let a = perim[i];
        let b = perim[(i + 1) % n];
        let mid = pos2((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
        let d = mid.distance(pointer);
        let w = (1.0 - (d / falloff_dist).clamp(0.0, 1.0)).powi(2);
        let alpha = (peak_alpha * w).clamp(0.0, 1.0);
        if alpha > 0.008 {
            ui.painter()
                .line_segment([a, b], Stroke::new(stroke_w, rim_rgb.gamma_multiply(alpha)));
        }
    }
}

fn build_outer_halo_mesh(
    rect: Rect,
    corner_radius: CornerRadius,
    spread: f32,
    color: Color32,
) -> Shape {
    let perim = rounded_perimeter(rect, corner_radius);
    let n = perim.len();
    if n < 3 {
        return Shape::Noop;
    }

    let c = rect.center();
    let ring_fracts = [0.0_f32, 0.35, 0.70, 1.0];
    let ring_alphas = [1.0_f32, 0.48, 0.14, 0.0];
    let mut mesh = Mesh::default();

    for (r_idx, &frac) in ring_fracts.iter().enumerate() {
        let col = if ring_alphas[r_idx] <= 0.0 {
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0)
        } else {
            color.gamma_multiply(ring_alphas[r_idx])
        };
        let dist = spread * frac;
        for &pt in &perim {
            let dir = (pt - c).normalized();
            mesh.colored_vertex(pt + dir * dist, col);
        }
    }

    for r_idx in 0..(ring_fracts.len() - 1) {
        let b0 = r_idx * n;
        let b1 = (r_idx + 1) * n;
        for i in 0..n {
            let next = (i + 1) % n;
            let i0 = (b0 + i) as u32;
            let i1 = (b0 + next) as u32;
            let o0 = (b1 + i) as u32;
            let o1 = (b1 + next) as u32;
            mesh.add_triangle(i0, o0, o1);
            mesh.add_triangle(i0, o1, i1);
        }
    }

    Shape::mesh(mesh)
}
