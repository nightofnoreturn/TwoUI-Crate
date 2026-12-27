//! Opt-in Ambient Lighting Engine, perceptual HSB harmonizer, and palette extractor.
//!
//! Designed for calm atmospheric washes, hero card auras, and reactive touch/pointer halos.
//! All GPU paths automatically degrade cleanly to radial vertex-mesh synthesis when
//! `blur` is disabled or GL state is unavailable.

pub mod extractor;
pub mod harmonizer;
pub mod renderer;
pub mod timeline;

pub use extractor::AmbientPalette;
pub use harmonizer::{
    HsbColor, PolarityTone, color32_to_hsb, derive_polarity_tone, harmonize_accent,
    hsb_to_color32, hsb_to_rgb, rgb_to_hsb,
};
pub use renderer::{
    AmbientBackdrop, AmbientOrb, AmbientPreset, paint_ambient_orbs, paint_card_aura,
    paint_reactive_halo,
};
pub use timeline::{
    AmbientClip, AmbientColorRole, AmbientEasing, AmbientKeyframe, AmbientLoopMode,
    AmbientOrbTrackPoint, AmbientPlaybackMode, AmbientPlayer,
};
