//! Design tokens, light/dark palettes, theme management, and touch recoil helpers for `egui`.

pub mod ambient;
pub mod backdrop_blur;
pub mod feedback;
pub mod gradient_text;
pub mod motion;
pub mod palette;
pub mod system_mode;
pub mod theme;
pub mod tokens;
pub mod typography;

pub use ambient::{
    color32_to_hsb, derive_polarity_tone, harmonize_accent, hsb_to_color32, hsb_to_rgb,
    paint_ambient_orbs, paint_card_aura, paint_reactive_halo, rgb_to_hsb, AmbientBackdrop,
    AmbientClip, AmbientColorRole, AmbientEasing, AmbientKeyframe, AmbientLoopMode, AmbientOrb,
    AmbientOrbTrackPoint, AmbientPalette, AmbientPlaybackMode, AmbientPlayer, AmbientPreset,
    HsbColor, PolarityTone,
};
pub use backdrop_blur::{
    enable_backdrop_blur, is_backdrop_blur_enabled, set_backdrop_blur_enabled,
};
pub use feedback::{
    apply_interactive_cursor, concentric_radius, contrast_foreground, elevation_shadow,
    interaction_factors, interactive_fill, paint_floating_capsule, paint_focus_ring,
    paint_frosted_surface, paint_frosted_surface_elevated, paint_optional_frosted_surface,
    paint_pill_press_ripple, paint_state_overlay, paint_touch_ripple, recoil_rect,
    show_frosted_frame, show_optional_frosted_frame, ElevationTier,
};
pub use gradient_text::{
    apply_gradient_to_galley, paint_gradient_galley, paint_gradient_text, GradientStop,
    TextGradient, TextShadow, TwoUiGradientText,
};
pub use motion::{
    animate_presence, animate_presence_ctx, animate_spring, animate_spring_2d,
    animate_spring_2d_ctx, animate_spring_ctx, animate_toggle, animate_toggle_ctx, cubic_bezier,
    ease_elastic, ease_elastic_40, ease_elastic_50, ease_fast_out_slow_in, ease_release,
    ease_sine_in_out_70, ease_sine_in_out_80, ease_sine_in_out_90, ease_sine_out_33,
    ease_sine_out_70, ease_sine_out_80, PresenceState, Spring1D, Spring2D, SpringConfig,
};
pub use palette::{TwoUiMode, TwoUiPalette};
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
    fn harmonizer_avoids_yellow_zone_and_caps_neon_greens() {
        let glare_yellow = hsb_to_color32(52.0, 0.95, 1.0, 255);
        let harmonized_yellow = harmonize_accent(glare_yellow);
        let (h, s, b) = color32_to_hsb(harmonized_yellow);
        assert!(
            !(41.0..=65.0).contains(&h),
            "harmonized yellow hue {h} should stay outside [41, 65]"
        );
        assert!(s >= 0.50 && b >= 0.50);

        let neon_green = hsb_to_color32(130.0, 1.0, 1.0, 255);
        let (_, _, green_b) = color32_to_hsb(harmonize_accent(neon_green));
        assert!(
            green_b <= 0.83,
            "green brightness {green_b} should be capped for surface balance"
        );
    }

    #[test]
    fn polarity_tone_lifts_dark_and_deepens_light() {
        let seed = Color32::from_rgb(56, 122, 255);
        let tone = derive_polarity_tone(seed);
        let (_, dark_s, dark_b) = color32_to_hsb(tone.primary_dark);
        let (_, _, light_b) = color32_to_hsb(tone.primary_light);

        assert!(dark_b >= 0.88, "dark primary brightness {dark_b} should lift");
        assert!(dark_s <= 0.88, "dark primary saturation {dark_s} should soften");
        assert!(light_b < dark_b, "light primary brightness {light_b} should deepen below dark");
    }

    #[test]
    fn extractor_finds_dominant_image_peaks_and_harmonizes() {
        let mut rgba = Vec::with_capacity(32 * 32 * 4);
        for y in 0..32 {
            for _x in 0..32 {
                if y < 18 {
                    rgba.extend_from_slice(&[56, 122, 255, 255]); // Dominant blue
                } else {
                    rgba.extend_from_slice(&[235, 168, 40, 255]); // Secondary yellow/amber
                }
            }
        }
        let palette = AmbientPalette::from_rgba(32, 32, &rgba);
        assert!(palette.raw_swatches.len() >= 2);
        assert_eq!(palette.raw_swatches.len(), palette.harmonized_swatches.len());
        let (ph, _, _) = color32_to_hsb(palette.primary);
        assert!((ph - 220.0).abs() < 25.0, "expected blue dominant hue, got {ph}");
    }

    #[test]
    fn palette_with_accent_stays_raw_while_harmonized_adjusts() {
        let washed = hsb_to_color32(52.0, 0.25, 1.0, 255);
        let raw_pal = TwoUiPalette::dark().with_accent(washed);
        let harm_pal = TwoUiPalette::dark().with_harmonized_accent(washed);
        assert_eq!(raw_pal.primary, washed);
        assert_ne!(harm_pal.primary, washed);
    }

    #[test]
    fn contrast_foreground_picks_accessible_ink_for_light_and_dark() {
        assert_eq!(contrast_foreground(Color32::WHITE), gray::GRAY_100);
        assert_eq!(
            contrast_foreground(Color32::from_rgb(245, 232, 96)),
            gray::GRAY_100
        );
        assert_eq!(contrast_foreground(Color32::BLACK), gray::GRAY_01);
        assert_eq!(
            contrast_foreground(Color32::from_rgb(36, 72, 168)),
            gray::GRAY_01
        );
    }

    #[test]
    fn ambient_timeline_presets_sample_and_wrap_modes() {
        let palette = AmbientPalette::default();
        for clip in [
            AmbientClip::loading_orbit(),
            AmbientClip::thinking(),
            AmbientClip::pulse_once(),
            AmbientClip::horizon_sweep(),
            AmbientClip::blank(),
        ] {
            let bd = clip.sample(clip.duration_s * 0.5, &palette, true);
            assert!(!bd.orbs.is_empty(), "clip {} should emit orbs", clip.name);
        }

        let once = AmbientClip::pulse_once();
        assert!((once.wrapped_time(9.0) - once.duration_s).abs() < 1e-4);

        let looped = AmbientClip::loading_orbit();
        assert!((looped.wrapped_time(looped.duration_s + 0.5) - 0.5).abs() < 1e-4);

        let ping = AmbientClip::thinking();
        assert!((ping.wrapped_time(ping.duration_s + 0.4) - (ping.duration_s - 0.4)).abs() < 1e-4);
    }

    #[test]
    fn ambient_timeline_json_roundtrip_and_invalid_input() {
        let mut original = AmbientClip::thinking();
        original.keyframes[0].orbs[0].color = AmbientColorRole::Custom(Color32::from_rgb(0x12, 0xAB, 0xEF));
        let json = original.to_json();
        let decoded = AmbientClip::from_json(&json).expect("valid ambient clip json");
        assert_eq!(decoded.name, original.name);
        assert_eq!(decoded.loop_mode, original.loop_mode);
        assert_eq!(decoded.keyframes.len(), original.keyframes.len());
        assert_eq!(
            decoded.keyframes[0].orbs[0].color,
            AmbientColorRole::Custom(Color32::from_rgb(0x12, 0xAB, 0xEF))
        );

        let snippet = decoded.to_rust_snippet();
        assert!(snippet.contains("AmbientClip"));
        assert!(snippet.contains("AmbientColorRole::Custom"));

        assert!(AmbientClip::from_json("{ invalid").is_err());
    }

    #[test]
    fn ambient_defaults_have_zero_specular_sheen() {
        let palette = AmbientPalette::default();
        assert_eq!(AmbientBackdrop::from_orbs(Vec::new()).specular_sheen, 0.0);
        for preset in AmbientPreset::ALL {
            assert_eq!(
                AmbientBackdrop::from_palette(&palette, preset, true).specular_sheen,
                0.0
            );
            assert_eq!(
                AmbientBackdrop::from_palette(&palette, preset, false).specular_sheen,
                0.0
            );
        }
        for clip in [
            AmbientClip::loading_orbit(),
            AmbientClip::thinking(),
            AmbientClip::pulse_once(),
            AmbientClip::horizon_sweep(),
            AmbientClip::blank(),
            AmbientClip::idle(),
        ] {
            for kf in &clip.keyframes {
                assert_eq!(kf.specular_sheen, 0.0, "clip {} should default to 0.0 sheen", clip.name);
            }
        }
        let minimal_json = r#"{
            "name": "No Sheen",
            "duration_s": 1.0,
            "loop_mode": "loop",
            "keyframes": [
                { "time_s": 0.0, "easing": "linear", "orbs": [] }
            ]
        }"#;
        let parsed = AmbientClip::from_json(minimal_json).expect("minimal json without sheen");
        assert_eq!(parsed.keyframes[0].specular_sheen, 0.0);
    }

    #[test]
    fn ambient_player_crossfade_hold_reverse_and_two_phase_loop() {
        let palette = AmbientPalette::default();
        let mut player = AmbientPlayer::new(AmbientClip::thinking());
        player.hold_at_keyframe(0);
        let initial = player.sample_current(&palette, true);
        assert!(!initial.orbs.is_empty());
        assert!(!player.playing);

        // Crossfade into Pulse Once and verify intermediate blend differs from idle/target.
        player.crossfade_to(AmbientClip::pulse_once(), 0.4);
        assert!(player.is_animating());
        player.step_dt(0.08);
        player.step_dt(0.08);
        let mid = player.sample_current(&palette, true);
        assert!(!mid.orbs.is_empty());
        assert!(player.is_animating());

        // Advance past crossfade completion.
        for _ in 0..5 {
            player.step_dt(0.08);
        }

        // Play forward to keyframe 1 and verify it stops cleanly on hold.
        player.set_clip(AmbientClip::thinking());
        player.play_to_keyframe(1);
        assert!(player.playing);
        let kf1_t = player.clip.keyframes[1].time_s;
        for _ in 0..20 {
            player.step_dt(0.1);
        }
        assert!(!player.playing);
        assert!((player.elapsed_s - kf1_t).abs() < 1e-4);

        // Reverse smoothly back to keyframe 0.
        player.reverse_to_keyframe(0);
        assert!(player.playing);
        player.step_dt(0.1);
        assert!(player.elapsed_s < kf1_t);
        for _ in 0..20 {
            player.step_dt(0.1);
        }
        assert!(!player.playing);
        assert!(player.elapsed_s.abs() < 1e-4);

        // Two-phase intro -> loop segment stays within [kf1, kf2].
        let kf2_t = player.clip.keyframes[2].time_s;
        player.play_two_phase_loop(1, 2);
        for _ in 0..30 {
            player.step_dt(0.1);
        }
        assert!(player.playing);
        assert!(player.elapsed_s >= kf1_t - 1e-4 && player.elapsed_s <= kf2_t + 1e-4);

        // Crossfade to idle settles cleanly with is_animating() == false.
        player.crossfade_to_idle(0.3);
        assert!(player.is_animating());
        for _ in 0..5 {
            player.step_dt(0.08);
        }
        assert!(!player.is_animating());
        assert!(player.sample_current(&palette, true).orbs.is_empty());
    }

    #[test]
    fn gradient_text_colors_glyph_vertices_smoothly() {
        let ctx = Context::default();
        let top = Color32::from_rgb(0x20, 0x80, 0xFF);
        let bottom = Color32::from_rgb(0xFF, 0x40, 0x90);
        let left = Color32::from_rgb(0x10, 0xD0, 0x90);
        let right = Color32::from_rgb(0xFF, 0xB0, 0x20);

        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let galley = ui.painter().layout_no_wrap(
                "TwoUI Gradient".to_owned(),
                egui::FontId::proportional(28.0),
                Color32::WHITE,
            );

            let v_galley = apply_gradient_to_galley(&galley, &TextGradient::vertical(top, bottom));
            let v_row = &v_galley.rows[0].row;
            let v_verts = &v_row.visuals.mesh.vertices[v_row.visuals.glyph_vertex_range.clone()];
            assert!(!v_verts.is_empty());
            let min_y_v = v_verts.iter().min_by(|a, b| a.pos.y.total_cmp(&b.pos.y)).unwrap();
            let max_y_v = v_verts.iter().max_by(|a, b| a.pos.y.total_cmp(&b.pos.y)).unwrap();
            assert_ne!(min_y_v.color, max_y_v.color, "vertical gradient must vary top to bottom");
            assert!(min_y_v.color.b() > max_y_v.color.b());
            assert!(max_y_v.color.r() > min_y_v.color.r());

            let h_galley = apply_gradient_to_galley(&galley, &TextGradient::horizontal(left, right));
            let h_row = &h_galley.rows[0].row;
            let h_verts = &h_row.visuals.mesh.vertices[h_row.visuals.glyph_vertex_range.clone()];
            let min_x_v = h_verts.iter().min_by(|a, b| a.pos.x.total_cmp(&b.pos.x)).unwrap();
            let max_x_v = h_verts.iter().max_by(|a, b| a.pos.x.total_cmp(&b.pos.x)).unwrap();
            assert_ne!(min_x_v.color, max_x_v.color, "horizontal gradient must vary left to right");
            assert!(min_x_v.color.b() > max_x_v.color.b());
            assert!(max_x_v.color.r() > min_x_v.color.r());
        });
        output.textures_delta.clear();
    }
}
