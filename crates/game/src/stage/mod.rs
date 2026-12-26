//! ตัววาดภาพ 3 มิติ: เงา พื้นโลก โมเดล ท้องฟ้า เอฟเฟกต์ และแสงเรือง

mod shaders;

use crate::gl::{self, Batch, Gl, bytes};
use glam::{Mat4, Vec3, Vec4};
use glow::HasContext;
use gw_view::art::{self, Art};
use gw_view::mesh::{Rig, Vert};
use gw_view::models::{Id, Kit};
use gw_view::relief::{COLS, ROWS, Relief};
use gw_view::{Camera, mesh};
use gw_world::World;
use gw_world::map::{H, W};

/// วัตถุหนึ่งชิ้นในฉาก 32 ไบต์
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Inst {
    pub pos: [f32; 3],
    pub scale: f32,
    pub yaw: f32,
    /// ส่วนเต็มคือท่า เศษคือจังหวะ
    pub anim: f32,
    /// สีอาณาจักร แล้วตามด้วยรอยไหม้
    pub tint: [u8; 4],
    /// สีผิว สีผม แสงในหน้าต่าง หิมะที่เกาะ
    pub extra: [u8; 4],
}

impl Inst {
    pub fn new(x: f32, h: f32, y: f32, size: f32) -> Inst {
        Inst { pos: [x, h, y], scale: size * mesh::SCALE, yaw: 0.0, anim: 0.0, tint: [255, 255, 255, 0], extra: [0; 4] }
    }
    pub fn yaw(mut self, a: f32) -> Inst {
        self.yaw = a;
        self
    }
    pub fn anim(mut self, pose: f32, beat: f32) -> Inst {
        self.anim = pose + beat.rem_euclid(1.0).min(0.999);
        self
    }
    pub fn tint(mut self, c: [u8; 3]) -> Inst {
        self.tint = [c[0], c[1], c[2], self.tint[3]];
        self
    }
    pub fn burnt(mut self, f: f32) -> Inst {
        self.tint[3] = (f.clamp(0.0, 1.0) * 255.0) as u8;
        self
    }
    pub fn extra(mut self, e: [f32; 4]) -> Inst {
        self.extra = e.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
        self
    }
}

/// รายการวัตถุแยกตามโมเดล
#[derive(Default)]
pub struct Cast {
    /// ใกล้มาก ใกล้ ไกล
    lists: [Vec<Vec<Inst>>; 3],
    /// ซูมใกล้พอจะเห็นชิ้นจิ๋ว
    pub close: bool,
}

impl Cast {
    pub fn new(kinds: usize) -> Cast {
        Cast { lists: std::array::from_fn(|_| vec![vec![]; kinds]), close: true }
    }
    pub fn clear(&mut self) {
        self.lists.iter_mut().flatten().for_each(Vec::clear);
    }
    pub fn push(&mut self, model: Id, i: Inst) {
        self.lists[usize::from(!self.close)][model as usize].push(i);
    }
    /// ใกล้แต่ยังเล็กบนจอ ไม่วาดชิ้นจิ๋ว
    pub fn push_mid(&mut self, model: Id, i: Inst) {
        self.lists[1][model as usize].push(i);
    }
    /// ของไกล วาดเฉพาะส่วนหยาบ
    pub fn push_far(&mut self, model: Id, i: Inst) {
        self.lists[2][model as usize].push(i);
    }
}

struct Part {
    first: i32,
    count: i32,
    middle: i32,
    coarse: i32,
    rough: i32,
    rig: Rig,
    pivots: [f32; 24],
}

#[derive(Clone, Copy)]
struct Run {
    model: usize,
    offset: i32,
    count: i32,
    /// ลำดับใน `Cast::lists`
    away: usize,
}

/// ชุดวัตถุบนการ์ดจอ
pub struct Crowd {
    buffer: glow::Buffer,
    room: usize,
    runs: Vec<Run>,
    pub count: usize,
}

impl Crowd {
    pub fn new(gl: &glow::Context) -> Result<Crowd, String> {
        Ok(Crowd { buffer: unsafe { gl.create_buffer()? }, room: 0, runs: vec![], count: 0 })
    }
    pub fn upload(&mut self, gl: &glow::Context, cast: &Cast, flat: &mut Vec<Inst>) {
        flat.clear();
        self.runs.clear();
        for (away, list) in cast.lists.iter().enumerate() {
            for (model, v) in list.iter().enumerate().filter(|m| !m.1.is_empty()) {
                let offset = (flat.len() * size_of::<Inst>()) as i32;
                self.runs.push(Run { model, offset, count: v.len() as i32, away });
                flat.extend_from_slice(v);
            }
        }
        self.count = flat.len();
        if flat.is_empty() {
            return;
        }
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            if flat.len() > self.room {
                self.room = flat.len().next_power_of_two();
            }
            gl.buffer_data_size(glow::ARRAY_BUFFER, (self.room * size_of::<Inst>()) as i32, glow::DYNAMIC_DRAW);
            gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes(flat));
        }
    }
}

type Spot = Option<glow::UniformLocation>;

struct Program {
    id: glow::Program,
    spots: Vec<(&'static str, Spot)>,
}

const TEXTURES: [(&str, i32); 11] = [
    ("u_height", 0),
    ("u_noise", 1),
    ("u_shadow", 2),
    ("u_land", 3),
    ("u_owner", 4),
    ("u_art", 5),
    ("u_image", 6),
    ("u_glare", 7),
    ("u_text", 8),
    ("u_depth", 9),
    ("u_corner", 10),
];

impl Program {
    fn new(
        gl: &glow::Context,
        defines: &str,
        vertex: &str,
        fragment: &[&str],
        names: &[&'static str],
    ) -> Result<Program, String> {
        let head = format!("{defines}{}", shaders::COMMON);
        let id = gl::program(gl, &format!("{head}{vertex}"), &format!("{head}{}", fragment.concat()))?;
        unsafe {
            gl.use_program(Some(id));
            if let Some(block) = gl.get_uniform_block_index(id, "Frame") {
                gl.uniform_block_binding(id, block, 0);
            }
            for (name, unit) in TEXTURES {
                gl.uniform_1_i32(gl.get_uniform_location(id, name).as_ref(), unit);
            }
            let spots = names.iter().map(|n| (*n, gl.get_uniform_location(id, n))).collect();
            Ok(Program { id, spots })
        }
    }
    fn at(&self, name: &str) -> Option<&glow::UniformLocation> {
        self.spots.iter().find(|s| s.0 == name).and_then(|s| s.1.as_ref())
    }
}

/// ภาพที่วาดลงได้
struct Target {
    frame: glow::Framebuffer,
    texture: glow::Texture,
    size: (i32, i32),
}

struct Canvas {
    size: (i32, i32),
    samples: i32,
    frame: glow::Framebuffer,
    parts: [glow::Renderbuffer; 2],
    flat: Target,
    /// ความลึกที่อ่านได้ กับเงาในซอก
    depth: Target,
    corner: Target,
    glare: Vec<Target>,
}

/// ความละเอียดตามกำลังเครื่องหรือตามที่ผู้เล่นเลือก
#[derive(Clone, Copy, PartialEq)]
pub struct Grade {
    pub samples: i32,
    pub shadow: i32,
    pub grass: i32,
    /// ผิวนูน เงานุ่ม และเงาในซอก 0 ปิด 1 เต็ม 2 สูงสุด
    pub rich: u8,
    /// ตัวคูณระยะที่ยังวาดโมเดลละเอียด
    pub reach: f32,
}

/// บรรยากาศของเฟรมนี้
pub struct Air {
    pub time: f32,
    pub season: [f32; 4],
    pub eclipse: f32,
    pub flash: f32,
    pub shake: (f32, f32),
}

pub struct Ground {
    pub brush: [f32; 4],
    pub borders: bool,
}

pub struct Stage {
    pub kit: Kit,
    pub art: Art,
    pub grade: Grade,
    parts: Vec<Part>,
    models: glow::VertexArray,
    patches: glow::VertexArray,
    patch_buffer: glow::Buffer,
    patch_index: i32,
    blank: glow::VertexArray,
    frame: glow::Buffer,
    model: Program,
    model_shadow: Program,
    grass: Program,
    terrain: Program,
    terrain_shadow: Program,
    sky: Program,
    sprite: Program,
    shrink: Program,
    grow: Program,
    finish: Program,
    corner: Program,
    shade: Target,
    /// มุมแสงของเงาที่วาดค้างไว้ในแผนที่ พร้อมจุดที่มองและระยะตอนนั้น
    held: Option<([Mat4; 2], Vec3, f32)>,
    /// รอบนี้วาดเงาระยะไหน
    turn: bool,
    canvas: Option<Canvas>,
    height: glow::Texture,
    land: glow::Texture,
    owner: glow::Texture,
    noise: glow::Texture,
    atlas: glow::Texture,
    seen: Option<u32>,
}

fn smooth(gl: &glow::Context, wrap: u32, min: u32) {
    unsafe {
        for (key, value) in [
            (glow::TEXTURE_MIN_FILTER, min),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, wrap),
            (glow::TEXTURE_WRAP_T, wrap),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
        }
    }
}

fn target(gl: &glow::Context, w: i32, h: i32) -> Result<Target, String> {
    unsafe {
        let texture = gl::texture(gl)?;
        gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::RGBA8, w, h);
        smooth(gl, glow::CLAMP_TO_EDGE, glow::LINEAR);
        let frame = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(frame));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(texture), 0);
        Ok(Target { frame, texture, size: (w, h) })
    }
}

/// แผนที่เงาสองระยะวางติดกัน
fn shade(gl: &Gl, side: i32) -> Result<Target, String> {
    unsafe {
        let shadow = gl::texture(gl)?;
        gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::DEPTH_COMPONENT24, side * 2, side);
        smooth(gl, glow::CLAMP_TO_EDGE, glow::LINEAR);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL as i32);
        let shade_frame = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(shade_frame));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(shadow), 0);
        gl.draw_buffers(&[glow::NONE]);
        gl.read_buffer(glow::NONE);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        Ok(Target { frame: shade_frame, texture: shadow, size: (side, side) })
    }
}

const PATCH: u32 = 16;

impl Stage {
    pub fn new(gl: &Gl, grade: Grade) -> Result<Stage, String> {
        gl.active(0);
        let kit = Kit::load();
        let art = Art::paint();
        let (mut verts, mut index, mut parts): (Vec<Vert>, Vec<u32>, Vec<Part>) = (vec![], vec![], vec![]);
        for m in &kit.meshes {
            let base = verts.len() as u32;
            let mut pivots = [0.0; 24];
            m.pivots.iter().flatten().enumerate().for_each(|(k, v)| pivots[k] = *v);
            parts.push(Part {
                first: (index.len() * 4) as i32,
                count: m.index.len() as i32,
                middle: m.middle as i32,
                coarse: m.coarse as i32,
                rough: m.rough as i32,
                rig: m.rig,
                pivots,
            });
            verts.extend_from_slice(&m.verts);
            index.extend(m.index.iter().map(|i| i + base));
        }
        unsafe {
            let models = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(models));
            let (vb, ib) = (gl.create_buffer()?, gl.create_buffer()?);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&verts), glow::STATIC_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(&index), glow::STATIC_DRAW);
            gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, 24, 0);
            gl.vertex_attrib_pointer_f32(1, 4, glow::BYTE, false, 24, 12);
            gl.vertex_attrib_pointer_f32(2, 4, glow::UNSIGNED_BYTE, false, 24, 16);
            gl.vertex_attrib_pointer_f32(3, 4, glow::UNSIGNED_BYTE, false, 24, 20);
            for at in 0..8 {
                gl.enable_vertex_attrib_array(at);
                gl.vertex_attrib_divisor(at, (at > 3) as u32);
            }

            let patches = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(patches));
            let (grid, order) = patch();
            let (gb, go) = (gl.create_buffer()?, gl.create_buffer()?);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(gb));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&grid), glow::STATIC_DRAW);
            gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, 12, 0);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(go));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(&order), glow::STATIC_DRAW);
            let patch_buffer = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(patch_buffer));
            gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, 12, 0);
            gl.vertex_attrib_divisor(1, 1);
            gl.enable_vertex_attrib_array(0);
            gl.enable_vertex_attrib_array(1);
            let blank = gl.create_vertex_array()?;
            gl.bind_vertex_array(None);

            let frame = gl.create_buffer()?;
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(frame));
            gl.buffer_data_size(glow::UNIFORM_BUFFER, 84 * 4, glow::DYNAMIC_DRAW);
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, 0, Some(frame));

            let shade_map = shade(gl, grade.shadow)?;

            let noise = gl::texture(gl)?;
            let grit = art::grit(256);
            let data = glow::PixelUnpackData::Slice(Some(&grit));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                256,
                256,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                data,
            );
            gl.generate_mipmap(glow::TEXTURE_2D);
            smooth(gl, glow::REPEAT, glow::LINEAR_MIPMAP_LINEAR);

            let atlas = gl::texture(gl)?;
            let size = art.size as i32;
            let data = glow::PixelUnpackData::Slice(Some(&art.pixels));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                size,
                size,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                data,
            );
            gl.generate_mipmap(glow::TEXTURE_2D);
            smooth(gl, glow::CLAMP_TO_EDGE, glow::LINEAR_MIPMAP_LINEAR);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 2);

            let (height, land, owner) = (gl::texture(gl)?, gl::texture(gl)?, gl::texture(gl)?);
            use shaders::*;
            let model_names = ["u_rig", "u_pivot"];
            let dark = "#define SHADOW\n";
            Ok(Stage {
                model: Program::new(gl, "", MODEL_VERTEX, &[LIGHT, MODEL_FRAGMENT], &model_names)?,
                model_shadow: Program::new(
                    gl,
                    dark,
                    MODEL_VERTEX,
                    &[SHADOW_FRAGMENT],
                    &["u_rig", "u_pivot", "u_light"],
                )?,
                grass: Program::new(
                    gl,
                    "#define GRASS\n",
                    MODEL_VERTEX,
                    &[LIGHT, MODEL_FRAGMENT],
                    &["u_rig", "u_pivot", "u_field"],
                )?,
                terrain: Program::new(gl, "", TERRAIN_VERTEX, &[LIGHT, TERRAIN_FRAGMENT], &["u_brush", "u_borders"])?,
                terrain_shadow: Program::new(gl, dark, TERRAIN_VERTEX, &[NOTHING], &["u_light"])?,
                sky: Program::new(gl, "", SCREEN_VERTEX, &[LIGHT, SKY_FRAGMENT], &["u_back"])?,
                sprite: Program::new(gl, "", SPRITE_VERTEX, &[SPRITE_FRAGMENT], &["u_side", "u_top", "u_bright"])?,
                shrink: Program::new(gl, "", SCREEN_VERTEX, &[SHRINK_FRAGMENT], &["u_step"])?,
                grow: Program::new(gl, "", SCREEN_VERTEX, &[GROW_FRAGMENT], &["u_step"])?,
                finish: Program::new(gl, "", SCREEN_VERTEX, &[FINISH_FRAGMENT], &["u_near"])?,
                corner: Program::new(gl, "", SCREEN_VERTEX, &[CORNER_FRAGMENT], &["u_back"])?,
                shade: shade_map,
                held: None,
                turn: false,
                kit,
                art,
                grade,
                parts,
                models,
                patches,
                patch_buffer,
                patch_index: order.len() as i32,
                blank,
                frame,
                canvas: None,
                height,
                land,
                owner,
                noise,
                atlas,
                seen: None,
            })
        }
    }

    pub fn forget(&mut self) {
        self.seen = None;
    }

    /// เปลี่ยนความละเอียดระหว่างเล่น
    pub fn regrade(&mut self, gl: &Gl, grade: Grade) {
        if grade.shadow != self.grade.shadow {
            gl.active(0);
            // สร้างใหม่ไม่ได้ก็ใช้แผนที่เงาเดิมต่อ
            let Ok(new) = shade(gl, grade.shadow) else { return };
            self.held = None;
            let old = std::mem::replace(&mut self.shade, new);
            unsafe {
                gl.delete_framebuffer(old.frame);
                gl.delete_texture(old.texture);
            }
        }
        self.grade = grade;
    }

    /// ส่งแผนที่ให้การ์ดจอเมื่อมีอะไรเปลี่ยน `reshaped` คือรูปทรงแผ่นดินเปลี่ยนด้วย
    pub fn sync(&mut self, gl: &Gl, world: &World, land: &Relief, reshaped: bool) {
        let upload = |t: glow::Texture, inner: u32, (w, h): (usize, usize), format: u32, kind: u32, data: &[u8]| unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(t));
            let data = glow::PixelUnpackData::Slice(Some(data));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, inner as i32, w as i32, h as i32, 0, format, kind, data);
        };
        if reshaped {
            upload(self.height, glow::R32F, (COLS, ROWS), glow::RED, glow::FLOAT, bytes(&land.height));
        }
        let map = &world.map;
        if self.seen == Some(map.version) {
            return;
        }
        self.seen = Some(map.version);
        let mut cells = Vec::with_capacity(W * H * 4);
        let mut owner = Vec::with_capacity(W * H * 4);
        for i in 0..W * H {
            let nation = map.owner[i].checked_sub(1).map(|o| (o, &world.nations[o as usize]));
            let modern = nation.is_some_and(|n| n.1.age == 7);
            cells.extend([
                map.biome[i] as u8 | (map.land_use[i] & 7) << 4 | (modern as u8) << 7,
                (map.boost[i] as i16 + 128) as u8,
                map.wood[i],
                map.flow[i],
            ]);
            match nation {
                Some((o, n)) => owner.extend([n.color[0], n.color[1], n.color[2], (o % 255) as u8 + 1]),
                None => owner.extend([0; 4]),
            }
        }
        upload(self.land, glow::RGBA8UI, (W, H), glow::RGBA_INTEGER, glow::UNSIGNED_BYTE, &cells);
        upload(self.owner, glow::RGBA8, (W, H), glow::RGBA, glow::UNSIGNED_BYTE, &owner);
    }

    fn fit(&mut self, gl: &Gl, w: i32, h: i32) -> Result<(), String> {
        if self.canvas.as_ref().is_some_and(|c| c.size == (w, h) && c.samples == self.grade.samples) {
            return Ok(());
        }
        unsafe {
            if let Some(old) = self.canvas.take() {
                gl.delete_framebuffer(old.frame);
                old.parts.into_iter().for_each(|p| gl.delete_renderbuffer(p));
                for t in old.glare.into_iter().chain([old.flat, old.depth, old.corner]) {
                    gl.delete_framebuffer(t.frame);
                    gl.delete_texture(t.texture);
                }
            }
            gl.active_texture(glow::TEXTURE0);
            let samples = self.grade.samples.min(gl.get_parameter_i32(glow::MAX_SAMPLES));
            let frame = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(frame));
            let parts = [gl.create_renderbuffer()?, gl.create_renderbuffer()?];
            for (part, (kind, spot)) in parts
                .into_iter()
                .zip([(glow::RGBA8, glow::COLOR_ATTACHMENT0), (glow::DEPTH_COMPONENT24, glow::DEPTH_ATTACHMENT)])
            {
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(part));
                gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, samples, kind, w, h);
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, spot, glow::RENDERBUFFER, Some(part));
            }
            let flat = target(gl, w, h)?;
            let corner = target(gl, w, h)?;
            let depth = {
                let texture = gl::texture(gl)?;
                gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::DEPTH_COMPONENT24, w, h);
                smooth(gl, glow::CLAMP_TO_EDGE, glow::NEAREST);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
                let frame = gl.create_framebuffer()?;
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(frame));
                let spot = glow::DEPTH_ATTACHMENT;
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, spot, glow::TEXTURE_2D, Some(texture), 0);
                gl.draw_buffers(&[glow::NONE]);
                gl.read_buffer(glow::NONE);
                Target { frame, texture, size: (w, h) }
            };
            let mut glare = vec![];
            for k in 1..6 {
                glare.push(target(gl, (w >> k).max(2), (h >> k).max(2))?);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.canvas =
                Some(Canvas { size: (w, h), samples: self.grade.samples, frame, parts, flat, depth, corner, glare });
        }
        Ok(())
    }

    fn draw_crowd(&self, gl: &Gl, program: &Program, crowd: &Crowd, shadow: Option<usize>) {
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(crowd.buffer));
            for r in &crowd.runs {
                // เงาใกล้มีแต่ของใกล้
                if shadow == Some(0) && r.away == 2 {
                    continue;
                }
                let part = &self.parts[r.model];
                let leafy = part.rig == Rig::Sway;
                // ซูมใกล้มากข้ามทรงหยาบที่ส่วนต้น
                let (skip, end) = if r.away == 2 || (shadow.is_some() && !(leafy && shadow == Some(0))) {
                    (0, part.coarse)
                } else if r.away == 1 || shadow.is_some() {
                    (0, part.middle)
                } else {
                    (part.rough, part.count)
                };
                let (count, first) = (end - skip, part.first + skip * 4);
                gl.vertex_attrib_pointer_f32(4, 4, glow::FLOAT, false, 32, r.offset);
                gl.vertex_attrib_pointer_f32(5, 2, glow::FLOAT, false, 32, r.offset + 16);
                gl.vertex_attrib_pointer_f32(6, 4, glow::UNSIGNED_BYTE, true, 32, r.offset + 24);
                gl.vertex_attrib_pointer_f32(7, 4, glow::UNSIGNED_BYTE, true, 32, r.offset + 28);
                gl.uniform_1_i32(program.at("u_rig"), part.rig as i32);
                if part.rig != Rig::Still && part.rig != Rig::Sway {
                    gl.uniform_3_f32_slice(program.at("u_pivot"), &part.pivots);
                }
                gl.draw_elements_instanced(glow::TRIANGLES, count, glow::UNSIGNED_INT, first, r.count);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gl: &Gl,
        cam: &Camera,
        air: &Air,
        ground: &Ground,
        crowds: [&Crowd; 2],
        sprites: [&Batch; 2],
    ) -> Result<(), String> {
        let (w, h) = (cam.width as i32, cam.height as i32);
        self.fit(gl, w, h)?;
        let sun = Vec3::new(-0.52, 0.68, 0.46).normalize();
        let dist = cam.dist();
        let reach = [(dist * 0.62).clamp(1.2, 60.0), (dist * 2.5).clamp(5.0, 190.0)];
        let mut lights = reach.map(|s| light(cam, sun, s, self.grade.shadow as f32));
        // วาดเงาใหม่เฟรมละระยะสลับกัน อีกระยะใช้ภาพเดิมกับมุมแสงเดิม กล้องกระโดดไกลจึงวาดทั้งคู่
        self.turn = !self.turn;
        let mut fresh = [true; 2];
        if let Some((old, at, from)) = self.held
            && at.distance(cam.target()) < from * 0.04
            && (dist / from - 1.0).abs() < 0.04
        {
            let keep = usize::from(self.turn);
            (lights[keep], fresh[keep]) = (old[keep], false);
        }
        self.held = Some((lights, cam.target(), dist));
        let Some(canvas) = &self.canvas else { return Ok(()) };
        let mut view = cam.matrix();
        view = Mat4::from_translation(Vec3::new(air.shake.0, air.shake.1, 0.0)) * view;
        self.fill_frame(gl, cam, air, view, lights, sun, reach[1]);
        let patches = patches(cam, &view);
        unsafe {
            for (unit, t) in
                [self.height, self.noise, self.shade.texture, self.land, self.owner, self.atlas].iter().enumerate()
            {
                // ห้ามอ่านแผนที่เงาระหว่างที่กำลังวาดลงไป
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(glow::TEXTURE_2D, (unit != 2).then_some(*t));
            }
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.patch_buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&patches), glow::DYNAMIC_DRAW);

            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            gl.enable(glow::CULL_FACE);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.shade.frame));
            gl.clear_depth_f32(1.0);
            let side = self.shade.size.0;
            gl.enable(glow::SCISSOR_TEST);
            for (k, m) in lights.iter().enumerate().filter(|(k, _)| fresh[*k]) {
                gl.viewport(side * k as i32, 0, side, side);
                gl.scissor(side * k as i32, 0, side, side);
                gl.clear(glow::DEPTH_BUFFER_BIT);
                gl.use_program(Some(self.terrain_shadow.id));
                gl.uniform_matrix_4_f32_slice(self.terrain_shadow.at("u_light"), false, &m.to_cols_array());
                self.draw_patches(gl, patches.len());
                gl.use_program(Some(self.model_shadow.id));
                gl.uniform_matrix_4_f32_slice(self.model_shadow.at("u_light"), false, &m.to_cols_array());
                gl.bind_vertex_array(Some(self.models));
                for c in crowds {
                    self.draw_crowd(gl, &self.model_shadow, c, Some(k));
                }
            }

            gl.disable(glow::SCISSOR_TEST);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(canvas.frame));
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.shade.texture));
            gl.viewport(0, 0, w, h);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.bind_vertex_array(Some(self.models));
            gl.use_program(Some(self.model.id));
            for c in crowds {
                self.draw_crowd(gl, &self.model, c, None);
            }
            let css = cam.zoom / cam.ratio;
            if css > 50.0 && self.grade.grass > 0 {
                let tuft = &self.parts[self.kit.tuft as usize];
                let n = self.grade.grass;
                let gap = (dist * 0.0125).clamp(0.026, 0.085);
                let half = gap * n as f32 / 2.0;
                // เลื่อนแปลงหญ้าไปข้างหน้ากล้องเล็กน้อย
                gl.use_program(Some(self.grass.id));
                gl.uniform_1_i32(self.grass.at("u_rig"), Rig::Sway as i32);
                gl.uniform_4_f32(self.grass.at("u_field"), cam.x - half, cam.y - half, gap, n as f32);
                gl.draw_elements_instanced(glow::TRIANGLES, tuft.count, glow::UNSIGNED_INT, tuft.first, n * n);
            }
            gl.use_program(Some(self.terrain.id));
            let b = ground.brush;
            gl.uniform_4_f32(self.terrain.at("u_brush"), b[0], b[1], b[2], b[3]);
            gl.uniform_1_f32(self.terrain.at("u_borders"), ground.borders as u8 as f32);
            self.draw_patches(gl, patches.len());

            gl.disable(glow::CULL_FACE);
            gl.use_program(Some(self.sky.id));
            gl.uniform_matrix_4_f32_slice(self.sky.at("u_back"), false, &view.inverse().to_cols_array());
            gl.bind_vertex_array(Some(self.blank));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            gl.depth_mask(false);
            gl.enable(glow::BLEND);
            gl.use_program(Some(self.sprite.id));
            let (r, u) = (cam.right(), cam.up());
            gl.uniform_3_f32(self.sprite.at("u_side"), r.x, r.y, r.z);
            gl.uniform_3_f32(self.sprite.at("u_top"), u.x, u.y, u.z);
            gl.uniform_1_f32(self.sprite.at("u_bright"), 0.0);
            gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE_MINUS_SRC_ALPHA);
            sprites[0].draw(gl);
            gl.uniform_1_f32(self.sprite.at("u_bright"), 1.0);
            gl.blend_func(glow::ONE, glow::ONE);
            sprites[1].draw(gl);
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(true);

            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(canvas.frame));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(canvas.flat.frame));
            gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
            if self.grade.rich > 0 {
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(canvas.depth.frame));
                gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::DEPTH_BUFFER_BIT, glow::NEAREST);
            }
            gl.invalidate_framebuffer(glow::READ_FRAMEBUFFER, &[glow::DEPTH_ATTACHMENT, glow::COLOR_ATTACHMENT0]);
            if self.grade.rich > 0 {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(canvas.corner.frame));
                gl.active_texture(glow::TEXTURE9);
                gl.bind_texture(glow::TEXTURE_2D, Some(canvas.depth.texture));
                gl.use_program(Some(self.corner.id));
                gl.uniform_matrix_4_f32_slice(self.corner.at("u_back"), false, &view.inverse().to_cols_array());
                gl.bind_vertex_array(Some(self.blank));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            self.finish(gl, canvas, cam);
        }
        Ok(())
    }

    /// แสงเรืองแล้วส่งขึ้นจอ
    unsafe fn finish(&self, gl: &Gl, canvas: &Canvas, cam: &Camera) {
        unsafe {
            gl.bind_vertex_array(Some(self.blank));
            gl.active_texture(glow::TEXTURE6);
            gl.use_program(Some(self.shrink.id));
            let mut from = &canvas.flat;
            for (k, t) in canvas.glare.iter().enumerate() {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.frame));
                gl.viewport(0, 0, t.size.0, t.size.1);
                gl.bind_texture(glow::TEXTURE_2D, Some(from.texture));
                let first = if k == 0 { 1.0 } else { 0.0 };
                gl.uniform_3_f32(self.shrink.at("u_step"), 1.0 / from.size.0 as f32, 1.0 / from.size.1 as f32, first);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                from = t;
            }
            gl.use_program(Some(self.grow.id));
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE);
            for k in (1..canvas.glare.len()).rev() {
                let (from, to) = (&canvas.glare[k], &canvas.glare[k - 1]);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(to.frame));
                gl.viewport(0, 0, to.size.0, to.size.1);
                gl.bind_texture(glow::TEXTURE_2D, Some(from.texture));
                gl.uniform_3_f32(self.grow.at("u_step"), 1.0 / from.size.0 as f32, 1.0 / from.size.1 as f32, 0.62);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            gl.disable(glow::BLEND);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, canvas.size.0, canvas.size.1);
            gl.bind_texture(glow::TEXTURE_2D, Some(canvas.flat.texture));
            gl.active_texture(glow::TEXTURE7);
            gl.bind_texture(glow::TEXTURE_2D, Some(canvas.glare[0].texture));
            gl.active_texture(glow::TEXTURE9);
            gl.bind_texture(glow::TEXTURE_2D, Some(canvas.depth.texture));
            gl.active_texture(glow::TEXTURE10);
            gl.bind_texture(glow::TEXTURE_2D, Some(canvas.corner.texture));
            gl.use_program(Some(self.finish.id));
            let (near, far) = cam.planes();
            gl.uniform_4_f32(self.finish.at("u_near"), near, far, (self.grade.rich > 0) as u8 as f32, 0.0);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    unsafe fn draw_patches(&self, gl: &Gl, count: usize) {
        unsafe {
            gl.bind_vertex_array(Some(self.patches));
            gl.draw_elements_instanced(glow::TRIANGLES, self.patch_index, glow::UNSIGNED_SHORT, 0, count as i32);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_frame(&self, gl: &Gl, cam: &Camera, air: &Air, view: Mat4, lights: [Mat4; 2], sun: Vec3, reach: f32) {
        let planet = air.season[3] as usize;
        let mut day = [[1.72, 1.50, 1.16], [1.70, 1.60, 1.50], [1.70, 1.05, 0.72], [2.00, 1.72, 1.24]][planet];
        let mut high = [[0.10, 0.31, 0.82], [0.27, 0.33, 0.74], [0.20, 0.07, 0.10], [0.05, 0.38, 0.80]][planet];
        let mut low = [[0.56, 0.76, 0.94], [0.70, 0.73, 0.92], [0.80, 0.33, 0.16], [0.58, 0.88, 0.94]][planet];
        let mix = |a: &mut [f32; 3], b: [f32; 3], f: f32| (0..3).for_each(|k| a[k] += (b[k] - a[k]) * f);
        let snow = air.season[0];
        mix(&mut day, [1.45, 1.45, 1.45], snow * 0.7);
        mix(&mut high, [0.36, 0.48, 0.68], snow * 0.6);
        mix(&mut low, [0.80, 0.86, 0.93], snow * 0.7);
        mix(&mut high, [0.52, 0.44, 0.34], air.season[2] * 0.6);
        mix(&mut low, [0.86, 0.68, 0.42], air.season[2] * 0.6);
        let (eye, aim) = (cam.eye(), cam.target());
        let mut f: Vec<f32> = Vec::with_capacity(84);
        f.extend(view.to_cols_array());
        lights.iter().for_each(|m| f.extend(m.to_cols_array()));
        f.extend([eye.x, eye.y, eye.z, cam.dist()]);
        f.extend([aim.x, aim.y, aim.z, 0.5 / cam.radius()]);
        f.extend([sun.x, sun.y, sun.z, air.eclipse]);
        f.extend([day[0], day[1], day[2], air.time]);
        f.extend([high[0], high[1], high[2], air.season[2]]);
        f.extend([low[0], low[1], low[2], air.flash]);
        f.extend(air.season);
        f.extend([cam.width, cam.height, cam.ratio / cam.zoom, reach * 0.94]);
        f.extend([self.grade.rich as f32, 0.0, 0.0, 0.0]);
        unsafe {
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.frame));
            gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, bytes(&f));
        }
    }
}

trait Active {
    fn active(&self, unit: u32);
}
impl Active for glow::Context {
    fn active(&self, unit: u32) {
        unsafe { self.active_texture(glow::TEXTURE0 + unit) }
    }
}

/// มุมมองจากดวงอาทิตย์ครอบรัศมี `s` เลื่อนทีละพิกเซลเพื่อไม่ให้เงาสั่น
fn light(cam: &Camera, sun: Vec3, s: f32, size: f32) -> Mat4 {
    let look = Mat4::look_at_rh(sun, Vec3::ZERO, Vec3::Y);
    // ขยับไปข้างหน้ากล้อง ส่วนใหญ่ของภาพอยู่ทางนั้น
    let ahead = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos()) * s * 0.22;
    let c = look.transform_point3(cam.target() + ahead);
    let texel = 2.0 * s / size;
    let (x, y) = ((c.x / texel).round() * texel, (c.y / texel).round() * texel);
    let deep = s + 14.0;
    Mat4::orthographic_rh_gl(x - s, x + s, y - s, y + s, -c.z - deep, -c.z + deep) * look
}

/// ระนาบขอบภาพ ใช้ตัดของที่มองไม่เห็น
pub struct Frustum {
    planes: [Vec4; 5],
    cam: Camera,
    horizon: f32,
}

impl Frustum {
    pub fn new(cam: &Camera, view: &Mat4) -> Frustum {
        let r = [0, 1, 2, 3].map(|k| view.row(k));
        let planes = [r[3] + r[0], r[3] - r[0], r[3] + r[1], r[3] - r[1], r[3] + r[2]];
        let e = cam.eye();
        let high = (e.y + cam.drop(e.x, e.z)).max(0.1);
        let from = (e.x - cam.x).hypot(e.z - cam.y);
        let horizon = (2.0 * cam.radius() * high).sqrt() + from;
        Frustum { planes: planes.map(|p| p / p.truncate().length()), cam: *cam, horizon }
    }
    /// ทรงกลมรัศมี `r` ที่จุดนี้อยู่ในภาพหรือไม่ `tall` คือความสูงที่โผล่พ้นขอบฟ้าได้
    pub fn sees(&self, x: f32, h: f32, y: f32, r: f32, tall: f32) -> bool {
        let far = (x - self.cam.x).hypot(y - self.cam.y) - r;
        if far > self.horizon + (2.0 * self.cam.radius() * tall).sqrt() {
            return false;
        }
        let p = Vec4::new(x, h - self.cam.drop(x, y), y, 1.0);
        self.planes.iter().all(|q| q.dot(p) > -r)
    }
}

/// แบ่งพื้นโลกเป็นแผ่น ใกล้ละเอียด ไกลหยาบ รวมทะเลรอบแผนที่
fn patches(cam: &Camera, view: &Mat4) -> Vec<[f32; 3]> {
    let sight = Frustum::new(cam, view);
    let mut out = vec![];
    let mut todo = vec![];
    for y in -2..4 {
        for x in -2..5 {
            todo.push([x as f32 * 128.0, y as f32 * 128.0, 128.0]);
        }
    }
    let eye = cam.eye();
    while let Some([x, y, s]) = todo.pop() {
        let (mx, my) = (x + s / 2.0, y + s / 2.0);
        // แผ่นใหญ่โค้งลงมาก รัศมีต้องรวมส่วนที่โค้งด้วย
        let sag = s * s / (4.0 * cam.radius());
        if s < 128.0 && !sight.sees(mx, 1.0, my, s * 0.75 + 4.0 + sag, 5.0) {
            continue;
        }
        let gap = ((mx - eye.x).abs() - s / 2.0).max(0.0).hypot(((my - eye.z).abs() - s / 2.0).max(0.0));
        let away = gap.hypot(eye.y.max(0.5));
        if s > 8.0 && (s > away * 0.7 || sag > cam.dist() * 0.02) {
            let h = s / 2.0;
            todo.extend([[x, y, h], [x + h, y, h], [x, y + h, h], [x + h, y + h, h]]);
        } else {
            out.push([x, y, s]);
        }
    }
    out
}

fn patch() -> (Vec<[f32; 3]>, Vec<u16>) {
    let n = PATCH;
    let mut grid = vec![];
    // แถวนอกสุดพับลงเป็นชาย ปิดรอยต่อระหว่างแผ่นคนละขนาด
    for y in 0..n + 3 {
        for x in 0..n + 3 {
            let at = |v: u32| (v.clamp(1, n + 1) - 1) as f32 / n as f32;
            let skirt = x == 0 || y == 0 || x == n + 2 || y == n + 2;
            grid.push([at(x), at(y), skirt as u8 as f32]);
        }
    }
    let wide = n + 3;
    let mut order = vec![];
    for y in 0..n + 2 {
        for x in 0..n + 2 {
            let a = (y * wide + x) as u16;
            let (b, c, d) = (a + 1, a + wide as u16, a + wide as u16 + 1);
            order.extend([a, c, b, b, c, d]);
        }
    }
    (grid, order)
}
