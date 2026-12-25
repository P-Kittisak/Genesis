//! ตัวช่วยของ WebGL2 และชุดภาพที่วาดซ้ำ

use glow::HasContext;
use gw_view::art::Sprite;
use std::rc::Rc;

pub type Gl = Rc<glow::Context>;

pub fn program(gl: &glow::Context, vertex: &str, fragment: &str) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        for (kind, source) in [(glow::VERTEX_SHADER, vertex), (glow::FRAGMENT_SHADER, fragment)] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(
                shader,
                &format!("#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n{source}"),
            );
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(gl.get_shader_info_log(shader));
            }
            gl.attach_shader(program, shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            return Err(gl.get_program_info_log(program));
        }
        Ok(program)
    }
}

pub fn texture(gl: &glow::Context) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        for (key, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::NEAREST),
            (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
        }
        Ok(t)
    }
}

/// มองข้อมูลเป็นไบต์เพื่อส่งให้การ์ดจอ
pub fn bytes<T: Copy>(data: &[T]) -> &[u8] {
    // ใช้กับชนิดตัวเลขล้วนที่ไม่มีช่องว่างระหว่างฟิลด์เท่านั้น
    unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), size_of_val(data)) }
}

/// ภาพหนึ่งใบบนแผนที่ 32 ไบต์
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Quad {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    /// ยกขึ้นจากพื้น หน่วยเป็นช่อง
    pub lift: f32,
    pub uv: [u16; 4],
    pub tint: [u8; 4],
    /// ความทึบ, มุมเอียง (0 ไม่เอียง 128 ตั้งตรง), กลับซ้ายขวา, จุดยึด (0 ขอบล่าง 255 ขอบบน)
    pub extra: [u8; 4],
}

impl Quad {
    pub fn new(s: Sprite, x: f32, y: f32) -> Quad {
        Quad {
            x,
            y,
            scale: s.wide * 16.0 / s.w as f32,
            lift: 0.0,
            uv: [s.x, s.y, s.w, s.h],
            tint: [255; 4],
            extra: [255, 0, 0, 0],
        }
    }
    pub fn scale(mut self, s: f32) -> Quad {
        self.scale *= s;
        self
    }
    pub fn lift(mut self, l: f32) -> Quad {
        self.lift = l;
        self
    }
    pub fn tint(mut self, c: [u8; 3]) -> Quad {
        self.tint = [c[0], c[1], c[2], 255];
        self
    }
    pub fn alpha(mut self, a: f32) -> Quad {
        self.extra[0] = (a.clamp(0.0, 1.0) * 255.0) as u8;
        self
    }
    /// เอียงบนจอ หน่วยเรเดียน
    pub fn lean(mut self, a: f32) -> Quad {
        let f = (a / std::f32::consts::TAU + 0.5).rem_euclid(1.0);
        self.extra[1] = (f * 255.0).round().max(1.0) as u8;
        self
    }
    pub fn centered(mut self) -> Quad {
        self.extra[3] = 128;
        self
    }
}

pub struct Batch {
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    room: usize,
    pub len: usize,
}

impl Batch {
    pub fn new(gl: &glow::Context) -> Result<Batch, String> {
        unsafe {
            let vao = gl.create_vertex_array()?;
            let buffer = gl.create_buffer()?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            let stride = size_of::<Quad>() as i32;
            let floats = [(0, 2, 0), (1, 2, 8)];
            for (at, size, offset) in floats {
                gl.vertex_attrib_pointer_f32(at, size, glow::FLOAT, false, stride, offset);
            }
            gl.vertex_attrib_pointer_f32(2, 4, glow::UNSIGNED_SHORT, false, stride, 16);
            gl.vertex_attrib_pointer_f32(3, 4, glow::UNSIGNED_BYTE, true, stride, 24);
            gl.vertex_attrib_pointer_f32(4, 4, glow::UNSIGNED_BYTE, true, stride, 28);
            for at in 0..5 {
                gl.enable_vertex_attrib_array(at);
                gl.vertex_attrib_divisor(at, 1);
            }
            gl.bind_vertex_array(None);
            Ok(Batch { vao, buffer, room: 0, len: 0 })
        }
    }

    pub fn upload(&mut self, gl: &glow::Context, quads: &[Quad]) {
        self.len = quads.len();
        if quads.is_empty() {
            return;
        }
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            if quads.len() > self.room {
                self.room = quads.len().next_power_of_two();
            }
            // จองใหม่ทุกครั้ง การ์ดจอจึงไม่ต้องรอเฟรมก่อนใช้เสร็จ
            gl.buffer_data_size(glow::ARRAY_BUFFER, (self.room * size_of::<Quad>()) as i32, glow::DYNAMIC_DRAW);
            gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes(quads));
        }
    }

    pub fn draw(&self, gl: &glow::Context) {
        if self.len > 0 {
            unsafe {
                gl.bind_vertex_array(Some(self.vao));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, self.len as i32);
            }
        }
    }
}
