use crate::game::{Art, Wesen};
use crate::koerper::skelett;
use glow::HasContext;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext};

/// Position und Radius eines Wesens in CSS-Pixeln.
pub fn lage(w: &Wesen, br: f64, ho: f64) -> (f64, f64, f64) {
    let r = (br.min(ho) * 0.032).max(16.0) * (1.0 + 0.03 * w.stufe.min(12) as f64);
    (w.x * br, w.y * ho, r)
}

fn physik(w: &mut [Wesen], aktiv: Option<usize>, t: f64, dt: f64, br: f64, ho: f64) {
    for i in 0..w.len() {
        if aktiv == Some(i) { continue; }
        let (x, y, r) = lage(&w[i], br, ho);
        let (mut ax, mut ay) = (0.0, 0.0);
        for (j, o) in w.iter().enumerate() {
            let (ox, oy, or) = lage(o, br, ho);
            let d = (x - ox).hypot(y - oy).max(1.0);
            let nah = (r + or) * 1.7 - d;
            if i != j && nah > 0.0 { ax += (x - ox) / d * nah; ay += (y - oy) / d * nah; }
        }
        let k = &mut w[i];
        let s = k.seed as f64;
        if k.art == Art::Keim { // treibt nur
            ax += (t * 0.23 + s).sin() * 5.0;
            ay += (t * 0.17 + s).cos() * 5.0;
            k.winkel += 0.08 * dt;
        } else {
            let tempo = 5.0 + 3.0 * k.glieder.len().min(6) as f64;
            k.winkel += (t * 0.31 + s).sin() * 0.4 * dt;
            ax += k.winkel.cos() * tempo - k.vx * 0.5;
            ay += k.winkel.sin() * tempo - k.vy * 0.5;
            // am Rand zur Mitte drehen
            if !(0.1..0.9).contains(&k.x) || !(0.12..0.85).contains(&k.y) {
                let ziel = (0.5 - k.y).atan2(0.5 - k.x) - k.winkel;
                k.winkel += ziel.sin().atan2(ziel.cos()) * dt;
            }
        }
        ax += (0.5 - k.x).signum() * if (0.08..0.92).contains(&k.x) { 0.0 } else { 20.0 };
        ay += (0.5 - k.y).signum() * if (0.1..0.9).contains(&k.y) { 0.0 } else { 20.0 };
        k.vx = (k.vx + ax * dt) * (1.0 - 0.3 * dt);
        k.vy = (k.vy + ay * dt) * (1.0 - 0.3 * dt);
        k.x += k.vx * dt / br;
        k.y += k.vy * dt / ho;
    }
}

pub struct Renderer { gl: glow::Context, prog: glow::Program, canvas: HtmlCanvasElement, zuletzt: std::cell::Cell<f64> }

impl Renderer {
    pub fn new(canvas: HtmlCanvasElement) -> Self {
        let ctx = canvas.get_context("webgl2").unwrap().expect("WebGL2 fehlt")
            .dyn_into::<WebGl2RenderingContext>().unwrap();
        let gl = glow::Context::from_webgl2_context(ctx);
        let prog = unsafe {
            let prog = gl.create_program().unwrap();
            for (typ, src) in [(glow::VERTEX_SHADER, include_str!("shader.vert")),
                               (glow::FRAGMENT_SHADER, include_str!("shader.frag"))] {
                let s = gl.create_shader(typ).unwrap();
                gl.shader_source(s, src);
                gl.compile_shader(s);
                assert!(gl.get_shader_compile_status(s), "{}", gl.get_shader_info_log(s));
                gl.attach_shader(prog, s);
            }
            gl.link_program(prog);
            assert!(gl.get_program_link_status(prog), "{}", gl.get_program_info_log(prog));
            let vao = gl.create_vertex_array().unwrap();
            gl.bind_vertex_array(Some(vao));
            gl.use_program(Some(prog));
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            prog
        };
        Renderer { gl, prog, canvas, zuletzt: Default::default() }
    }

    pub fn draw(&self, wesen: &mut [Wesen], aktiv: Option<usize>, t: f64) {
        let dpr = web_sys::window().unwrap().device_pixel_ratio();
        let (br, ho) = (self.canvas.client_width() as f64, self.canvas.client_height() as f64);
        let (pw, ph) = ((br * dpr) as u32, (ho * dpr) as u32);
        if self.canvas.width() != pw || self.canvas.height() != ph {
            self.canvas.set_width(pw);
            self.canvas.set_height(ph);
        }
        let dt = (t - self.zuletzt.replace(t)).clamp(0.0, 0.05);
        physik(wesen, aktiv, t, dt, br, ho);
        let gl = &self.gl;
        unsafe {
            let loc = |n: &str| gl.get_uniform_location(self.prog, n);
            let f = |n: &str, v: f32| gl.uniform_1_f32(loc(n).as_ref(), v);
            let int = |n: &str, v: i32| gl.uniform_1_i32(loc(n).as_ref(), v);
            gl.viewport(0, 0, pw as i32, ph as i32);
            gl.uniform_2_f32(loc("u_res").as_ref(), pw as f32, ph as f32);
            f("u_time", t as f32);
            int("u_mode", 0);
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            int("u_mode", 1);
            for (i, w) in wesen.iter_mut().enumerate() {
                let (mut x, mut y, r) = lage(w, br, ho);
                let s = skelett(w, t, (x, y), r);
                let mut einheit = r;
                if aktiv == Some(i) {
                    (x, y) = (br * 0.5, ho * 0.34);
                    einheit = (br.min(ho) * 0.25 / s.weite as f64).min(br.min(ho) * 0.07);
                }
                let v4 = |n: &str, d: &[f32]| gl.uniform_4_f32_slice(loc(n).as_ref(), d);
                v4("u_seg", &s.seg);
                v4("u_rad", &s.rad);
                v4("u_col", &s.col);
                int("u_n", s.n as i32);
                gl.uniform_2_f32(loc("u_center").as_ref(), (x * dpr) as f32, (y * dpr) as f32);
                f("u_half", (einheit * s.weite as f64 * dpr) as f32);
                f("u_ext", s.weite);
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }
        }
    }
}
