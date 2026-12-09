//! Hardware-accelerated multi-orb ambient backdrop shader with IGN dithering to eliminate banding.

use std::sync::Arc;

use egui::{Context, CornerRadius, Id, PaintCallback, PaintCallbackInfo, Rect, Shape};
use egui_glow::glow::{self, HasContext as _};
use egui_glow::{CallbackFn, Painter};

pub(crate) const MAX_AMBIENT_ORBS: usize = 6;

const VS_AMBIENT: &str = r#"
void main() {
    float x = float((gl_VertexID & 1) << 2) - 1.0;
    float y = float((gl_VertexID & 2) << 1) - 1.0;
    gl_Position = vec4(x, y, 0.0, 1.0);
}
"#;

const FS_AMBIENT: &str = r#"
out vec4 frag_color;
uniform vec2 u_rect_center;
uniform vec2 u_half_size;
uniform vec4 u_radii;
uniform vec4 u_orb_pos_0;
uniform vec4 u_orb_col_0;
uniform vec4 u_orb_pos_1;
uniform vec4 u_orb_col_1;
uniform vec4 u_orb_pos_2;
uniform vec4 u_orb_col_2;
uniform vec4 u_orb_pos_3;
uniform vec4 u_orb_col_3;
uniform vec4 u_orb_pos_4;
uniform vec4 u_orb_col_4;
uniform vec4 u_orb_pos_5;
uniform vec4 u_orb_col_5;

float sd_rounded_box(vec2 p, vec2 b, vec4 r) {
    vec2 rr = (p.x > 0.0) ? r.xy : r.zw;
    float rad = (p.y > 0.0) ? rr.x : rr.y;
    vec2 q = abs(p) - b + vec2(rad);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - rad;
}

float ign(vec2 p) {
    vec3 magic = vec3(0.06711056, 0.00583715, 52.9829189);
    return fract(magic.z * fract(dot(p, magic.xy)));
}

void accum_orb(vec2 frag, vec4 pos_rad, vec4 col, inout vec3 mix_rgb, inout float total_w, inout float total_a) {
    if (pos_rad.w <= 0.0 || col.a <= 0.001) {
        return;
    }
    float d = length((frag - pos_rad.xy) / max(pos_rad.z, 1.0));
    if (d >= 1.0) {
        return;
    }
    float w = exp(-pos_rad.w * d * d) * (1.0 - smoothstep(0.68, 1.0, d));
    float a = col.a * w;
    mix_rgb += col.rgb * a;
    total_w += a;
    total_a = 1.0 - (1.0 - total_a) * (1.0 - a);
}

void main() {
    vec2 p = gl_FragCoord.xy - u_rect_center;
    float sdf = sd_rounded_box(p, u_half_size, u_radii);
    float sdf_a = 1.0 - smoothstep(-0.5, 0.5, sdf);
    if (sdf_a <= 0.001) {
        discard;
    }

    vec3 mix_rgb = vec3(0.0);
    float total_w = 0.0;
    float total_a = 0.0;

    accum_orb(gl_FragCoord.xy, u_orb_pos_0, u_orb_col_0, mix_rgb, total_w, total_a);
    accum_orb(gl_FragCoord.xy, u_orb_pos_1, u_orb_col_1, mix_rgb, total_w, total_a);
    accum_orb(gl_FragCoord.xy, u_orb_pos_2, u_orb_col_2, mix_rgb, total_w, total_a);
    accum_orb(gl_FragCoord.xy, u_orb_pos_3, u_orb_col_3, mix_rgb, total_w, total_a);
    accum_orb(gl_FragCoord.xy, u_orb_pos_4, u_orb_col_4, mix_rgb, total_w, total_a);
    accum_orb(gl_FragCoord.xy, u_orb_pos_5, u_orb_col_5, mix_rgb, total_w, total_a);

    float final_a = total_a * sdf_a;
    if (final_a <= 0.001) {
        discard;
    }

    vec3 final_rgb = total_w > 1e-5 ? (mix_rgb / total_w) : vec3(0.0);
    float dither = (ign(gl_FragCoord.xy) - 0.5) * (1.5 / 255.0);
    final_rgb = clamp(final_rgb + dither, 0.0, 1.0);
    frag_color = vec4(final_rgb * final_a, final_a);
}
"#;

#[derive(Clone, Copy)]
pub(crate) struct AmbientShaderParams {
    pub rect: Rect,
    pub corner_radius: CornerRadius,
    pub orb_pos_rad: [[f32; 4]; MAX_AMBIENT_ORBS],
    pub orb_col: [[f32; 4]; MAX_AMBIENT_ORBS],
}

pub(crate) fn make_ambient_backdrop_shape(ctx: &Context, params: AmbientShaderParams) -> Shape {
    let engine_id = Id::unique("twoui_glow_ambient_engine");
    let engine = ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(engine_id, AmbientShaderEngine::default)
            .clone()
    });

    Shape::Callback(PaintCallback {
        rect: params.rect,
        callback: Arc::new(CallbackFn::new(move |info, painter| {
            if let Ok(mut guard) = engine.lock() {
                guard.render(&info, painter, &params);
            }
        })),
    })
}

struct AmbientProgram {
    program: glow::Program,
    vao: glow::VertexArray,
    u_rect_center: Option<glow::UniformLocation>,
    u_half_size: Option<glow::UniformLocation>,
    u_radii: Option<glow::UniformLocation>,
    u_orb_pos: [Option<glow::UniformLocation>; MAX_AMBIENT_ORBS],
    u_orb_col: [Option<glow::UniformLocation>; MAX_AMBIENT_ORBS],
}

#[derive(Default)]
struct AmbientEngineInner {
    gl: Option<Arc<glow::Context>>,
    prog: Option<AmbientProgram>,
    failed: bool,
}

impl Drop for AmbientEngineInner {
    fn drop(&mut self) {
        let Some(gl) = self.gl.take() else {
            return;
        };
        if let Some(p) = self.prog.take() {
            unsafe {
                gl.delete_program(p.program);
                gl.delete_vertex_array(p.vao);
            }
        }
    }
}

#[derive(Default, Clone)]
struct AmbientShaderEngine {
    inner: Arc<std::sync::Mutex<AmbientEngineInner>>,
}

impl AmbientShaderEngine {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, AmbientEngineInner>, std::sync::PoisonError<std::sync::MutexGuard<'_, AmbientEngineInner>>> {
        self.inner.lock()
    }
}

impl AmbientEngineInner {
    fn ensure_program(&mut self, gl: &Arc<glow::Context>) -> bool {
        if self.prog.is_some() {
            return true;
        }
        if self.failed {
            return false;
        }
        match create_ambient_program(gl) {
            Ok(p) => {
                self.gl = Some(gl.clone());
                self.prog = Some(p);
                true
            }
            Err(_) => {
                self.failed = true;
                false
            }
        }
    }

    fn render(&mut self, info: &PaintCallbackInfo, painter: &Painter, params: &AmbientShaderParams) {
        let gl = painter.gl();
        if !self.ensure_program(gl) {
            return;
        }
        let Some(p) = self.prog.as_ref() else {
            return;
        };

        let ppp = info.pixels_per_point.max(0.5);
        let sw_f = info.screen_size_px[0] as f32;
        let sh_f = info.screen_size_px[1] as f32;
        let sw = info.screen_size_px[0].min(i32::MAX as u32) as i32;
        let sh = info.screen_size_px[1].min(i32::MAX as u32) as i32;
        if sw < 2 || sh < 2 {
            return;
        }

        let rx0 = params.rect.min.x * ppp;
        let rx1 = params.rect.max.x * ppp;
        let ry0 = sh_f - params.rect.max.y * ppp;
        let ry1 = sh_f - params.rect.min.y * ppp;
        let rhw = (rx1 - rx0) * 0.5;
        let rhh = (ry1 - ry0) * 0.5;
        if rhw <= 0.5 || rhh <= 0.5 {
            return;
        }

        let dx0 = (rx0.floor() as i32).clamp(0, sw);
        let dx1 = (rx1.ceil() as i32).clamp(0, sw);
        let dy0 = (ry0.floor() as i32).clamp(0, sh);
        let dy1 = (ry1.ceil() as i32).clamp(0, sh);
        let dw = dx1 - dx0;
        let dh = dy1 - dy0;
        if dw < 2 || dh < 2 {
            return;
        }

        let cx0 = (info.clip_rect.min.x * ppp).floor().max(0.0) as i32;
        let cx1 = (info.clip_rect.max.x * ppp).ceil().min(sw_f) as i32;
        let cy0 = (sh_f - info.clip_rect.max.y * ppp).floor().max(0.0) as i32;
        let cy1 = (sh_f - info.clip_rect.min.y * ppp).ceil().min(sh_f) as i32;
        let cw = cx1 - cx0;
        let ch = cy1 - cy0;
        if cw <= 0 || ch <= 0 {
            return;
        }

        let max_rad = rhw.min(rhh);
        let r_ne = (f32::from(params.corner_radius.ne) * ppp).min(max_rad);
        let r_se = (f32::from(params.corner_radius.se) * ppp).min(max_rad);
        let r_nw = (f32::from(params.corner_radius.nw) * ppp).min(max_rad);
        let r_sw = (f32::from(params.corner_radius.sw) * ppp).min(max_rad);

        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, painter.intermediate_fbo());
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(cx0, cy0, cw, ch);
            gl.enable(glow::BLEND);
            gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
            gl.blend_func_separate(
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE_MINUS_DST_ALPHA,
                glow::ONE,
            );
            gl.viewport(dx0, dy0, dw, dh);

            gl.use_program(Some(p.program));
            gl.bind_vertex_array(Some(p.vao));
            gl.uniform_2_f32(p.u_rect_center.as_ref(), (rx0 + rx1) * 0.5, (ry0 + ry1) * 0.5);
            gl.uniform_2_f32(p.u_half_size.as_ref(), rhw, rhh);
            gl.uniform_4_f32(p.u_radii.as_ref(), r_ne, r_se, r_nw, r_sw);

            for i in 0..MAX_AMBIENT_ORBS {
                let pr = params.orb_pos_rad[i];
                let col = params.orb_col[i];
                gl.uniform_4_f32(
                    p.u_orb_pos[i].as_ref(),
                    pr[0] * ppp,
                    sh_f - pr[1] * ppp,
                    pr[2] * ppp,
                    pr[3],
                );
                gl.uniform_4_f32(p.u_orb_col[i].as_ref(), col[0], col[1], col[2], col[3]);
            }

            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, painter.intermediate_fbo());
        }
    }
}

fn create_ambient_program(gl: &glow::Context) -> Result<AmbientProgram, String> {
    let header = if gl.version().is_embedded {
        "#version 300 es\nprecision highp float;\n"
    } else {
        "#version 330 core\n"
    };
    let vs_src = format!("{header}{VS_AMBIENT}");
    let fs_src = format!("{header}{FS_AMBIENT}");
    let vs = compile_shader(gl, glow::VERTEX_SHADER, &vs_src)?;
    let fs = match compile_shader(gl, glow::FRAGMENT_SHADER, &fs_src) {
        Ok(s) => s,
        Err(err) => {
            unsafe { gl.delete_shader(vs) };
            return Err(err);
        }
    };

    unsafe {
        let program = match gl.create_program() {
            Ok(p) => p,
            Err(err) => {
                gl.delete_shader(vs);
                gl.delete_shader(fs);
                return Err(err);
            }
        };
        gl.attach_shader(program, vs);
        gl.attach_shader(program, fs);
        gl.link_program(program);
        let ok = gl.get_program_link_status(program);
        let log = if ok {
            String::new()
        } else {
            gl.get_program_info_log(program)
        };
        gl.detach_shader(program, vs);
        gl.detach_shader(program, fs);
        gl.delete_shader(vs);
        gl.delete_shader(fs);
        if !ok {
            gl.delete_program(program);
            return Err(log);
        }

        let vao = match gl.create_vertex_array() {
            Ok(v) => v,
            Err(err) => {
                gl.delete_program(program);
                return Err(err);
            }
        };

        let u_orb_pos = [
            gl.get_uniform_location(program, "u_orb_pos_0"),
            gl.get_uniform_location(program, "u_orb_pos_1"),
            gl.get_uniform_location(program, "u_orb_pos_2"),
            gl.get_uniform_location(program, "u_orb_pos_3"),
            gl.get_uniform_location(program, "u_orb_pos_4"),
            gl.get_uniform_location(program, "u_orb_pos_5"),
        ];
        let u_orb_col = [
            gl.get_uniform_location(program, "u_orb_col_0"),
            gl.get_uniform_location(program, "u_orb_col_1"),
            gl.get_uniform_location(program, "u_orb_col_2"),
            gl.get_uniform_location(program, "u_orb_col_3"),
            gl.get_uniform_location(program, "u_orb_col_4"),
            gl.get_uniform_location(program, "u_orb_col_5"),
        ];

        Ok(AmbientProgram {
            program,
            vao,
            u_rect_center: gl.get_uniform_location(program, "u_rect_center"),
            u_half_size: gl.get_uniform_location(program, "u_half_size"),
            u_radii: gl.get_uniform_location(program, "u_radii"),
            u_orb_pos,
            u_orb_col,
        })
    }
}

fn compile_shader(gl: &glow::Context, shader_type: u32, source: &str) -> Result<glow::Shader, String> {
    unsafe {
        let shader = gl.create_shader(shader_type)?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            let log = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            return Err(log);
        }
        Ok(shader)
    }
}
