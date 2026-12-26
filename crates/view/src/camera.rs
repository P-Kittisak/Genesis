use crate::relief::Relief;
use glam::{Mat4, Vec3, Vec4};
use gw_world::map::{H, W};

/// กล้อง 3 มิติ มองไปที่จุดหนึ่งบนแผนที่ ซูมเป็นพิกเซลจอต่อหนึ่งช่องตรงจุดนั้น
/// พื้นโลกโค้งลงตามระยะจากจุดที่มอง จึงเห็นขอบฟ้าโค้งเหมือนดาวดวงเล็ก
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
    pub width: f32,
    pub height: f32,
    /// พิกเซลจริงต่อพิกเซล CSS
    pub ratio: f32,
    /// มุมหมุนรอบตัว เรเดียน 0 คือทิศเหนืออยู่บน
    pub yaw: f32,
    /// ส่วนที่ผู้เล่นเอียงเพิ่มจากมุมอัตโนมัติ
    pub tilt: f32,
    /// ความสูงพื้นตรงจุดที่มอง เกลี่ยให้นุ่ม
    pub floor: f32,
    /// เงยกล้องเพิ่มเพื่อไม่ให้มุดภูเขา
    raise: f32,
}

/// ครึ่งมุมมองแนวตั้ง
const HALF: f32 = 0.33;

impl Camera {
    /// ซูมใกล้สุด หน่วยพิกเซล CSS ต่อช่อง
    pub const CLOSEST: f32 = 900.0;

    pub fn new(width: f32, height: f32) -> Self {
        let mut cam = Camera {
            x: W as f32 / 2.0,
            y: H as f32 / 2.0,
            zoom: 1.0,
            width,
            height,
            ratio: 1.0,
            yaw: 0.0,
            tilt: 0.0,
            floor: 0.0,
            raise: 0.0,
        };
        cam.zoom = cam.min_zoom();
        cam
    }
    /// ซูมออกสุดเห็นทั้งแผ่นดิน
    pub fn min_zoom(&self) -> f32 {
        (self.width / W as f32).min(self.height / H as f32).max(1.0)
    }
    pub fn max_zoom(&self) -> f32 {
        Self::CLOSEST * self.ratio
    }
    pub fn resize(&mut self, width: f32, height: f32, ratio: f32) {
        // ความละเอียดที่ปรับเองเปลี่ยนขนาดภาพ แต่ต้องยังเห็นพื้นที่เท่าเดิม
        self.zoom *= ratio / self.ratio;
        (self.width, self.height, self.ratio) = (width, height, ratio);
        self.settle();
    }
    pub fn look_at(&mut self, x: f32, y: f32, zoom: f32) {
        (self.x, self.y, self.zoom) = (x, y, zoom);
        self.settle();
    }

    /// ระยะจากตากล้องถึงจุดที่มอง หน่วยช่อง
    pub fn dist(&self) -> f32 {
        self.height / 2.0 / HALF.tan() / self.zoom
    }
    /// มุมก้ม ยิ่งใกล้ยิ่งมองราบ
    pub fn pitch(&self) -> f32 {
        let css = (self.zoom / self.ratio).max(1.0);
        let near = ((css / 5.0).ln() / (Self::CLOSEST / 5.0).ln()).clamp(0.0, 1.0);
        let auto = 1.30 - 1.04 * near.powf(0.55);
        (auto + self.tilt + self.raise).clamp(0.12, 1.5)
    }
    /// รัศมีของดาวที่มองเห็น
    pub fn radius(&self) -> f32 {
        24.0 + self.dist() * 1.35
    }
    pub fn drop(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.x, z - self.y);
        (dx * dx + dz * dz) / (2.0 * self.radius())
    }
    /// ทิศจากจุดที่มองถึงตากล้อง
    fn back(&self) -> Vec3 {
        let (p, a) = (self.pitch(), self.yaw);
        Vec3::new(a.sin() * p.cos(), p.sin(), a.cos() * p.cos())
    }
    pub fn target(&self) -> Vec3 {
        Vec3::new(self.x, self.floor, self.y)
    }
    pub fn eye(&self) -> Vec3 {
        self.target() + self.back() * self.dist()
    }
    pub fn right(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin())
    }
    pub fn up(&self) -> Vec3 {
        self.back().cross(self.right())
    }
    pub fn matrix(&self) -> Mat4 {
        let view = Mat4::look_at_rh(self.eye(), self.target(), Vec3::Y);
        let (near, far) = self.planes();
        Mat4::perspective_rh_gl(HALF * 2.0, self.width / self.height, near, far) * view
    }
    /// ระยะใกล้สุดและไกลสุดที่วาด
    pub fn planes(&self) -> (f32, f32) {
        let d = self.dist();
        (d * 0.04, d * 7.0 + 60.0)
    }

    /// จุดในโลกอยู่ตรงไหนของจอ และไกลจากตาแค่ไหน None ถ้าอยู่หลังกล้อง
    pub fn project(&self, p: Vec3) -> Option<(f32, f32, f32)> {
        let bent = Vec4::new(p.x, p.y - self.drop(p.x, p.z), p.z, 1.0);
        let c = self.matrix() * bent;
        (c.w > 0.001).then(|| ((c.x / c.w * 0.5 + 0.5) * self.width, (0.5 - c.y / c.w * 0.5) * self.height, c.w))
    }
    /// กี่ช่องต่อหนึ่งพิกเซล CSS ที่ระยะ `depth`
    pub fn grain(&self, depth: f32) -> f32 {
        depth / self.dist() / self.zoom * self.ratio
    }
    /// จุดนี้ถูกความโค้งของโลกบังหรือไม่
    pub fn sees(&self, p: Vec3) -> bool {
        let eye = self.eye();
        let end = p - Vec3::Y * self.drop(p.x, p.z);
        // จุดยอดของพื้นโค้งบนเส้นสายตา เทียบกับแนวเส้น
        (1..8).all(|k| {
            let q = eye.lerp(end, k as f32 / 8.0);
            q.y > -self.drop(q.x, q.z) - 0.05
        })
    }

    /// เส้นสายตาผ่านจุดบนจอ
    pub fn ray(&self, sx: f32, sy: f32) -> (Vec3, Vec3) {
        let t = HALF.tan();
        let (nx, ny) =
            ((sx / self.width * 2.0 - 1.0) * t * self.width / self.height, (1.0 - sy / self.height * 2.0) * t);
        (self.eye(), (self.right() * nx + self.up() * ny - self.back()).normalize())
    }
    /// ช่องแผนที่ใต้จุดบนจอ ถ้าเป็นท้องฟ้าได้จุดบนขอบฟ้า
    pub fn to_world(&self, land: &Relief, sx: f32, sy: f32) -> (f32, f32) {
        let (eye, dir) = self.ray(sx, sy);
        let above = |t: f32| {
            let p = eye + dir * t;
            p.y + self.drop(p.x, p.z) - land.ground(p.x, p.z)
        };
        let (mut t, mut step, far) = (0.0, self.dist() * 0.03, self.dist() * 6.0 + 60.0);
        let mut best = (f32::MAX, 0.0);
        while t < far {
            let next = t + step;
            let h = above(next);
            if h < 0.0 {
                let (mut a, mut b) = (t, next);
                for _ in 0..18 {
                    let m = (a + b) / 2.0;
                    if above(m) < 0.0 { b = m } else { a = m }
                }
                best = (0.0, b);
                break;
            }
            if h < best.0 {
                best = (h, next);
            }
            (t, step) = (next, step * 1.035);
        }
        let p = eye + dir * best.1;
        (p.x, p.z)
    }

    /// ระยะบนพื้นที่ตรงกับการลากบนจอ
    pub fn sweep(&self, dx: f32, dy: f32) -> (f32, f32) {
        let (r, a) = (self.right(), self.yaw);
        let (dx, dy) = (dx / self.zoom, dy / self.zoom / self.pitch().sin().max(0.35));
        (r.x * dx + a.sin() * dy, r.z * dx + a.cos() * dy)
    }
    pub fn pan(&mut self, dx: f32, dy: f32) {
        let (dx, dy) = self.sweep(dx, dy);
        (self.x, self.y) = (self.x - dx, self.y - dy);
        self.settle();
    }
    /// ซูมโดยให้จุดใต้เมาส์อยู่ที่เดิม
    pub fn zoom_at(&mut self, land: &Relief, sx: f32, sy: f32, factor: f32) {
        let before = self.to_world(land, sx, sy);
        self.zoom *= factor;
        self.settle();
        let after = self.to_world(land, sx, sy);
        // ใกล้ขอบฟ้า จุดบนพื้นวิ่งเร็วมาก จำกัดระยะเลื่อนไว้
        let (dx, dy) = (before.0 - after.0, before.1 - after.1);
        let most = self.dist() * 0.4;
        let f = (most / dx.hypot(dy).max(1e-4)).min(1.0);
        (self.x, self.y) = (self.x + dx * f, self.y + dy * f);
        self.settle();
    }
    pub fn turn(&mut self, yaw: f32, tilt: f32) {
        self.yaw = (self.yaw + yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        self.tilt = (self.tilt + tilt).clamp(-0.55, 0.9);
    }
    /// ให้กล้องเกาะตามพื้น และไม่มุดภูเขา
    pub fn ride(&mut self, land: &Relief, dt: f32) {
        let f = if dt > 0.0 { 1.0 - (-dt * 6.0).exp() } else { 1.0 };
        self.floor += (land.ground(self.x, self.y) + self.dist().min(4.0) * 0.045 - self.floor) * f;
        let want = {
            let mut probe = *self;
            probe.raise = 0.0;
            while probe.raise < 1.1 {
                let e = probe.eye();
                if e.y + self.drop(e.x, e.z) > land.ground(e.x, e.z) + 0.10 + self.dist() * 0.03 {
                    break;
                }
                probe.raise += 0.03;
            }
            probe.raise
        };
        self.raise += (want - self.raise) * if want > self.raise { f.max(0.35) } else { f * 0.4 };
    }
    fn settle(&mut self) {
        self.zoom = self.zoom.clamp(self.min_zoom(), self.max_zoom());
        let (hw, hh) = (self.width / 2.6 / self.zoom, self.height / 2.6 / self.zoom);
        let keep = |v: f32, half: f32, size: f32| {
            if half * 2.0 >= size { size / 2.0 } else { v.clamp(half, size - half) }
        };
        self.x = keep(self.x, hw, W as f32);
        self.y = keep(self.y, hh, H as f32);
    }
}
