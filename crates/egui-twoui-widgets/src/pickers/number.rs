//! Vertical spinning-wheel number picker with inertia, smooth scroll, and keyboard input.

use egui::{
    pos2, vec2, Align2, CornerRadius, CursorIcon, Event, FontFamily, FontId, Id, Key, Rect,
    Response, Sense, Ui, Widget,
};
use egui_twoui_tokens::{interaction_factors, theme_from_ui};

/// Vertical wheel number picker (`144dp` height).
pub struct TwoUiNumberPicker<'a> {
    id_salt: &'a str,
    value: &'a mut i32,
    min: i32,
    max: i32,
    width: f32,
    height: f32,
    min_digits: usize,
    wrap_around: bool,
    labels: Option<&'a [&'a str]>,
    text_size: f32,
}

impl<'a> TwoUiNumberPicker<'a> {
    pub fn new(id_salt: &'a str, value: &'a mut i32, min: i32, max: i32) -> Self {
        let lo = min.min(max);
        let hi = min.max(max);
        *value = (*value).clamp(lo, hi);
        Self {
            id_salt,
            value,
            min: lo,
            max: hi,
            width: 82.0,
            height: 144.0,
            min_digits: 1,
            wrap_around: true,
            labels: None,
            text_size: 25.0,
        }
    }

    pub fn text_size(mut self, size: f32) -> Self {
        self.text_size = size.clamp(14.0, 34.0);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.clamp(52.0, 180.0);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.clamp(112.0, 240.0);
        self
    }

    pub fn min_digits(mut self, digits: usize) -> Self {
        self.min_digits = digits.max(1);
        self
    }

    pub fn wrap_around(mut self, wrap: bool) -> Self {
        self.wrap_around = wrap;
        self
    }

    pub fn displayed_labels(mut self, labels: &'a [&'a str]) -> Self {
        self.labels = Some(labels);
        self
    }

    fn step_value(&self, v: i32, delta: i32) -> i32 {
        let span = self.max - self.min + 1;
        if span <= 1 {
            return self.min;
        }
        if self.wrap_around {
            self.min + (v - self.min + delta).rem_euclid(span)
        } else {
            (v + delta).clamp(self.min, self.max)
        }
    }

    fn format_val(&self, v: i32) -> String {
        if let Some(labels) = self.labels {
            let idx = (v - self.min) as usize;
            if let Some(lbl) = labels.get(idx) {
                return (*lbl).to_owned();
            }
        }
        if self.min_digits > 1 && v >= 0 {
            format!("{:0width$}", v, width = self.min_digits)
        } else {
            v.to_string()
        }
    }
}

#[derive(Clone, Copy)]
struct WheelState {
    offset_px: f32,
    velocity: f32,
    last_time: f64,
    typed_digits: i32,
    typed_at: f64,
}

impl Widget for TwoUiNumberPicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme_from_ui(ui);
        let p = &theme.palette;
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(self.width, self.height), Sense::click_and_drag());

        let now = ui.input(|i| i.time);
        let wheel_id = Id::unique(("twoui_num_wheel", self.id_salt, ui.scope_id()));
        let mut wheel = ui.ctx().data(|d| d.get_temp::<WheelState>(wheel_id)).unwrap_or(WheelState {
            offset_px: 0.0,
            velocity: 0.0,
            last_time: now,
            typed_digits: 0,
            typed_at: -10.0,
        });
        let dt = ((now - wheel.last_time).max(0.0) as f32).min(1.0 / 20.0);
        wheel.last_time = now;

        let row_h = self.height / 3.0;
        let prev_val = *self.value;

        if response.dragged() {
            let dy = response.drag_delta().y;
            wheel.offset_px += dy;
            if dt > 0.001 {
                let inst_v = (dy / dt).clamp(-2200.0, 2200.0);
                wheel.velocity = wheel.velocity * 0.4 + inst_v * 0.6;
            }
            response = response.on_hover_cursor(CursorIcon::Grabbing);
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else {
            response = response.on_hover_cursor(CursorIcon::Grab);
            if dt > 0.0 {
                wheel.velocity *= (-9.5 * dt).exp();
                wheel.offset_px += wheel.velocity * dt;
                if wheel.velocity.abs() < 45.0 {
                    wheel.offset_px *= (-18.0 * dt).exp();
                }
            }
            if wheel.offset_px.abs() < 0.3 && wheel.velocity.abs() < 8.0 {
                wheel.offset_px = 0.0;
                wheel.velocity = 0.0;
            }
        }

        if response.hovered() {
            let wheel_y = ui.input(|i| i.smooth_scroll_delta.y);
            if wheel_y.abs() > 0.5 {
                wheel.offset_px += wheel_y * 0.9;
                wheel.velocity = (wheel_y * 12.0).clamp(-1600.0, 1600.0);
            }
        }

        if response.clicked() {
            response.request_focus();
            if let Some(pos) = response.interact_pointer_pos() {
                if pos.y < rect.top() + row_h {
                    *self.value = self.step_value(*self.value, -1);
                    wheel.offset_px = -row_h * 0.55;
                    wheel.velocity = 0.0;
                } else if pos.y > rect.bottom() - row_h {
                    *self.value = self.step_value(*self.value, 1);
                    wheel.offset_px = row_h * 0.55;
                    wheel.velocity = 0.0;
                }
            }
        }

        if response.has_focus() {
            let mut key_step = 0;
            ui.input(|i| {
                if i.key_pressed(Key::ArrowUp) {
                    key_step -= 1;
                }
                if i.key_pressed(Key::ArrowDown) {
                    key_step += 1;
                }
                if i.key_pressed(Key::PageUp) {
                    key_step -= 5;
                }
                if i.key_pressed(Key::PageDown) {
                    key_step += 5;
                }
                if self.labels.is_none() {
                    for ev in &i.events {
                        if let Event::Text(txt) = ev {
                            for ch in txt.chars() {
                                if let Some(dig) = ch.to_digit(10) {
                                    let within = (now - wheel.typed_at) < 0.75;
                                    let combined = if within {
                                        wheel
                                            .typed_digits
                                            .saturating_mul(10)
                                            .saturating_add(dig as i32)
                                    } else {
                                        dig as i32
                                    };
                                    wheel.typed_digits = combined;
                                    wheel.typed_at = now;
                                    *self.value = if combined >= self.min && combined <= self.max {
                                        combined
                                    } else {
                                        (dig as i32).clamp(self.min, self.max)
                                    };
                                    wheel.offset_px = 0.0;
                                    wheel.velocity = 0.0;
                                }
                            }
                        }
                    }
                }
            });
            if key_step != 0 {
                *self.value = self.step_value(*self.value, key_step);
                wheel.offset_px = if key_step > 0 { row_h * 0.45 } else { -row_h * 0.45 };
                wheel.velocity = 0.0;
            }
        }

        let half_row = row_h * 0.5;
        while wheel.offset_px <= -half_row {
            let next = self.step_value(*self.value, 1);
            if next == *self.value && !self.wrap_around {
                wheel.offset_px = wheel.offset_px.max(-half_row * 0.35);
                wheel.velocity = 0.0;
                break;
            }
            *self.value = next;
            wheel.offset_px += row_h;
        }
        while wheel.offset_px >= half_row {
            let prev = self.step_value(*self.value, -1);
            if prev == *self.value && !self.wrap_around {
                wheel.offset_px = wheel.offset_px.min(half_row * 0.35);
                wheel.velocity = 0.0;
                break;
            }
            *self.value = prev;
            wheel.offset_px -= row_h;
        }

        let still_moving = wheel.offset_px.abs() > 0.3 || wheel.velocity.abs() > 8.0;
        ui.ctx().data_mut(|d| d.insert_temp(wheel_id, wheel));
        if still_moving {
            ui.ctx().request_repaint();
        }

        if *self.value != prev_val {
            response.mark_changed();
        }

        if ui.is_rect_visible(rect) {
            let (press_t, hover_t) = interaction_factors(ui, &response);
            let center_band = Rect::from_center_size(
                rect.center(),
                vec2((rect.width() - 8.0).max(20.0), row_h - 4.0),
            );
            let band_fill = p.tone_on_tone.lerp_to_gamma(
                p.primary.gamma_multiply(0.16),
                (hover_t * 0.4 + press_t * 0.6).min(1.0),
            );
            ui.painter()
                .rect_filled(center_band, CornerRadius::same(16), band_fill);

            let wheel_clip = rect.intersect(ui.clip_rect());
            let clipped = ui.painter().with_clip_rect(wheel_clip);
            let neighbor_size = (self.text_size * 0.64).max(14.0);
            for step_offset in -2..=2 {
                let candidate = if self.wrap_around {
                    self.step_value(*self.value, step_offset)
                } else {
                    let raw = *self.value + step_offset;
                    if raw < self.min || raw > self.max {
                        continue;
                    }
                    raw
                };
                let y = rect.center().y + step_offset as f32 * row_h + wheel.offset_px;
                let dist_norm = ((y - rect.center().y).abs() / row_h).clamp(0.0, 1.5);
                let focus_t = (1.0 - dist_norm).clamp(0.0, 1.0);
                let size = egui::lerp(neighbor_size..=self.text_size, focus_t);
                let col = p
                    .text_muted
                    .gamma_multiply(0.68)
                    .lerp_to_gamma(p.text_primary, focus_t)
                    .gamma_multiply((1.35 - dist_norm * 0.65).clamp(0.0, 1.0));
                clipped.text(
                    pos2(rect.center().x, y),
                    Align2::CENTER_CENTER,
                    self.format_val(candidate),
                    FontId::new(size, FontFamily::Proportional),
                    col,
                );
            }
        }

        response
    }
}
