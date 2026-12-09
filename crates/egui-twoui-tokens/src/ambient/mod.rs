//! Ambient lighting engine: perceptual color extraction, static/animated orb washes,
//! localized card auras, and 3-tier reactive pointer halos.

mod backdrop;
mod effects;
mod palette_extract;
#[cfg(all(feature = "blur", not(target_arch = "wasm32")))]
mod shader;

use egui::{Context, Id};

pub use backdrop::{AmbientBackdrop, AmbientOrb};
pub use effects::{paint_card_aura, paint_reactive_halo, CardAura, ReactiveHalo};
pub use palette_extract::{ambient_wash_color, AmbientPalette};

fn ambient_shader_state_id() -> Id {
    Id::unique("twoui_ambient_shaders_enabled")
}

/// Explicitly enables hardware GLSL ambient shaders for smooth IGN-dithered gradient backdrops.
pub fn enable_ambient_shaders(ctx: &Context) {
    set_ambient_shaders_enabled(ctx, true);
}

/// Explicitly enables or disables GLSL ambient shaders on `ctx` (falling back to smooth CPU meshes).
pub fn set_ambient_shaders_enabled(ctx: &Context, enabled: bool) {
    ctx.data_mut(|d| d.insert_temp(ambient_shader_state_id(), enabled));
}

/// Returns `true` when GLSL ambient backdrop shaders are compiled in and enabled on `ctx`.
pub fn is_ambient_shader_enabled(ctx: &Context) -> bool {
    #[cfg(all(feature = "blur", not(target_arch = "wasm32")))]
    {
        if let Some(explicit) = ctx.data(|d| d.get_temp::<bool>(ambient_shader_state_id())) {
            return explicit;
        }
        crate::backdrop_blur::is_backdrop_blur_enabled(ctx)
    }
    #[cfg(not(all(feature = "blur", not(target_arch = "wasm32"))))]
    {
        let _ = ctx;
        false
    }
}
