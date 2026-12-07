//! Interpolators, analytical damped harmonic springs, and overlay presence lifecycle helpers.

use std::f32::consts::TAU;

use egui::{Context, Id, Ui, Vec2};

/// Evaluates a cubic Bézier easing curve `(x1, y1, x2, y2)` at `t in 0.0..=1.0`.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    let mut u = t;
    for _ in 0..10 {
        let inv = 1.0 - u;
        let x = 3.0 * inv * inv * u * x1 + 3.0 * inv * u * u * x2 + u * u * u;
        if x < t {
            lo = u;
        } else {
            hi = u;
        }
        u = 0.5 * (lo + hi);
    }
    let inv = 1.0 - u;
    3.0 * inv * inv * u * y1 + 3.0 * inv * u * u * y2 + u * u * u
}

/// Release deceleration curve (`0.22, 0.25, 0.0, 1.0`).
pub fn ease_release(t: f32) -> f32 {
    cubic_bezier(0.22, 0.25, 0.0, 1.0, t)
}

/// Out-33 sine curve (`0.17, 0.17, 0.67, 1.0`).
pub fn ease_sine_out_33(t: f32) -> f32 {
    cubic_bezier(0.17, 0.17, 0.67, 1.0, t)
}

/// Out-70 sine curve (`0.17, 0.17, 0.3, 1.0`).
pub fn ease_sine_out_70(t: f32) -> f32 {
    cubic_bezier(0.17, 0.17, 0.3, 1.0, t)
}

/// Out-80 sine curve (`0.17, 0.17, 0.2, 1.0`).
pub fn ease_sine_out_80(t: f32) -> f32 {
    cubic_bezier(0.17, 0.17, 0.2, 1.0, t)
}

/// In-out-70 curve (`0.33, 0.0, 0.3, 1.0`).
pub fn ease_sine_in_out_70(t: f32) -> f32 {
    cubic_bezier(0.33, 0.0, 0.3, 1.0, t)
}

/// In-out-80 curve (`0.33, 0.0, 0.2, 1.0`).
pub fn ease_sine_in_out_80(t: f32) -> f32 {
    cubic_bezier(0.33, 0.0, 0.2, 1.0, t)
}

/// In-out-90 curve (`0.33, 0.0, 0.1, 1.0`).
pub fn ease_sine_in_out_90(t: f32) -> f32 {
    cubic_bezier(0.33, 0.0, 0.1, 1.0, t)
}

/// Standard fast-out-slow-in curve (`0.4, 0.0, 0.2, 1.0`).
pub fn ease_fast_out_slow_in(t: f32) -> f32 {
    cubic_bezier(0.4, 0.0, 0.2, 1.0, t)
}

/// Elastic ease-out curve with configurable `amplitude` (`>= 1.0` for overshoot) and `period`.
pub fn ease_elastic(t: f32, amplitude: f32, period: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let p = if period <= 0.0 { 0.3 } else { period };
    let (a, s) = if amplitude < 1.0 {
        (1.0, p * 0.25)
    } else {
        (amplitude, (1.0 / amplitude).asin() * (p / TAU))
    };
    a * 2.0_f32.powf(-10.0 * t) * ((t - s) * TAU / p).sin() + 1.0
}

/// Pre-tuned 40%-tension elastic ease-out curve (`amplitude = 1.0, period = 0.8`).
pub fn ease_elastic_40(t: f32) -> f32 {
    ease_elastic(t, 1.0, 0.8)
}

/// Pre-tuned 50%-tension elastic ease-out curve (`amplitude = 1.0, period = 0.7`).
pub fn ease_elastic_50(t: f32) -> f32 {
    ease_elastic(t, 1.0, 0.7)
}

/// Animates a boolean toggle `0.0..=1.0` with a directional easing function.
pub fn animate_toggle(
    ui: &Ui,
    id: Id,
    target: bool,
    duration: f32,
    ease: fn(f32) -> f32,
) -> f32 {
    animate_toggle_ctx(ui.ctx(), id, target, duration, ease)
}

/// Context-level helper matching [`animate_toggle`], also usable by overlays (`Modal`/`Area`).
pub fn animate_toggle_ctx(
    ctx: &Context,
    id: Id,
    target: bool,
    duration: f32,
    ease: fn(f32) -> f32,
) -> f32 {
    let linear = ctx.animate_bool_with_time(id, target, duration);
    if target {
        ease(linear)
    } else {
        1.0 - ease(1.0 - linear)
    }
}

/// Parameters governing a damped harmonic spring solver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringConfig {
    /// Spring stiffness coefficient (higher values respond faster).
    pub stiffness: f32,
    /// Damping ratio (`1.0` critically damped, `< 1.0` underdamped overshoot, `> 1.0` overdamped).
    pub damping_ratio: f32,
}

impl SpringConfig {
    /// Critically damped, fast desktop response (`stiffness = 1500.0, damping_ratio = 1.0`).
    pub const SNAPPY: Self = Self {
        stiffness: 1500.0,
        damping_ratio: 1.0,
    };

    /// Responsive spring with subtle overshoot (`stiffness = 900.0, damping_ratio = 0.82`).
    pub const STIFF: Self = Self {
        stiffness: 900.0,
        damping_ratio: 0.82,
    };

    /// Playful bouncy spring (`stiffness = 520.0, damping_ratio = 0.72`).
    pub const BOUNCY: Self = Self {
        stiffness: 520.0,
        damping_ratio: 0.72,
    };

    /// Gentle damped spring (`stiffness = 320.0, damping_ratio = 0.88`).
    pub const GENTLE: Self = Self {
        stiffness: 320.0,
        damping_ratio: 0.88,
    };
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self::SNAPPY
    }
}

/// Analytical closed-form 1D damped harmonic spring integrator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring1D {
    pub value: f32,
    pub velocity: f32,
    pub config: SpringConfig,
    pub settle_epsilon: f32,
}

impl Spring1D {
    /// Creates a resting [`Spring1D`] positioned at `initial`.
    pub fn new(initial: f32, config: SpringConfig) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            config,
            settle_epsilon: 0.0005,
        }
    }

    /// Overrides the convergence epsilon used by [`Self::is_settled`].
    pub fn with_epsilon(mut self, eps: f32) -> Self {
        self.settle_epsilon = eps.max(1e-6);
        self
    }

    /// Immediately moves the spring to `value` and zeroes velocity.
    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.velocity = 0.0;
    }

    /// Adds an instantaneous impulse to [`Self::velocity`].
    pub fn impulse(&mut self, delta_velocity: f32) {
        self.velocity += delta_velocity;
    }

    /// Returns `true` when position and velocity are both within the settle threshold around `target`.
    pub fn is_settled(&self, target: f32) -> bool {
        (self.value - target).abs() <= self.settle_epsilon
            && self.velocity.abs() <= self.settle_epsilon * 10.0
    }

    /// Advances the spring toward `target` by `dt` seconds. Returns `true` while still in motion.
    pub fn step(&mut self, target: f32, dt: f32) -> bool {
        if dt <= 0.0 {
            return !self.is_settled(target);
        }
        let dt = dt.min(1.0 / 20.0);
        let omega = self.config.stiffness.max(1.0).sqrt();
        let zeta = self.config.damping_ratio.max(0.05);
        let x0 = self.value - target;
        let v0 = self.velocity;

        let (x, v) = if (zeta - 1.0).abs() <= 1e-4 {
            let decay = (-omega * dt).exp();
            let c2 = v0 + omega * x0;
            let x = (x0 + c2 * dt) * decay;
            let v = (c2 - omega * (x0 + c2 * dt)) * decay;
            (x, v)
        } else if zeta < 1.0 {
            let omega_d = omega * (1.0 - zeta * zeta).sqrt();
            let decay = (-zeta * omega * dt).exp();
            let a = x0;
            let b = (v0 + zeta * omega * x0) / omega_d;
            let cos = (omega_d * dt).cos();
            let sin = (omega_d * dt).sin();
            let x = decay * (a * cos + b * sin);
            let v = decay
                * ((-zeta * omega * a + omega_d * b) * cos
                    - (zeta * omega * b + omega_d * a) * sin);
            (x, v)
        } else {
            let root = omega * (zeta * zeta - 1.0).sqrt();
            let r1 = -zeta * omega + root;
            let r2 = -zeta * omega - root;
            let c2 = (r1 * x0 - v0) / (r1 - r2);
            let c1 = x0 - c2;
            let e1 = (r1 * dt).exp();
            let e2 = (r2 * dt).exp();
            let x = c1 * e1 + c2 * e2;
            let v = c1 * r1 * e1 + c2 * r2 * e2;
            (x, v)
        };

        self.value = target + x;
        self.velocity = v;
        if self.is_settled(target) {
            self.value = target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

/// Paired 2D damped harmonic spring (`x`, `y`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring2D {
    pub x: Spring1D,
    pub y: Spring1D,
}

impl Spring2D {
    /// Creates a resting [`Spring2D`] positioned at `initial`.
    pub fn new(initial: Vec2, config: SpringConfig) -> Self {
        Self {
            x: Spring1D::new(initial.x, config),
            y: Spring1D::new(initial.y, config),
        }
    }

    /// Returns the current 2D spring value.
    pub fn value(&self) -> Vec2 {
        Vec2::new(self.x.value, self.y.value)
    }

    /// Immediately moves both axes to `target` and zeroes velocity.
    pub fn snap(&mut self, target: Vec2) {
        self.x.snap(target.x);
        self.y.snap(target.y);
    }

    /// Advances both axes toward `target` by `dt` seconds. Returns `true` while either axis moves.
    pub fn step(&mut self, target: Vec2, dt: f32) -> bool {
        let ax = self.x.step(target.x, dt);
        let ay = self.y.step(target.y, dt);
        ax || ay
    }
}

#[derive(Clone, Copy)]
struct Spring1DMem {
    spring: Spring1D,
    last_time: f64,
}

#[derive(Clone, Copy)]
struct Spring2DMem {
    spring: Spring2D,
    last_time: f64,
}

/// Context-level 1D spring animator stored in `ctx` temp memory.
pub fn animate_spring_ctx(ctx: &Context, id: Id, target: f32, config: SpringConfig) -> f32 {
    let now = ctx.input(|i| i.time);
    let (val, active) = ctx.data_mut(|d| {
        let mem = d.get_temp_mut_or_insert_with(id, || Spring1DMem {
            spring: Spring1D::new(target, config),
            last_time: now,
        });
        mem.spring.config = config;
        let dt = (now - mem.last_time).max(0.0) as f32;
        mem.last_time = now;
        let active = mem.spring.step(target, dt);
        (mem.spring.value, active)
    });
    if active {
        ctx.request_repaint();
    }
    val
}

/// Convenience wrapper over [`animate_spring_ctx`] taking `&Ui`.
pub fn animate_spring(ui: &Ui, id: Id, target: f32, config: SpringConfig) -> f32 {
    animate_spring_ctx(ui.ctx(), id, target, config)
}

/// Context-level 2D spring animator stored in `ctx` temp memory.
pub fn animate_spring_2d_ctx(ctx: &Context, id: Id, target: Vec2, config: SpringConfig) -> Vec2 {
    let now = ctx.input(|i| i.time);
    let (val, active) = ctx.data_mut(|d| {
        let mem = d.get_temp_mut_or_insert_with(id, || Spring2DMem {
            spring: Spring2D::new(target, config),
            last_time: now,
        });
        mem.spring.x.config = config;
        mem.spring.y.config = config;
        let dt = (now - mem.last_time).max(0.0) as f32;
        mem.last_time = now;
        let active = mem.spring.step(target, dt);
        (mem.spring.value(), active)
    });
    if active {
        ctx.request_repaint();
    }
    val
}

/// Convenience wrapper over [`animate_spring_2d_ctx`] taking `&Ui`.
pub fn animate_spring_2d(ui: &Ui, id: Id, target: Vec2, config: SpringConfig) -> Vec2 {
    animate_spring_2d_ctx(ui.ctx(), id, target, config)
}

/// Overlay enter/exit visibility and progress snapshot returned by [`animate_presence_ctx`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PresenceState {
    /// `true` while the overlay is open OR still completing its exit transition.
    pub visible: bool,
    /// Normalized linear visibility progress `0.0..=1.0`.
    pub progress: f32,
    /// `true` when opening (`open == true`), `false` while closing.
    pub entering: bool,
}

impl PresenceState {
    /// Curved slide/scale interpolation (`SINE_OUT_80` entering, `SINE_OUT_70` exiting).
    pub fn slide_t(&self) -> f32 {
        if self.entering {
            ease_sine_out_80(self.progress)
        } else {
            ease_sine_out_70(self.progress)
        }
    }

    /// Opacity factor peaking early during enter and fading smoothly during exit.
    pub fn alpha_t(&self) -> f32 {
        (self.progress * 1.45).clamp(0.0, 1.0)
    }

    /// Linearly interpolates scale between `min_scale` (`progress = 0.0`) and `1.0` (`progress = 1.0`).
    pub fn scale_t(&self, min_scale: f32) -> f32 {
        egui::lerp(min_scale..=1.0, self.slide_t())
    }
}

#[derive(Clone, Copy, Default)]
struct PresenceMem {
    progress: f32,
    last_time: f64,
    mounted: bool,
}

/// Drives enter and exit lifecycle transitions for modals, sheets, popups, and menus.
pub fn animate_presence_ctx(
    ctx: &Context,
    id: Id,
    open: bool,
    enter_secs: f32,
    exit_secs: f32,
) -> PresenceState {
    let now = ctx.input(|i| i.time);
    let (state, needs_repaint) = animate_presence_at(ctx, id, open, enter_secs, exit_secs, now);
    if needs_repaint {
        ctx.request_repaint();
    }
    state
}

pub(crate) fn animate_presence_at(
    ctx: &Context,
    id: Id,
    open: bool,
    enter_secs: f32,
    exit_secs: f32,
    now: f64,
) -> (PresenceState, bool) {
    ctx.data_mut(|d| {
        let mem = d.get_temp_mut_or_insert_with(id, || PresenceMem {
            progress: 0.0,
            last_time: now,
            mounted: false,
        });
        let dt = ((now - mem.last_time).max(0.0) as f32).min(1.0 / 20.0);
        mem.last_time = now;

        if open {
            mem.mounted = true;
            mem.progress = (mem.progress + dt / enter_secs.max(0.01)).min(1.0);
            let st = PresenceState {
                visible: true,
                progress: mem.progress,
                entering: true,
            };
            (st, mem.progress < 1.0)
        } else if mem.mounted {
            mem.progress = (mem.progress - dt / exit_secs.max(0.01)).max(0.0);
            if mem.progress <= 0.001 {
                mem.progress = 0.0;
                mem.mounted = false;
                (
                    PresenceState {
                        visible: false,
                        progress: 0.0,
                        entering: false,
                    },
                    false,
                )
            } else {
                (
                    PresenceState {
                        visible: true,
                        progress: mem.progress,
                        entering: false,
                    },
                    true,
                )
            }
        } else {
            (
                PresenceState {
                    visible: false,
                    progress: 0.0,
                    entering: false,
                },
                false,
            )
        }
    })
}

/// Convenience wrapper over [`animate_presence_ctx`] taking `&Ui`.
pub fn animate_presence(
    ui: &Ui,
    id: Id,
    open: bool,
    enter_secs: f32,
    exit_secs: f32,
) -> PresenceState {
    animate_presence_ctx(ui.ctx(), id, open, enter_secs, exit_secs)
}
