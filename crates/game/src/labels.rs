//! ชื่อเมืองและอาณาจักรบนแผนที่ เรียงพิมพ์ด้วยเบราว์เซอร์ครั้งเดียวต่อชื่อ แล้ววาดเป็นภาพ

use crate::gl::{self, Gl, bytes};
use glow::HasContext;
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const SIZE: i32 = 2048;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Style {
    City,
    Capital,
    Nation,
}

pub struct Label {
    pub text: String,
    pub style: Style,
    pub x: f32,
    pub y: f32,
    pub color: [u8; 3],
    pub alpha: f32,
}

#[derive(Clone, Copy)]
struct Print {
    u: i32,
    v: i32,
    w: i32,
    h: i32,
}

pub struct Labels {
    program: glow::Program,
    view: Option<glow::UniformLocation>,
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    texture: glow::Texture,
    canvas: HtmlCanvasElement,
    pen: CanvasRenderingContext2d,
    prints: HashMap<(Style, String), Print>,
    scale: f32,
    x: i32,
    y: i32,
    row: i32,
}

const VERTEX: &str = r#"
layout(location=0) in vec4 a_rect;
layout(location=1) in vec4 a_uv;
layout(location=2) in vec4 a_tint;
uniform vec2 u_view;
out vec2 v_uv;
flat out vec4 v_tint;
void main() {
  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  vec2 p = (a_rect.xy + c * a_rect.zw) / u_view * 2.0 - 1.0;
  gl_Position = vec4(p.x, -p.y, 0.0, 1.0);
  v_uv = a_uv.xy + c * a_uv.zw;
  v_tint = a_tint;
}"#;

const FRAGMENT: &str = r#"
in vec2 v_uv;
flat in vec4 v_tint;
uniform sampler2D u_text;
out vec4 color;
void main() {
  vec4 t = texelFetch(u_text, ivec2(v_uv), 0);
  color = vec4(t.rgb * v_tint.rgb, t.a * v_tint.a);
}"#;

impl Labels {
    pub fn new(gl: &Gl) -> Result<Labels, String> {
        let program = gl::program(gl, VERTEX, FRAGMENT)?;
        let texture = gl::texture(gl)?;
        let document = web_sys::window().and_then(|w| w.document()).ok_or("ไม่มีหน้าเว็บ")?;
        let canvas: HtmlCanvasElement =
            document.create_element("canvas").map_err(|_| "สร้าง canvas ไม่ได้")?.unchecked_into();
        let options = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&options, &"willReadFrequently".into(), &true.into());
        let pen = canvas.get_context_with_context_options("2d", &options).ok().flatten().ok_or("ไม่มี canvas 2d")?;
        unsafe {
            gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::RGBA8, SIZE, SIZE);
            let vao = gl.create_vertex_array()?;
            let buffer = gl.create_buffer()?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            for at in 0..3 {
                gl.vertex_attrib_pointer_f32(at, 4, glow::FLOAT, false, 48, at as i32 * 16);
                gl.enable_vertex_attrib_array(at);
                gl.vertex_attrib_divisor(at, 1);
            }
            gl.bind_vertex_array(None);
            Ok(Labels {
                view: gl.get_uniform_location(program, "u_view"),
                program,
                vao,
                buffer,
                texture,
                canvas,
                pen: pen.unchecked_into(),
                prints: HashMap::new(),
                scale: 0.0,
                x: 0,
                y: 0,
                row: 0,
            })
        }
    }

    pub fn forget(&mut self) {
        self.prints.clear();
        (self.x, self.y, self.row) = (0, 0, 0);
    }

    fn print(&mut self, gl: &Gl, style: Style, text: &str) -> Print {
        if let Some(p) = self.prints.get(&(style, text.to_string())) {
            return *p;
        }
        let (size, font) = match style {
            Style::City => (14.0, "600 {}px Plex, 'Leelawadee UI', sans-serif"),
            Style::Capital => (16.0, "600 {}px Plex, 'Leelawadee UI', sans-serif"),
            Style::Nation => (23.0, "700 {}px Trirong, 'Leelawadee UI', serif"),
        };
        let size = size * self.scale;
        let font = font.replace("{}", &format!("{size:.1}"));
        self.pen.set_font(&font);
        let pad = (size * 0.3).ceil();
        let wide = self.pen.measure_text(text).map_or(80.0, |m| m.width() as f32);
        let (w, h) = (((wide + pad * 2.0).ceil() as i32).min(SIZE), (size * 1.95).ceil() as i32);
        if self.x + w > SIZE {
            (self.x, self.y, self.row) = (0, self.y + self.row, 0);
        }
        if self.y + h > SIZE {
            // แผ่นเต็มเพราะมีชื่อเก่าสะสม เริ่มแผ่นใหม่ ชื่อที่ยังใช้จะพิมพ์ใหม่เอง
            self.forget();
        }
        self.canvas.set_width(w as u32);
        self.canvas.set_height(h as u32);
        // เปลี่ยนขนาด canvas แล้วค่าต่างๆ ถูกล้าง ต้องตั้งใหม่
        self.pen.set_font(&font);
        self.pen.set_line_join("round");
        self.pen.set_line_width((size * 0.26) as f64);
        self.pen.set_stroke_style_str("rgba(14,16,18,0.86)");
        self.pen.set_fill_style_str("#fff");
        let base = (size * 1.32) as f64;
        let _ = self.pen.stroke_text(text, pad as f64, base);
        let _ = self.pen.fill_text(text, pad as f64, base);
        let p = Print { u: self.x, v: self.y, w, h };
        if let Ok(image) = self.pen.get_image_data(0.0, 0.0, w as f64, h as f64) {
            unsafe {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
                let data = image.data();
                let data = glow::PixelUnpackData::Slice(Some(&data));
                gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, p.u, p.v, w, h, glow::RGBA, glow::UNSIGNED_BYTE, data);
            }
        }
        self.x += w;
        self.row = self.row.max(h);
        self.prints.insert((style, text.to_string()), p);
        p
    }

    /// วาดตามลำดับความสำคัญ ป้ายที่ทับป้ายก่อนหน้าไม่ถูกวาด
    pub fn draw(&mut self, gl: &Gl, view: (f32, f32), scale: f32, labels: &[Label]) {
        if (self.scale - scale).abs() > 0.01 {
            self.scale = scale;
            self.forget();
        }
        let mut placed: Vec<[f32; 4]> = Vec::new();
        let mut data: Vec<[f32; 12]> = Vec::new();
        for l in labels {
            let p = self.print(gl, l.style, &l.text);
            let (w, h) = (p.w as f32, p.h as f32);
            let (x, y) = ((l.x - w / 2.0).round(), (l.y - h / 2.0).round());
            if x > view.0 || y > view.1 || x + w < 0.0 || y + h < 0.0 {
                continue;
            }
            let body = [x, y + h * 0.2, x + w, y + h * 0.85];
            if placed.iter().any(|b| body[0] < b[2] && body[2] > b[0] && body[1] < b[3] && body[3] > b[1]) {
                continue;
            }
            placed.push(body);
            let c = l.color.map(|v| v as f32 / 255.0);
            data.push([x, y, w, h, p.u as f32, p.v as f32, w, h, c[0], c[1], c[2], l.alpha]);
        }
        if data.is_empty() {
            return;
        }
        unsafe {
            gl.use_program(Some(self.program));
            gl.uniform_2_f32(self.view.as_ref(), view.0, view.1);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&data), glow::DYNAMIC_DRAW);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, data.len() as i32);
            gl.disable(glow::BLEND);
        }
    }
}
