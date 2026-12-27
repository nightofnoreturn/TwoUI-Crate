//! Designer-friendly keyframe animation timeline and JSON import/export for ambient fields.
//!
//! Zero-dependency pure Rust clip player that binds orb colors to semantic palette roles
//! (`Primary`, `Secondary`, `Tertiary`) or locked custom colors so authored animations
//! adapt cleanly across light/dark polarity and dynamic wallpapers.

use std::fmt::Write as _;

use egui::{Color32, CornerRadius, Pos2, Rect, Ui};

use super::extractor::AmbientPalette;
use super::renderer::{AmbientBackdrop, AmbientOrb};
use crate::motion::{
    ease_elastic_40, ease_fast_out_slow_in, ease_sine_in_out_80, ease_sine_out_33,
};

const MAX_ORBS: usize = 4;

/// Easing curve applied when interpolating out of a keyframe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AmbientEasing {
    /// Constant velocity interpolation.
    Linear,
    /// Gentle deceleration curve.
    #[default]
    SineOut,
    /// Smooth ease in and ease out.
    SineInOut,
    /// Crisp asymmetric acceleration and soft landing.
    FastOutSlowIn,
    /// Subtle elastic overshoot.
    Elastic,
}

impl AmbientEasing {
    /// All easing choices in selector order.
    pub const ALL: [Self; 5] = [
        Self::Linear,
        Self::SineOut,
        Self::SineInOut,
        Self::FastOutSlowIn,
        Self::Elastic,
    ];

    /// Short display title.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::SineOut => "Sine Out",
            Self::SineInOut => "Sine InOut",
            Self::FastOutSlowIn => "FastOut",
            Self::Elastic => "Elastic",
        }
    }

    /// Stable identifier used in JSON export/import.
    #[must_use]
    pub const fn as_key(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::SineOut => "sine_out",
            Self::SineInOut => "sine_in_out",
            Self::FastOutSlowIn => "fast_out_slow_in",
            Self::Elastic => "elastic",
        }
    }

    /// Parses an easing identifier from JSON.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "linear" => Some(Self::Linear),
            "sine_out" => Some(Self::SineOut),
            "sine_in_out" => Some(Self::SineInOut),
            "fast_out_slow_in" => Some(Self::FastOutSlowIn),
            "elastic" => Some(Self::Elastic),
            _ => None,
        }
    }

    /// Samples the curve at normalized progress `t` (`0.0..=1.0`).
    #[must_use]
    pub fn sample(self, t: f32) -> f32 {
        let u = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => u,
            Self::SineOut => ease_sine_out_33(u),
            Self::SineInOut => ease_sine_in_out_80(u),
            Self::FastOutSlowIn => ease_fast_out_slow_in(u),
            Self::Elastic => ease_elastic_40(u),
        }
    }
}

/// Playback wrap mode for an [`AmbientClip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AmbientLoopMode {
    /// Plays once and stops at `duration_s`.
    Once,
    /// Repeats from `0.0` after reaching `duration_s`.
    #[default]
    Loop,
    /// Alternates forward and backward across `0.0..=duration_s`.
    PingPong,
}

impl AmbientLoopMode {
    /// All loop modes in selector order.
    pub const ALL: [Self; 3] = [Self::Once, Self::Loop, Self::PingPong];

    /// Short display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Once => "Once",
            Self::Loop => "Loop",
            Self::PingPong => "Ping-Pong",
        }
    }

    /// Stable identifier used in JSON export/import.
    #[must_use]
    pub const fn as_key(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Loop => "loop",
            Self::PingPong => "ping_pong",
        }
    }

    /// Parses a loop mode identifier from JSON.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "once" => Some(Self::Once),
            "loop" => Some(Self::Loop),
            "ping_pong" => Some(Self::PingPong),
            _ => None,
        }
    }
}

/// Color binding for an animated orb track point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AmbientColorRole {
    /// Resolves dynamically to the palette primary wash color.
    #[default]
    Primary,
    /// Resolves dynamically to the palette secondary wash color.
    Secondary,
    /// Resolves dynamically to the palette tertiary wash color.
    Tertiary,
    /// Fixed opaque RGB color independent of palette changes.
    Custom(Color32),
}

impl AmbientColorRole {
    /// Resolves this binding against `palette` for the active polarity.
    #[must_use]
    pub fn resolve(self, palette: &AmbientPalette, dark_mode: bool) -> Color32 {
        let [c1, c2, c3] = palette.wash_colors(dark_mode);
        match self {
            Self::Primary => c1,
            Self::Secondary => c2,
            Self::Tertiary => c3,
            Self::Custom(c) => Color32::from_rgb(c.r(), c.g(), c.b()),
        }
    }

    /// Serializes this color binding for JSON output.
    #[must_use]
    pub fn to_json_string(self) -> String {
        match self {
            Self::Primary => "primary".to_owned(),
            Self::Secondary => "secondary".to_owned(),
            Self::Tertiary => "tertiary".to_owned(),
            Self::Custom(c) => format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()),
        }
    }

    /// Parses a color binding (`"primary"`, `"secondary"`, `"tertiary"`, or `"#RRGGBB"`).
    #[must_use]
    pub fn from_json_string(s: &str) -> Option<Self> {
        match s {
            "primary" => Some(Self::Primary),
            "secondary" => Some(Self::Secondary),
            "tertiary" => Some(Self::Tertiary),
            hex if hex.len() == 7 && hex.starts_with('#') => {
                let r = u8::from_str_radix(&hex[1..3], 16).ok()?;
                let g = u8::from_str_radix(&hex[3..5], 16).ok()?;
                let b = u8::from_str_radix(&hex[5..7], 16).ok()?;
                Some(Self::Custom(Color32::from_rgb(r, g, b)))
            }
            _ => None,
        }
    }

    fn to_rust_expr(self) -> String {
        match self {
            Self::Primary => "AmbientColorRole::Primary".to_owned(),
            Self::Secondary => "AmbientColorRole::Secondary".to_owned(),
            Self::Tertiary => "AmbientColorRole::Tertiary".to_owned(),
            Self::Custom(c) => {
                format!(
                    "AmbientColorRole::Custom(Color32::from_rgb({}, {}, {}))",
                    c.r(),
                    c.g(),
                    c.b()
                )
            }
        }
    }
}

/// Snapshot of a single orb emitter inside an [`AmbientKeyframe`].
#[derive(Debug, Clone, PartialEq)]
pub struct AmbientOrbTrackPoint {
    /// Normalized `(x, y)` center inside the target rect.
    pub center: Pos2,
    /// Radius fraction relative to the target rect max dimension.
    pub radius: f32,
    /// Emission intensity (`0.0..=1.0`).
    pub intensity: f32,
    /// Semantic color role or fixed RGB color.
    pub color: AmbientColorRole,
}

impl AmbientOrbTrackPoint {
    /// Creates a clamped orb track point.
    #[must_use]
    pub fn new(center: Pos2, radius: f32, intensity: f32, color: AmbientColorRole) -> Self {
        Self {
            center: Pos2::new(center.x.clamp(-0.35, 1.35), center.y.clamp(-0.35, 1.35)),
            radius: radius.clamp(0.08, 1.8),
            intensity: intensity.clamp(0.0, 1.0),
            color,
        }
    }
}

/// A single keyframe holding orb states and rim sheen at `time_s`.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbientKeyframe {
    /// Timestamp within `0.0..=duration_s`.
    pub time_s: f32,
    /// Easing curve used when interpolating toward the next keyframe.
    pub easing: AmbientEasing,
    /// Specular rim sheen opacity (`0.0..=1.0`).
    pub specular_sheen: f32,
    /// Up to 4 orb emitters captured at this timestamp.
    pub orbs: Vec<AmbientOrbTrackPoint>,
}

impl AmbientKeyframe {
    /// Creates a keyframe with normalized values.
    #[must_use]
    pub fn new(
        time_s: f32,
        easing: AmbientEasing,
        specular_sheen: f32,
        orbs: Vec<AmbientOrbTrackPoint>,
    ) -> Self {
        Self {
            time_s: time_s.max(0.0),
            easing,
            specular_sheen: specular_sheen.clamp(0.0, 1.0),
            orbs: orbs.into_iter().take(MAX_ORBS).collect(),
        }
    }
}

/// Reusable keyframe animation clip for ambient lighting backdrops.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbientClip {
    /// Human-readable clip title.
    pub name: String,
    /// Total clip length in seconds (`>= 0.1`).
    pub duration_s: f32,
    /// Playback wrapping behavior.
    pub loop_mode: AmbientLoopMode,
    /// Time-ordered keyframes (minimum 1 for sampling).
    pub keyframes: Vec<AmbientKeyframe>,
}

impl Default for AmbientClip {
    fn default() -> Self {
        Self::loading_orbit()
    }
}

impl AmbientClip {
    /// Calm two-orb orbital loop suited for loading states.
    #[must_use]
    pub fn loading_orbit() -> Self {
        Self {
            name: "Loading Orbit".to_owned(),
            duration_s: 2.4,
            loop_mode: AmbientLoopMode::Loop,
            keyframes: vec![
                AmbientKeyframe::new(
                    0.0,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.28, 0.36),
                            0.58,
                            0.46,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.72, 0.64),
                            0.56,
                            0.40,
                            AmbientColorRole::Secondary,
                        ),
                    ],
                ),
                AmbientKeyframe::new(
                    0.8,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.70, 0.28),
                            0.62,
                            0.50,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.30, 0.72),
                            0.60,
                            0.44,
                            AmbientColorRole::Secondary,
                        ),
                    ],
                ),
                AmbientKeyframe::new(
                    1.6,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.66, 0.72),
                            0.56,
                            0.44,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.34, 0.28),
                            0.58,
                            0.42,
                            AmbientColorRole::Secondary,
                        ),
                    ],
                ),
                AmbientKeyframe::new(
                    2.4,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.28, 0.36),
                            0.58,
                            0.46,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.72, 0.64),
                            0.56,
                            0.40,
                            AmbientColorRole::Secondary,
                        ),
                    ],
                ),
            ],
        }
    }

    /// Three-orb converge-and-bloom motion suited for active processing states.
    #[must_use]
    pub fn thinking() -> Self {
        Self {
            name: "Thinking".to_owned(),
            duration_s: 2.8,
            loop_mode: AmbientLoopMode::PingPong,
            keyframes: vec![
                AmbientKeyframe::new(
                    0.0,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.24, 0.42),
                            0.48,
                            0.38,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.76, 0.40),
                            0.48,
                            0.34,
                            AmbientColorRole::Secondary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.50, 0.76),
                            0.52,
                            0.32,
                            AmbientColorRole::Tertiary,
                        ),
                    ],
                ),
                AmbientKeyframe::new(
                    1.4,
                    AmbientEasing::FastOutSlowIn,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.46, 0.48),
                            0.68,
                            0.52,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.56, 0.50),
                            0.64,
                            0.46,
                            AmbientColorRole::Secondary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.50, 0.54),
                            0.58,
                            0.42,
                            AmbientColorRole::Tertiary,
                        ),
                    ],
                ),
                AmbientKeyframe::new(
                    2.8,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.74, 0.30),
                            0.54,
                            0.42,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.28, 0.66),
                            0.56,
                            0.38,
                            AmbientColorRole::Secondary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.62, 0.74),
                            0.50,
                            0.36,
                            AmbientColorRole::Tertiary,
                        ),
                    ],
                ),
            ],
        }
    }

    /// One-shot central bloom suited for completion or confirmation feedback.
    #[must_use]
    pub fn pulse_once() -> Self {
        Self {
            name: "Pulse Once".to_owned(),
            duration_s: 1.1,
            loop_mode: AmbientLoopMode::Once,
            keyframes: vec![
                AmbientKeyframe::new(
                    0.0,
                    AmbientEasing::SineOut,
                    0.0,
                    vec![AmbientOrbTrackPoint::new(
                        Pos2::new(0.50, 0.50),
                        0.28,
                        0.18,
                        AmbientColorRole::Primary,
                    )],
                ),
                AmbientKeyframe::new(
                    0.35,
                    AmbientEasing::FastOutSlowIn,
                    0.0,
                    vec![AmbientOrbTrackPoint::new(
                        Pos2::new(0.50, 0.50),
                        0.82,
                        0.62,
                        AmbientColorRole::Primary,
                    )],
                ),
                AmbientKeyframe::new(
                    1.1,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![AmbientOrbTrackPoint::new(
                        Pos2::new(0.50, 0.50),
                        0.62,
                        0.08,
                        AmbientColorRole::Primary,
                    )],
                ),
            ],
        }
    }

    /// Soft upper horizon wash sweeping smoothly left to right.
    #[must_use]
    pub fn horizon_sweep() -> Self {
        Self {
            name: "Horizon Sweep".to_owned(),
            duration_s: 3.2,
            loop_mode: AmbientLoopMode::PingPong,
            keyframes: vec![
                AmbientKeyframe::new(
                    0.0,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.18, 0.14),
                            0.74,
                            0.44,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.64, 0.18),
                            0.64,
                            0.30,
                            AmbientColorRole::Secondary,
                        ),
                    ],
                ),
                AmbientKeyframe::new(
                    3.2,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.82, 0.16),
                            0.74,
                            0.44,
                            AmbientColorRole::Primary,
                        ),
                        AmbientOrbTrackPoint::new(
                            Pos2::new(0.32, 0.22),
                            0.66,
                            0.32,
                            AmbientColorRole::Secondary,
                        ),
                    ],
                ),
            ],
        }
    }

    /// Minimal two-keyframe starter template for authoring from scratch.
    #[must_use]
    pub fn blank() -> Self {
        Self {
            name: "Custom Clip".to_owned(),
            duration_s: 2.0,
            loop_mode: AmbientLoopMode::Loop,
            keyframes: vec![
                AmbientKeyframe::new(
                    0.0,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![AmbientOrbTrackPoint::new(
                        Pos2::new(0.30, 0.50),
                        0.58,
                        0.42,
                        AmbientColorRole::Primary,
                    )],
                ),
                AmbientKeyframe::new(
                    2.0,
                    AmbientEasing::SineInOut,
                    0.0,
                    vec![AmbientOrbTrackPoint::new(
                        Pos2::new(0.70, 0.50),
                        0.58,
                        0.42,
                        AmbientColorRole::Primary,
                    )],
                ),
            ],
        }
    }

    /// Empty idle clip emitting zero orbs and zero rim sheen.
    #[must_use]
    pub fn idle() -> Self {
        Self {
            name: "Idle".to_owned(),
            duration_s: 0.1,
            loop_mode: AmbientLoopMode::Once,
            keyframes: vec![AmbientKeyframe::new(
                0.0,
                AmbientEasing::Linear,
                0.0,
                Vec::new(),
            )],
        }
    }

    /// Clamps keyframe timestamps to `0.0..=duration_s` and sorts them chronologically.
    pub fn normalize_keyframes(&mut self) {
        self.duration_s = self.duration_s.max(0.1);
        for kf in &mut self.keyframes {
            kf.time_s = kf.time_s.clamp(0.0, self.duration_s);
            kf.specular_sheen = kf.specular_sheen.clamp(0.0, 1.0);
            kf.orbs.truncate(MAX_ORBS);
        }
        self.keyframes
            .sort_by(|a, b| a.time_s.total_cmp(&b.time_s));
    }

    /// Wraps raw `elapsed_s` according to `loop_mode` and `duration_s`.
    #[must_use]
    pub fn wrapped_time(&self, elapsed_s: f32) -> f32 {
        let dur = self.duration_s.max(0.1);
        let t = elapsed_s.max(0.0);
        match self.loop_mode {
            AmbientLoopMode::Once => t.min(dur),
            AmbientLoopMode::Loop => t.rem_euclid(dur),
            AmbientLoopMode::PingPong => {
                let cycle = dur * 2.0;
                let m = t.rem_euclid(cycle);
                if m <= dur { m } else { cycle - m }
            }
        }
    }

    /// Samples this clip at `elapsed_s` after wrapping according to `loop_mode`.
    #[must_use]
    pub fn sample(
        &self,
        elapsed_s: f32,
        palette: &AmbientPalette,
        dark_mode: bool,
    ) -> AmbientBackdrop {
        self.sample_unwrapped(self.wrapped_time(elapsed_s), palette, dark_mode)
    }

    /// Samples this clip directly at `time_s` clamped to `0.0..=duration_s` without wrapping.
    #[must_use]
    pub fn sample_unwrapped(
        &self,
        time_s: f32,
        palette: &AmbientPalette,
        dark_mode: bool,
    ) -> AmbientBackdrop {
        if self.keyframes.is_empty() {
            return AmbientBackdrop::from_orbs(Vec::new());
        }
        let gain = if dark_mode { 1.0 } else { 0.72 };
        if self.keyframes.len() == 1 {
            let kf = &self.keyframes[0];
            let orbs = kf
                .orbs
                .iter()
                .take(MAX_ORBS)
                .map(|o| {
                    AmbientOrb::new(
                        o.center,
                        o.radius,
                        o.color.resolve(palette, dark_mode),
                        o.intensity * gain,
                    )
                })
                .collect();
            return AmbientBackdrop::from_orbs(orbs).with_specular_sheen(kf.specular_sheen);
        }

        let t = time_s.clamp(0.0, self.duration_s.max(0.1));
        let first = &self.keyframes[0];
        let last = &self.keyframes[self.keyframes.len() - 1];

        let (k0, k1, local_t) = if t <= first.time_s {
            (first, first, 0.0)
        } else if t >= last.time_s {
            (last, last, 1.0)
        } else {
            let mut found = (first, last, 0.0);
            for pair in self.keyframes.windows(2) {
                let a = &pair[0];
                let b = &pair[1];
                if t >= a.time_s && t <= b.time_s {
                    let span = (b.time_s - a.time_s).max(1e-5);
                    let raw = ((t - a.time_s) / span).clamp(0.0, 1.0);
                    found = (a, b, a.easing.sample(raw));
                    break;
                }
            }
            found
        };

        let count = k0.orbs.len().max(k1.orbs.len()).min(MAX_ORBS);
        let mut orbs = Vec::with_capacity(count);
        for i in 0..count {
            let oa = k0.orbs.get(i).or_else(|| k1.orbs.get(i));
            let ob = k1.orbs.get(i).or_else(|| k0.orbs.get(i));
            if let (Some(a), Some(b)) = (oa, ob) {
                let ia = if i < k0.orbs.len() { a.intensity } else { 0.0 };
                let ib = if i < k1.orbs.len() { b.intensity } else { 0.0 };
                let ca = a.color.resolve(palette, dark_mode);
                let cb = b.color.resolve(palette, dark_mode);
                let center = a.center.lerp(b.center, local_t);
                let radius = a.radius + (b.radius - a.radius) * local_t;
                let intensity = (ia + (ib - ia) * local_t).clamp(0.0, 1.0) * gain;
                let color = ca.lerp_to_gamma(cb, local_t.clamp(0.0, 1.0));
                orbs.push(AmbientOrb::new(center, radius, color, intensity));
            }
        }

        let sheen = (k0.specular_sheen + (k1.specular_sheen - k0.specular_sheen) * local_t)
            .clamp(0.0, 1.0);
        AmbientBackdrop::from_orbs(orbs).with_specular_sheen(sheen)
    }

    /// Serializes this clip into formatted, deterministic JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(512);
        let _ = writeln!(out, "{{");
        let _ = writeln!(out, "  \"name\": \"{}\",", escape_json_str(&self.name));
        let _ = writeln!(out, "  \"duration_s\": {:.3},", self.duration_s.max(0.1));
        let _ = writeln!(out, "  \"loop_mode\": \"{}\",", self.loop_mode.as_key());
        let _ = writeln!(out, "  \"keyframes\": [");
        for (ki, kf) in self.keyframes.iter().enumerate() {
            let _ = writeln!(out, "    {{");
            let _ = writeln!(out, "      \"time_s\": {:.3},", kf.time_s);
            let _ = writeln!(out, "      \"easing\": \"{}\",", kf.easing.as_key());
            let _ = writeln!(out, "      \"specular_sheen\": {:.3},", kf.specular_sheen);
            let _ = writeln!(out, "      \"orbs\": [");
            for (oi, orb) in kf.orbs.iter().take(MAX_ORBS).enumerate() {
                let comma = if oi + 1 < kf.orbs.len().min(MAX_ORBS) {
                    ","
                } else {
                    ""
                };
                let _ = writeln!(
                    out,
                    "        {{ \"x\": {:.3}, \"y\": {:.3}, \"radius\": {:.3}, \"intensity\": {:.3}, \"color\": \"{}\" }}{}",
                    orb.center.x,
                    orb.center.y,
                    orb.radius,
                    orb.intensity,
                    orb.color.to_json_string(),
                    comma
                );
            }
            let _ = writeln!(out, "      ]");
            let kf_comma = if ki + 1 < self.keyframes.len() { "," } else { "" };
            let _ = writeln!(out, "    }}{kf_comma}");
        }
        let _ = writeln!(out, "  ]");
        let _ = write!(out, "}}");
        out
    }

    /// Parses an [`AmbientClip`] from JSON produced by [`Self::to_json`] or authored manually.
    pub fn from_json(input: &str) -> Result<Self, String> {
        let mut parser = JsonParser::new(input);
        let value = parser.parse_value()?;
        parser.skip_ws();
        if parser.pos < parser.bytes.len() {
            return Err("Unexpected trailing characters after JSON object".to_owned());
        }

        let obj = value
            .as_object()
            .ok_or_else(|| "Root JSON value must be an object".to_owned())?;

        let name = get_str(obj, "name")?.to_owned();
        let duration_s = get_f32(obj, "duration_s")?;
        if !duration_s.is_finite() || duration_s < 0.1 {
            return Err("duration_s must be a finite number >= 0.1".to_owned());
        }

        let loop_key = get_str(obj, "loop_mode")?;
        let loop_mode = AmbientLoopMode::from_key(loop_key)
            .ok_or_else(|| format!("Invalid loop_mode: {loop_key}"))?;

        let kf_arr = obj
            .iter()
            .find(|(k, _)| k == "keyframes")
            .and_then(|(_, v)| v.as_array())
            .ok_or_else(|| "Missing keyframes array".to_owned())?;
        if kf_arr.is_empty() {
            return Err("keyframes must contain at least one entry".to_owned());
        }

        let mut keyframes = Vec::with_capacity(kf_arr.len());
        for (ki, item) in kf_arr.iter().enumerate() {
            let ko = item
                .as_object()
                .ok_or_else(|| format!("keyframes[{ki}] must be an object"))?;
            let time_s = get_f32(ko, "time_s")?;
            let easing_key = get_str(ko, "easing")?;
            let easing = AmbientEasing::from_key(easing_key)
                .ok_or_else(|| format!("Invalid easing in keyframes[{ki}]: {easing_key}"))?;
            let specular_sheen = get_f32_opt(ko, "specular_sheen")?.unwrap_or(0.0);
            let orb_arr = ko
                .iter()
                .find(|(k, _)| k == "orbs")
                .and_then(|(_, v)| v.as_array())
                .ok_or_else(|| format!("Missing orbs array in keyframes[{ki}]"))?;

            let mut orbs = Vec::with_capacity(orb_arr.len().min(MAX_ORBS));
            for (oi, orb_v) in orb_arr.iter().take(MAX_ORBS).enumerate() {
                let oo = orb_v
                    .as_object()
                    .ok_or_else(|| format!("keyframes[{ki}].orbs[{oi}] must be an object"))?;
                let x = get_f32(oo, "x")?;
                let y = get_f32(oo, "y")?;
                let radius = get_f32(oo, "radius")?;
                let intensity = get_f32(oo, "intensity")?;
                let color_s = get_str(oo, "color")?;
                let color = AmbientColorRole::from_json_string(color_s).ok_or_else(|| {
                    format!("Invalid color in keyframes[{ki}].orbs[{oi}]: {color_s}")
                })?;
                orbs.push(AmbientOrbTrackPoint::new(
                    Pos2::new(x, y),
                    radius,
                    intensity,
                    color,
                ));
            }
            keyframes.push(AmbientKeyframe::new(time_s, easing, specular_sheen, orbs));
        }

        let mut clip = Self {
            name,
            duration_s,
            loop_mode,
            keyframes,
        };
        clip.normalize_keyframes();
        Ok(clip)
    }

    /// Generates a copy-pasteable Rust constructor snippet for this clip.
    #[must_use]
    pub fn to_rust_snippet(&self) -> String {
        let mut out = String::with_capacity(512);
        let _ = writeln!(out, "AmbientClip {{");
        let _ = writeln!(out, "    name: \"{}\".to_owned(),", escape_json_str(&self.name));
        let _ = writeln!(out, "    duration_s: {:.2},", self.duration_s);
        let _ = writeln!(out, "    loop_mode: AmbientLoopMode::{:?},", self.loop_mode);
        let _ = writeln!(out, "    keyframes: vec![");
        for kf in &self.keyframes {
            let _ = writeln!(out, "        AmbientKeyframe::new(");
            let _ = writeln!(out, "            {:.2},", kf.time_s);
            let _ = writeln!(out, "            AmbientEasing::{:?},", kf.easing);
            let _ = writeln!(out, "            {:.2},", kf.specular_sheen);
            let _ = writeln!(out, "            vec![");
            for orb in kf.orbs.iter().take(MAX_ORBS) {
                let _ = writeln!(
                    out,
                    "                AmbientOrbTrackPoint::new(Pos2::new({:.2}, {:.2}), {:.2}, {:.2}, {}),",
                    orb.center.x,
                    orb.center.y,
                    orb.radius,
                    orb.intensity,
                    orb.color.to_rust_expr()
                );
            }
            let _ = writeln!(out, "            ],");
            let _ = writeln!(out, "        ),");
        }
        let _ = writeln!(out, "    ],");
        let _ = write!(out, "}}");
        out
    }
}

/// Active playback target mode for [`AmbientPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AmbientPlaybackMode {
    /// Follow the active clip's own `loop_mode` across `0.0..=duration_s`.
    #[default]
    ClipDefault,
    /// Advance forward or backward to the timestamp and stop holding there.
    HoldAtTime(f32),
    /// Advance to `start_s` if before it, then loop cleanly inside `start_s..=end_s`.
    LoopSegment {
        /// Segment start timestamp in seconds.
        start_s: f32,
        /// Segment end timestamp in seconds.
        end_s: f32,
    },
    /// Advance to `start_s` if before it, then ping-pong inside `start_s..=end_s`.
    PingPongSegment {
        /// Segment start timestamp in seconds.
        start_s: f32,
        /// Segment end timestamp in seconds.
        end_s: f32,
    },
}

#[derive(Debug, Clone)]
enum CrossfadeFrom {
    Backdrop(AmbientBackdrop),
    Clip {
        clip: AmbientClip,
        elapsed_s: f32,
        unwrapped: bool,
    },
}

impl CrossfadeFrom {
    fn resolve(&self, palette: &AmbientPalette, dark_mode: bool) -> AmbientBackdrop {
        match self {
            Self::Backdrop(bd) => bd.clone(),
            Self::Clip {
                clip,
                elapsed_s,
                unwrapped,
            } => {
                if *unwrapped {
                    clip.sample_unwrapped(*elapsed_s, palette, dark_mode)
                } else {
                    clip.sample(*elapsed_s, palette, dark_mode)
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
struct CrossfadeState {
    from: CrossfadeFrom,
    duration_s: f32,
    elapsed_s: f32,
}

/// Stateful playback controller for an [`AmbientClip`].
///
/// Supports smooth clip crossfading, keyframe holds, reverse playback, and
/// two-phase intro-plus-segment loops without snapping.
#[derive(Debug, Clone)]
pub struct AmbientPlayer {
    /// Active keyframe clip.
    pub clip: AmbientClip,
    /// Whether playback is currently advancing.
    pub playing: bool,
    /// Playback speed multiplier (`0.25..=2.0`).
    pub speed: f32,
    /// Current playhead position in seconds (`0.0..=clip.duration_s`).
    pub elapsed_s: f32,
    last_time: Option<f64>,
    playback_mode: AmbientPlaybackMode,
    direction: f32,
    crossfade: Option<CrossfadeState>,
    last_sampled: Option<AmbientBackdrop>,
}

impl Default for AmbientPlayer {
    fn default() -> Self {
        Self::new(AmbientClip::loading_orbit())
    }
}

impl AmbientPlayer {
    /// Creates a new player positioned at `0.0s` (paused by default).
    #[must_use]
    pub fn new(clip: AmbientClip) -> Self {
        Self {
            clip,
            playing: false,
            speed: 1.0,
            elapsed_s: 0.0,
            last_time: None,
            playback_mode: AmbientPlaybackMode::ClipDefault,
            direction: 1.0,
            crossfade: None,
            last_sampled: None,
        }
    }

    /// Returns the active [`AmbientPlaybackMode`].
    #[must_use]
    pub const fn playback_mode(&self) -> AmbientPlaybackMode {
        self.playback_mode
    }

    /// Returns `true` while playback or a clip crossfade is actively animating.
    #[must_use]
    pub fn is_animating(&self) -> bool {
        self.playing || self.crossfade.is_some()
    }

    /// Replaces the active clip immediately and resets playback to `0.0s`.
    pub fn set_clip(&mut self, mut clip: AmbientClip) {
        clip.normalize_keyframes();
        self.clip = clip;
        self.elapsed_s = 0.0;
        self.last_time = None;
        self.playback_mode = AmbientPlaybackMode::ClipDefault;
        self.direction = 1.0;
        self.crossfade = None;
        self.last_sampled = None;
    }

    /// Cross-fades smoothly from the currently visible ambient state into `clip`
    /// over `duration_s` seconds and begins playing the new clip.
    pub fn crossfade_to(&mut self, mut clip: AmbientClip, duration_s: f32) {
        clip.normalize_keyframes();
        if duration_s > 0.001 {
            let from = if let Some(bd) = self.last_sampled.take() {
                CrossfadeFrom::Backdrop(bd)
            } else {
                CrossfadeFrom::Clip {
                    clip: self.clip.clone(),
                    elapsed_s: self.elapsed_s,
                    unwrapped: !matches!(self.playback_mode, AmbientPlaybackMode::ClipDefault),
                }
            };
            self.crossfade = Some(CrossfadeState {
                from,
                duration_s,
                elapsed_s: 0.0,
            });
        } else {
            self.crossfade = None;
            self.last_sampled = None;
        }
        self.clip = clip;
        self.elapsed_s = 0.0;
        self.last_time = None;
        self.playback_mode = AmbientPlaybackMode::ClipDefault;
        self.direction = 1.0;
        self.playing = true;
    }

    /// Cross-fades smoothly to an empty idle field over `duration_s` seconds,
    /// then stops animating so idle frames incur zero repaints.
    pub fn crossfade_to_idle(&mut self, duration_s: f32) {
        self.crossfade_to(AmbientClip::idle(), duration_s);
        self.playing = false;
    }

    /// Rewinds to `0.0s` and starts playing using the clip's default loop mode.
    pub fn restart(&mut self) {
        self.elapsed_s = 0.0;
        self.last_time = None;
        self.playback_mode = AmbientPlaybackMode::ClipDefault;
        self.direction = 1.0;
        self.playing = true;
    }

    /// Moves the playhead to `time_s` within clip bounds.
    pub fn scrub_to(&mut self, time_s: f32) {
        self.elapsed_s = time_s.clamp(0.0, self.clip.duration_s.max(0.1));
        self.last_time = None;
    }

    /// Smoothly plays forward or backward from the current playhead to `target_s`,
    /// then stops and holds at `target_s`.
    pub fn play_to_time(&mut self, target_s: f32) {
        let clamped = target_s.clamp(0.0, self.clip.duration_s.max(0.1));
        self.playback_mode = AmbientPlaybackMode::HoldAtTime(clamped);
        self.playing = (clamped - self.elapsed_s).abs() > 1e-4;
        if !self.playing {
            self.elapsed_s = clamped;
        }
        self.last_time = None;
    }

    /// Smoothly plays forward or backward to `keyframe_idx`, then holds there.
    pub fn play_to_keyframe(&mut self, keyframe_idx: usize) {
        if let Some(t) = self.keyframe_time(keyframe_idx) {
            self.play_to_time(t);
        }
    }

    /// Reverses smoothly back to `keyframe_idx` and holds there.
    pub fn reverse_to_keyframe(&mut self, keyframe_idx: usize) {
        self.play_to_keyframe(keyframe_idx);
    }

    /// Jumps immediately to `keyframe_idx` and holds paused there.
    pub fn hold_at_keyframe(&mut self, keyframe_idx: usize) {
        if let Some(t) = self.keyframe_time(keyframe_idx) {
            self.elapsed_s = t;
            self.playback_mode = AmbientPlaybackMode::HoldAtTime(t);
            self.playing = false;
            self.last_time = None;
        }
    }

    /// Plays intro frames up to `start_kf`, then loops seamlessly across `start_kf..=end_kf`.
    pub fn play_two_phase_loop(&mut self, start_kf: usize, end_kf: usize) {
        if let Some((start_s, end_s)) = self.keyframe_span(start_kf, end_kf) {
            self.playback_mode = AmbientPlaybackMode::LoopSegment { start_s, end_s };
            self.direction = 1.0;
            self.playing = true;
            self.last_time = None;
        }
    }

    /// Plays intro frames up to `start_kf`, then ping-pongs across `start_kf..=end_kf`.
    pub fn play_two_phase_ping_pong(&mut self, start_kf: usize, end_kf: usize) {
        if let Some((start_s, end_s)) = self.keyframe_span(start_kf, end_kf) {
            self.playback_mode = AmbientPlaybackMode::PingPongSegment { start_s, end_s };
            self.direction = 1.0;
            self.playing = true;
            self.last_time = None;
        }
    }

    fn keyframe_time(&self, idx: usize) -> Option<f32> {
        if self.clip.keyframes.is_empty() {
            return None;
        }
        let clamped_idx = idx.min(self.clip.keyframes.len() - 1);
        Some(
            self.clip.keyframes[clamped_idx]
                .time_s
                .clamp(0.0, self.clip.duration_s.max(0.1)),
        )
    }

    fn keyframe_span(&self, a: usize, b: usize) -> Option<(f32, f32)> {
        let ta = self.keyframe_time(a)?;
        let tb = self.keyframe_time(b)?;
        Some((ta.min(tb), ta.max(tb)))
    }

    /// Advances playback and any active crossfade by a deterministic `dt` in seconds.
    pub fn step_dt(&mut self, dt: f32) -> f32 {
        let dt = dt.clamp(0.0, 0.1);

        if let Some(cf) = self.crossfade.as_mut() {
            cf.elapsed_s += dt;
            if cf.elapsed_s >= cf.duration_s {
                self.crossfade = None;
            }
        }

        if !self.playing {
            return self.elapsed_s;
        }

        let dur = self.clip.duration_s.max(0.1);
        let delta = dt * self.speed.clamp(0.1, 4.0);

        match self.playback_mode {
            AmbientPlaybackMode::ClipDefault => {
                let next = self.elapsed_s + delta;
                match self.clip.loop_mode {
                    AmbientLoopMode::Once => {
                        if next >= dur {
                            self.elapsed_s = dur;
                            self.playing = false;
                            self.last_time = None;
                        } else {
                            self.elapsed_s = next;
                        }
                    }
                    AmbientLoopMode::Loop | AmbientLoopMode::PingPong => {
                        self.elapsed_s = next;
                    }
                }
            }
            AmbientPlaybackMode::HoldAtTime(target) => {
                let target = target.clamp(0.0, dur);
                let diff = target - self.elapsed_s;
                if diff.abs() <= delta || diff.abs() <= 1e-4 {
                    self.elapsed_s = target;
                    self.playing = false;
                    self.last_time = None;
                } else {
                    self.elapsed_s += diff.signum() * delta;
                }
            }
            AmbientPlaybackMode::LoopSegment { start_s, end_s } => {
                let span = end_s - start_s;
                if span <= 1e-4 {
                    self.elapsed_s = start_s;
                    self.playing = false;
                    self.last_time = None;
                } else if self.elapsed_s < start_s {
                    let next = self.elapsed_s + delta;
                    if next <= start_s {
                        self.elapsed_s = next;
                    } else {
                        self.elapsed_s = start_s + (next - start_s).rem_euclid(span);
                    }
                } else if self.elapsed_s > end_s {
                    self.elapsed_s = (self.elapsed_s - delta).max(end_s);
                } else {
                    let next = self.elapsed_s + delta;
                    self.elapsed_s = start_s + (next - start_s).rem_euclid(span);
                }
            }
            AmbientPlaybackMode::PingPongSegment { start_s, end_s } => {
                let span = end_s - start_s;
                if span <= 1e-4 {
                    self.elapsed_s = start_s;
                    self.playing = false;
                    self.last_time = None;
                } else if self.elapsed_s < start_s {
                    let next = self.elapsed_s + delta;
                    if next <= start_s {
                        self.elapsed_s = next;
                    } else {
                        self.direction = 1.0;
                        self.elapsed_s = (start_s + (next - start_s)).min(end_s);
                    }
                } else if self.elapsed_s > end_s {
                    let next = self.elapsed_s - delta;
                    if next >= end_s {
                        self.elapsed_s = next;
                    } else {
                        self.direction = -1.0;
                        self.elapsed_s = (end_s - (end_s - next)).max(start_s);
                    }
                } else {
                    let mut next = self.elapsed_s + delta * self.direction;
                    if next >= end_s {
                        next = end_s - (next - end_s).min(span);
                        self.direction = -1.0;
                    } else if next <= start_s {
                        next = start_s + (start_s - next).min(span);
                        self.direction = 1.0;
                    }
                    self.elapsed_s = next.clamp(start_s, end_s);
                }
            }
        }

        self.elapsed_s
    }

    /// Advances playback time using `ctx`'s clock, requesting repaints only while animating.
    pub fn advance_ctx(&mut self, ctx: &egui::Context) -> f32 {
        if !self.is_animating() {
            self.last_time = None;
            return self.elapsed_s;
        }

        let now = ctx.input(|i| i.time);
        let dt = self
            .last_time
            .map(|prev| (now - prev).clamp(0.0, 0.1) as f32)
            .unwrap_or(0.0);
        self.last_time = Some(now);

        let cur = self.step_dt(dt);
        if self.is_animating() {
            ctx.request_repaint();
        }
        cur
    }

    /// Advances playback time using `ui`'s clock, requesting repaints only while animating.
    pub fn advance(&mut self, ui: &Ui) -> f32 {
        self.advance_ctx(ui.ctx())
    }

    /// Returns the currently visible timestamp inside `0.0..=duration_s`.
    #[must_use]
    pub fn display_time(&self) -> f32 {
        let dur = self.clip.duration_s.max(0.1);
        match self.playback_mode {
            AmbientPlaybackMode::ClipDefault => self.clip.wrapped_time(self.elapsed_s),
            _ => self.elapsed_s.clamp(0.0, dur),
        }
    }

    /// Samples the active clip state (blending any active crossfade) and caches it
    /// so subsequent crossfades continue seamlessly from the current visual frame.
    pub fn sample_current(
        &mut self,
        palette: &AmbientPalette,
        dark_mode: bool,
    ) -> AmbientBackdrop {
        let target = match self.playback_mode {
            AmbientPlaybackMode::ClipDefault => {
                self.clip.sample(self.elapsed_s, palette, dark_mode)
            }
            _ => self
                .clip
                .sample_unwrapped(self.elapsed_s, palette, dark_mode),
        };

        let result = if let Some(cf) = self.crossfade.as_ref() {
            let raw_t = (cf.elapsed_s / cf.duration_s.max(1e-4)).clamp(0.0, 1.0);
            let eased = ease_sine_out_33(raw_t);
            let from_bd = cf.from.resolve(palette, dark_mode);
            AmbientBackdrop::lerp(&from_bd, &target, eased)
        } else {
            target
        };

        self.last_sampled = Some(result.clone());
        result
    }

    /// Advances playback and paints the sampled ambient field into `rect`.
    pub fn paint(
        &mut self,
        ui: &Ui,
        rect: Rect,
        rounding: CornerRadius,
        palette: &AmbientPalette,
        dark_mode: bool,
    ) {
        self.advance(ui);
        self.sample_current(palette, dark_mode)
            .paint(ui, rect, rounding);
    }

    /// Advances playback and paints the sampled ambient field into `rect` with zero border outline.
    pub fn paint_background(
        &mut self,
        ui: &Ui,
        rect: Rect,
        rounding: CornerRadius,
        palette: &AmbientPalette,
        dark_mode: bool,
    ) {
        self.advance(ui);
        self.sample_current(palette, dark_mode)
            .paint_background(ui, rect, rounding);
    }

    /// Advances playback and paints the sampled ambient field across the entire viewport
    /// background layer with zero corner rounding and zero border outline.
    pub fn paint_fullscreen(
        &mut self,
        ctx: &egui::Context,
        palette: &AmbientPalette,
        dark_mode: bool,
    ) {
        self.advance_ctx(ctx);
        self.sample_current(palette, dark_mode).paint_fullscreen(ctx);
    }
}

fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

enum JsonVal {
    Str(String),
    Num(f64),
    Arr(Vec<JsonVal>),
    Obj(Vec<(String, JsonVal)>),
    Bool(bool),
    Null,
}

impl JsonVal {
    fn as_object(&self) -> Option<&[(String, JsonVal)]> {
        match self {
            Self::Obj(entries) => Some(entries),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[JsonVal]> {
        match self {
            Self::Arr(items) => Some(items),
            _ => None,
        }
    }
}

fn get_str<'a>(obj: &'a [(String, JsonVal)], key: &str) -> Result<&'a str, String> {
    obj.iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| match v {
            JsonVal::Str(s) => Some(s.as_str()),
            _ => None,
        })
        .ok_or_else(|| format!("Missing or invalid string field: {key}"))
}

fn get_f32(obj: &[(String, JsonVal)], key: &str) -> Result<f32, String> {
    get_f32_opt(obj, key)?.ok_or_else(|| format!("Missing numeric field: {key}"))
}

fn get_f32_opt(obj: &[(String, JsonVal)], key: &str) -> Result<Option<f32>, String> {
    match obj.iter().find(|(k, _)| k == key) {
        None => Ok(None),
        Some((_, JsonVal::Num(n))) if n.is_finite() => Ok(Some(*n as f32)),
        Some(_) => Err(format!("Field must be a finite number: {key}")),
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\n' | b'\r' | b'\t' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<JsonVal, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonVal::Str),
            Some(b't') => self.expect_lit(b"true", JsonVal::Bool(true)),
            Some(b'f') => self.expect_lit(b"false", JsonVal::Bool(false)),
            Some(b'n') => self.expect_lit(b"null", JsonVal::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_number().map(JsonVal::Num),
            Some(c) => Err(format!("Unexpected character '{}' at byte {}", c as char, self.pos)),
            None => Err("Unexpected end of JSON input".to_owned()),
        }
    }

    fn expect_lit(&mut self, lit: &[u8], val: JsonVal) -> Result<JsonVal, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(format!("Invalid token at byte {}", self.pos))
        }
    }

    fn parse_object(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        let mut entries = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(JsonVal::Obj(entries));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("Expected ':' at byte {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Obj(entries));
                }
                _ => return Err(format!("Expected ',' or '}}' at byte {}", self.pos)),
            }
        }
    }

    fn parse_array(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(JsonVal::Arr(items));
            }
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Arr(items));
                }
                _ => return Err(format!("Expected ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.skip_ws();
        if self.peek() != Some(b'"') {
            return Err(format!("Expected '\"' at byte {}", self.pos));
        }
        self.pos += 1;
        let mut raw = Vec::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => {
                    return String::from_utf8(raw)
                        .map_err(|_| "Invalid UTF-8 inside JSON string".to_owned());
                }
                b'\\' => {
                    let esc = self
                        .bytes
                        .get(self.pos)
                        .copied()
                        .ok_or_else(|| "Unterminated escape sequence".to_owned())?;
                    self.pos += 1;
                    match esc {
                        b'"' => raw.push(b'"'),
                        b'\\' => raw.push(b'\\'),
                        b'/' => raw.push(b'/'),
                        b'n' => raw.push(b'\n'),
                        b'r' => raw.push(b'\r'),
                        b't' => raw.push(b'\t'),
                        _ => return Err(format!("Unsupported escape '\\{}'", esc as char)),
                    }
                }
                _ => raw.push(b),
            }
        }
        Err("Unterminated JSON string".to_owned())
    }

    fn parse_number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b'0'..=b'9') = self.peek() {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "Invalid UTF-8 in number".to_owned())?;
        s.parse::<f64>()
            .map_err(|_| format!("Invalid numeric literal: {s}"))
    }
}
