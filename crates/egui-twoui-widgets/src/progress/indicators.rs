use std::f32::consts::TAU;

use egui::{
    pos2, vec2, Color32, CornerRadius, CursorIcon, Key, Mesh, Rect, Response, Role, Sense, Shape,
    Ui, Vec2, Widget, WidgetInfo,
};
use egui_twoui_tokens::{
    animate_spring, animate_toggle, ease_elastic_40, ease_sine_out_80, theme_from_ui,
    SpringConfig,
};

/// Clamps `index` safely within `0..count` (returning `0` when `count == 0`).
pub fn clamp_page_index(index: usize, count: usize) -> usize {
    if count == 0 {
        0
    } else {
        index.min(count - 1)
    }
}

/// Visual marker size for [`TwoUiPageIndicator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PageIndicatorSize {
    /// Standard compact `6dp` marker dots.
    #[default]
    Small,
    /// Large `8dp` marker dots.
    Large,
}

/// Interactive pagination dot/capsule strip for carousels and paged headers.
pub struct TwoUiPageIndicator<'a> {
    id_salt: &'a str,
    count: usize,
    current: &'a mut usize,
    size: PageIndicatorSize,
    capsule_active: bool,
    active_color: Option<Color32>,
    inactive_color: Option<Color32>,
}

impl<'a> TwoUiPageIndicator<'a> {
    pub fn new(id_salt: &'a str, count: usize, current: &'a mut usize) -> Self {
        Self {
            id_salt,
            count,
            current,
            size: PageIndicatorSize::Small,
            capsule_active: true,
            active_color: None,
            inactive_color: None,
        }
    }

    pub fn size(mut self, size: PageIndicatorSize) -> Self {
        self.size = size;
        self
    }

    /// Stretches the active marker into a pill capsule (`true` by default).
    pub fn capsule_active(mut self, capsule: bool) -> Self {
        self.capsule_active = capsule;
        self
    }

    pub fn active_color(mut self, color: Color32) -> Self {
        self.active_color = Some(color);
        self
    }

    pub fn inactive_color(mut self, color: Color32) -> Self {
        self.inactive_color = Some(color);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        ui.push_id(self.id_salt, |ui| {
            if self.count == 0 {
                let (_, resp) = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
                return resp;
            }
            *self.current = clamp_page_index(*self.current, self.count);

            let theme = theme_from_ui(ui);
            let p = &theme.palette;
            let on_col = self.active_color.unwrap_or(p.primary);
            let off_col = self
                .inactive_color
                .unwrap_or_else(|| p.text_muted.gamma_multiply(0.45));

            let (dot_d, cap_w, gap) = match self.size {
                PageIndicatorSize::Small => (6.0_f32, 18.0_f32, 6.0_f32),
                PageIndicatorSize::Large => (8.0_f32, 22.0_f32, 8.0_f32),
            };
            let cell_h = dot_d + 12.0;

            let mut changed = false;
            let mut combined: Option<Response> = None;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for i in 0..self.count {
                    let is_active = *self.current == i;
                    let t = if theme.effects.expressive_motion {
                        animate_spring(
                            ui,
                            ui.make_persistent_id(("pg_dot", i)),
                            if is_active { 1.0 } else { 0.0 },
                            SpringConfig::SNAPPY,
                        )
                        .clamp(0.0, 1.15)
                    } else {
                        animate_toggle(
                            ui,
                            ui.make_persistent_id(("pg_dot", i)),
                            is_active,
                            0.18,
                            ease_sine_out_80,
                        )
                    };

                    let w = if self.capsule_active {
                        egui::lerp(dot_d..=cap_w, t.clamp(0.0, 1.0))
                    } else {
                        dot_d * (1.0 + 0.15 * t)
                    };
                    let hit_w = w + 6.0;
                    let (rect, mut resp) =
                        ui.allocate_exact_size(vec2(hit_w, cell_h), Sense::click());
                    resp = resp.on_hover_cursor(CursorIcon::PointingHand);

                    if resp.clicked() && *self.current != i {
                        *self.current = i;
                        changed = true;
                    }

                    if ui.is_rect_visible(rect) {
                        let col = off_col.lerp_to_gamma(on_col, t.clamp(0.0, 1.0));
                        let draw_r = Rect::from_center_size(rect.center(), vec2(w, dot_d));
                        ui.painter()
                            .rect_filled(draw_r, CornerRadius::same(dot_d.ceil() as u8), col);
                    }

                    resp.widget_info(|| {
                        WidgetInfo::selected(Role::RadioButton, true, is_active, format!("Page {}", i + 1))
                    });
                    combined = Some(match combined.take() {
                        Some(prev) => prev.union(resp),
                        None => resp,
                    });
                }
            });

            let mut resp = combined.expect("non-empty page indicator");
            if resp.hovered() {
                if ui.input(|i| i.key_pressed(Key::ArrowRight))
                    && *self.current + 1 < self.count
                {
                    *self.current += 1;
                    changed = true;
                } else if ui.input(|i| i.key_pressed(Key::ArrowLeft)) && *self.current > 0 {
                    *self.current -= 1;
                    changed = true;
                }
            }
            if changed {
                resp.mark_changed();
            }
            resp
        })
        .inner
    }
}

/// Evaluates the normalized radial contour radius (`0.55..=1.02`) at angle `theta` (radians)
/// for one of the 7 geometric morph shapes in [`TwoUiLoadingIndicator`].
pub fn morph_radius_at(shape_idx: usize, theta: f32) -> f32 {
    match shape_idx % 7 {
        // Soft 10-lobe burst
        0 => 0.80 + 0.14 * (10.0 * theta).cos(),
        // 9-scallop cookie
        1 => 0.78 + 0.15 * (9.0 * theta).cos().abs(),
        // Rounded pentagon
        2 => 0.78 / (0.86 + 0.11 * (5.0 * theta).cos()),
        // Rounded capsule / pill
        3 => {
            let sx = theta.cos();
            let sy = theta.sin() * 1.42;
            (0.84 / (sx * sx + sy * sy).sqrt().max(0.65)).clamp(0.56, 0.96)
        }
        // 8-petal sunny flower
        4 => 0.79 + 0.16 * (8.0 * theta).cos(),
        // 4-lobe clover
        5 => 0.77 + 0.18 * (4.0 * theta).cos(),
        // Smooth tilted oval
        _ => 0.82 + 0.12 * (2.0 * theta).cos(),
    }
}

/// Expressive morphing geometric polygon loading indicator driven by a continuous rotation +
/// elastic shape-morph cycle (`650ms` per shape across 7 contours).
pub struct TwoUiLoadingIndicator {
    size: f32,
    contained: bool,
    color: Option<Color32>,
    container_color: Option<Color32>,
}

impl Default for TwoUiLoadingIndicator {
    fn default() -> Self {
        Self::new()
    }
}

impl TwoUiLoadingIndicator {
    pub fn new() -> Self {
        Self {
            size: 48.0,
            contained: false,
            color: None,
            container_color: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(24.0, 120.0);
        self
    }

    /// Wraps the morphing indicator inside a circular tonal container plate.
    pub fn contained(mut self, contained: bool) -> Self {
        self.contained = contained;
        self
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    pub fn container_color(mut self, color: Color32) -> Self {
        self.container_color = Some(color);
        self
    }
}

impl Widget for TwoUiLoadingIndicator {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());

        if ui.is_rect_visible(rect) {
            ui.ctx().request_repaint();

            if self.contained {
                let plate = self.container_color.unwrap_or(p.surface_container);
                ui.painter()
                    .circle_filled(rect.center(), self.size * 0.5, plate);
            }

            let duration_per_shape = 0.65_f32;
            let now = ui.input(|i| i.time) as f32;
            let cycles = now / duration_per_shape;
            let base_cycle = cycles.floor();
            let frac = cycles - base_cycle;
            let spring_t = ease_elastic_40(frac);

            let shape_a = (base_cycle as usize) % 7;
            let shape_b = (shape_a + 1) % 7;

            let rot_deg = (50.0 + 90.0) * base_cycle + 50.0 * frac + 90.0 * spring_t;
            let rot_rad = (rot_deg - 90.0).to_radians();

            let max_r = if self.contained {
                self.size * 0.34
            } else {
                self.size * 0.45
            };
            let fill_col = self.color.unwrap_or(p.primary);
            let center = rect.center();

            const STEPS: usize = 64;
            let mut mesh = Mesh::default();
            mesh.colored_vertex(center, fill_col);
            for i in 0..STEPS {
                let theta = (i as f32 / STEPS as f32) * TAU;
                let ra = morph_radius_at(shape_a, theta);
                let rb = morph_radius_at(shape_b, theta);
                let r = egui::lerp(ra..=rb, spring_t).clamp(0.45, 1.05) * max_r;
                let world_a = theta + rot_rad;
                mesh.colored_vertex(
                    pos2(center.x + r * world_a.cos(), center.y + r * world_a.sin()),
                    fill_col,
                );
            }
            for i in 0..STEPS {
                let v1 = 1 + i as u32;
                let v2 = 1 + ((i + 1) % STEPS) as u32;
                mesh.add_triangle(0, v1, v2);
            }
            ui.painter().add(Shape::mesh(mesh));
        }

        response
    }
}

#[cfg(test)]
mod tests {
    use super::{clamp_page_index, morph_radius_at};

    #[test]
    fn clamp_page_index_handles_empty_and_bounds() {
        assert_eq!(clamp_page_index(3, 0), 0);
        assert_eq!(clamp_page_index(5, 3), 2);
        assert_eq!(clamp_page_index(1, 4), 1);
    }

    #[test]
    fn morph_shapes_stay_bounded_and_finite() {
        for shape in 0..7 {
            for step in 0..32 {
                let theta = (step as f32 / 32.0) * std::f32::consts::TAU;
                let r = morph_radius_at(shape, theta);
                assert!(r.is_finite() && (0.5..=1.05).contains(&r));
            }
        }
    }
}
