//! Touch press recoil, surface elevation, concentric corners, and radial ripple helpers.

use std::f32::consts::{FRAC_PI_2, PI};

use egui::{
    epaint::{Mesh, Shadow},
    pos2, vec2, Color32, CornerRadius, CursorIcon, Frame, InnerResponse, Margin, Pos2, Rect,
    Response, Shape, Stroke, StrokeKind, Ui, Vec2,
};

pub use crate::motion::{
    animate_toggle, animate_toggle_ctx, cubic_bezier, ease_fast_out_slow_in, ease_release,
    ease_sine_in_out_80, ease_sine_out_33, ease_sine_out_70, ease_sine_out_80,
};
use crate::palette::TwoUiPalette;
use crate::tokens::gray;

/// Surface elevation tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ElevationTier {
    /// Flat level (`0dp`).
    Zero,
    /// Subtle level (`2dp`).
    Sm,
    /// Standard floating pill level (`4dp`).
    #[default]
    Md,
    /// Dialogs and floating panes (`8dp`).
    Lg,
    /// High-emphasis overlays (`16dp`).
    Xl,
}

/// Builds an `egui::epaint::Shadow` for the given [`ElevationTier`].
pub fn elevation_shadow(tier: ElevationTier, dark: bool) -> Shadow {
    let (offset_y, blur, light_alpha, dark_alpha) = match tier {
        ElevationTier::Zero => return Shadow::NONE,
        ElevationTier::Sm => (2, 8, 22, 72),
        ElevationTier::Md => (4, 16, 30, 108),
        ElevationTier::Lg => (8, 28, 42, 148),
        ElevationTier::Xl => (12, 36, 54, 180),
    };
    Shadow {
        offset: [0, offset_y],
        blur,
        spread: 0,
        color: Color32::from_black_alpha(if dark { dark_alpha } else { light_alpha }),
    }
}

/// Computes a concentric inner radius given `outer_radius` and `inset`, preserving full rounding when `outer_radius >= 250`.
pub fn concentric_radius(outer_radius: u8, inset: f32) -> CornerRadius {
    if outer_radius >= 250 {
        return CornerRadius::same(255);
    }
    let inner = (f32::from(outer_radius) - inset).max(0.0).round() as u8;
    CornerRadius::same(inner)
}

/// Paints an accessible keyboard focus indicator around `rect`.
pub fn paint_focus_ring(ui: &Ui, rect: Rect, corner_radius: CornerRadius, palette: &TwoUiPalette) {
    let ring_round = CornerRadius {
        nw: if corner_radius.nw >= 250 {
            255
        } else {
            corner_radius.nw.saturating_add(2)
        },
        ne: if corner_radius.ne >= 250 {
            255
        } else {
            corner_radius.ne.saturating_add(2)
        },
        sw: if corner_radius.sw >= 250 {
            255
        } else {
            corner_radius.sw.saturating_add(2)
        },
        se: if corner_radius.se >= 250 {
            255
        } else {
            corner_radius.se.saturating_add(2)
        },
    };
    ui.painter().rect_stroke(
        rect.expand(1.5),
        ring_round,
        Stroke::new(2.0, palette.primary_high),
        StrokeKind::Outside,
    );
}

/// Applies pointer cursor semantics (`PointingHand` when enabled, `NotAllowed` when disabled).
pub fn apply_interactive_cursor(response: Response, enabled: bool) -> Response {
    response.on_hover_cursor(if enabled {
        CursorIcon::PointingHand
    } else {
        CursorIcon::NotAllowed
    })
}

/// Returns a high-contrast dark or light foreground color appropriate for `bg`.
#[must_use]
pub fn contrast_foreground(bg: Color32) -> Color32 {
    let lum = 0.299 * f32::from(bg.r()) + 0.587 * f32::from(bg.g()) + 0.114 * f32::from(bg.b());
    if lum > 168.0 {
        gray::GRAY_100
    } else {
        gray::GRAY_01
    }
}

/// Paints an elevated borderless frosted surface with smooth elevation interpolation (`0.0..=1.0`).
pub fn paint_frosted_surface_elevated(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    fill: Color32,
    tier: ElevationTier,
    dark: bool,
    elevation_t: f32,
) {
    let t = elevation_t.clamp(0.0, 1.0);
    if t <= 0.001 || rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    if let Some(blur_shape) = crate::backdrop_blur::backdrop_blur_shape_elevated(
        ui.ctx(),
        rect,
        corner_radius,
        fill,
        tier,
        dark,
        t,
    ) {
        ui.painter().add(blur_shape);
        return;
    }

    let mut shadow = elevation_shadow(tier, dark);
    if shadow != Shadow::NONE {
        shadow.offset[1] = (f32::from(shadow.offset[1]) * t).round() as i8;
        shadow.blur = (f32::from(shadow.blur) * t).round() as u8;
        shadow.color = shadow.color.gamma_multiply(t);
        if shadow.color.a() > 0 {
            ui.painter().add(shadow.as_shape(rect, corner_radius));
        }
    }
    ui.painter()
        .rect_filled(rect, corner_radius, fill.gamma_multiply(t));
}

/// Paints an elevated borderless frosted surface (using GPU backdrop blur when active).
pub fn paint_frosted_surface(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    fill: Color32,
    _stroke_color: Color32,
    tier: ElevationTier,
    dark: bool,
) {
    paint_frosted_surface_elevated(ui, rect, corner_radius, fill, tier, dark, 1.0);
}

/// Renders `add_contents` inside a borderless floating container backed by GPU backdrop blur
/// when enabled, or a shadowed translucent fill otherwise.
pub fn show_frosted_frame<R>(
    ui: &mut Ui,
    corner_radius: CornerRadius,
    fill: Color32,
    margin: Margin,
    tier: ElevationTier,
    dark: bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let shadow_idx = ui.painter().add(Shape::Noop);
    let surface_idx = ui.painter().add(Shape::Noop);
    let resp = Frame::NONE.inner_margin(margin).show(ui, add_contents);
    let rect = resp.response.rect;

    if let Some(blur_shape) =
        crate::backdrop_blur::backdrop_blur_shape(ui.ctx(), rect, corner_radius, fill, tier, dark)
    {
        ui.painter().set(surface_idx, blur_shape);
    } else {
        let shadow = elevation_shadow(tier, dark);
        if shadow != Shadow::NONE {
            ui.painter()
                .set(shadow_idx, shadow.as_shape(rect, corner_radius));
        }
        ui.painter()
            .set(surface_idx, Shape::rect_filled(rect, corner_radius, fill));
    }

    resp
}

/// Paints either a borderless frosted surface (when [`crate::TwoUiEffects::extended_surface_blur`]
/// is enabled) or a solid elevated surface backed by `solid_fill` and `elevation_shadow`.
pub fn paint_optional_frosted_surface(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    solid_fill: Color32,
    frosted_fill: Color32,
    tier: ElevationTier,
    dark: bool,
) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    if crate::theme::theme_from_ui(ui).effects.extended_surface_blur {
        paint_frosted_surface(
            ui,
            rect,
            corner_radius,
            frosted_fill,
            Color32::TRANSPARENT,
            tier,
            dark,
        );
        return;
    }

    let shadow = elevation_shadow(tier, dark);
    if shadow != Shadow::NONE {
        ui.painter().add(shadow.as_shape(rect, corner_radius));
    }
    ui.painter().rect_filled(rect, corner_radius, solid_fill);
}

/// Renders `add_contents` inside a frosted frame when [`crate::TwoUiEffects::extended_surface_blur`]
/// is enabled, or inside a solid elevated container (`solid_fill`) otherwise.
#[allow(clippy::too_many_arguments)]
pub fn show_optional_frosted_frame<R>(
    ui: &mut Ui,
    corner_radius: CornerRadius,
    solid_fill: Color32,
    frosted_fill: Color32,
    margin: Margin,
    tier: ElevationTier,
    dark: bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    if crate::theme::theme_from_ui(ui).effects.extended_surface_blur {
        return show_frosted_frame(
            ui,
            corner_radius,
            frosted_fill,
            margin,
            tier,
            dark,
            add_contents,
        );
    }

    let shadow_idx = ui.painter().add(Shape::Noop);
    let surface_idx = ui.painter().add(Shape::Noop);
    let resp = Frame::NONE.inner_margin(margin).show(ui, add_contents);
    let rect = resp.response.rect;

    let shadow = elevation_shadow(tier, dark);
    if shadow != Shadow::NONE {
        ui.painter()
            .set(shadow_idx, shadow.as_shape(rect, corner_radius));
    }
    ui.painter().set(
        surface_idx,
        Shape::rect_filled(rect, corner_radius, solid_fill),
    );

    resp
}

/// Paints a floating capsule (`ElevationTier::Md`, borderless pill).
pub fn paint_floating_capsule(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    dark: bool,
    palette: &TwoUiPalette,
) {
    paint_frosted_surface(
        ui,
        rect,
        corner_radius,
        palette.floating_surface,
        Color32::TRANSPARENT,
        ElevationTier::Md,
        dark,
    );
}

/// Computes `0.0..=1.0` press and hover progress (`100ms` press, `350ms` `(0.22, 0.25, 0.0, 1.0)` release).
pub fn interaction_factors(ui: &Ui, response: &Response) -> (f32, f32) {
    let pressed = response.is_pointer_button_down_on()
        || (response.has_focus() && ui.input(|i| i.key_down(egui::Key::Space)));
    let press_dur = if pressed { 0.10 } else { 0.35 };
    let linear_press = ui
        .ctx()
        .animate_bool_with_time(response.id.with("twoui_press"), pressed, press_dur);
    let press_t = if pressed {
        linear_press
    } else {
        1.0 - ease_release(1.0 - linear_press)
    };
    let hover_t = animate_toggle(
        ui,
        response.id.with("twoui_hover"),
        response.hovered(),
        0.15,
        ease_sine_out_80,
    );
    (press_t, hover_t)
}

/// Applies subtle press recoil shrink to `rect` without altering layout allocation.
pub fn recoil_rect(rect: Rect, press_t: f32, max_shrink_px: f32) -> Rect {
    if press_t <= 0.001 {
        return rect;
    }
    let delta = max_shrink_px * press_t;
    let max_safe = (rect.width().min(rect.height()) * 0.12).min(delta);
    rect.shrink2(Vec2::splat(max_safe))
}

/// Blends an interactive state overlay (hover + press) onto `base_fill`.
pub fn interactive_fill(
    base_fill: Color32,
    palette: &TwoUiPalette,
    hover_t: f32,
    press_t: f32,
) -> Color32 {
    let mut result = base_fill;
    if hover_t > 0.001 {
        result = result.blend(palette.hover_overlay.gamma_multiply(hover_t));
    }
    if press_t > 0.001 {
        result = result.blend(palette.press_overlay.gamma_multiply(press_t));
    }
    result
}

/// Paints a hover/press overlay pill directly over `rect`.
pub fn paint_state_overlay(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    palette: &TwoUiPalette,
    hover_t: f32,
    press_t: f32,
) {
    if hover_t > 0.001 {
        ui.painter().rect_filled(
            rect,
            corner_radius,
            palette.hover_overlay.gamma_multiply(hover_t),
        );
    }
    if press_t > 0.001 {
        ui.painter().rect_filled(
            rect,
            corner_radius,
            palette.press_overlay.gamma_multiply(press_t),
        );
    }
}

/// Paints a full-pill press highlight covering the exact `rect` and `corner_radius`.
pub fn paint_pill_press_ripple(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    palette: &TwoUiPalette,
    press_t: f32,
) {
    if press_t <= 0.001 || rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let dark = palette.round_and_bg.r() < 40;
    let alpha = if dark {
        (60.0 * press_t).round() as u8
    } else {
        (40.0 * press_t).round() as u8
    };
    let col = if dark {
        Color32::from_white_alpha(alpha)
    } else {
        Color32::from_black_alpha(alpha)
    };
    ui.painter().rect_filled(rect, corner_radius, col);
}

#[derive(Clone, Copy)]
struct TouchRippleMem {
    origin: Pos2,
    start_time: f64,
    release_time: Option<f64>,
    active: bool,
    was_down: bool,
}

/// Paints press feedback clipped inside the rounded `rect` (`corner_radius`):
/// uniform press tint recoil (`100ms` enter / `350ms` `ease_sine_out_33` release) by default,
/// or a pointer-origin radial wave when [`crate::TwoUiEffects::radial_ripple`] is enabled.
pub fn paint_touch_ripple(
    ui: &Ui,
    rect: Rect,
    corner_radius: CornerRadius,
    palette: &TwoUiPalette,
    response: &Response,
) {
    if rect.width() <= 2.0 || rect.height() <= 2.0 {
        return;
    }
    let ctx = ui.ctx();
    let now = ctx.input(|i| i.time);
    let key = response.id.with("twoui_touch_ripple");
    let down = response.is_pointer_button_down_on()
        || (response.has_focus() && ui.input(|i| i.key_down(egui::Key::Space)));

    let mem = ctx.data_mut(|d| {
        let state = d.get_temp_mut_or_insert_with(key, || TouchRippleMem {
            origin: rect.center(),
            start_time: now,
            release_time: None,
            active: false,
            was_down: false,
        });
        if down && !state.was_down {
            let safe = rect.shrink(1.0);
            let raw = response
                .interact_pointer_pos()
                .unwrap_or_else(|| rect.center());
            state.origin = pos2(
                raw.x.clamp(safe.left(), safe.right()),
                raw.y.clamp(safe.top(), safe.bottom()),
            );
            state.start_time = now;
            state.release_time = None;
            state.active = true;
        } else if !down && state.was_down && state.active && state.release_time.is_none() {
            state.release_time = Some(now);
        }
        state.was_down = down;
        *state
    });

    if !mem.active {
        return;
    }

    let dark = palette.round_and_bg.r() < 40;
    let radial = crate::theme::theme_from_ui(ui).effects.radial_ripple;

    if !radial {
        let enter = ((now - mem.start_time) as f32 / 0.10).clamp(0.0, 1.0);
        let exit = if let Some(rel) = mem.release_time {
            1.0 - ease_sine_out_33(((now - rel) as f32 / 0.35).clamp(0.0, 1.0))
        } else {
            1.0
        };
        if exit <= 0.001 {
            ctx.data_mut(|d| {
                d.insert_temp(
                    key,
                    TouchRippleMem {
                        active: false,
                        ..mem
                    },
                );
            });
            return;
        }
        if enter < 1.0 || mem.release_time.is_some() {
            ctx.request_repaint();
        }
        let intensity = enter * exit;
        let peak_alpha = if dark { 38.0 } else { 25.0 };
        let alpha = (peak_alpha * intensity).round() as u8;
        if alpha > 0 {
            let col = if dark {
                Color32::from_white_alpha(alpha)
            } else {
                Color32::from_black_alpha(alpha)
            };
            ui.painter().rect_filled(rect, corner_radius, col);
        }
        return;
    }

    let expand_t = ease_sine_out_80(((now - mem.start_time) as f32 / 0.24).clamp(0.0, 1.0));
    let fade = if let Some(rel) = mem.release_time {
        1.0 - ease_sine_out_33(((now - rel) as f32 / 0.22).clamp(0.0, 1.0))
    } else {
        1.0
    };

    if fade <= 0.001 {
        ctx.data_mut(|d| {
            d.insert_temp(
                key,
                TouchRippleMem {
                    active: false,
                    ..mem
                },
            );
        });
        return;
    }

    if expand_t < 1.0 || mem.release_time.is_some() {
        ctx.request_repaint();
    }

    let origin = mem.origin;
    let max_dist = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ]
    .into_iter()
    .map(|c| c.distance(origin))
    .fold(0.0_f32, f32::max);
    let radius = (max_dist * expand_t).max(1.0);
    let r_core = radius * 0.72;
    let feather = (radius - r_core).max(1e-3);

    let peak_alpha = ((if dark { 44.0 } else { 28.0 }) * fade).round() as u8;
    if peak_alpha == 0 {
        return;
    }
    let peak_col = if dark {
        Color32::from_white_alpha(peak_alpha)
    } else {
        Color32::from_black_alpha(peak_alpha)
    };
    let zero_col = if dark {
        Color32::from_white_alpha(0)
    } else {
        Color32::from_black_alpha(0)
    };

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

    let n = perim.len();
    if n < 3 {
        return;
    }
    let mut mesh = Mesh::default();
    mesh.colored_vertex(origin, peak_col);

    for pt in &perim {
        let delta = *pt - origin;
        let dist = delta.length().max(1e-3);
        let dir = delta / dist;
        let r1 = r_core.min(dist);
        let r2 = radius.min(dist);
        let outer_col = if dist <= r_core {
            peak_col
        } else if dist <= radius {
            let t = 1.0 - (dist - r_core) / feather;
            let a = (f32::from(peak_alpha) * t).round() as u8;
            if dark {
                Color32::from_white_alpha(a)
            } else {
                Color32::from_black_alpha(a)
            }
        } else {
            zero_col
        };
        mesh.colored_vertex(origin + dir * r1, peak_col);
        mesh.colored_vertex(origin + dir * r2, outer_col);
    }

    for i in 0..n {
        let next = (i + 1) % n;
        let i_in = 1 + (i * 2) as u32;
        let i_out = i_in + 1;
        let n_in = 1 + (next * 2) as u32;
        let n_out = n_in + 1;
        mesh.add_triangle(0, i_in, n_in);
        mesh.add_triangle(i_in, i_out, n_out);
        mesh.add_triangle(i_in, n_out, n_in);
    }

    ui.painter().add(Shape::mesh(mesh));
}
