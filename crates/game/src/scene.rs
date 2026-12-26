//! แปลงสถานะโลกเป็นวัตถุ 3 มิติ: ธรรมชาติ เมือง ผู้คน และหน่วยที่เดินทาง

use crate::gl::Quad;
use crate::stage::{Cast, Frustum, Inst};
use glam::Vec3;
use gw_view::art::Art;
use gw_view::folk;
use gw_view::mesh::SCALE;
use gw_view::models::{Id, Kit};
use gw_view::town::{self, Spot};
use gw_view::{Camera, Relief};
use gw_world::map::{Biome, H, Map, Res, W};
use gw_world::rng::hash2;
use gw_world::{City, FoeKind, Planet, Prayer, SeasonKind, Task, UnitKind, World};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// อาคารมากสุดต่อเมือง
const MOST: usize = 72;
/// ช่องต่อด้านของหนึ่งแปลง
const PLOT: usize = 10;
const WIDE: usize = W / PLOT;
const PLOTS: usize = WIDE * (H / PLOT);
/// แปลงธรรมชาติที่ปรับใหม่ต่อเฟรม
const PER_FRAME: usize = 14;

/// ท่าของคน ตรงกับส่วนเต็มของ `Inst::anim`
const IDLE: f32 = 0.0;
const WALK: f32 = 1.0;
const WORK: f32 = 2.0;
const FLAIL: f32 = 3.0;
const CHEER: f32 = 4.0;

/// สิ่งที่มือเทพถืออยู่ ฉากต้องไม่วาดซ้ำที่เดิม
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lifted {
    Folk(u32, i32),
    Foe(u32),
    Child(u32),
}

/// ท่าทางของคนหนึ่งในเฟรมนี้
#[derive(Clone, Copy)]
pub struct Stroll {
    pub x: f32,
    pub y: f32,
    pub yaw: f32,
    moving: bool,
    tool: bool,
}

/// จุดที่มีควันหรือไฟในเมือง
#[derive(Clone, Copy)]
pub struct Vent {
    pub x: f32,
    pub y: f32,
    pub high: f32,
    /// 0 กองไฟ 1 ปล่องบ้าน 2 ปล่องโรงงาน
    pub kind: u8,
}

#[derive(Clone, Copy)]
struct Prop {
    inst: Inst,
    model: Id,
    /// โมเดลย่อและสีของมันเมื่ออยู่ไกล
    far: Id,
    hue: [u8; 3],
    luck: f32,
}

pub struct Scene {
    spots: HashMap<u32, Vec<Spot>>,
    shape: u32,
    built: Vec<bool>,
    wild: Vec<Vec<Prop>>,
    towns: Vec<Vec<Prop>>,
    next: usize,
    pub vents: Vec<Vent>,
    /// ตัวคูณระยะที่ยังวาดโมเดลละเอียด
    pub reach: f32,
}

fn plot(x: f32, y: f32) -> usize {
    let (x, y) = ((x as usize).min(W - 1) / PLOT, (y as usize).min(H - 1) / PLOT);
    y * WIDE + x
}

fn pick<T: Copy>(items: &[T], luck: f32) -> T {
    items[((luck * items.len() as f32) as usize).min(items.len() - 1)]
}

/// ขยายของเล็กเมื่อมองจากไกล ให้ไม่เล็กกว่า `px` พิกเซล CSS
fn grown(cam: &Camera, p: Vec3, tall: f32, px: f32, most: f32) -> f32 {
    let depth = (p - cam.eye()).length();
    (px * cam.grain(depth) / (tall * SCALE)).clamp(1.0, most)
}

impl Scene {
    pub fn new(reach: f32) -> Scene {
        Scene {
            spots: HashMap::new(),
            shape: u32::MAX,
            built: vec![false; W * H],
            wild: vec![vec![]; PLOTS],
            towns: vec![vec![]; PLOTS],
            next: 0,
            vents: vec![],
            reach,
        }
    }

    pub fn forget(&mut self) {
        self.shape = u32::MAX;
    }

    fn refresh_spots(&mut self, w: &World) {
        if self.shape != w.map.shape {
            self.shape = w.map.shape;
            self.spots.clear();
        }
        if self.spots.len() > w.cities.len() * 2 + 40 {
            self.spots.retain(|id, _| w.city(*id).is_some());
        }
        for c in &w.cities {
            self.spots.entry(c.id).or_insert_with(|| town::spots(c, &w.map, MOST));
        }
    }

    pub fn build_towns(&mut self, w: &World, land: &Relief, kit: &Kit) {
        self.refresh_spots(w);
        self.built.fill(false);
        self.towns.iter_mut().for_each(Vec::clear);
        self.vents.clear();
        let winter = w.season() == Some(SeasonKind::Winter);
        for c in &w.cities {
            let n = &w.nations[c.nation as usize];
            let (age, style) = (n.age as usize, n.style as usize % 6);
            let count = town::size(c.pop).min(MOST);
            let capital = n.capital == c.id;
            let (cx, cy) = (c.x as f32 + 0.5, c.y as f32 + 0.5);
            let ruin = ((0.55 - c.walls) * 1.6).clamp(0.0, 0.9);
            let snow = coldness(w, c.y as usize * W + c.x as usize);
            let spots: Vec<Spot> = self.spots[&c.id].iter().take(count).copied().collect();
            for (order, s) in spots.iter().enumerate() {
                self.built[s.y as usize * W + s.x as usize] = true;
                let h = |k: i32| hash2(c.id as u64 * 53 + 9, order as i32, k);
                // เมืองเปลี่ยนยุคทีละหลัง ชานเมืองยังเป็นบ้านแบบเก่า
                let era = if order > count * 2 / 3 && s.luck > 0.45 { age.saturating_sub(1) } else { age };
                let mut size = 0.94 + h(1) * 0.16;
                let model = match order {
                    0 => {
                        size = if capital { 1.12 } else { 0.86 };
                        kit.hall[style][age]
                    }
                    5 if capital && (c.love > 0.55 || c.fear > 0.4) => kit.statue[(c.fear > c.love) as usize],
                    3 if c.faith.is_some() => kit.temple[[0, 0, 1, 1, 2, 2, 2, 2][age]],
                    9 if capital && age == 7 => kit.gantry,
                    _ if age == 6 && order % 8 == 5 => kit.factory[order / 8 % 2],
                    _ if (age == 4 || age == 5) && order % 12 == 7 => kit.windmill,
                    _ if age == 7 && order % 16 == 13 => kit.turbine,
                    _ if age == 0 && order % 9 == 6 => kit.tower,
                    // ตึกสูงอยู่ใจกลาง รอบนอกเป็นตึกเตี้ย
                    _ if era == 7 && order < 26 => pick(&kit.future, s.luck),
                    _ if era >= 6 => pick(&kit.town, s.luck),
                    _ if era == 0 => pick(&kit.hut, s.luck),
                    _ => kit.house[style][era - 1][(s.luck * 2.0) as usize % 2],
                };
                let inward = (cx - s.x).atan2(cy - s.y);
                let yaw = if order == 0 {
                    (h(2) - 0.5) * 0.5
                } else if s.luck > 0.55 {
                    inward + (h(2) - 0.5) * 0.7
                } else {
                    (h(2) - 0.5) * 1.5
                };
                let ground = land.footing(s.x, s.y, 0.2);
                let burnt = if h(3) < ruin * 1.3 { ruin } else { 0.0 };
                let lamps = if age >= 6 { 0.8 } else { 0.35 * h(4) };
                let inst = Inst::new(s.x, ground, s.y, size).yaw(yaw).tint(n.color).burnt(burnt);
                let far = if era >= 6 { kit.far[3] } else { kit.far[2] };
                let inst = inst.extra([0.0, 0.0, lamps, snow]).anim(0.0, h(5));
                self.towns[plot(s.x, s.y)].push(Prop { inst, model, far, hue: n.color, luck: s.luck });
                if model == kit.gantry && w.star.is_none() {
                    let inst = Inst { pos: [s.x, ground + 0.04, s.y], ..inst };
                    self.towns[plot(s.x, s.y)].push(Prop { inst, model: kit.rocket, far, hue: n.color, luck: 1.0 });
                }
                let vent = |dx: f32, dy: f32, high: f32, kind| {
                    let (s0, c0) = yaw.sin_cos();
                    let k = size * SCALE;
                    Vent {
                        x: s.x + (dx * c0 + dy * s0) * k,
                        y: s.y + (dy * c0 - dx * s0) * k,
                        high: ground + high * k,
                        kind,
                    }
                };
                if model == kit.factory[0] {
                    self.vents.extend([vent(1.75, -0.8, 5.6, 2), vent(1.75, 0.25, 4.9, 2)]);
                } else if model == kit.factory[1] {
                    self.vents.push(vent(-1.2, 1.0, 4.7, 2));
                } else if era == 6 && h(6) > 0.5 || (3..6).contains(&era) && h(6) > 0.8 {
                    self.vents.push(vent(-0.7, -0.45, 4.4, 1));
                }
                self.dress(kit, land, s, order, age, winter, n.color, snow, c.id);
            }
        }
    }

    /// ของเล็กๆ ข้างบ้าน
    #[allow(clippy::too_many_arguments)]
    fn dress(
        &mut self,
        kit: &Kit,
        land: &Relief,
        s: &Spot,
        order: usize,
        age: usize,
        winter: bool,
        color: [u8; 3],
        snow: f32,
        city: u32,
    ) {
        let h = |k: i32| hash2(city as u64 * 91 + 3, order as i32, k);
        let green = [kit.oak[0], kit.oak[2], kit.birch, kit.bush[0]];
        for slot in 0..2 {
            let r = h(10 + slot);
            let a = h(20 + slot) * TAU;
            let far = 0.40 + h(30 + slot) * 0.10;
            let (x, y) = (s.x + a.cos() * far, s.y + a.sin() * far);
            if land.depth(x, y) < 0.03 {
                continue;
            }
            let model = if winter && r > 0.88 {
                kit.snowman
            } else {
                match (age, (r * 10.0) as i32) {
                    (0, 0..=1) => kit.campfire,
                    (0, 2..=3) => kit.banner,
                    (0, 4) => kit.rack,
                    (0, 5) => kit.rocks[0],
                    (1..=3, 0) => kit.well,
                    (1..=3, 1..=2) => kit.hay,
                    (1..=3, 3) => kit.fence,
                    (1..=3, 4) => kit.stall[0],
                    (1..=3, 5) => kit.sheep,
                    (4..=5, 0..=1) => kit.stall[order % 2],
                    (4..=5, 2) => kit.well,
                    (4..=5, 3) if order < 9 => kit.fountain,
                    (4..=5, 4) => kit.hay,
                    (6, 0..=2) => kit.lamp[0],
                    (6, 3) => kit.yard,
                    (6, 4) => kit.bench,
                    (6, 5) if order < 9 => kit.fountain,
                    (7, 0..=2) => kit.lamp[1],
                    (7, 3) => kit.car[order % 3],
                    (7, 4) if order < 9 => kit.fountain,
                    (7, 5) => pick(&[kit.alien[0], kit.alien[2], kit.alien[3], kit.alien[4]], h(50 + slot)),
                    (_, 6..=7) => pick(&green, h(50 + slot)),
                    (_, 8) => kit.flowers[order % 3],
                    _ => continue,
                }
            };
            let tree = green.contains(&model) || kit.alien.contains(&model);
            let size = if tree { 0.62 } else { 0.95 };
            let ground = land.ground(x, y);
            let inst = Inst::new(x, ground, y, size).yaw(h(40 + slot) * TAU).tint(color).extra([0.0, 0.0, 0.4, snow]);
            if model == kit.campfire {
                self.vents.push(Vent { x, y, high: ground + 0.06, kind: 0 });
            }
            // ของชิ้นเล็กหายไปเมื่อมองไกล จึงใช้ตัวเองเป็นโมเดลย่อ
            self.towns[plot(x, y)].push(Prop { inst, model, far: model, hue: color, luck: 0.0 });
        }
    }

    /// ปรับธรรมชาติทีละไม่กี่แปลงต่อเฟรม `all` คือทำใหม่ทั้งหมด ต้องเรียกหลัง `build_towns`
    pub fn build_wild(&mut self, w: &World, land: &Relief, kit: &Kit, all: bool) {
        for _ in 0..if all { PLOTS } else { PER_FRAME } {
            let k = self.next;
            self.next = (k + 1) % PLOTS;
            let mut list = std::mem::take(&mut self.wild[k]);
            list.clear();
            let (x0, y0) = (k % WIDE * PLOT, k / WIDE * PLOT);
            for y in y0..y0 + PLOT {
                for x in x0..x0 + PLOT {
                    if !self.built[y * W + x] && w.map.is_land(y * W + x) {
                        grow(&w.map, land, kit, w.life.planet, coldness(w, y * W + x), x, y, &mut list);
                    }
                }
            }
            self.wild[k] = list;
        }
    }

    /// เลือกสิ่งที่มองเห็น พร้อมความละเอียดตามระยะ
    /// `focus` คือจุดที่ต้องไม่มีอะไรบัง เช่นคนที่ตามดูอยู่ และรัศมีที่ต้องโล่งรอบจุดนั้น
    /// `glades` คือจุดที่ต้นไม้ต้องหลบ ให้เห็นสัตว์ที่ซ่อนอยู่ในป่า
    pub fn gather(
        &self,
        cam: &Camera,
        sight: &Frustum,
        land: &Relief,
        focus: Option<(Vec3, f32)>,
        glades: &[(f32, f32)],
        out: &mut Cast,
    ) {
        out.clear();
        let eye = cam.eye();
        let blocks = |at: Vec3, r: f32| {
            focus.is_some_and(|(f, clear)| {
                if (at.x - f.x).hypot(at.z - f.z) < clear {
                    return true;
                }
                let way = f - eye;
                let t = (at - eye).dot(way) / way.length_squared();
                let gap = eye + way * t - at;
                (0.0..0.985).contains(&t) && Vec3::new(gap.x, 0.0, gap.z).length() < r && gap.y < r * 3.4
            })
        };
        let half = PLOT as f32 / 2.0;
        for k in 0..PLOTS {
            if self.wild[k].is_empty() && self.towns[k].is_empty() {
                continue;
            }
            let (x, y) = ((k % WIDE * PLOT) as f32 + half, (k / WIDE * PLOT) as f32 + half);
            let h = land.ground(x, y);
            if !sight.sees(x, h + 0.5, y, half * 1.5 + 0.8, h + 1.6) {
                continue;
            }
            for (list, town) in [(&self.wild[k], false), (&self.towns[k], true)] {
                for p in list {
                    let [px, ph, py] = p.inst.pos;
                    if !town && glades.iter().any(|g| (g.0 - px).hypot((g.1 - py) * 0.6) < 0.85) {
                        continue;
                    }
                    let at = Vec3::new(px, ph - cam.drop(px, py), py);
                    // พิกเซล CSS ต่อช่องตรงนั้น
                    let fine = self.reach / cam.grain((at - eye).length());
                    if fine > if town { 44.0 } else { 52.0 } {
                        let r = if town { 0.34 } else { 0.22 };
                        if sight.sees(px, ph + 0.3, py, 0.9, ph + 2.0) && !blocks(at, r) {
                            // เห็นชิ้นจิ๋วเมื่อคนหนึ่งคนสูงราวสิบห้าพิกเซลขึ้นไป
                            if fine > 100.0 { out.push(p.model, p.inst) } else { out.push_mid(p.model, p.inst) }
                        }
                    } else if fine > if town { 15.0 } else { 17.0 } {
                        if p.far != p.model || fine > 24.0 {
                            out.push_far(p.model, p.inst);
                        }
                    } else if p.far != p.model {
                        // ไกลมาก: ปลูกบางลงแต่ต้นใหญ่ขึ้น ภาพรวมจึงเหมือนเดิม
                        let keep = if town { 1.0 } else { (fine / 11.0).clamp(0.22, 1.0) };
                        if p.luck < keep {
                            let mut i = p.inst.tint(p.hue);
                            i.scale *= keep.powf(-0.42) * if town { (11.0 / fine).clamp(1.0, 1.7) } else { 1.0 };
                            out.push_far(p.far, i);
                        }
                    }
                }
            }
        }
    }

    /// สิ่งที่ขยับทุกเฟรม
    #[allow(clippy::too_many_arguments)]
    pub fn movers(
        &self,
        w: &World,
        cam: &Camera,
        sight: &Frustum,
        land: &Relief,
        (kit, art): (&Kit, &Art),
        time: f32,
        part: f32,
        lifted: Option<Lifted>,
        out: &mut Cast,
        over: &mut Vec<Quad>,
        bright: &mut Vec<Quad>,
    ) {
        let up = |x: f32, y: f32| Vec3::new(x, land.ground(x, y), y);
        let css = cam.zoom / cam.ratio;
        for c in &w.cities {
            let (x, y) = (c.x as f32 + 0.5, c.y as f32 + 0.5);
            let g = up(x, y);
            if !sight.sees(x, g.y, y, 6.0, g.y + 2.0) {
                continue;
            }
            let n = &w.nations[c.nation as usize];
            let depth = (g - cam.eye()).length();
            let grain = cam.grain(depth);
            if grain < 1.0 / 26.0 {
                self.walkers(w, c, land, kit, time, lifted, out);
                self.traffic(w, c, land, kit, time, out);
            }
            if n.capital == c.id && grain < 1.0 / 9.0 {
                let (fx, fy) = (x + 0.62, y + 0.48);
                out.push(
                    kit.flag,
                    Inst::new(fx, land.ground(fx, fy), fy, 1.25).tint(n.color).anim(0.0, c.id as f32 * 0.37),
                );
            }
            let bob = (time * 2.0 + c.id as f32).sin() * 3.0;
            let top = 0.95 + n.age as f32 * 0.09;
            // จดหมายและคำสัญญาลอยข้างๆ คำอธิษฐาน
            let mut icons = vec![];
            if let Some(p) = c.prayer {
                icons.push(match p {
                    Prayer::Rain => 0,
                    Prayer::Heal => 1,
                    Prayer::Save => 2,
                });
            }
            icons.extend(w.life.letters.iter().any(|l| l.city == c.id).then_some(3));
            icons.extend(w.life.deeds.iter().any(|d| d.city == c.id && d.task != Task::Carry).then_some(4));
            let side = cam.right();
            for (k, icon) in icons.iter().enumerate() {
                let big = if *icon > 2 { 46.0 } else { 34.0 } * grain * if css < 12.0 { 0.7 } else { 1.0 };
                let off = (k as f32 - (icons.len() - 1) as f32 / 2.0) * 44.0 * grain;
                let q = Quad::new(art.bubble[*icon], x + side.x * off, y + side.z * off);
                let sink = g.y - land.ground(x + side.x * off, y + side.z * off);
                over.push(q.lift(top + sink + bob * grain).scale(big / 0.8));
            }
        }
        for d in w.life.deeds.iter().filter(|d| d.task == Task::Carry && lifted != Some(Lifted::Child(d.id))) {
            let (x, y) = d.spot;
            let g = up(x, y);
            let big = grown(cam, g, 0.74, 20.0, 9.0);
            let grain = cam.grain((g - cam.eye()).length());
            out.push(
                kit.child,
                Inst::new(x, g.y, y, big)
                    .yaw(cam.yaw)
                    .anim(CHEER, time * 0.9)
                    .tint([246, 190, 70])
                    .extra([0.2, 0.3, 0.0, 0.0]),
            );
            let q = Quad::new(art.bubble[5], x, y).lift(0.13 * big + (time * 2.4).sin() * 3.0 * grain);
            over.push(q.scale(42.0 * grain / 0.8));
            let f = (time * 0.8).fract();
            let ring = Quad::new(art.glow, x, y).lift(0.06 * big).centered().scale(0.35 * big * (0.6 + f));
            bright.push(ring.tint([255, 214, 120]).alpha(0.6 * (1.0 - f)));
        }
        self.wildlife(w, cam, sight, land, (kit, art), time, out, over);
        for f in w.life.foes.iter().filter(|f| lifted != Some(Lifted::Foe(f.id))) {
            let (x, y) = (f.was.0 + (f.x - f.was.0) * part, f.was.1 + (f.y - f.was.1) * part);
            if sight.sees(x, land.ground(x, y) + 1.0, y, 4.0, 5.0) {
                let yaw = if f.x == f.was.0 && f.y == f.was.1 {
                    time * 0.2 + f.id as f32
                } else {
                    (f.x - f.was.0).atan2(f.y - f.was.1)
                };
                let g = up(x, y);
                self.foe(f.kind, f.id, g, yaw, time, cam, land, (kit, art), out, bright);
                // ป้ายเตือนลอยเหนือตัว มองหาเจอแม้อยู่ในป่า
                let grain = cam.grain((g - cam.eye()).length());
                let top = match f.kind {
                    FoeKind::Wolves => 0.75,
                    FoeKind::Vine => 2.1,
                    FoeKind::Saucer => 2.7,
                };
                let hop = (time * 5.0).sin().abs() * 6.0 * grain;
                over.push(Quad::new(art.bubble[6], x, y).lift(top + hop).scale(38.0 * grain / 0.8));
            }
        }
        for u in &w.units {
            let (x, y) = u.place(u.was + (u.at - u.was) * part);
            let g = up(x, y);
            if !sight.sees(x, g.y, y, 1.5, g.y + 1.0) {
                continue;
            }
            let n = &w.nations[u.nation as usize];
            let ahead = u.place(u.at + 0.6);
            let (dx, dy) = (ahead.0 - x, ahead.1 - y);
            let yaw = if dx.hypot(dy) > 0.01 { dx.atan2(dy) } else { u.id as f32 };
            let i = (y as usize).min(H - 1) * W + (x as usize).min(W - 1);
            let base = |px: f32, tall: f32| grown(cam, g, tall, px, 5.0);
            if !w.map.is_land(i) {
                let ship = match n.age {
                    0..=4 => 0,
                    5 => 1,
                    _ => 2,
                };
                let size = base(15.0, 2.0) * 1.1;
                out.push(
                    kit.boat[ship],
                    Inst::new(x, 0.03, y, size).yaw(yaw).tint(n.color).anim(0.0, u.id as f32 * 0.31),
                );
                continue;
            }
            match u.kind {
                UnitKind::Army => {
                    let era = [0, 1, 1, 1, 2, 2, 3, 4][n.age as usize];
                    let size = base(11.0, 1.0);
                    let step = 0.11 * size;
                    let (s, c) = yaw.sin_cos();
                    for k in 0..14 {
                        let h = |s: u64| hash2(s, u.id as i32, k);
                        let (row, col) = ((k / 4) as f32, (k % 4) as f32 - 1.5);
                        let (px, py) = if u.siege {
                            let a = k as f32 / 14.0 * TAU;
                            (x + a.cos() * 1.25, y + a.sin() * 1.1)
                        } else {
                            let (a, b) = ((col + (h(1) - 0.5) * 0.4) * step, -(row + (h(2) - 0.5) * 0.4) * step * 1.3);
                            (x + a * c + b * s, y - a * s + b * c)
                        };
                        let face = if u.siege { (x - px).atan2(y - py) } else { yaw };
                        let pose = if u.siege { WORK } else { WALK };
                        let inst = Inst::new(px, land.ground(px, py), py, size).yaw(face).tint(n.color);
                        let inst = inst.anim(pose, time * 1.4 + h(3)).extra([h(4), h(5), 0.0, 0.0]);
                        if n.age >= 6 && k % 7 == 0 {
                            out.push(kit.tank, inst.anim(0.0, 0.0));
                        } else {
                            out.push(kit.soldier[era], inst);
                        }
                    }
                    out.push(kit.flag, Inst::new(x, g.y, y, size * 0.7).tint(n.color).anim(0.0, u.id as f32 * 0.2));
                }
                UnitKind::Settlers | UnitKind::Caravan => {
                    let cart = match (u.kind, n.age) {
                        (_, 7..) => 3,
                        (_, 6) => 2,
                        (UnitKind::Settlers, _) => 1,
                        _ => 0,
                    };
                    let size = base(14.0, 1.4);
                    let hop = (time * 9.0 + u.id as f32).sin().max(0.0) * 0.006 * size;
                    out.push(
                        kit.wagon[cart],
                        Inst::new(x, g.y + hop, y, size).yaw(yaw).tint(n.color).anim(0.0, time * 0.1),
                    );
                    if u.kind == UnitKind::Settlers {
                        for k in 0..4 {
                            let (a, b) =
                                (((k % 2) as f32 - 0.5) * 0.24 * size, -0.30 * size - (k / 2) as f32 * 0.12 * size);
                            let (s, c) = yaw.sin_cos();
                            let (px, py) = (x + a * c + b * s, y - a * s + b * c);
                            let h = |s: i32| hash2(u.id as u64, k, s);
                            let who = kit.folk[era_dress(n.age as usize)][(k % 2) as usize];
                            let inst = Inst::new(px, land.ground(px, py), py, size).yaw(yaw).tint(n.color);
                            out.push(who, inst.anim(WALK, time * 1.4 + h(1)).extra([h(2), h(3), 0.0, 0.0]));
                        }
                    }
                }
            }
        }
        for (k, b) in w.beasts.iter().enumerate() {
            let (x, y) = (b.was.0 + (b.x - b.was.0) * part, b.was.1 + (b.y - b.was.1) * part);
            let g = up(x, y);
            if !sight.sees(x, g.y + 1.5, y, 4.0, 5.0) {
                continue;
            }
            let k = k as f32;
            let size = grown(cam, g, 7.0, 90.0, 6.0) * 1.9;
            // บินวนเหนือเมือง
            let (a, r) = (time * 0.55 + k * 2.0, 0.75 * size / 1.9);
            let (px, py) = (x + a.cos() * r, y + a.sin() * r);
            let yaw = if b.x == b.was.0 && b.y == b.was.1 { -a } else { (b.x - b.was.0).atan2(b.y - b.was.1) };
            let high = g.y + 0.95 * size.sqrt() + (time * 1.6 + k).sin() * 0.1;
            out.push(kit.dragon, Inst::new(px, high, py, size).yaw(yaw).anim(0.0, time * 0.75 + k * 0.3));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn foe(
        &self,
        kind: FoeKind,
        id: u32,
        g: Vec3,
        yaw: f32,
        time: f32,
        cam: &Camera,
        land: &Relief,
        (kit, art): (&Kit, &Art),
        out: &mut Cast,
        bright: &mut Vec<Quad>,
    ) {
        let (x, y) = (g.x, g.z);
        match kind {
            FoeKind::Wolves => {
                let big = grown(cam, g, 0.9, 15.0, 7.0) * 1.15;
                for k in 0..7 {
                    let h = |s: u64| hash2(s, id as i32, k);
                    let a = time * (0.25 + h(3) * 0.2) + h(1) * TAU;
                    let r = (0.10 + h(2) * 0.30) * big;
                    let (px, py) = (x + a.cos() * r, y + a.sin() * r);
                    let inst = Inst::new(px, land.ground(px, py), py, if k == 0 { 1.3 } else { 1.0 } * big);
                    out.push(kit.wolf, inst.yaw(-a).anim(WALK, time * 1.8 + h(4)));
                }
                let _ = yaw;
            }
            FoeKind::Vine => {
                let big = grown(cam, g, 6.4, 90.0, 5.0);
                for (k, (dx, dy, s)) in [(0.0, 0.0, 2.1), (-0.62, 0.34, 1.1), (0.66, 0.22, 1.35), (0.15, -0.66, 0.95)]
                    .into_iter()
                    .enumerate()
                {
                    let (px, py) = (x + dx * big, y + dy * big);
                    let inst = Inst::new(px, land.ground(px, py), py, s * big).yaw(k as f32 * 1.7 + id as f32);
                    out.push(kit.tentacle, inst.anim(0.0, k as f32 * 0.27));
                }
            }
            FoeKind::Saucer => {
                let big = grown(cam, g, 5.0, 90.0, 6.0) * 2.1;
                let high = 1.45 * big.sqrt() + (time * 2.0).sin() * 0.05;
                out.push(kit.saucer, Inst::new(x, g.y + high, y, big).yaw(time * 0.7));
                // ลำแสงดูดคน
                let top = high - 0.08 * big;
                for k in 0..16 {
                    let f = k as f32 / 15.0;
                    let pulse = 0.55 + 0.25 * (time * 11.0 - f * 7.0).sin();
                    let q = Quad::new(art.glow, x, y).lift(top * (1.0 - f)).centered().scale((0.085 + f * 0.075) * big);
                    bright.push(q.tint([24, 150, 255]).alpha(pulse * 0.62));
                    let core =
                        Quad::new(art.glow, x, y).lift(top * (1.0 - f)).centered().scale((0.04 + f * 0.03) * big);
                    bright.push(core.tint([120, 226, 255]).alpha(0.36));
                }
                let flare = |high: f32, s: f32| Quad::new(art.star, x, y).lift(high).centered().scale(s * big);
                bright.push(flare(0.05, 1.5 + 0.3 * (time * 13.0).sin()).tint([170, 240, 255]).lean(time * 0.8));
                bright.push(flare(0.05, 1.2).tint([120, 220, 255]).lean(-time * 1.1 + 0.6));
                bright.push(flare(top, 1.1 + 0.2 * (time * 17.0).sin()).tint([200, 250, 255]).lean(time * 1.3));
                for k in 0..10 {
                    let t = (time * 0.7 + k as f32 * 0.1).fract();
                    let a = k as f32 * 2.4 + time;
                    let r = 0.12 * big * (1.0 - t * 0.6);
                    let q = Quad::new(art.spark, x + a.cos() * r, y + a.sin() * r).lift(t * top).centered();
                    bright.push(q.scale(0.5 * big).tint([190, 246, 255]));
                }
            }
        }
    }

    /// ฝูงนก กวาง และวาฬ ตำแหน่งมาจากเวลาอย่างเดียว
    #[allow(clippy::too_many_arguments)]
    fn wildlife(
        &self,
        w: &World,
        cam: &Camera,
        sight: &Frustum,
        land: &Relief,
        (kit, art): (&Kit, &Art),
        time: f32,
        out: &mut Cast,
        over: &mut Vec<Quad>,
    ) {
        let css = cam.zoom / cam.ratio;
        if css < 7.0 {
            return;
        }
        for k in 0..14 {
            let clock = time / 60.0 + k as f32 * 0.37;
            let trip = clock.floor() as i32;
            let h = |s: i32| hash2(400 + k as u64, trip, s);
            let right = h(1) > 0.5;
            let along = if right { clock.fract() } else { 1.0 - clock.fract() };
            let (x, y) =
                (along * (W as f32 + 30.0) - 15.0, h(2) * H as f32 + (clock.fract() * 5.0 + h(3) * 6.0).sin() * 6.0);
            if !sight.sees(x, 2.4, y, 3.0, 4.0) {
                continue;
            }
            let g = Vec3::new(x, 2.0, y);
            let size = grown(cam, g, 1.4, 14.0, 6.0) * 0.8;
            for b in -3..=3i32 {
                let back = b.abs() as f32 * 0.17 * size * if right { -1.0 } else { 1.0 };
                let (bx, by) = (x + back, y + b as f32 * 0.15 * size);
                let high = 1.7 + h(4) + land.ground(x, y) * 0.8;
                let inst = Inst::new(bx, high, by, size).yaw(if right { PI / 2.0 } else { -PI / 2.0 });
                out.push(kit.bird, inst.anim(0.0, time * 1.5 + b as f32 * 0.13));
            }
        }
        if css > 26.0 {
            // กวางเล็มหญ้าใกล้จุดที่มอง
            let (cx, cy) = (cam.x as i32 / 4, cam.y as i32 / 4);
            for gy in cy - 3..=cy + 3 {
                for gx in cx - 3..=cx + 3 {
                    let h = |s: i32| hash2(612, gx * 31 + s, gy);
                    if h(1) > 0.34 {
                        continue;
                    }
                    for k in 0..3 {
                        let q = |s: i32| hash2(613 + k, gx * 57 + s, gy);
                        let clock = time * 0.05 + q(1) * 9.0;
                        let leg = clock.floor() as i32;
                        let goal = |l: i32| {
                            let r = |s: i32| hash2(620 + k, gx * 91 + l, gy * 7 + s);
                            (
                                (gx as f32 + 0.5) * 4.0 + (h(2) + r(1) - 1.0) * 2.2,
                                (gy as f32 + 0.5) * 4.0 + (h(3) + r(2) - 1.0) * 2.2,
                            )
                        };
                        let (a, b) = (goal(leg), goal(leg + 1));
                        let f = (clock.fract() * 2.5).min(1.0);
                        let (x, y) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                        let Some(i) = w.map.idx(x.floor() as i32, y.floor() as i32) else { continue };
                        let fit =
                            matches!(w.map.biome[i], Biome::Grass | Biome::Savanna | Biome::Forest | Biome::Taiga);
                        if !fit
                            || self.built[i]
                            || land.depth(x, y) < 0.05
                            || !sight.sees(x, land.ground(x, y), y, 0.5, 1.0)
                        {
                            continue;
                        }
                        let inst = Inst::new(x, land.ground(x, y), y, 0.95).yaw((b.0 - a.0).atan2(b.1 - a.1));
                        out.push(kit.deer, inst.anim(if f < 1.0 { WALK } else { IDLE }, time * 0.9 + q(4)));
                    }
                }
            }
        }
        if w.life.planet == Planet::Lava {
            return;
        }
        for k in 0..60 {
            let clock = time / 9.0 + k as f32 * 0.618;
            let (turn, f) = (clock.floor() as i32, clock.fract());
            let h = |s: i32| hash2(500 + k as u64, turn, s);
            let (x, y) = (h(1) * W as f32, h(2) * H as f32);
            if f > 0.6 || land.depth(x, y) > -0.45 || !sight.sees(x, 0.0, y, 2.0, 1.0) {
                continue;
            }
            let yaw = h(3) * TAU;
            let size = grown(cam, Vec3::new(x, 0.0, y), 4.0, 34.0, 5.0) * 0.95;
            let swim = (f - 0.3) * 1.6 * size;
            let (px, py) = (x + yaw.sin() * swim, y + yaw.cos() * swim);
            let rise = ((f / 0.6 * PI).sin() * 0.20 - 0.18) * size;
            out.push(kit.whale, Inst::new(px, rise, py, size).yaw(yaw));
            if (0.18..0.42).contains(&f) {
                let (bx, by) = (px + yaw.sin() * 0.16 * size, py + yaw.cos() * 0.16 * size);
                for d in 0..9 {
                    let t = (time * 1.3 + d as f32 * 0.11).fract();
                    let side = (d as f32 - 4.0) * 0.03 * t * size;
                    let spray = Quad::new(art.puff, bx + side, by).centered();
                    let high = rise + 0.15 * size + t * (1.0 - t) * 1.5 * size;
                    over.push(spray.lift(high).scale(0.12 * size).tint([236, 248, 255]).alpha(0.75));
                }
            }
        }
    }

    /// ของที่มือเทพถือ ห้อยใต้มือและแกว่งตามแรงเหวี่ยง หรือกำลังลอยอยู่เองที่ความสูง `high`
    #[allow(clippy::too_many_arguments)]
    pub fn carried(
        &self,
        w: &World,
        what: Lifted,
        (x, y): (f32, f32),
        (swing, high): (f32, Option<f32>),
        time: f32,
        cam: &Camera,
        land: &Relief,
        (kit, art): (&Kit, &Art),
        out: &mut Cast,
        bright: &mut Vec<Quad>,
    ) {
        let g = Vec3::new(x, land.ground(x, y), y);
        let big = grown(cam, g, 1.0, 46.0, 40.0);
        let unit = big * SCALE;
        let side = cam.right();
        let lift = high.unwrap_or(0.35 * unit);
        let base = |dx: f32, dy: f32| {
            let off = side * (dx - swing * 0.25) * unit;
            Inst::new(x + off.x, g.y + lift + dy * unit, y + off.z, big).yaw(cam.yaw + swing * 0.6)
        };
        match what {
            Lifted::Folk(city, k) => {
                let Some(c) = w.city(city) else { return };
                let n = &w.nations[c.nation as usize];
                let looks = folk::person(w, c, k).looks;
                let who = kit.folk[era_dress(n.age as usize)][(looks[2] > 0.5) as usize];
                out.push(
                    who,
                    base(0.0, 0.0).tint(n.color).anim(FLAIL, time * 1.4).extra([looks[0], looks[1], 0.0, 0.0]),
                );
            }
            Lifted::Child(_) => {
                out.push(kit.child, base(0.0, 0.0).tint([246, 190, 70]).anim(CHEER, time).extra([0.2, 0.3, 0.0, 0.0]));
            }
            Lifted::Foe(_) => {
                for k in 0..3 {
                    let i = base((k as f32 - 1.0) * 0.75, (k % 2) as f32 * 0.3).anim(WALK, time * 2.6 + k as f32 * 0.3);
                    out.push(kit.wolf, i.yaw(cam.yaw + 1.2 + k as f32 * 0.9));
                }
            }
        }
        if high.is_some() {
            return;
        }
        let halo = Quad::new(art.glow, x, y).lift(0.9 * unit).centered().scale(1.0 * unit);
        bright.push(halo.tint([255, 214, 120]).alpha(0.5));
        let mut hand = Inst::new(x, g.y + 1.32 * unit, y, big * 1.05).yaw(cam.yaw + swing * 0.3);
        hand.pos[1] += (time * 2.6).sin() * 0.03 * unit;
        out.push(kit.hand, hand);
    }

    /// จดหมายที่ลอยอยู่ใต้จุดนี้บนจอ
    pub fn letter_at(&self, w: &World, cam: &Camera, land: &Relief, sx: f32, sy: f32) -> Option<u32> {
        w.life.letters.iter().find_map(|l| {
            let c = w.city(l.city)?;
            let (x, y) = (c.x as f32 + 0.5, c.y as f32 + 0.5);
            let top = 0.95 + w.nations[c.nation as usize].age as f32 * 0.09;
            let p = Vec3::new(x, land.ground(x, y) + top, y);
            let (px, py, _) = cam.project(p).filter(|_| cam.sees(p))?;
            let more = c.prayer.is_some() as i32 as f32
                - w.life.deeds.iter().any(|d| d.city == c.id && d.task != Task::Carry) as i32 as f32;
            let (dx, dy) = ((sx - px) / cam.ratio - more * 22.0, (sy - py) / cam.ratio + 23.0);
            (dx.abs() < 28.0 && dy.abs() < 30.0).then_some(l.id)
        })
    }

    /// คนที่ใกล้จุดนี้บนจอที่สุด ใช้ตอนแตะหรือหยิบ ระยะเป็นพิกเซล CSS
    #[allow(clippy::too_many_arguments)]
    pub fn walker_at(
        &self,
        w: &World,
        cam: &Camera,
        land: &Relief,
        (sx, sy): (f32, f32),
        near: (f32, f32),
        reach: f32,
        time: f32,
    ) -> Option<(u32, i32)> {
        let mut best = (reach, None);
        for c in w.cities.iter().filter(|c| (c.x as f32 - near.0).hypot(c.y as f32 - near.1) < 14.0) {
            for k in 0..self.crowd(c) {
                let Some(s) = self.stroll(w, c, k, time) else { continue };
                let p = Vec3::new(s.x, land.ground(s.x, s.y) + 0.08, s.y);
                let Some((px, py, _)) = cam.project(p) else { continue };
                let d = (px - sx).hypot(py - sy) / cam.ratio;
                if d < best.0 {
                    best = (d, Some((c.id, k)));
                }
            }
        }
        best.1
    }

    fn crowd(&self, c: &City) -> i32 {
        folk::count(self.spots.get(&c.id).map_or(0, |s| town::size(c.pop).min(s.len())))
    }

    /// ชาวเมืองเดินไปมาระหว่างอาคาร ตำแหน่งคำนวณจากเวลาโดยตรง ไม่ต้องเก็บสถานะ
    pub fn stroll(&self, w: &World, c: &City, k: i32, time: f32) -> Option<Stroll> {
        let spots = self.spots.get(&c.id).filter(|s| !s.is_empty())?;
        let used = town::size(c.pop).min(spots.len());
        let farms = w.nations[c.nation as usize].age >= 1;
        let h = |s: i32| hash2(c.id as u64 * 31 + 5, k, s);
        let clock = time * (0.07 + h(1) * 0.05) + h(2) * 40.0;
        let leg = clock.floor() as i32;
        // หยุดยืนหน้าบ้าน ไม่ใช่กลางบ้าน
        let goal = |leg: i32| {
            let r = |s: i32| hash2(c.id as u64 + 77, k * 13 + s, leg);
            let s = spots[(r(0) * used as f32) as usize % used];
            let a = r(1) * TAU;
            (s.x + a.cos() * 0.46, s.y + a.sin() * 0.46)
        };
        let (a, b) = (goal(leg), goal(leg + 1));
        let f = (clock.fract() * 1.35).min(1.0);
        let (x, y) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
        let i = (y.max(0.0) as usize).min(H - 1) * W + (x.max(0.0) as usize).min(W - 1);
        let yaw = (b.0 - a.0).atan2(b.1 - a.1);
        w.map.is_land(i).then_some(Stroll { x, y, yaw, moving: f < 1.0, tool: farms && h(4) > 0.68 })
    }

    #[allow(clippy::too_many_arguments)]
    fn walkers(
        &self,
        w: &World,
        c: &City,
        land: &Relief,
        kit: &Kit,
        time: f32,
        lifted: Option<Lifted>,
        out: &mut Cast,
    ) {
        let n = &w.nations[c.nation as usize];
        let dress = era_dress(n.age as usize);
        for k in 0..self.crowd(c) {
            if lifted == Some(Lifted::Folk(c.id, k)) {
                continue;
            }
            let Some(s) = self.stroll(w, c, k, time) else { continue };
            let looks = folk::person(w, c, k).looks;
            let who = kit.folk[dress][if s.tool { 2 } else { (looks[2] > 0.5) as usize }];
            let pose = match (s.moving, s.tool) {
                (true, _) => WALK,
                (_, true) => WORK,
                _ if c.love > 0.6 && looks[3] > 0.6 => CHEER,
                _ => IDLE,
            };
            let pace = if pose == WALK { 1.35 } else { 0.7 };
            let inst = Inst::new(s.x, land.ground(s.x, s.y), s.y, 0.94 + looks[3] * 0.12).yaw(s.yaw).tint(n.color);
            out.push(who, inst.anim(pose, time * pace + looks[1]).extra([looks[0], looks[1], 0.0, 0.0]));
        }
    }

    /// บอลลูนยุคอุตสาหกรรมและรถลอยยุคอวกาศ
    fn traffic(&self, w: &World, c: &City, land: &Relief, kit: &Kit, time: f32, out: &mut Cast) {
        let n = &w.nations[c.nation as usize];
        let (cx, cy) = (c.x as f32 + 0.5, c.y as f32 + 0.5);
        let size = town::size(c.pop).min(MOST) as f32;
        let h = |k: i32, s: i32| hash2(c.id as u64 + 811, k, s);
        if n.age == 6 {
            for k in 0..2 {
                let a = time * 0.03 + h(k, 1) * TAU;
                let r = 1.2 + h(k, 2) * 2.4;
                let (x, y) = (cx + a.cos() * r, cy + a.sin() * r);
                let inst = Inst::new(x, land.ground(x, y) + 1.25 + h(k, 3) * 0.7, y, 1.25).tint(n.color);
                out.push(kit.balloon, inst.anim(0.0, h(k, 4)).yaw(a));
            }
        }
        if n.age == 7 {
            for k in 0..(size / 5.0) as i32 {
                let turn = if k % 2 == 0 { 1.0 } else { -1.0 };
                let r = 0.9 + h(k, 2) * (size.sqrt() * 0.52);
                let a = turn * time * (0.55 / r) + h(k, 1) * TAU;
                let (x, y) = (cx + a.cos() * r, cy + a.sin() * r);
                let high = land.ground(x, y) + if k % 3 == 0 { 0.06 } else { 0.45 + h(k, 3) * 0.7 };
                let inst = Inst::new(x, high, y, 1.0).yaw(-a + if turn > 0.0 { 0.0 } else { PI });
                out.push(kit.car[(k % 3) as usize], inst.anim(0.0, h(k, 4)));
            }
        }
    }
}

/// ชุดของคนแต่ละยุค
fn era_dress(age: usize) -> usize {
    [0, 1, 1, 1, 2, 2, 3, 4][age]
}

/// หิมะที่เกาะค้างตามภูมิอากาศ 0..1
fn coldness(w: &World, i: usize) -> f32 {
    let t = w.map.warmth(i);
    match w.life.planet {
        Planet::Lava => 0.0,
        Planet::Ice => ((0.52 - t) * 5.0).clamp(0.0, 0.95),
        _ if w.map.biome[i] == Biome::Snow => 0.95,
        _ => ((0.27 - t) * 8.0).clamp(0.0, 0.8),
    }
}

/// สิ่งที่ขึ้นเองในช่องหนึ่ง
#[allow(clippy::too_many_arguments)]
fn grow(map: &Map, land: &Relief, kit: &Kit, planet: Planet, snow: f32, x: usize, y: usize, out: &mut Vec<Prop>) {
    let i = y * W + x;
    let r = |k: u64| hash2(900 + k, x as i32, y as i32);
    let (fx, fy) = (x as f32, y as f32);
    let mut put = |model: Id, far: Id, hue: [u8; 3], (px, py): (f32, f32), size: f32, luck: f32| {
        let h = land.depth(px, py);
        if h > 0.035 {
            let inst = Inst::new(px, h, py, size).yaw(luck * 31.0).extra([0.0, 0.0, 0.0, snow]);
            out.push(Prop { inst, model, far, hue, luck });
        }
    };
    let biome = map.biome[i];
    let [round, cone, ..] = kit.far;
    let grey = [168, 162, 154];
    if biome == Biome::Mountain {
        if r(1) > 0.72 {
            put(pick(&kit.rocks, r(2)), round, grey, (fx + r(3), fy + r(4)), 1.0 + r(5) * 1.3, r(6));
        }
        return;
    }
    if map.res[i] != Res::None {
        let ore = kit.ore[map.res[i] as usize - 1];
        put(ore, ore, grey, (fx + 0.5, fy + 0.5), 1.15, 0.0);
    }
    if map.land_use[i] == 0 {
        let odds = match biome {
            Biome::Hill => 0.20,
            Biome::Tundra | Biome::Desert => 0.10,
            _ => 0.045,
        };
        if r(7) < odds {
            let model = match (biome, planet) {
                (Biome::Desert, _) if r(8) > 0.6 => kit.pillars,
                (Biome::Desert, _) => kit.red_rocks,
                _ => pick(&kit.rocks, r(8)),
            };
            let hue = if biome == Biome::Desert { [226, 142, 76] } else { grey };
            put(model, round, hue, (fx + r(9), fy + r(10)), 0.6 + r(11) * 0.8, r(12));
        }
        if matches!(biome, Biome::Grass | Biome::Forest | Biome::Hill)
            && snow < 0.3
            && r(13) > 0.62
            && planet != Planet::Lava
        {
            let model = if r(14) > 0.35 { pick(&kit.flowers, r(15)) } else { pick(&kit.bush, r(15)) };
            put(model, model, [0; 3], (fx + r(16), fy + r(17)), 0.9 + r(18) * 0.5, 0.0);
        }
    }
    let wood = map.wood[i] as f32 / 255.0 * 3.6;
    for t in 0..(wood + r(6)) as i32 {
        let h = |k: i32| hash2(1700 + k as u64, i as i32, t);
        let mut size = 0.80 + h(5) * 0.42;
        let warm = map.warmth(i);
        let (model, far, hue): (Id, Id, [u8; 3]) = match (planet, biome) {
            (Planet::Lava, Biome::Desert) => (kit.red_rocks, round, [120, 70, 60]),
            (Planet::Lava, _) => (pick(&kit.ember, h(3)), round, [206, 88, 46]),
            (Planet::Ice, b) if b != Biome::Forest || h(4) > 0.5 => {
                let k = pick(&[0usize, 0, 1, 1, 5, 2, 3, 4], h(3));
                let hue =
                    [[40, 160, 140], [96, 140, 214], [240, 92, 124], [250, 150, 60], [190, 130, 70], [226, 132, 52]][k];
                (kit.alien[k], if matches!(k, 2..=3) { round } else { cone }, hue)
            }
            (Planet::Ocean, b) if b != Biome::Taiga && h(4) > 0.45 => (pick(&kit.palm, h(3)), round, [88, 160, 60]),
            (_, Biome::Taiga | Biome::Tundra | Biome::Snow | Biome::Hill) => {
                (pick(&kit.pine, h(3)), cone, [56, 136, 76])
            }
            (_, Biome::Jungle) => (pick(&kit.jungle, h(3)), round, [66, 154, 56]),
            (_, Biome::Savanna) => (pick(&kit.acacia, h(3)), round, [146, 160, 62]),
            (_, Biome::Desert) => (pick(&kit.cactus, h(3)), cone, [86, 142, 78]),
            (_, Biome::Grass) if h(4) > 0.62 => {
                size *= 1.1;
                (pick(&kit.bush, h(3)), round, [104, 164, 56])
            }
            (_, _) if warm < 0.5 && h(4) > 0.5 => (pick(&kit.pine, h(3)), cone, [62, 142, 74]),
            (_, _) if h(4) < 0.09 => (kit.birch, round, [170, 180, 66]),
            _ => (
                pick(&kit.oak, h(3)),
                round,
                pick(&[[104, 168, 52], [82, 148, 50], [128, 182, 58], [92, 156, 66]], h(3)),
            ),
        };
        put(model, far, hue, (fx + h(1), fy + h(2)), size, h(7));
    }
}
