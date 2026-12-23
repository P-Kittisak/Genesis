//! หาเส้นทางเดินบกและเดินเรือ

use crate::map::{Biome, DIRS, H, Map, ROAD, W};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// ไปทางน้ำได้แค่ไหน
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Sail {
    No,
    Coast,
    Ocean,
}

fn cost(map: &Map, i: usize, sail: Sail) -> Option<f32> {
    if map.land_use[i] & ROAD != 0 {
        return Some(0.5);
    }
    // ข้ามแม่น้ำได้ แต่ไม่เดินทวนไปตามลำน้ำ
    let ford = if map.is_river(i) { 1.6 } else { 0.0 };
    Some(
        ford + match map.biome[i] {
            Biome::Ocean if sail < Sail::Ocean => return None,
            Biome::Shallows if sail < Sail::Coast => return None,
            Biome::Ocean => 0.7,
            Biome::Shallows => 0.9,
            Biome::Grass | Biome::Savanna => 1.0,
            Biome::Forest | Biome::Desert | Biome::Taiga | Biome::Tundra => 1.5,
            Biome::Jungle | Biome::Hill | Biome::Snow => 2.0,
            Biome::Mountain => 6.0,
        },
    )
}

/// เส้นทางรวมต้นทางและปลายทาง หรือ None ถ้าไปไม่ถึงภายใน `limit` ช่องที่ค้น
pub fn find(map: &Map, from: (u16, u16), to: (u16, u16), sail: Sail, limit: usize) -> Option<Vec<(u16, u16)>> {
    let at = |p: (u16, u16)| p.1 as usize * W + p.0 as usize;
    let (start, goal) = (at(from), at(to));
    // คนละแผ่นดินกัน ไม่ต้องเสียเวลาค้น
    if sail != Sail::Ocean && map.regions[sail as usize][start] != map.regions[sail as usize][goal] {
        return None;
    }
    // เดาสูงกว่าทางที่ถูกที่สุดเล็กน้อย เส้นทางอาจอ้อมนิดหน่อยแต่ค้นเร็วขึ้นหลายเท่า
    let guess = |i: usize| {
        let dx = (i % W).abs_diff(to.0 as usize) as f32;
        let dy = (i / W).abs_diff(to.1 as usize) as f32;
        (dx.max(dy) + 0.41 * dx.min(dy)) * 0.85
    };
    let mut best = vec![f32::INFINITY; W * H];
    let mut back = vec![u8::MAX; W * H];
    let mut heap = BinaryHeap::from([Reverse(((guess(start) * 100.0) as u32, start))]);
    best[start] = 0.0;
    let mut searched = 0;
    while let Some(Reverse((key, i))) = heap.pop() {
        if i == goal {
            let mut path = vec![to];
            let mut i = goal;
            while i != start {
                let (dx, dy) = DIRS[back[i] as usize];
                i = (i as i32 - dx - dy * W as i32) as usize;
                path.push(((i % W) as u16, (i / W) as u16));
            }
            path.reverse();
            return Some(path);
        }
        if key > ((best[i] + guess(i)) * 100.0) as u32 {
            continue;
        }
        searched += 1;
        if searched > limit {
            return None;
        }
        let (x, y) = ((i % W) as i32, (i / W) as i32);
        for (d, (dx, dy)) in DIRS.iter().enumerate() {
            let Some(j) = map.idx(x + dx, y + dy) else { continue };
            let Some(c) = cost(map, j, sail) else { continue };
            let g = best[i] + c * if d % 2 == 1 { 1.41 } else { 1.0 };
            if g < best[j] {
                best[j] = g;
                back[j] = d as u8;
                heap.push(Reverse((((g + guess(j)) * 100.0) as u32, j)));
            }
        }
    }
    None
}
