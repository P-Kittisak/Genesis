//! เครื่องมือปั้นโมเดล 3 มิติด้วยโค้ด หน่วยคือความสูงของคนหนึ่งคน แกน y ชี้ขึ้น

use glam::{Affine3A, Quat, Vec3};
use gw_world::rng::hash2;
use std::f32::consts::{PI, TAU};

/// คนหนึ่งคนสูงเท่านี้ในหน่วยช่องแผนที่
pub const SCALE: f32 = 0.15;

/// ผิววัสดุ ตัว shader ใช้เลือกลวดลายและความมันวาว
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Mat {
    Plain,
    Leaf,
    Wood,
    Stone,
    Brick,
    Tile,
    Thatch,
    Metal,
    Glass,
    Cloth,
    Skin,
    Glow,
    Plaster,
    /// ผนังตึกที่มีแถวหน้าต่าง
    Windows,
    /// แผ่นใบไม้ที่ตัดขอบเป็นรูปใบ
    Card,
    Rock,
}

/// จุดหนึ่งของโมเดล 24 ไบต์
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vert {
    pub pos: [f32; 3],
    /// ทิศผิว แล้วตามด้วยหมายเลขข้อต่อ
    pub normal: [i8; 4],
    /// สี แล้วตามด้วยส่วนที่ย้อมสีอาณาจักร
    pub color: [u8; 4],
    /// วัสดุ, แสงแวดล้อมที่เข้าถึง, u, v
    pub misc: [u8; 4],
}

/// วิธีที่ข้อต่อขยับ
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Rig {
    #[default]
    Still,
    /// ไหวตามลม
    Sway,
    Human,
    Beast,
    /// ข้อ 1 หมุนรอบแกน z ข้อ 2 หมุนรอบแกน y
    Spin,
    /// ปีกข้อ 1 และ 2 กระพือ
    Wings,
    /// ผ้าสะบัดตาม u
    Flag,
    /// หนวดบิดตามความสูง
    Tentacle,
    /// ลอยขึ้นลง
    Hover,
}

#[derive(Clone, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub index: Vec<u32>,
    /// จำนวน index ของส่วนหยาบ ใช้วาดเมื่ออยู่ไกลและในแผนที่เงา
    pub coarse: usize,
    /// ส่วนต้นที่เป็นทรงหยาบ ซูมใกล้มากจะเริ่มวาดหลังส่วนนี้ เพราะในชิ้นจิ๋วมีทรงมนมาแทน
    pub rough: usize,
    /// จำนวน index เมื่อไม่รวมชิ้นจิ๋วที่เห็นเฉพาะตอนซูมใกล้มาก
    pub middle: usize,
    pub rig: Rig,
    pub pivots: [[f32; 3]; 8],
}

pub type Rgb = [u8; 3];

pub fn shade(c: Rgb, by: f32) -> Rgb {
    c.map(|v| (v as f32 * by).clamp(0.0, 255.0) as u8)
}

pub fn blend(a: Rgb, b: Rgb, f: f32) -> Rgb {
    std::array::from_fn(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * f) as u8)
}

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const ROUGH: u8 = 255;

pub struct Build {
    verts: Vec<Vert>,
    rough: Vec<u32>,
    base: Vec<u32>,
    fine: Vec<u32>,
    tiny: Vec<u32>,
    stack: Vec<Affine3A>,
    at: Affine3A,
    color: Rgb,
    tint: u8,
    mat: Mat,
    bone: u8,
    /// 0 เห็นทุกระยะ 1 ระยะใกล้ 2 ใกล้มาก และ [`ROUGH`] เห็นจนกว่าจะซูมใกล้มาก
    detail: u8,
    seed: i32,
    rig: Rig,
    pivots: [[f32; 3]; 8],
}

impl Default for Build {
    fn default() -> Self {
        Build::new()
    }
}

impl Build {
    pub fn new() -> Build {
        Build {
            verts: vec![],
            rough: vec![],
            base: vec![],
            fine: vec![],
            tiny: vec![],
            stack: vec![],
            at: Affine3A::IDENTITY,
            color: [200; 3],
            tint: 0,
            mat: Mat::Plain,
            bone: 0,
            detail: 0,
            seed: 1,
            rig: Rig::Still,
            pivots: [[0.0; 3]; 8],
        }
    }

    pub fn done(mut self) -> Mesh {
        let rough = self.rough.len();
        let mut index = self.rough;
        index.append(&mut self.base);
        let coarse = index.len();
        index.append(&mut self.fine);
        let middle = index.len();
        index.append(&mut self.tiny);
        // เรียงจุดตามลำดับที่วาด ระยะไกลจึงอ่านหน่วยความจำติดกัน ไม่กระโดดข้ามจุดของชิ้นจิ๋ว
        let mut place = vec![u32::MAX; self.verts.len()];
        let mut verts = Vec::with_capacity(self.verts.len());
        for i in &mut index {
            let new = &mut place[*i as usize];
            if *new == u32::MAX {
                *new = verts.len() as u32;
                verts.push(self.verts[*i as usize]);
            }
            *i = *new;
        }
        Mesh { verts, index, coarse, rough, middle, rig: self.rig, pivots: self.pivots }
    }

    pub fn rig(&mut self, rig: Rig) -> &mut Self {
        self.rig = rig;
        self
    }

    /// เลขสุ่ม 0..1 ลำดับถัดไป
    pub fn luck(&mut self) -> f32 {
        self.seed += 1;
        hash2(4242, self.seed, self.seed / 7)
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.luck()
    }
    pub fn seed(&mut self, s: i32) -> &mut Self {
        self.seed = s * 1000;
        self
    }

    pub fn ink(&mut self, mat: Mat, color: Rgb) -> &mut Self {
        (self.mat, self.color, self.tint) = (mat, color, 0);
        self
    }
    /// ย้อมสีอาณาจักร `color` เป็นความสว่าง
    pub fn dye(&mut self, mat: Mat, light: u8) -> &mut Self {
        (self.mat, self.color, self.tint) = (mat, [light; 3], 255);
        self
    }

    /// เปลี่ยนรหัสช่องสีของผิวที่กำลังใช้
    pub fn recode(&mut self, code: u8) -> &mut Self {
        self.tint = code;
        self
    }

    /// ปั้นในกรอบที่ย้ายไป
    pub fn at(&mut self, p: Vec3, f: impl FnOnce(&mut Self)) -> &mut Self {
        self.with(Affine3A::from_translation(p), f)
    }
    pub fn turned(&mut self, p: Vec3, yaw: f32, f: impl FnOnce(&mut Self)) -> &mut Self {
        self.with(Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), p), f)
    }
    pub fn posed(&mut self, p: Vec3, q: Quat, f: impl FnOnce(&mut Self)) -> &mut Self {
        self.with(Affine3A::from_rotation_translation(q, p), f)
    }
    pub fn scaled(&mut self, s: f32, f: impl FnOnce(&mut Self)) -> &mut Self {
        self.with(Affine3A::from_scale(Vec3::splat(s)), f)
    }
    fn with(&mut self, m: Affine3A, f: impl FnOnce(&mut Self)) -> &mut Self {
        self.stack.push(self.at);
        self.at *= m;
        f(self);
        self.at = self.stack.pop().unwrap_or_default();
        self
    }
    /// รายละเอียดที่เห็นเฉพาะระยะใกล้
    pub fn fine(&mut self, f: impl FnOnce(&mut Self)) -> &mut Self {
        self.level(1, f)
    }
    /// ชิ้นจิ๋วที่เห็นเฉพาะตอนซูมใกล้มาก
    pub fn tiny(&mut self, f: impl FnOnce(&mut Self)) -> &mut Self {
        self.level(2, f)
    }
    fn level(&mut self, at_least: u8, f: impl FnOnce(&mut Self)) -> &mut Self {
        let was = self.detail;
        self.detail = was.max(at_least);
        f(self);
        self.detail = was;
        self
    }
    /// ส่วนที่ขยับตามข้อต่อ `bone` หมุนรอบ `pivot`
    pub fn joint(&mut self, bone: u8, pivot: Vec3, f: impl FnOnce(&mut Self)) -> &mut Self {
        self.pivots[bone as usize] = self.at.transform_point3(pivot).to_array();
        let was = std::mem::replace(&mut self.bone, bone);
        f(self);
        self.bone = was;
        self
    }

    fn vert(&mut self, p: Vec3, n: Vec3, uv: (f32, f32)) -> u32 {
        let p = self.at.transform_point3(p);
        let n = self.at.transform_vector3(n).normalize_or_zero();
        let i = |x: f32| (x * 127.0).round() as i8;
        let u = |x: f32| (x.clamp(0.0, 1.0) * 255.0) as u8;
        self.verts.push(Vert {
            pos: p.to_array(),
            normal: [i(n.x), i(n.y), i(n.z), self.bone as i8],
            color: [self.color[0], self.color[1], self.color[2], self.tint],
            misc: [self.mat as u8, 255, u(uv.0), u(uv.1)],
        });
        self.verts.len() as u32 - 1
    }
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        let into = match self.detail {
            0 => &mut self.base,
            1 => &mut self.fine,
            ROUGH => &mut self.rough,
            _ => &mut self.tiny,
        };
        into.extend([a, b, c]);
    }

    /// แผ่นแบนหลายมุม เรียงทวนเข็มเมื่อมองจากด้านหน้า
    pub fn face(&mut self, points: &[Vec3]) -> &mut Self {
        let n = (points[1] - points[0]).cross(points[2] - points[0]).normalize_or_zero();
        self.face_toward(points, n)
    }
    fn face_toward(&mut self, points: &[Vec3], n: Vec3) -> &mut Self {
        const UV: [(f32, f32); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let ids: Vec<u32> = points.iter().enumerate().map(|(k, p)| self.vert(*p, n, UV[k % 4])).collect();
        for k in 1..ids.len() - 1 {
            self.tri(ids[0], ids[k], ids[k + 1]);
        }
        self
    }
    /// แผ่นสองหน้า
    pub fn sheet(&mut self, points: &[Vec3]) -> &mut Self {
        let back: Vec<Vec3> = points.iter().rev().copied().collect();
        self.face(points).face(&back)
    }

    /// กล่องลบเหลี่ยม `p` คือกลางฐาน
    pub fn block(&mut self, p: Vec3, size: Vec3, bevel: f32) -> &mut Self {
        let r = bevel.min(size.min_element() * 0.45);
        let (h, c) = (size / 2.0, p + Vec3::Y * size.y / 2.0);
        if r <= 0.0 {
            for (n, a, b) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::Y, Vec3::Z, Vec3::X), (Vec3::Z, Vec3::X, Vec3::Y)] {
                for s in [1.0, -1.0] {
                    let m = c + n * h * s;
                    let (a, b) = (a * h, b * h * s);
                    self.face(&[m - a - b, m + a - b, m + a + b, m - a + b]);
                }
            }
            return self;
        }
        let i = h - Vec3::splat(r);
        let corner = |sx: f32, sy: f32, sz: f32| Vec3::new(sx, sy, sz);
        for (n, a, b) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::Y, Vec3::Z, Vec3::X), (Vec3::Z, Vec3::X, Vec3::Y)] {
            for s in [1.0, -1.0] {
                let m = c + n * h * s;
                let (u, w) = (a * i, b * i * s);
                self.face(&[m - u - w, m + u - w, m + u + w, m - u + w]);
            }
            // ขอบลบเหลี่ยมที่ขนานกับแกน n
            for (sa, sb) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                let len = n * i;
                let pa = c + a * h * sa + b * i * sb;
                let pb = c + a * i * sa + b * h * sb;
                let want = a * sa + b * sb;
                let mut q = [pa - len, pa + len, pb + len, pb - len];
                if (q[1] - q[0]).cross(q[2] - q[0]).dot(want) < 0.0 {
                    q.reverse();
                }
                self.face(&q);
            }
        }
        for sx in [1.0, -1.0] {
            for sy in [1.0, -1.0] {
                for sz in [1.0, -1.0] {
                    let s = corner(sx, sy, sz);
                    let (px, py, pz) = (
                        c + s * Vec3::new(h.x, i.y, i.z),
                        c + s * Vec3::new(i.x, h.y, i.z),
                        c + s * Vec3::new(i.x, i.y, h.z),
                    );
                    if sx * sy * sz > 0.0 {
                        self.face(&[px, py, pz])
                    } else {
                        self.face(&[px, pz, py])
                    };
                }
            }
        }
        self
    }
    /// กล่องธรรมดาจากกว้าง สูง ลึก
    pub fn slab(&mut self, p: Vec3, w: f32, h: f32, d: f32) -> &mut Self {
        self.block(p, v(w, h, d), 0.0)
    }

    /// ท่อตามแนวจุด รัศมีแต่ละจุดต่างกันได้
    pub fn tube(&mut self, path: &[(Vec3, f32)], sides: usize) -> &mut Self {
        let mut side = Vec3::ZERO;
        let mut rings: Vec<u32> = vec![];
        for (k, &(p, r)) in path.iter().enumerate() {
            let ahead = path.get(k + 1).map_or(p, |n| n.0) - if k > 0 { path[k - 1].0 } else { p };
            let dir = ahead.normalize_or(Vec3::Y);
            side = if side == Vec3::ZERO { dir.any_orthonormal_vector() } else { side - dir * side.dot(dir) };
            side = side.normalize_or(dir.any_orthonormal_vector());
            let up = dir.cross(side);
            rings.push(self.verts.len() as u32);
            for s in 0..=sides {
                let a = s as f32 / sides as f32 * TAU;
                let n = side * a.cos() + up * a.sin();
                self.vert(p + n * r, n, (s as f32 / sides as f32, k as f32 / (path.len() - 1).max(1) as f32));
            }
        }
        for w in rings.windows(2) {
            for s in 0..sides as u32 {
                self.tri(w[0] + s, w[0] + s + 1, w[1] + s + 1);
                self.tri(w[0] + s, w[1] + s + 1, w[1] + s);
            }
        }
        for (end, sign) in [(0, -1.0), (path.len() - 1, 1.0)] {
            let (p, r) = path[end];
            if r < 0.02 {
                continue;
            }
            let near = if end == 0 { path[1].0 } else { path[end - 1].0 };
            let n = (p - near).normalize_or(Vec3::Y);
            let hub = self.vert(p, n, (0.5, 0.5));
            let first = rings[end];
            let rim: Vec<u32> = (0..=sides as u32)
                .map(|s| {
                    let copy = self.verts[(first + s) as usize];
                    self.verts.push(copy);
                    let at = self.at.transform_vector3(n).normalize_or_zero();
                    let new = self.verts.len() - 1;
                    let i = |x: f32| (x * 127.0).round() as i8;
                    let bone = self.verts[new].normal[3];
                    self.verts[new].normal = [i(at.x), i(at.y), i(at.z), bone];
                    new as u32
                })
                .collect();
            for s in 0..sides {
                if sign > 0.0 { self.tri(hub, rim[s], rim[s + 1]) } else { self.tri(hub, rim[s + 1], rim[s]) }
            }
        }
        self
    }
    pub fn log(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize) -> &mut Self {
        self.tube(&[(a, r), (b, r)], sides)
    }
    /// เส้นโค้งผ่าน 3 จุด เช่นงา เชือก หรือท่อ
    pub fn arc(&mut self, a: Vec3, bend: Vec3, b: Vec3, (r0, r1): (f32, f32), steps: usize, sides: usize) -> &mut Self {
        let path: Vec<_> = (0..=steps)
            .map(|k| {
                let f = k as f32 / steps as f32;
                (a.lerp(bend, f).lerp(bend.lerp(b, f), f), r0 + (r1 - r0) * f)
            })
            .collect();
        self.tube(&path, sides)
    }

    /// ทรงกลึง: (รัศมี, ความสูง) จากล่างขึ้นบน มุมหักจะคมเอง
    pub fn lathe(&mut self, p: Vec3, profile: &[(f32, f32)], sides: usize) -> &mut Self {
        if sides < 9 {
            return self.spun(p, profile, sides);
        }
        self.round(|b| b.spun(p, profile, sides), |b| b.spun(p, profile, sides * 3 / 2))
    }
    /// ของที่เห็นทุกระยะมีสองทรง: หยาบเป็นปกติ มนเมื่อซูมใกล้มาก
    fn round(
        &mut self,
        rough: impl FnOnce(&mut Self) -> &mut Self,
        smooth: impl FnOnce(&mut Self) -> &mut Self,
    ) -> &mut Self {
        match self.detail {
            0 => {
                self.detail = ROUGH;
                rough(self);
                self.detail = 2;
                smooth(self);
                self.detail = 0;
            }
            1 => {
                rough(self);
            }
            _ => {
                smooth(self);
            }
        }
        self
    }
    fn spun(&mut self, p: Vec3, profile: &[(f32, f32)], sides: usize) -> &mut Self {
        let slope = |a: (f32, f32), b: (f32, f32)| {
            let d = (b.0 - a.0, b.1 - a.1);
            let l = d.0.hypot(d.1).max(1e-5);
            (d.1 / l, -d.0 / l)
        };
        let whole = (sides as f32) > 5.5;
        for (k, w) in profile.windows(2).enumerate() {
            let n = slope(w[0], w[1]);
            let blend = |o: Option<(f32, f32)>| {
                o.filter(|o| o.0 * n.0 + o.1 * n.1 > 0.72).map_or(n, |o| (o.0 + n.0, o.1 + n.1))
            };
            let n0 = blend(k.checked_sub(1).map(|j| slope(profile[j], profile[j + 1])));
            let n1 = blend(profile.get(k + 2).map(|q| slope(w[1], *q)));
            for s in 0..sides {
                let a = [s, s + 1].map(|s| s as f32 / sides as f32 * TAU);
                let mid = (a[0] + a[1]) / 2.0;
                let corner = |(r, y): (f32, f32), a: f32| p + v(a.cos() * r, y, -a.sin() * r);
                let normal = |n: (f32, f32), a: f32| v(a.cos() * n.0, n.1, -a.sin() * n.0);
                let turn = |k: usize| if whole { a[k] } else { mid };
                let q = [(w[0], n0, 0), (w[0], n0, 1), (w[1], n1, 1), (w[1], n1, 0)];
                let ids = q.map(|(at, n, k)| {
                    let uv = ((s + k) as f32 / sides as f32, k as f32);
                    self.vert(corner(at, a[k]), normal(n, turn(k)), uv)
                });
                self.tri(ids[0], ids[1], ids[2]);
                self.tri(ids[0], ids[2], ids[3]);
            }
        }
        self
    }
    /// ทรงกระบอกหรือกรวยปลายตัด ปิดฝาบน
    pub fn drum(&mut self, p: Vec3, r0: f32, r1: f32, h: f32, sides: usize) -> &mut Self {
        self.lathe(p, &[(r0, 0.0), (r1, h), (0.0, h)], sides)
    }
    pub fn cone(&mut self, p: Vec3, r: f32, h: f32, sides: usize) -> &mut Self {
        self.lathe(p, &[(0.0, 0.0), (r, 0.0), (0.0, h)], sides)
    }
    pub fn dome(&mut self, p: Vec3, r: f32, h: f32, sides: usize) -> &mut Self {
        let profile: Vec<_> = (0..=6).map(|k| k as f32 / 6.0 * PI / 2.0).map(|a| (a.cos() * r, a.sin() * h)).collect();
        self.lathe(p, &profile, sides)
    }

    /// ทรงกลมบุบได้ `rough` 0..1 ผิวเรียบต่อเนื่อง
    pub fn ball(&mut self, c: Vec3, r: Vec3, rows: usize, rough: f32) -> &mut Self {
        // ลูกบุบคือพุ่มไม้ รูปทรงมาจากจำนวนแถวเดิม
        if rough > 0.0 || rows < 4 {
            return self.lump(c, r, rows, rough);
        }
        self.round(|b| b.lump(c, r, rows, rough), |b| b.lump(c, r, rows + 3, rough))
    }
    fn lump(&mut self, c: Vec3, r: Vec3, rows: usize, rough: f32) -> &mut Self {
        let cols = rows * 2;
        let seed = self.seed as u64 + 17;
        self.seed += 3;
        let bump = |i: usize, j: usize| {
            let j = if i == 0 || i == rows { 0 } else { j % cols };
            1.0 + (hash2(seed, i as i32, j as i32) - 0.5) * rough
        };
        let point = |i: usize, j: usize| {
            let (a, b) = (i as f32 / rows as f32 * PI, j as f32 / cols as f32 * TAU);
            v(a.sin() * b.cos(), a.cos(), a.sin() * b.sin()) * bump(i, j)
        };
        let first = self.verts.len() as u32;
        for i in 0..=rows {
            for j in 0..=cols {
                let d = point(i, j);
                let n = if rough > 0.0 && i > 0 && i < rows {
                    let along = point(i + 1, j) - point(i - 1, j);
                    let round = point(i, j + 1) - point(i, (j + cols - 1) % cols);
                    let n = round.cross(along).normalize_or(d);
                    if n.dot(d) < 0.0 { -n } else { n }
                } else {
                    d
                };
                self.vert(c + d * r, (n / r).normalize_or(d), (j as f32 / cols as f32, 1.0 - i as f32 / rows as f32));
            }
        }
        let wide = cols as u32 + 1;
        for i in 0..rows as u32 {
            for j in 0..cols as u32 {
                let (a, b) = (first + i * wide + j, first + (i + 1) * wide + j);
                if i > 0 {
                    self.tri(a, a + 1, b);
                }
                if i + 1 < rows as u32 {
                    self.tri(a + 1, b + 1, b);
                }
            }
        }
        self
    }

    /// ก้อนหินเหลี่ยม ฐานจมดินเล็กน้อย
    pub fn rock(&mut self, p: Vec3, size: Vec3) -> &mut Self {
        // หินก้อนเล็กใช้เหลี่ยมน้อย
        let (rows, cols) = if size.max_element() > 0.5 { (7, 12) } else { (4, 7) };
        let was = self.mat;
        if was == Mat::Stone {
            self.mat = Mat::Rock;
        }
        let seed = self.seed as u64 + 91;
        self.seed += 5;
        let cuts: Vec<(Vec3, f32)> = (0..9)
            .map(|k| {
                let h = |s: i32| hash2(seed, k, s);
                let (a, up) = (h(1) * TAU, h(2) * 1.3 - 0.3);
                (v(a.cos(), up, a.sin()).normalize(), 0.42 + h(3) * 0.4)
            })
            .collect();
        let point = |i: usize, j: usize| {
            let j = if i == 0 || i == rows { 0 } else { j % cols };
            let (a, b) = (i as f32 / rows as f32 * PI, (j as f32 + (i % 2) as f32 * 0.5) / cols as f32 * TAU);
            let mut d = v(a.sin() * b.cos(), a.cos(), a.sin() * b.sin());
            d *= 0.9 + hash2(seed, i as i32, j as i32) * 0.3;
            for (n, far) in &cuts {
                let over = d.dot(*n) - far;
                if over > 0.0 {
                    d -= *n * over;
                }
            }
            p + v(d.x * size.x / 2.0, (d.y * 0.5 + 0.38) * size.y, d.z * size.z / 2.0)
        };
        for i in 0..rows {
            for j in 0..cols {
                let (a, b, c, d) = (point(i, j), point(i, j + 1), point(i + 1, j + 1), point(i + 1, j));
                if i > 0 {
                    self.face(&[a, b, if i % 2 == 0 { d } else { c }]);
                }
                if i + 1 < rows {
                    if i % 2 == 0 {
                        self.face(&[b, c, d]);
                    } else {
                        self.face(&[a, c, d]);
                    }
                }
            }
        }
        self.mat = was;
        self
    }

    /// หลังคาจั่วมีความหนา สันอยู่ตามแกน x `lift` คือปลายสันงอน
    pub fn gable(&mut self, p: Vec3, w: f32, d: f32, h: f32, lift: f32) -> &mut Self {
        const STEPS: usize = 6;
        let thick = 0.09;
        let ridge = |k: usize| {
            let f = k as f32 / STEPS as f32 * 2.0 - 1.0;
            (f * w / 2.0, f.abs().powi(3) * lift)
        };
        let steps = if lift > 0.0 { STEPS } else { 1 };
        let at = |k: usize, f: f32, y: f32| {
            let (x, up) = if lift > 0.0 { ridge(k) } else { (w * (k as f32 - 0.5), 0.0) };
            // ชายคาโค้งแอ่นเมื่อมีสันงอน
            let sag = if lift > 0.0 { -(f.abs() * PI).sin() * h * 0.10 } else { 0.0 };
            p + v(x, h * (1.0 - f.abs()) + up + sag + y, f * d / 2.0)
        };
        let rows = if lift > 0.0 { 3 } else { 1 };
        for side in [1.0f32, -1.0] {
            for k in 0..steps {
                for r in 0..rows {
                    let (a, b) = (r as f32 / rows as f32 * side, (r + 1) as f32 / rows as f32 * side);
                    let mut top = [at(k, b, 0.0), at(k + 1, b, 0.0), at(k + 1, a, 0.0), at(k, a, 0.0)];
                    let mut low = [at(k, a, -thick), at(k + 1, a, -thick), at(k + 1, b, -thick), at(k, b, -thick)];
                    if side < 0.0 {
                        top.reverse();
                        low.reverse();
                    }
                    self.face(&top).face(&low);
                }
                let mut lip = [at(k, side, -thick), at(k + 1, side, -thick), at(k + 1, side, 0.0), at(k, side, 0.0)];
                if side < 0.0 {
                    lip.reverse();
                }
                self.face(&lip);
            }
            for (end, flip) in [(0, side < 0.0), (steps, side > 0.0)] {
                for r in 0..rows {
                    let (a, b) = (r as f32 / rows as f32 * side, (r + 1) as f32 / rows as f32 * side);
                    let mut q = [at(end, a, 0.0), at(end, a, -thick), at(end, b, -thick), at(end, b, 0.0)];
                    if flip {
                        q.reverse();
                    }
                    self.face(&q);
                }
            }
        }
        let ridge_line: Vec<Vec3> = (0..=steps).map(|k| at(k, 0.0, 0.02)).collect();
        let eaves = [1.0f32, -1.0].map(|s| {
            let mut line: Vec<Vec3> = (0..=steps).map(|k| at(k, s, -thick * 0.5)).collect();
            // เรียงให้ปลายลอนหันออกนอกชายคาทั้งสองด้าน
            if s < 0.0 {
                line.reverse();
            }
            line
        });
        self.crest(&[ridge_line], &eaves);
        self
    }
    /// ครอบสันกับชายคา: กระเบื้องมีครอบสันและปลายลอน ฟางมีเส้นห้อย เห็นเฉพาะระยะใกล้
    fn crest(&mut self, ridges: &[Vec<Vec3>], eaves: &[Vec<Vec3>]) {
        let (mat, color, tint) = (self.mat, self.color, self.tint);
        if !matches!(mat, Mat::Tile | Mat::Thatch) {
            return;
        }
        self.tiny(|b| {
            b.color = shade(color, if tint == 0 { 0.8 } else { 0.86 });
            for line in ridges {
                let r = if mat == Mat::Tile { 0.052 } else { 0.075 };
                b.mat = if mat == Mat::Tile { Mat::Plain } else { mat };
                b.tube(&line.iter().map(|p| (*p, r)).collect::<Vec<_>>(), 6);
                if mat == Mat::Tile {
                    // รอยซ้อนของครอบสัน
                    for w in line.windows(2) {
                        let long = (w[1] - w[0]).length();
                        let n = (long / 0.6) as usize;
                        let d = (w[1] - w[0]).normalize_or(Vec3::X) * 0.03;
                        for k in 0..n {
                            let p = w[0].lerp(w[1], (k as f32 + 0.5) / n as f32);
                            b.band(p - d, p + d, 0.066);
                        }
                    }
                }
            }
            for line in eaves {
                for w in line.windows(2) {
                    let along = w[1] - w[0];
                    let gap = if mat == Mat::Tile { 0.17 } else { 0.10 };
                    let n = (along.length() / gap).round().max(1.0) as usize;
                    let out = along.cross(Vec3::Y).normalize_or(Vec3::Z);
                    for k in 0..n {
                        let p = w[0].lerp(w[1], (k as f32 + 0.5) / n as f32);
                        if mat == Mat::Tile {
                            b.mat = Mat::Plain;
                            let side = along.normalize_or(Vec3::X) * 0.056;
                            let (front, up) = (p + out * 0.02, Vec3::Y * 0.056);
                            b.face(&[front - side, front - up * 0.8, front + side, front + up]);
                        } else {
                            b.mat = Mat::Thatch;
                            b.color = shade(color, b.between(0.74, 1.05));
                            let half = along.normalize_or(Vec3::X) * 0.062;
                            let tip = p - Vec3::Y * b.between(0.10, 0.20) + out * b.between(-0.03, 0.03);
                            b.sheet(&[p - half + Vec3::Y * 0.05, tip, p + half + Vec3::Y * 0.05]);
                        }
                    }
                }
            }
        });
        (self.mat, self.color, self.tint) = (mat, color, tint);
    }
    /// ปลอกหกเหลี่ยมรอบท่อ ไม่มีฝาปิด
    fn band(&mut self, a: Vec3, b: Vec3, r: f32) {
        let dir = (b - a).normalize_or(Vec3::X);
        let side = dir.any_orthonormal_vector();
        let up = dir.cross(side);
        let rim = |k: usize| {
            let w = k as f32 / 6.0 * TAU;
            (side * w.cos() + up * w.sin()) * r
        };
        for k in 0..6 {
            self.face(&[a + rim(k), a + rim(k + 1), b + rim(k + 1), b + rim(k)]);
        }
    }
    /// ผนังจั่วสามเหลี่ยมใต้หลังคา ทั้งสองด้าน
    pub fn gable_walls(&mut self, p: Vec3, w: f32, d: f32, h: f32) -> &mut Self {
        for s in [1.0, -1.0] {
            let x = w / 2.0 * s;
            self.face(&[p + v(x, 0.0, d / 2.0 * s), p + v(x, 0.0, -d / 2.0 * s), p + v(x, h, 0.0)]);
        }
        self
    }
    /// หลังคาปั้นหยา `flare` ทำให้ชายคางอนขึ้น `top` คือสัดส่วนที่เหลือบนยอด
    pub fn hip(&mut self, p: Vec3, w: f32, d: f32, h: f32, flare: f32, top: f32) -> &mut Self {
        const ROWS: usize = 4;
        let long = (w - d).max(0.0) / 2.0;
        let ring = |r: usize| {
            let f = r as f32 / ROWS as f32;
            let g = 1.0 - (1.0 - top) * f;
            let y = h * (f + flare * (f * PI).sin() * -0.22);
            let (hw, hd) = (long + (w / 2.0 - long) * g, d / 2.0 * g);
            let kick = flare * (1.0 - f).powi(4) * h * 0.24;
            let c = [v(hw, y + kick, hd), v(-hw, y + kick, hd), v(-hw, y + kick, -hd), v(hw, y + kick, -hd)];
            let m = [v(0.0, y, hd), v(-hw, y, 0.0), v(0.0, y, -hd), v(hw, y, 0.0)];
            [c[0], m[0], c[1], m[1], c[2], m[2], c[3], m[3]].map(|q| q + p)
        };
        let rows = if flare > 0.0 { ROWS } else { 1 };
        let pick = |r: usize| if flare > 0.0 { ring(r) } else { ring(r * ROWS) };
        for r in 0..rows {
            let (a, b) = (pick(r), pick(r + 1));
            for k in 0..8 {
                let j = (k + 1) % 8;
                self.face(&[a[j], a[k], b[k], b[j]]);
            }
        }
        let low = pick(0).map(|q| q - Vec3::Y * 0.01);
        self.face(&low);
        if top > 0.0 {
            let mut lid = pick(rows);
            lid.reverse();
            self.face(&lid);
        }
        // ตะเข้สันทับรอยต่อสี่มุม และชายคารอบบ้าน
        let corner = |k: usize| (0..=rows).map(|r| pick(r)[k] + Vec3::Y * 0.02).collect::<Vec<_>>();
        let mut ridges = [0, 2, 4, 6].map(corner).to_vec();
        if long > 0.05 && top == 0.0 {
            ridges.push(vec![pick(rows)[2] + Vec3::Y * 0.02, pick(rows)[0] + Vec3::Y * 0.02]);
        }
        let foot = pick(0);
        let eaves: Vec<Vec<Vec3>> = (0..8)
            .map(|k| vec![foot[(k + 1) % 8], foot[k]].into_iter().map(|p| p - Vec3::Y * 0.03).collect())
            .collect();
        self.crest(&ridges, &eaves);
        self
    }

    /// ผืนผ้าจากมุมทั้งสี่ ห้อยลงตรงกลาง
    pub fn drape(&mut self, q: [Vec3; 4], sag: f32, steps: usize) -> &mut Self {
        let at = |i: usize, j: usize| {
            let (a, b) = (i as f32 / steps as f32, j as f32 / steps as f32);
            let p = q[0].lerp(q[1], a).lerp(q[3].lerp(q[2], a), b);
            p - Vec3::Y * sag * (a * PI).sin() * (b * PI).sin()
        };
        for back in [false, true] {
            let first = self.verts.len() as u32;
            for j in 0..=steps {
                for i in 0..=steps {
                    let e = |x: usize| (x.saturating_sub(1), (x + 1).min(steps));
                    let ((i0, i1), (j0, j1)) = (e(i), e(j));
                    let n = (at(i1, j) - at(i0, j)).cross(at(i, j1) - at(i, j0)).normalize_or(Vec3::Y);
                    let (a, b) = (i as f32 / steps as f32, j as f32 / steps as f32);
                    self.vert(at(i, j), if back { -n } else { n }, (a, b));
                }
            }
            let wide = steps as u32 + 1;
            for j in 0..steps as u32 {
                for i in 0..steps as u32 {
                    let a = first + j * wide + i;
                    let q = [a, a + 1, a + 1 + wide, a + wide];
                    if back {
                        self.tri(q[0], q[2], q[1]);
                        self.tri(q[0], q[3], q[2]);
                    } else {
                        self.tri(q[0], q[1], q[2]);
                        self.tri(q[0], q[2], q[3]);
                    }
                }
            }
        }
        self
    }

    /// แผ่นใบไม้กระจายรอบทรงกลม ผิวชี้ออกจากกลางพุ่มเพื่อให้แสงนุ่ม
    pub fn leaves(&mut self, c: Vec3, r: Vec3, n: usize, size: f32) -> &mut Self {
        let color = self.color;
        // ใบครึ่งหนึ่งโผล่เฉพาะตอนมองใกล้ จากไกลพุ่มยังทึบเท่าเดิม
        let (n, size) = (n * 2, size * 0.84);
        self.mat = Mat::Card;
        for k in 0..n {
            let f = (k as f32 + 0.5) / n as f32;
            let (up, a) = (1.0 - f * 1.75, k as f32 * 2.399_963);
            let flat = (1.0 - up * up).max(0.0).sqrt();
            let out = v(a.cos() * flat, up, a.sin() * flat);
            let at = c + out * r * self.between(0.82, 1.04);
            let spin = Quat::from_rotation_arc(Vec3::Z, out.normalize_or(Vec3::Y))
                * Quat::from_rotation_z(self.luck() * TAU)
                * Quat::from_rotation_x(self.between(-0.75, 0.75));
            let s = size * self.between(0.75, 1.2);
            self.color = shade(color, 0.86 + 0.3 * (up * 0.5 + 0.5) + self.between(-0.07, 0.07));
            let q = [v(-0.5, -0.5, 0.0), v(0.5, -0.5, 0.0), v(0.5, 0.5, 0.0), v(-0.5, 0.5, 0.0)];
            let q = q.map(|p| at + spin * (p * s));
            let n = (out + Vec3::Y * 0.25).normalize_or(Vec3::Y);
            self.level(if k % 2 == 1 { 2 } else { 0 }, |b| {
                b.face_toward(&q, n);
            });
        }
        self.color = color;
        self
    }

    /// กรอบไม้หรือปูนรอบช่อง พร้อมบานกระจก หันไปทาง +z
    pub fn window(&mut self, p: Vec3, w: f32, h: f32, frame: Rgb) -> &mut Self {
        let keep = (self.mat, self.color, self.tint);
        self.ink(Mat::Glass, [70, 96, 118]);
        let z = Vec3::Z * 0.02;
        let q = [v(-w / 2.0, 0.0, 0.0), v(w / 2.0, 0.0, 0.0), v(w / 2.0, h, 0.0), v(-w / 2.0, h, 0.0)];
        self.face(&q.map(|c| p + z + c));
        self.fine(|b| {
            b.ink(Mat::Plain, frame);
            b.slab(p + v(0.0, -0.07, 0.04), w + 0.16, 0.07, 0.12);
            b.slab(p + v(0.0, h, 0.03), w + 0.12, 0.06, 0.08);
            b.slab(p + v(-w / 2.0, 0.0, 0.03), 0.05, h, 0.06);
            b.slab(p + v(w / 2.0, 0.0, 0.03), 0.05, h, 0.06);
            b.slab(p + v(0.0, 0.0, 0.03), 0.035, h, 0.04);
        });
        self.tiny(|b| {
            b.ink(Mat::Plain, frame); // ซี่ขวางและบานเกล็ดสองข้าง
            b.slab(p + v(0.0, h * 0.58, 0.028), w, 0.024, 0.034);
            if h > 0.42 {
                let leaf = shade(frame, 0.78);
                for s in [1.0f32, -1.0] {
                    let x = s * (w / 2.0 + 0.095);
                    let q = [v(-0.062, 0.0, 0.035), v(0.062, 0.0, 0.035), v(0.062, h, 0.035), v(-0.062, h, 0.035)];
                    b.ink(Mat::Wood, leaf).face(&q.map(|c| p + v(x, 0.0, 0.0) + c));
                    b.ink(Mat::Plain, shade(leaf, 0.82));
                    for k in 0..5 {
                        // เกล็ดเอียงแผ่นเดียว หน้าต่างมีหลายบานจึงต้องเบา
                        let y = h * (0.10 + k as f32 * 0.172);
                        let q = [
                            v(-0.046, y, 0.05),
                            v(0.046, y, 0.05),
                            v(0.046, y + 0.05, 0.037),
                            v(-0.046, y + 0.05, 0.037),
                        ];
                        b.face(&q.map(|c| p + v(x, 0.0, 0.0) + c));
                    }
                }
            }
        });
        (self.mat, self.color, self.tint) = keep;
        self
    }
    pub fn door(&mut self, p: Vec3, w: f32, h: f32, color: Rgb, frame: Rgb) -> &mut Self {
        let keep = (self.mat, self.color, self.tint);
        self.ink(Mat::Wood, color).slab(p + v(0.0, 0.0, 0.02), w, h, 0.05);
        self.fine(|b| {
            b.ink(Mat::Plain, frame);
            b.slab(p + v(-w / 2.0 - 0.04, 0.0, 0.04), 0.08, h + 0.08, 0.1);
            b.slab(p + v(w / 2.0 + 0.04, 0.0, 0.04), 0.08, h + 0.08, 0.1);
            b.slab(p + v(0.0, h, 0.04), w + 0.16, 0.08, 0.1);
        });
        self.tiny(|b| {
            b.ink(Mat::Plain, frame);
            b.slab(p + v(0.0, h + 0.08, 0.05), w + 0.24, 0.04, 0.14);
            b.ink(Mat::Stone, [150, 144, 134]).slab(p + v(0.0, -0.02, 0.09), w + 0.1, 0.05, 0.2);
            // แผงบนบานประตู บานพับ และมือจับ
            b.ink(Mat::Wood, shade(color, 0.78));
            for x in [-0.24, 0.24] {
                for (y, tall) in [(0.08, 0.34), (0.5, 0.4)] {
                    b.block(p + v(x * w, y * h, 0.045), v(w * 0.36, h * tall, 0.03), 0.012);
                }
            }
            b.ink(Mat::Metal, [60, 58, 62]);
            for y in [0.2, 0.78] {
                b.slab(p + v(-w * 0.32, h * y, 0.055), w * 0.3, 0.025, 0.02);
            }
            b.ink(Mat::Metal, [226, 180, 84]).ball(p + v(w * 0.36, h * 0.46, 0.075), Vec3::splat(0.026), 3, 0.0);
        });
        (self.mat, self.color, self.tint) = keep;
        self
    }
    /// ทำซ้ำสี่ด้านของกล่องกว้าง `w` ลึก `d` โดยหน้าผนังอยู่ที่ z = 0 ของแต่ละด้าน
    pub fn sides(&mut self, w: f32, d: f32, mut f: impl FnMut(&mut Self, f32)) -> &mut Self {
        for (k, (wide, far)) in [(w, d), (d, w), (w, d), (d, w)].into_iter().enumerate() {
            let q = Quat::from_rotation_y(k as f32 * PI / 2.0);
            self.posed(q * v(0.0, 0.0, far / 2.0), q, |b| f(b, wide));
        }
        self
    }
    /// ทำซ้ำรอบวง
    pub fn around(&mut self, n: usize, r: f32, mut f: impl FnMut(&mut Self, usize)) -> &mut Self {
        for k in 0..n {
            let q = Quat::from_rotation_y(k as f32 / n as f32 * TAU);
            self.posed(q * v(0.0, 0.0, r), q, |b| f(b, k));
        }
        self
    }
}
