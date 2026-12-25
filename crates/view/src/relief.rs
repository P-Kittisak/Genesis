//! ความสูงของพื้นดินที่ตาเห็น ละเอียดกว่าแผนที่ของแบบจำลองสองเท่า หน่วยเป็นช่อง

use gw_world::map::{Biome, H, Map, SEA, W};
use gw_world::rng::{fbm, noise};

/// จุดต่อช่อง
pub const FINE: usize = 2;
pub const COLS: usize = W * FINE + 1;
pub const ROWS: usize = H * FINE + 1;

pub struct Relief {
    /// บวกคือบก ลบคือความลึกของทะเล
    pub height: Vec<f32>,
    shape: Option<u32>,
}

impl Default for Relief {
    fn default() -> Self {
        Relief { height: vec![-1.0; COLS * ROWS], shape: None }
    }
}

impl Relief {
    pub fn forget(&mut self) {
        self.shape = None;
    }

    /// คืน true ถ้ารูปทรงของแผ่นดินเปลี่ยน
    pub fn sync(&mut self, map: &Map) -> bool {
        if self.shape == Some(map.shape) {
            return false;
        }
        self.shape = Some(map.shape);
        let cell = |x: i32, y: i32| {
            let i = y.clamp(0, H as i32 - 1) as usize * W + x.clamp(0, W as i32 - 1) as usize;
            (map.elev[i], map.biome[i] == Biome::Mountain)
        };
        for r in 0..ROWS {
            for c in 0..COLS {
                let (x, y) = (c as f32 / FINE as f32, r as f32 / FINE as f32);
                let (fx, fy) = (x - 0.5, y - 0.5);
                let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
                let (tx, ty) = (fx - ix as f32, fy - iy as f32);
                let q = [cell(ix, iy), cell(ix + 1, iy), cell(ix, iy + 1), cell(ix + 1, iy + 1)];
                let mix = |f: &dyn Fn(usize) -> f32| {
                    (f(0) * (1.0 - tx) + f(1) * tx) * (1.0 - ty) + (f(2) * (1.0 - tx) + f(3) * tx) * ty
                };
                let e = mix(&|k| q[k].0);
                self.height[r * COLS + c] = if e <= SEA {
                    (e - SEA) * 9.0 - 0.02
                } else {
                    let up = e - SEA;
                    let peak = mix(&|k| q[k].1 as u8 as f32);
                    let mut h = 0.03 + up * 5.2 + (noise(5, x * 0.31, y * 0.31) - 0.5) * (up * 6.0).min(0.34);
                    if peak > 0.0 {
                        let ridge = |s: f32, k: u64| 1.0 - (noise(k, x * s, y * s) * 2.0 - 1.0).abs();
                        let rugged =
                            ridge(0.42, 71) * 0.62 + ridge(0.95, 72) * 0.26 + fbm(73, x * 1.7, y * 1.7, 2) * 0.2;
                        h += peak * (0.35 + up * 4.2) * rugged;
                    }
                    h
                };
            }
        }
        true
    }

    /// ความสูงจริง ติดลบใต้ทะเล นอกแผนที่เป็นทะเลลึก
    pub fn depth(&self, x: f32, y: f32) -> f32 {
        if !(0.0..W as f32).contains(&x) || !(0.0..H as f32).contains(&y) {
            return -3.0;
        }
        let (fx, fy) = (x * FINE as f32, y * FINE as f32);
        let (c, r) = ((fx as usize).min(COLS - 2), (fy as usize).min(ROWS - 2));
        let (tx, ty) = (fx - c as f32, fy - r as f32);
        let at = |c: usize, r: usize| self.height[r * COLS + c];
        (at(c, r) * (1.0 - tx) + at(c + 1, r) * tx) * (1.0 - ty)
            + (at(c, r + 1) * (1.0 - tx) + at(c + 1, r + 1) * tx) * ty
    }
    /// พื้นที่ยืนได้ ผิวทะเลคือ 0
    pub fn ground(&self, x: f32, y: f32) -> f32 {
        self.depth(x, y).max(0.0)
    }
    /// จุดต่ำสุดรอบฐานกว้าง `r` บ้านจึงไม่ลอย
    pub fn footing(&self, x: f32, y: f32, r: f32) -> f32 {
        [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
            .into_iter()
            .map(|(dx, dy)| self.ground(x + dx, y + dy))
            .fold(self.ground(x, y), f32::min)
    }
}
