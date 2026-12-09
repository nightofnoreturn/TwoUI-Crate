//! Design tokens, light/dark palettes, theme management, and touch recoil helpers for `egui`.

#[cfg(feature = "ambient")]
pub mod ambient;
pub mod backdrop_blur;
pub mod feedback;
pub mod motion;
pub mod palette;
pub mod system_mode;
pub mod theme;
pub mod tokens;
pub mod typography;

#[cfg(feature = "ambient")]
pub use ambient::{
    ambient_wash_color, enable_ambient_shaders, is_ambient_shader_enabled, paint_card_aura,
    paint_reactive_halo, set_ambient_shaders_enabled, AmbientBackdrop, AmbientOrb, AmbientPalette,
    CardAura, ReactiveHalo,
};
pub use backdrop_blur::{
    enable_backdrop_blur, is_backdrop_blur_enabled, set_backdrop_blur_enabled,
};
pub use feedback::{
    concentric_radius, elevation_shadow, interaction_factors, interactive_fill,
    paint_floating_capsule, paint_frosted_surface, paint_frosted_surface_elevated,
    paint_optional_frosted_surface, paint_pill_press_ripple, paint_state_overlay,
    paint_touch_ripple, recoil_rect, show_frosted_frame, show_optional_frosted_frame,
    ElevationTier,
};
pub use motion::{
    animate_presence, animate_presence_ctx, animate_spring, animate_spring_2d,
    animate_spring_2d_ctx, animate_spring_ctx, animate_toggle, animate_toggle_ctx, cubic_bezier,
    ease_elastic, ease_elastic_40, ease_elastic_50, ease_fast_out_slow_in, ease_release,
    ease_sine_in_out_70, ease_sine_in_out_80, ease_sine_in_out_90, ease_sine_out_33,
    ease_sine_out_70, ease_sine_out_80, PresenceState, Spring1D, Spring2D, SpringConfig,
};
pub use palette::{harmonize_primary_color, hsb_to_rgb, rgb_to_hsb, TwoUiMode, TwoUiPalette};
pub use system_mode::detect_system_mode;
pub use theme::{
    apply_theme, install_themes, install_themes_with_preference, set_effects,
    set_show_button_shapes, theme_from_ctx, theme_from_ui, TwoUiEffects, TwoUiTheme,
};
pub use tokens::{colors, dimens, gray};
#[cfg(feature = "font")]
pub use typography::install_typography;
pub use typography::{
    build_variable_font_definitions, font_id, font_id_for, has_twoui_fonts, install_custom_font,
    install_custom_variable_font, reset_default_fonts, TwoUiFontWeight, TwoUiTypography,
};

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2, Color32, Context, Rect};

    #[test]
    fn install_themes_populates_ctx_light_and_dark() {
        let ctx = Context::default();
        let custom = Color32::from_rgb(0x11, 0xA8, 0x5F);

        install_themes(&ctx, Some(custom), TwoUiMode::Light);
        let light = theme_from_ctx(&ctx);
        assert!(!light.mode.is_dark());
        assert_eq!(light.palette.primary, custom);

        install_themes(&ctx, Some(custom), TwoUiMode::Dark);
        let dark = theme_from_ctx(&ctx);
        assert!(dark.mode.is_dark());
        assert_eq!(dark.palette.primary, custom);
    }

    #[test]
    fn recoil_rect_shrinks_proportionally_and_bounds_safely() {
        let base = Rect::from_min_size(pos2(10.0, 20.0), vec2(100.0, 40.0));
        let unpressed = recoil_rect(base, 0.0, 2.0);
        assert_eq!(unpressed, base);

        let pressed = recoil_rect(base, 1.0, 2.0);
        assert!(pressed.width() < base.width());
        assert!(pressed.height() < base.height());
        assert_eq!(pressed.center(), base.center());
    }

    #[test]
    fn concentric_radius_preserves_capsules_and_insets() {
        assert_eq!(concentric_radius(255, 6.0).nw, 255);
        assert_eq!(concentric_radius(22, 4.0).nw, 18);
        assert_eq!(concentric_radius(6, 10.0).nw, 0);
    }

    #[test]
    fn elastic_interpolator_boundaries_and_overshoot() {
        assert_eq!(ease_elastic_40(0.0), 0.0);
        assert_eq!(ease_elastic_40(1.0), 1.0);
        assert_eq!(ease_elastic_50(0.0), 0.0);
        assert_eq!(ease_elastic_50(1.0), 1.0);

        let peak = (1..40)
            .map(|i| ease_elastic_50(i as f32 / 40.0))
            .fold(0.0_f32, f32::max);
        assert!(peak > 1.0, "expected elastic overshoot > 1.0, got {peak}");
    }

    #[test]
    fn spring_1d_converges_and_settles_across_damping_regimes() {
        let dt = 1.0 / 60.0;

        // Critically damped snappy spring
        let mut snappy = Spring1D::new(0.0, SpringConfig::SNAPPY);
        for _ in 0..120 {
            snappy.step(1.0, dt);
        }
        assert_eq!(snappy.value, 1.0);
        assert!(snappy.is_settled(1.0));

        // Underdamped bouncy spring overshoots > 1.0 before settling
        let mut bouncy = Spring1D::new(0.0, SpringConfig::BOUNCY);
        let mut max_val = 0.0_f32;
        for _ in 0..180 {
            bouncy.step(1.0, dt);
            max_val = max_val.max(bouncy.value);
        }
        assert!(max_val > 1.02, "expected underdamped overshoot > 1.02, got {max_val}");
        assert_eq!(bouncy.value, 1.0);

        // Overdamped spring approaches monotonically without overshoot
        let mut over = Spring1D::new(0.0, SpringConfig {
            stiffness: 600.0,
            damping_ratio: 1.5,
        });
        for _ in 0..240 {
            over.step(1.0, dt);
            assert!(over.value <= 1.0001, "overdamped spring must not overshoot: {}", over.value);
        }
        assert_eq!(over.value, 1.0);

        // Huge dt clamping stays finite
        let mut clamped = Spring1D::new(0.0, SpringConfig::BOUNCY);
        clamped.step(10.0, 5.0);
        assert!(clamped.value.is_finite());
        assert!(clamped.velocity.is_finite());
    }

    #[test]
    fn spring_2d_converges_to_target() {
        let mut s = Spring2D::new(vec2(0.0, 0.0), SpringConfig::STIFF);
        let target = vec2(120.0, -40.0);
        for _ in 0..180 {
            s.step(target, 1.0 / 60.0);
        }
        assert!((s.value() - target).length() < 0.01);
    }

    #[test]
    fn presence_lifecycle_enters_and_exits_smoothly() {
        let ctx = Context::default();
        let id = egui::Id::unique("presence_test");

        let (st0, rep0) = motion::animate_presence_at(&ctx, id, false, 0.2, 0.2, 0.0);
        assert!(!st0.visible);
        assert!(!rep0);

        let (st1, rep1) = motion::animate_presence_at(&ctx, id, true, 0.2, 0.2, 0.0);
        assert!(st1.visible);
        assert!(st1.entering);
        assert!(rep1);

        let (st2, rep2) = motion::animate_presence_at(&ctx, id, true, 0.2, 0.2, 0.05);
        assert!(st2.visible);
        assert!(st2.progress > 0.2 && st2.progress < 0.3);
        assert!(rep2);

        // Finish entering in 4 * 50ms steps
        let mut t = 0.05;
        for _ in 0..4 {
            t += 0.05;
            let _ = motion::animate_presence_at(&ctx, id, true, 0.2, 0.2, t);
        }
        let (st_full, rep_full) = motion::animate_presence_at(&ctx, id, true, 0.2, 0.2, t);
        assert_eq!(st_full.progress, 1.0);
        assert!(!rep_full);

        // Start closing: stays visible while ramping down
        t += 0.05;
        let (st_exit, rep_exit) = motion::animate_presence_at(&ctx, id, false, 0.2, 0.2, t);
        assert!(st_exit.visible);
        assert!(!st_exit.entering);
        assert!(st_exit.progress < 1.0 && st_exit.progress > 0.5);
        assert!(rep_exit);

        for _ in 0..4 {
            t += 0.05;
            let _ = motion::animate_presence_at(&ctx, id, false, 0.2, 0.2, t);
        }
        let (st_done, rep_done) = motion::animate_presence_at(&ctx, id, false, 0.2, 0.2, t);
        assert!(!st_done.visible);
        assert_eq!(st_done.progress, 0.0);
        assert!(!rep_done);
    }

    #[test]
    fn show_button_shapes_toggles_theme_flag() {
        let ctx = Context::default();
        install_themes(&ctx, None, TwoUiMode::Light);
        assert!(!theme_from_ctx(&ctx).show_button_shapes);

        set_show_button_shapes(&ctx, true);
        assert!(theme_from_ctx(&ctx).show_button_shapes);

        set_show_button_shapes(&ctx, false);
        assert!(!theme_from_ctx(&ctx).show_button_shapes);
    }

    #[test]
    fn effects_default_disables_all_optional_extras() {
        let def = TwoUiEffects::default();
        assert!(!def.radial_ripple);
        assert!(!def.expressive_motion);
        assert!(!def.icon_state_pop);
        assert!(!def.slider_value_bubble);
        assert!(!def.extended_surface_blur);
        assert_eq!(def, TwoUiEffects::minimal());
        assert_eq!(TwoUiTheme::default().effects, TwoUiEffects::minimal());

        let all = TwoUiEffects::all();
        assert!(all.radial_ripple);
        assert!(all.expressive_motion);
        assert!(all.icon_state_pop);
        assert!(all.slider_value_bubble);
        assert!(all.extended_surface_blur);
    }

    #[test]
    fn set_effects_persists_across_theme_reinstall_and_syncs_icon_flag() {
        let ctx = Context::default();
        install_themes(&ctx, None, TwoUiMode::Light);
        assert_eq!(theme_from_ctx(&ctx).effects, TwoUiEffects::minimal());
        assert_eq!(
            ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("twoui_icon_state_pop"))),
            Some(false)
        );

        let all = TwoUiEffects::all();
        set_effects(&ctx, all);
        assert_eq!(theme_from_ctx(&ctx).effects, all);
        assert_eq!(
            ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("twoui_icon_state_pop"))),
            Some(true)
        );

        install_themes(&ctx, None, TwoUiMode::Dark);
        assert_eq!(theme_from_ctx(&ctx).effects, all);
        assert_eq!(
            ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("twoui_icon_state_pop"))),
            Some(true)
        );
    }

    #[test]
    fn harmonize_primary_color_respects_four_band_hsb_rules() {
        for valid in [
            Color32::from_rgb(0x38, 0x7A, 0xFF),
            Color32::from_rgb(0x11, 0xA8, 0x5F),
            Color32::from_rgb(0x7C, 0x5C, 0xFF),
            Color32::from_rgb(0xE6, 0x5B, 0x17),
        ] {
            assert_eq!(harmonize_primary_color(valid), valid);
        }

        // Raw yellow shifts cleanly outside forbidden hue band (41..=65).
        let (yh, ys, yb) = rgb_to_hsb(harmonize_primary_color(Color32::from_rgb(0xFF, 0xEA, 0x00)));
        assert!(!(41.0..=65.0).contains(&yh), "hue stayed in yellow gap: {yh}");
        assert!(ys >= 0.50 && yb >= 0.50);

        // Neon green caps brightness; raw blue caps saturation; pale lifts S; dark lifts B.
        let (_, _, gb) = rgb_to_hsb(harmonize_primary_color(Color32::from_rgb(0, 255, 0)));
        assert!(gb <= 0.86, "green brightness too high: {gb}");

        let (_, bs, _) = rgb_to_hsb(harmonize_primary_color(Color32::from_rgb(0, 0, 255)));
        assert!(bs <= 0.87, "blue saturation too high: {bs}");

        let (_, ps, _) = rgb_to_hsb(harmonize_primary_color(Color32::from_rgb(220, 230, 255)));
        assert!(ps >= 0.49, "pastel saturation too low: {ps}");

        let (_, _, db) = rgb_to_hsb(harmonize_primary_color(Color32::from_rgb(20, 40, 80)));
        assert!(db >= 0.50, "dark brightness too low: {db}");
    }

    #[cfg(feature = "ambient")]
    #[test]
    fn ambient_palette_from_image_extracts_and_harmonizes() {
        let empty = egui::ColorImage::from_rgba_unmultiplied([0, 0], &[]);
        let def_pal = AmbientPalette::from_image(&empty);
        assert_eq!(def_pal, AmbientPalette::default());

        let mut split_rgba = Vec::with_capacity(16 * 16 * 4);
        for y in 0..16 {
            for x in 0..16 {
                let c = if (x + y * 0) < 10 {
                    [225, 65, 85, 255]
                } else {
                    [45, 130, 240, 255]
                };
                split_rgba.extend_from_slice(&c);
            }
        }
        let split_img = egui::ColorImage::from_rgba_unmultiplied([16, 16], &split_rgba);
        let pal = AmbientPalette::from_image(&split_img);
        assert_ne!(pal.primary, pal.secondary);
        assert_eq!(pal.primary, harmonize_primary_color(pal.primary));
        assert_eq!(pal.secondary, harmonize_primary_color(pal.secondary));
    }

    #[cfg(feature = "ambient")]
    #[test]
    fn ambient_backdrop_presets_are_static_by_default() {
        let pal = AmbientPalette::default();
        assert_eq!(AmbientBackdrop::orbs(pal).drift_speed(), 0.0);
        assert_eq!(AmbientBackdrop::top_wash(pal).drift_speed(), 0.0);
        assert_eq!(AmbientBackdrop::artwork(pal).drift_speed(), 0.0);
    }
}
