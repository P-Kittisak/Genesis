//! แผนที่: ความสูง ภูมิอากาศ แม่น้ำ ทรัพยากร และสภาพดินที่เปลี่ยนไปตามเหตุการณ์

use crate::life::Planet;
use crate::rng::{Rng, fbm, hash2, noise};
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

pub const W: usize = 320;
pub const H: usize = 200;
/// ความสูงของผิวน้ำ บกคือช่องที่สูงกว่านี้
pub const SEA: f32 = 0.4;
pub const NO_FLOW: u8 = 255;
pub const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Biome {
    Ocean,
    Shallows,
    Grass,
    Savanna,
    Desert,
    Forest,
    Jungle,
    Taiga,
    Tundra,
    Snow,
    Hill,
    Mountain,
}

impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            Biome::Ocean => "มหาสมุทร",
            Biome::Shallows => "ทะเลตื้น",
            Biome::Grass => "ทุ่งหญ้า",
            Biome::Savanna => "ทุ่งสะวันนา",
            Biome::Desert => "ทะเลทราย",
            Biome::Forest => "ป่าไม้",
            Biome::Jungle => "ป่าฝน",
            Biome::Taiga => "ป่าสน",
            Biome::Tundra => "ทุนดรา",
            Biome::Snow => "ทุ่งหิมะ",
            Biome::Hill => "เนินเขา",
            Biome::Mountain => "ภูเขา",
        }
    }
    fn food(self) -> f32 {
        match self {
            Biome::Ocean => 0.15,
            Biome::Shallows => 0.4,
            Biome::Grass => 1.0,
            Biome::Savanna => 0.65,
            Biome::Desert => 0.08,
            Biome::Forest => 0.7,
            Biome::Jungle => 0.55,
            Biome::Taiga => 0.4,
            Biome::Tundra => 0.2,
            Biome::Snow => 0.04,
            Biome::Hill => 0.5,
            Biome::Mountain => 0.1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Res {
    None,
    Copper,
    Iron,
    Coal,
    Oil,
    Horse,
    Gold,
}

impl Res {
    pub const ALL: [Res; 6] = [Res::Copper, Res::Iron, Res::Coal, Res::Oil, Res::Horse, Res::Gold];
    pub fn name(self) -> &'static str {
        match self {
            Res::None => "",
            Res::Copper => "ทองแดง",
            Res::Iron => "เหล็ก",
            Res::Coal => "ถ่านหิน",
            Res::Oil => "น้ำมัน",
            Res::Horse => "ม้า",
            Res::Gold => "ทองคำ",
        }
    }
    fn home(self, b: Biome) -> bool {
        use Biome::*;
        match self {
            Res::None => false,
            Res::Copper | Res::Gold => matches!(b, Hill | Mountain),
            Res::Iron => matches!(b, Hill | Mountain | Taiga),
            Res::Coal => matches!(b, Hill | Forest | Taiga),
            Res::Oil => matches!(b, Desert | Tundra | Savanna),
            Res::Horse => matches!(b, Grass | Savanna),
        }
    }
}

/// ช่องที่คนใช้: ไร่นา ถนน
pub const FIELD: u8 = 1;
pub const ROAD: u8 = 2;
/// พื้นเมืองที่ปูแล้ว
pub const TOWN: u8 = 4;

#[derive(Clone)]
pub struct Map {
    pub elev: Vec<f32>,
    pub moist: Vec<f32>,
    pub temp: Vec<f32>,
    /// ความอุดมที่เปลี่ยนชั่วคราว หน่วยเป็นร้อยละ ลบคือแล้งหรือถูกเผา
    pub boost: Vec<i8>,
    /// ความหนาแน่นของต้นไม้ 0..255
    pub wood: Vec<u8>,
    pub biome: Vec<Biome>,
    pub res: Vec<Res>,
    /// ทิศที่แม่น้ำไหลไป (ลำดับใน DIRS) หรือ NO_FLOW
    pub flow: Vec<u8>,
    /// id อาณาจักรเจ้าของ + 1 หรือ 0 ถ้าไม่มี
    pub owner: Vec<u16>,
    pub land_use: Vec<u8>,
    /// กลุ่มช่องที่เดินถึงกันได้ ทางบกอย่างเดียว และบกกับทะเลตื้น
    pub regions: [Vec<u16>; 2],
    /// ช่องที่เคยจมน้ำจนเสียแม่น้ำหรือแร่ไปถาวร
    pub drained: Vec<u32>,
    /// อุณหภูมิและความชื้นที่ผู้เล่นเปลี่ยนถาวร หน่วยเป็นร้อยละ
    pub warm: Vec<i8>,
    pub damp: Vec<i8>,
    /// ช่องที่ผู้เล่นเปิดแม่น้ำหรือวางแร่ไว้
    pub remade: BTreeSet<u32>,
    /// เพิ่มเมื่อภูมิประเทศเปลี่ยน ให้ตัววาดรู้ว่าต้องส่งใหม่
    pub version: u32,
    /// เพิ่มเฉพาะเมื่อบก ทะเล หรือความสูงเปลี่ยน ไม่ได้บันทึกลงไฟล์
    pub shape: u32,
    pub planet: Planet,
    /// โลกร้อนที่คิดลงภูมิอากาศแล้ว 0..1
    pub heat: f32,
}

impl Map {
    pub fn generate(seed: u64) -> Map {
        Map::on(seed, Planet::Green)
    }

    pub fn on(seed: u64, planet: Planet) -> Map {
        let islands = planet == Planet::Ocean;
        // ดาวสมุทรเป็นเกาะเล็กๆ กระจายทั่ว
        let grain = if islands { 26.0 } else { 62.0 };
        let n = W * H;
        let mut rng = Rng::new(seed);
        let s = rng.bits();
        let mut raw = vec![0.0f32; n];
        for y in 0..H {
            for x in 0..W {
                let (fx, fy) = (x as f32, y as f32);
                let wx = (fbm(s ^ 11, fx / 40.0, fy / 40.0, 3) - 0.5) * 46.0;
                let wy = (fbm(s ^ 12, fx / 40.0, fy / 40.0, 3) - 0.5) * 46.0;
                let land = fbm(s ^ 13, (fx + wx) / grain, (fy + wy) / grain, 5);
                // ขอบโลกเป็นทะเลเสมอ แต่แนวชายฝั่งคดเคี้ยวไม่ขนานกับขอบแผนที่
                let (cx, cy) = (fx + wx * 1.5, fy + wy * 1.2);
                let ex = (cx.min(W as f32 - 1.0 - cx) / 52.0).clamp(0.0, 1.0);
                let ey = (cy.min(H as f32 - 1.0 - cy) / 38.0).clamp(0.0, 1.0);
                let rim = (fx.min(W as f32 - 1.0 - fx).min(fy).min(H as f32 - 1.0 - fy) / 9.0).min(1.0);
                let bowl = ex * (2.0 - ex) * ey * (2.0 - ey);
                let edge = if islands { bowl.sqrt().sqrt() } else { bowl } * rim;
                raw[y * W + x] = land * (0.35 + 0.65 * edge) - (1.0 - edge) * 0.25;
            }
        }
        // เลือกระดับน้ำจากสัดส่วนบกที่ต้องการ ทุกโลกจึงอยู่ได้
        let mut sorted = raw.clone();
        sorted.sort_by(f32::total_cmp);
        let land_share = rng.between(0.36, 0.48) * if islands { 0.5 } else { 1.0 };
        let level = sorted[((1.0 - land_share) * n as f32) as usize];
        let (low, high) = (sorted[0], sorted[n - 1]);
        let mut elev = vec![0.0f32; n];
        for y in 0..H {
            for x in 0..W {
                let i = y * W + x;
                let (fx, fy) = (x as f32, y as f32);
                elev[i] = if raw[i] <= level {
                    SEA * ((raw[i] - low) / (level - low)).powf(1.4) - 0.001
                } else {
                    let up = (raw[i] - level) / (high - level);
                    let ridge = 1.0 - (noise(s ^ 21, fx / 24.0, fy / 24.0) * 2.0 - 1.0).abs();
                    let detail = 1.0 - (noise(s ^ 22, fx / 9.0, fy / 9.0) * 2.0 - 1.0).abs();
                    let belt = ((fbm(s ^ 23, fx / 48.0, fy / 48.0, 2) - 0.47) * 6.0).clamp(0.0, 1.0);
                    let mountains = ridge.powi(3) * (0.6 + 0.4 * detail) * belt * (up * 6.0).min(1.0);
                    (SEA + 0.004 + up * 0.2 + mountains * 0.42).min(1.0)
                };
            }
        }
        let mut map = Map {
            elev,
            moist: vec![0.0; n],
            temp: vec![0.0; n],
            boost: vec![0; n],
            wood: vec![0; n],
            biome: vec![Biome::Ocean; n],
            res: vec![Res::None; n],
            flow: vec![NO_FLOW; n],
            owner: vec![0; n],
            land_use: vec![0; n],
            regions: [Vec::new(), Vec::new()],
            drained: Vec::new(),
            warm: vec![0; n],
            damp: vec![0; n],
            remade: BTreeSet::new(),
            version: 0,
            shape: 0,
            planet,
            heat: 0.0,
        };
        map.climate(s);
        map.rivers(s);
        for i in 0..n {
            map.refresh(i);
            map.wood[i] = map.wild_wood(i);
        }
        map.resources(&mut rng);
        map.find_regions();
        map
    }

    fn climate(&mut self, s: u64) {
        let near = self.water_distance();
        for y in 0..H {
            for x in 0..W {
                let i = y * W + x;
                let (fx, fy) = (x as f32, y as f32);
                let lat = (fy - H as f32 / 2.0).abs() / (H as f32 / 2.0);
                let wobble = (fbm(s ^ 31, fx / 30.0, fy / 30.0, 3) - 0.5) * 0.34;
                let height = (self.elev[i] - SEA).max(0.0);
                self.temp[i] = (1.02 - lat.powf(1.5) * 1.0 + wobble - height * 0.6).clamp(0.0, 1.0);
                // แถบแห้งแล้งอยู่ระหว่างเขตร้อนกับเขตอบอุ่นเหมือนบนโลก
                let dry_belt = (1.0 - ((lat - 0.38) / 0.2).abs()).max(0.0) * 0.16;
                let sea = (-(near[i] as f32) / 11.0).exp();
                let rain = fbm(s ^ 32, fx / 34.0, fy / 34.0, 4);
                self.moist[i] = ((rain - 0.5) * 1.5 + 0.42 + sea * 0.2 - dry_belt).clamp(0.0, 1.0);
                match self.planet {
                    Planet::Ice => {
                        // น้ำพุร้อนใต้น้ำแข็งทำให้มีที่อุ่นเป็นหย่อมๆ
                        let spring = ((fbm(s ^ 33, fx / 17.0, fy / 17.0, 2) - 0.52) * 5.0).clamp(0.0, 1.0);
                        self.temp[i] = (self.temp[i] * 0.42 + spring * 0.42).clamp(0.0, 1.0);
                    }
                    Planet::Lava => self.temp[i] = (self.temp[i] * 0.8 + 0.26).min(1.0),
                    Planet::Green | Planet::Ocean => {}
                }
            }
        }
    }

    /// ต้องเรียกใหม่ทุกครั้งที่บกหรือทะเลเปลี่ยน
    pub fn find_regions(&mut self) {
        self.shape += 1;
        for shallows in [false, true] {
            let open = |i: usize| self.is_land(i) || (shallows && self.biome[i] == Biome::Shallows);
            let mut region = vec![0u16; W * H];
            let mut last = 0;
            let mut queue = Vec::new();
            for start in 0..W * H {
                if region[start] != 0 || !open(start) {
                    continue;
                }
                last += 1;
                region[start] = last;
                queue.push(start);
                while let Some(i) = queue.pop() {
                    for j in self.around(i) {
                        if region[j] == 0 && open(j) {
                            region[j] = last;
                            queue.push(j);
                        }
                    }
                }
            }
            self.regions[shallows as usize] = region;
        }
    }

    fn water_distance(&self) -> Vec<u16> {
        let mut dist = vec![u16::MAX; W * H];
        let mut queue: Vec<usize> = (0..W * H).filter(|&i| !self.is_land(i)).collect();
        queue.iter().for_each(|&i| dist[i] = 0);
        let mut head = 0;
        while head < queue.len() {
            let i = queue[head];
            head += 1;
            for j in self.around(i) {
                if dist[j] == u16::MAX {
                    dist[j] = dist[i] + 1;
                    queue.push(j);
                }
            }
        }
        dist
    }

    /// ไล่เติมจากทะเลขึ้นที่สูง ทุกช่องบนบกจึงรู้ทางลงทะเลเสมอ แล้วรวมน้ำฝนตามทางนั้น
    fn rivers(&mut self, s: u64) {
        let mut down = vec![NO_FLOW; W * H];
        let mut seen = vec![false; W * H];
        let mut heap = BinaryHeap::new();
        for (i, seen) in seen.iter_mut().enumerate() {
            if !self.is_land(i) {
                *seen = true;
                heap.push(Reverse((0u32, i)));
            }
        }
        let mut order = Vec::new();
        while let Some(Reverse((level, i))) = heap.pop() {
            if self.is_land(i) {
                order.push(i);
            }
            let (x, y) = ((i % W) as i32, (i / W) as i32);
            for (d, (dx, dy)) in DIRS.iter().enumerate() {
                let Some(j) = self.idx(x + dx, y + dy) else { continue };
                if seen[j] {
                    continue;
                }
                seen[j] = true;
                down[j] = ((d + 4) % 8) as u8;
                let rough = hash2(s ^ 41, x + dx, y + dy) * 0.05;
                heap.push(Reverse((level.max(((self.elev[j] + rough) * 1e6) as u32), j)));
            }
        }
        let mut water: Vec<f32> = self.moist.iter().map(|m| (m - 0.12).max(0.02)).collect();
        for &i in order.iter().rev() {
            let (dx, dy) = DIRS[down[i] as usize];
            let j = (i as i32 + dx + dy * W as i32) as usize;
            water[j] += water[i];
            if water[i] > 26.0 {
                self.flow[i] = down[i];
            }
        }
        for i in 0..W * H {
            if self.flow[i] != NO_FLOW {
                self.moist[i] = (self.moist[i] + 0.12).min(1.0);
            }
        }
    }

    fn resources(&mut self, rng: &mut Rng) {
        for r in Res::ALL {
            let homes: Vec<usize> = (0..W * H).filter(|&i| r.home(self.biome[i])).collect();
            let homes = if homes.is_empty() { (0..W * H).filter(|&i| self.is_land(i)).collect() } else { homes };
            for _ in 0..42 {
                let i = *rng.pick(&homes);
                if self.res[i] == Res::None {
                    self.res[i] = r;
                }
            }
        }
    }

    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        ((0..W as i32).contains(&x) && (0..H as i32).contains(&y)).then(|| y as usize * W + x as usize)
    }
    pub fn is_land(&self, i: usize) -> bool {
        self.elev[i] > SEA
    }
    pub fn is_river(&self, i: usize) -> bool {
        self.flow[i] != NO_FLOW
    }
    pub fn around(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (x, y) = ((i % W) as i32, (i / W) as i32);
        DIRS.iter().filter_map(move |(dx, dy)| {
            let (x, y) = (x + dx, y + dy);
            ((0..W as i32).contains(&x) && (0..H as i32).contains(&y)).then(|| y as usize * W + x as usize)
        })
    }
    /// ทุกช่องในวงกลม พร้อมระยะจากศูนย์กลาง
    pub fn disc(&self, x: f32, y: f32, r: f32) -> impl Iterator<Item = (usize, f32)> + use<> {
        let clamp = |v: f32, max: usize| (v.max(0.0) as usize).min(max);
        let (x0, x1) = (clamp((x - r).floor(), W), clamp((x + r).ceil() + 1.0, W));
        let (y0, y1) = (clamp((y - r).floor(), H), clamp((y + r).ceil() + 1.0, H));
        (y0..y1).flat_map(move |ty| {
            (x0..x1).filter_map(move |tx| {
                let (dx, dy) = (tx as f32 + 0.5 - x, ty as f32 + 0.5 - y);
                let d2 = dx * dx + dy * dy;
                (d2 <= r * r).then(|| (ty * W + tx, d2.sqrt()))
            })
        })
    }

    pub fn warmth(&self, i: usize) -> f32 {
        (self.temp[i] + self.warm[i] as f32 / 100.0 + self.heat * 0.17).clamp(0.0, 1.0)
    }
    /// โลกร้อนขึ้นหรือเย็นลงทั้งใบ
    pub(crate) fn set_heat(&mut self, heat: f32) {
        self.heat = heat;
        (0..W * H).for_each(|i| self.refresh(i));
        self.version += 1;
    }
    pub fn dampness(&self, i: usize) -> f32 {
        (self.moist[i] + self.damp[i] as f32 / 100.0).clamp(0.0, 1.0)
    }
    /// เปลี่ยนภูมิอากาศถาวร ต้องเรียก refresh ตามเอง
    pub(crate) fn change_climate(&mut self, i: usize, warm: i32, damp: i32) {
        let add = |v: i8, by: i32| (v as i32 + by).clamp(-100, 100) as i8;
        (self.warm[i], self.damp[i]) = (add(self.warm[i], warm), add(self.damp[i], damp));
    }

    pub(crate) fn bury_ore(&mut self, i: usize, res: Res) {
        self.res[i] = res;
        self.remade.insert(i as u32);
    }

    /// เปิดตาน้ำที่ช่องนี้แล้วให้ไหลลงน้ำที่ใกล้ที่สุดตามทางลาด คืน false ถ้าทำไม่ได้
    pub(crate) fn carve_river(&mut self, start: usize) -> bool {
        const LONGEST: u32 = 90;
        if !self.is_land(start) || self.is_river(start) {
            return false;
        }
        let mut best = vec![u32::MAX; W * H];
        let mut from: Vec<(usize, u8, u32)> = vec![(usize::MAX, NO_FLOW, 0); W * H];
        let mut heap = BinaryHeap::from([Reverse((0u32, start))]);
        best[start] = 0;
        let mut end = None;
        while let Some(Reverse((cost, i))) = heap.pop() {
            if cost > best[i] {
                continue;
            }
            if !self.is_land(i) || self.is_river(i) {
                end = Some(i);
                break;
            }
            if from[i].2 >= LONGEST {
                continue;
            }
            let (x, y) = ((i % W) as i32, (i / W) as i32);
            for (d, (dx, dy)) in DIRS.iter().enumerate() {
                let Some(j) = self.idx(x + dx, y + dy) else { continue };
                let climb = (self.elev[j] - self.elev[i]).max(0.0) * 4000.0;
                let bend = hash2(91, x + dx, y + dy) * 9.0;
                let next = cost + 10 + (d % 2 * 4) as u32 + (climb + bend) as u32;
                if next < best[j] {
                    best[j] = next;
                    from[j] = (i, d as u8, from[i].2 + 1);
                    heap.push(Reverse((next, j)));
                }
            }
        }
        let Some(mut at) = end else { return false };
        while at != start {
            let (back, d, _) = from[at];
            self.flow[back] = d;
            self.remade.insert(back as u32);
            for i in self.around(back).chain([back]) {
                if self.is_land(i) {
                    self.change_climate(i, 0, 5);
                    self.refresh(i);
                }
            }
            at = back;
        }
        true
    }

    /// คำนวณภูมิประเทศใหม่หลังความสูงเปลี่ยน
    pub fn refresh(&mut self, i: usize) {
        use Biome::*;
        let (e, m, t) = (self.elev[i], self.dampness(i), self.warmth(i));
        self.biome[i] = if e <= SEA - 0.075 {
            Ocean
        } else if e <= SEA {
            Shallows
        } else if e > 0.745 {
            Mountain
        } else if e > 0.63 {
            Hill
        } else if t < 0.14 {
            Snow
        } else if t < 0.27 {
            Tundra
        } else if t < 0.44 && m > 0.4 {
            Taiga
        } else if t > 0.55 && m < 0.27 {
            Desert
        } else if t > 0.62 && m < 0.42 {
            Savanna
        } else if t > 0.72 && m > 0.6 {
            Jungle
        } else if m > 0.52 {
            Forest
        } else {
            Grass
        };
        if e <= SEA {
            if self.flow[i] != NO_FLOW || self.res[i] != Res::None {
                self.drained.push(i as u32);
            }
            self.flow[i] = NO_FLOW;
            self.wood[i] = 0;
            self.land_use[i] = 0;
            self.res[i] = Res::None;
        }
    }

    /// ต้นไม้เท่าที่ธรรมชาติตรงนี้เลี้ยงได้
    pub fn wild_wood(&self, i: usize) -> u8 {
        let base = match self.biome[i] {
            Biome::Forest => 200,
            Biome::Jungle => 250,
            Biome::Taiga => 190,
            Biome::Grass => 22,
            Biome::Savanna => 34,
            Biome::Hill => 50,
            Biome::Tundra => 14,
            Biome::Desert => 6,
            _ => 0,
        };
        let patch = noise(77, (i % W) as f32 / 5.0, (i / W) as f32 / 5.0);
        (base as f32 * (0.55 + patch * 0.7)).min(255.0) as u8
    }

    /// อาหารที่ช่องนี้ให้ ทุ่งหญ้าปกติเท่ากับ 1
    pub fn food(&self, i: usize) -> f32 {
        let mut f = self.biome[i].food();
        if self.planet == Planet::Lava {
            // ทะเลลาวาไม่มีปลา แต่เถ้าทำให้ดินอุดม
            f *= if self.is_land(i) { 1.25 } else { 0.0 };
        }
        if self.is_river(i) {
            f += 0.9;
        }
        f * (1.0 + self.boost[i] as f32 / 100.0).max(0.0)
    }
    pub fn add_boost(&mut self, i: usize, by: i32) {
        self.boost[i] = (self.boost[i] as i32 + by).clamp(-100, 100) as i8;
    }

    /// ธรรมชาติค่อยๆ กลับสู่ปกติ
    pub fn year(&mut self, year: i32) {
        for b in &mut self.boost {
            *b -= b.signum() * (b.unsigned_abs().min(2) as i8);
        }
        // ไล่ฟื้นป่าทีละแถบ ครบทั้งแผนที่ทุก 16 ปี
        for y in (year.rem_euclid(16) as usize..H).step_by(16) {
            for i in y * W..(y + 1) * W {
                let full = if self.land_use[i] == 0 { self.wild_wood(i) } else { 0 };
                let w = self.wood[i];
                self.wood[i] = if w < full && self.boost[i] > -20 {
                    w.saturating_add(9).min(full)
                } else if w > full {
                    w.saturating_sub(40).max(full)
                } else {
                    w
                };
            }
        }
    }
}
