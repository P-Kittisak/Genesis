//! เลขสุ่มที่ให้ผลซ้ำได้จากเลขตั้งต้น และ noise สำหรับสร้างแผนที่

use serde::{Deserialize, Serialize};

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(mix(seed ^ 0x9E37_79B9_7F4A_7C15))
    }
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }
    /// 0.0 ถึงน้อยกว่า 1.0
    pub fn f32(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u32 << 24) as f32
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f32()
    }
    /// จำนวนเต็มตั้งแต่ a ถึงน้อยกว่า b
    pub fn range(&mut self, a: i32, b: i32) -> i32 {
        a + (self.bits() % (b - a).max(1) as u64) as i32
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.range(0, items.len() as i32) as usize]
    }
}

/// ค่าคงที่ 0..1 ของพิกัดหนึ่ง
pub fn hash2(seed: u64, x: i32, y: i32) -> f32 {
    let h = mix(seed ^ (x as u32 as u64) ^ ((y as u32 as u64) << 32));
    (mix(h.wrapping_add(0x9E37_79B9)) >> 40) as f32 / (1u32 << 24) as f32
}

pub fn noise(seed: u64, x: f32, y: f32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (x0 as i32, y0 as i32);
    let top = hash2(seed, xi, yi) * (1.0 - u) + hash2(seed, xi + 1, yi) * u;
    let bottom = hash2(seed, xi, yi + 1) * (1.0 - u) + hash2(seed, xi + 1, yi + 1) * u;
    top * (1.0 - v) + bottom * v
}

/// noise หลายชั้น เฉลี่ยราว 0.5
pub fn fbm(seed: u64, x: f32, y: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut total, mut f) = (0.0, 1.0, 0.0, 1.0);
    for o in 0..octaves {
        sum += amp * noise(seed.wrapping_add(o as u64 * 1013), x * f, y * f);
        total += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    sum / total
}
