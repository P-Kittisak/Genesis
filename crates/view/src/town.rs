//! ผังเมือง: ตำแหน่งอาคารขึ้นกับตัวเมืองเท่านั้น เมืองโตแล้วของเดิมไม่ย้าย

use gw_world::City;
use gw_world::map::{Biome, Map};
use gw_world::rng::hash2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    /// ลำดับจากใจกลางเมือง
    pub rank: u16,
    /// ค่าสุ่มประจำจุด 0..1
    pub luck: f32,
}

/// จำนวนอาคารตามประชากร
pub fn size(pop: f32) -> usize {
    (3.0 + 4.0 * (pop / 45.0).max(1.0).log2()) as usize
}

/// จุดตั้งอาคารไม่เกิน `count` จุด เรียงจากใจกลาง
pub fn spots(city: &City, map: &Map, count: usize) -> Vec<Spot> {
    let seed = city.id as u64 * 7919 + 13;
    let (cx, cy) = (city.x as f32 + 0.5, city.y as f32 + 0.5);
    let turn = hash2(seed, 0, 0) * std::f32::consts::TAU;
    let mut out = Vec::with_capacity(count);
    for k in 0..count * 3 {
        if out.len() == count {
            break;
        }
        // เว้นลานรอบอาคารหลัก
        let ring = if k == 0 { 0.0 } else { 0.56 * (k as f32 + 1.9).sqrt() };
        let angle = turn + k as f32 * 2.399_963;
        let wobble = |n: i32| (hash2(seed, k as i32, n) - 0.5) * 0.22;
        let x = cx + ring * angle.cos() + wobble(1);
        let y = cy + ring * angle.sin() * 0.86 + wobble(2);
        let Some(i) = map.idx(x.floor() as i32, y.floor() as i32) else { continue };
        let mid_river = map.is_river(i) && (x.fract() - 0.5).abs() < 0.26 && (y.fract() - 0.5).abs() < 0.26;
        if !map.is_land(i) || map.biome[i] == Biome::Mountain || (mid_river && k > 0) {
            continue;
        }
        out.push(Spot { x, y, rank: k as u16, luck: hash2(seed, k as i32, 3) });
    }
    out
}
