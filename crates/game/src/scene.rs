//! แปลงสถานะโลกเป็นรายการภาพ: ธรรมชาติ เมือง ผู้คน และหน่วยที่เดินทาง

use crate::gl::Quad;
use gw_view::Camera;
use gw_view::art::Art;
use gw_view::folk;
use gw_view::town::{self, Spot};
use gw_world::map::{Biome, H, Res, W};
use gw_world::rng::hash2;
use gw_world::{City, FoeKind, Planet, Prayer, SeasonKind, Task, UnitKind, World};
use std::collections::HashMap;

/// อาคารมากสุดต่อเมือง
const MOST: usize = 72;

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
    frame: usize,
    tool: bool,
    left: bool,
}

pub struct Scene {
    pub art: Art,
    spots: HashMap<u32, Vec<Spot>>,
    shape: u32,
    built: Vec<bool>,
}

impl Scene {
    pub fn new() -> Scene {
        Scene { art: Art::paint(), spots: HashMap::new(), shape: u32::MAX, built: vec![false; W * H] }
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

    pub fn towns(&mut self, w: &World, out: &mut Vec<Quad>, shadows: &mut Vec<Quad>) {
        out.clear();
        shadows.clear();
        self.refresh_spots(w);
        self.built.fill(false);
        let winter = w.season() == Some(SeasonKind::Winter);
        for c in &w.cities {
            let n = &w.nations[c.nation as usize];
            let age = n.age as usize;
            let count = town::size(c.pop).min(MOST);
            let capital = n.capital == c.id;
            for (order, s) in self.spots[&c.id].iter().take(count).enumerate() {
                self.built[s.y as usize * W + s.x as usize] = true;
                if winter && s.luck > 0.88 {
                    out.push(Quad::new(self.art.snowman, s.x + 0.42, s.y + 0.34).scale(0.55));
                }
                // เมืองหลวงที่รักหรือกลัวเทพมากพอจะสร้างรูปปั้น
                if order == 5 && capital && (c.love > 0.55 || c.fear > 0.4) {
                    let kind = (c.fear > c.love) as usize;
                    out.push(Quad::new(self.art.statue[kind], s.x, s.y + 0.2).scale(0.8));
                    continue;
                }
                let pick = (s.luck * 3.99) as usize;
                // เมืองเปลี่ยนยุคทีละหลัง ชานเมืองยังเป็นบ้านแบบเก่า
                let style = if order > count * 2 / 3 && s.luck > 0.45 { age.saturating_sub(1) } else { age };
                let (sprite, scale) = match order {
                    0 if capital => (self.art.hall[age], 0.78),
                    0 => (self.art.hall[age], 0.56),
                    3 if c.faith.is_some() => (self.art.temple[[0, 0, 1, 1, 2, 2, 2, 2][age]], 0.62),
                    9 if capital && age == 7 => (self.art.gantry, 0.62),
                    _ if age == 6 && order % 9 == 5 => (self.art.factory[order % 2], 0.5),
                    _ if (age == 4 || age == 5) && order % 13 == 7 => (self.art.windmill, 0.6),
                    // ตึกสูงอยู่ใจกลาง รอบนอกเป็นตึกเตี้ย
                    _ if age == 7 && order > 14 => (self.art.house[6][pick], 0.52),
                    _ => (self.art.house[style][pick], if style == 7 { 0.56 } else { 0.6 }),
                };
                out.push(Quad::new(sprite, s.x, s.y + 0.12).scale(scale).tint(n.color));
                let width = sprite.w as f32 / 16.0 * scale * 1.15;
                shadows.push(
                    Quad::new(self.art.shadow, s.x + 0.07, s.y + 0.2).scale(width).tint([20, 22, 30]).alpha(0.32),
                );
            }
        }
    }

    /// เรียกหลัง `towns` เพื่อไม่ให้ต้นไม้ขึ้นกลางบ้าน
    pub fn nature(&self, w: &World, out: &mut Vec<Quad>) {
        out.clear();
        let (map, art) = (&w.map, &self.art);
        let winter = w.season() == Some(SeasonKind::Winter);
        let icy = w.life.planet == Planet::Ice;
        for y in 0..H {
            for x in 0..W {
                let i = y * W + x;
                if !map.is_land(i) || self.built[i] {
                    continue;
                }
                let r = |k: u64| hash2(900 + k, x as i32, y as i32);
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                let white = winter || (icy && map.warmth(i) < 0.44);
                let (oak, pine, jungle, acacia, hill) = if white {
                    (&art.snow_oak, &art.snow_pine, &art.snow_jungle, &art.snow_acacia, &art.snow_hill)
                } else {
                    (&art.oak, &art.pine, &art.jungle, &art.acacia, &art.hill)
                };
                match map.biome[i] {
                    Biome::Mountain if r(1) > 0.5 => {
                        let snow = white || map.warmth(i) < 0.34 || map.elev[i] > 0.9;
                        let k = (r(2) * 3.99) as usize;
                        let s = if snow { art.snow_mountain[k] } else { art.mountain[k] };
                        let q = Quad::new(s, cx + r(3) * 0.5 - 0.25, cy + r(4) * 0.4 + 0.2);
                        out.push(q.scale(0.85 + r(5) * 0.45));
                        continue;
                    }
                    Biome::Mountain => continue,
                    Biome::Hill if r(1) > 0.62 && map.land_use[i] == 0 => {
                        out.push(Quad::new(hill[(r(2) * 2.99) as usize], cx, cy + 0.2).scale(0.8 + r(3) * 0.4));
                    }
                    _ => {}
                }
                if map.res[i] != Res::None {
                    out.push(Quad::new(art.ore[map.res[i] as usize - 1], cx, cy + 0.25).scale(0.8));
                }
                let wood = map.wood[i] as f32 / 255.0 * 3.6;
                let count = (wood + r(6)) as i32;
                for t in 0..count {
                    let h = |k: i32| hash2(1700 + k as u64, i as i32, t);
                    let pick = |n: usize| ((h(3) * n as f32) as usize).min(n - 1);
                    let s = match map.biome[i] {
                        Biome::Taiga | Biome::Tundra | Biome::Hill => pine[pick(3)],
                        Biome::Jungle => jungle[pick(3)],
                        Biome::Savanna => acacia[pick(2)],
                        Biome::Desert => art.cactus[pick(2)],
                        Biome::Grass if h(4) > 0.55 => art.bush[pick(2)],
                        _ if map.warmth(i) < 0.5 && h(4) > 0.5 => pine[pick(3)],
                        _ => oak[pick(4)],
                    };
                    let q = Quad::new(s, x as f32 + h(1), y as f32 + h(2)).scale(0.62 + h(5) * 0.26);
                    out.push(q.sway(0.5).flip(h(6) > 0.5));
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn people(
        &self,
        w: &World,
        cam: &Camera,
        time: f32,
        part: f32,
        lifted: Option<Lifted>,
        out: &mut Vec<Quad>,
        over: &mut Vec<Quad>,
    ) {
        let (x0, y0) = cam.to_world(0.0, 0.0);
        let (x1, y1) = cam.to_world(cam.width, cam.height);
        let seen = |x: f32, y: f32, pad: f32| x > x0 - pad && x < x1 + pad && y > y0 - pad && y < y1 + pad;
        let close = cam.zoom > 15.0;
        let big = (13.0 / cam.zoom).clamp(1.0, 2.0);
        for c in w.cities.iter().filter(|c| seen(c.x as f32, c.y as f32, 6.0)) {
            let n = &w.nations[c.nation as usize];
            if close {
                self.walkers(w, c, n.color, time, lifted, out);
            }
            if n.capital == c.id {
                let frame = (time * 3.0 + c.id as f32) as usize % 2;
                let q = Quad::new(self.art.flag[frame], c.x as f32 + 1.0, c.y as f32 + 0.45);
                out.push(q.scale(0.75 * big).tint(n.color));
            }
            let bob = (time * 2.0 + c.id as f32).sin() * 0.08;
            let top = 1.5 + n.age as f32 * 0.16;
            if let Some(p) = c.prayer {
                let icon = match p {
                    Prayer::Rain => 0,
                    Prayer::Heal => 1,
                    Prayer::Save => 2,
                };
                let q = Quad::new(self.art.bubble[icon], c.x as f32 + 0.5, c.y as f32 + 0.5);
                over.push(q.lift(top * big.min(1.4) + bob).scale((26.0 / cam.zoom).clamp(0.8, 3.2)));
            }
            // จดหมายและคำสัญญาลอยข้างๆ คำอธิษฐาน
            let wrote = w.life.letters.iter().any(|l| l.city == c.id);
            let waits = w.life.deeds.iter().any(|d| d.city == c.id && d.task != Task::Carry);
            for (k, icon) in [(wrote, 3), (waits, 4)].into_iter().filter(|m| m.0).map(|m| m.1).enumerate() {
                let size = (30.0 / cam.zoom).clamp(0.9, 3.8);
                let side = if c.prayer.is_some() { 1.0 } else { 0.0 } + k as f32;
                let q = Quad::new(self.art.bubble[icon], c.x as f32 + 0.5 + side * size * 0.85, c.y as f32 + 0.5);
                over.push(q.lift(top * big.min(1.4) + bob * 1.6 + 0.1).scale(size));
            }
        }
        for d in w.life.deeds.iter().filter(|d| d.task == Task::Carry && lifted != Some(Lifted::Child(d.id))) {
            let (x, y) = d.spot;
            let hop = (time * 6.0).sin().abs() * 0.16;
            out.push(Quad::new(self.art.child[(time * 4.0) as usize % 2], x, y).scale(1.1 * big).lift(hop));
            let size = (30.0 / cam.zoom).clamp(0.9, 3.8);
            let q = Quad::new(self.art.bubble[5], x, y).lift(0.8 * big + (time * 2.4).sin() * 0.1);
            over.push(q.scale(size));
            let ring = 1.6 * big * (1.0 + (time * 1.6).fract());
            let glow = Quad::new(self.art.glow, x, y).centered().sway(1.0).scale(ring);
            over.push(glow.tint([255, 226, 140]).alpha(0.5 * (1.0 - (time * 1.6).fract())));
        }
        self.wildlife(w, cam, time, over, &seen);
        for f in w.life.foes.iter().filter(|f| lifted != Some(Lifted::Foe(f.id))) {
            let (x, y) = (f.was.0 + (f.x - f.was.0) * part, f.was.1 + (f.y - f.was.1) * part);
            if seen(x, y, 5.0) {
                self.foe(f.kind, f.id, (x, y), f.x < f.was.0, time, cam.zoom, out, over);
            }
        }
        for u in &w.units {
            let (x, y) = u.place(u.was + (u.at - u.was) * part);
            if !seen(x, y, 2.0) {
                continue;
            }
            let n = &w.nations[u.nation as usize];
            let ahead = u.place(u.at + 0.6);
            let left = ahead.0 < x - 0.01;
            let i = y as usize * W + x as usize;
            let afloat = !w.map.is_land(i);
            let frame = (time * 5.0 + u.id as f32) as usize % 2;
            let vessel = match n.age {
                0..=4 => 0,
                5 => 1,
                _ => 2,
            };
            if afloat {
                let bob = (time * 2.0 + u.id as f32).sin() * 0.03;
                out.push(
                    Quad::new(self.art.boat[vessel], x, y + 0.2).lift(bob).scale(0.9 * big).tint(n.color).flip(left),
                );
                continue;
            }
            match u.kind {
                UnitKind::Army => {
                    let era = if n.age >= 6 { 2 } else { (n.age >= 2) as usize };
                    let count = if era == 2 { 3 } else { 6 };
                    for k in 0..count {
                        let h = |s: u64| hash2(s, u.id as i32, k);
                        let spread = if u.siege { 1.5 } else { 0.9 };
                        let q = Quad::new(
                            self.art.soldier[era][(frame + k as usize) % 2],
                            x + (h(1) - 0.5) * spread,
                            y + (h(2) - 0.5) * spread * 0.8 + 0.2,
                        );
                        out.push(q.scale(0.8 * big).tint(n.color).flip(left));
                    }
                    let q = Quad::new(self.art.flag[frame], x, y + 0.1);
                    out.push(q.scale(0.7 * big).tint(n.color));
                }
                UnitKind::Settlers | UnitKind::Caravan => {
                    let cart = match (u.kind, n.age) {
                        (_, 6..) => 2,
                        (UnitKind::Settlers, _) => 1,
                        _ => 0,
                    };
                    let hop = (time * 9.0 + u.id as f32).sin().max(0.0) * 0.03;
                    let q = Quad::new(self.art.wagon[cart], x, y + 0.2).lift(hop);
                    // ภาพเกวียนหันขวาอยู่แล้ว
                    out.push(q.scale(0.75 * big).tint(n.color).flip(left));
                }
            }
        }
        for (k, b) in w.beasts.iter().enumerate() {
            let (x, y) = (b.was.0 + (b.x - b.was.0) * part, b.was.1 + (b.y - b.was.1) * part);
            if !seen(x, y, 6.0) {
                continue;
            }
            let beat = time * 2.6 + k as f32 * 0.7;
            let size = 1.5 * (20.0 / cam.zoom).clamp(1.0, 2.6);
            let high = 1.5 + (beat * std::f32::consts::TAU).sin() * 0.12;
            let shadow = Quad::new(self.art.shadow, x, y + 0.3).centered().scale(size * 1.3);
            over.push(shadow.tint([20, 22, 30]).alpha(0.35));
            // อยู่กับที่จะหันไปมา
            let left = if b.x == b.was.0 { (time * 0.4 + k as f32).sin() < 0.0 } else { b.x < b.was.0 };
            let q = Quad::new(self.art.dragon[(beat.fract() > 0.5) as usize], x, y);
            over.push(q.lift(high).centered().scale(size).flip(left));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn foe(
        &self,
        kind: FoeKind,
        id: u32,
        (x, y): (f32, f32),
        left: bool,
        time: f32,
        zoom: f32,
        out: &mut Vec<Quad>,
        over: &mut Vec<Quad>,
    ) {
        let big = (18.0 / zoom).clamp(1.0, 2.6);
        match kind {
            FoeKind::Wolves => {
                for k in 0..7 {
                    let h = |s: u64| hash2(s, id as i32, k);
                    let (dx, dy) = ((h(1) - 0.5) * 2.2 * big, (h(2) - 0.5) * 1.5 * big);
                    let (roam, frame) =
                        ((time * 0.8 + h(3) * 6.0).sin() * 0.25, (time * 7.0 + h(4) * 2.0) as usize % 2);
                    let hop = (time * 14.0 + h(3) * 6.0).sin().max(0.0) * 0.05;
                    let q = Quad::new(self.art.wolf[frame], x + dx + roam, y + dy).lift(hop);
                    out.push(q.scale(if k == 0 { 0.95 } else { 0.72 } * big).flip(left));
                }
            }
            FoeKind::Vine => {
                let wave = ((time * 1.7 + id as f32).sin() * 1.49 + 1.5) as usize;
                let shadow = Quad::new(self.art.shadow, x, y).centered().scale(1.6 * big);
                over.push(shadow.tint([30, 18, 34]).alpha(0.35));
                out.push(Quad::new(self.art.vine[wave.min(2)], x, y + 0.3).scale(0.95 * big).sway(1.0));
                for (k, (dx, dy, s)) in [(-1.2, 0.5, 0.45), (1.3, 0.3, 0.55)].into_iter().enumerate() {
                    let wave = ((time * 2.1 + k as f32 * 2.0).sin() * 1.49 + 1.5) as usize;
                    let q = Quad::new(self.art.vine[wave.min(2)], x + dx * big, y + dy * big);
                    out.push(q.scale(s * big).flip(k == 0));
                }
            }
            FoeKind::Saucer => {
                let high = 2.3 * big.sqrt() + (time * 2.0).sin() * 0.14;
                let shadow = Quad::new(self.art.shadow, x, y + 0.2).centered().scale(1.5 * big);
                over.push(shadow.tint([20, 22, 30]).alpha(0.34));
                for k in 0..7 {
                    let f = k as f32 / 6.0;
                    let q = Quad::new(self.art.glow, x, y).lift(high * (1.0 - f)).centered().sway(1.0);
                    let pulse = 0.2 + 0.08 * (time * 9.0 - f * 5.0).sin();
                    over.push(q.scale((0.22 + f * 0.34) * big).tint([160, 255, 214]).alpha(pulse));
                }
                over.push(Quad::new(self.art.saucer, x, y).lift(high).centered().scale(1.05 * big));
            }
        }
    }

    /// ฝูงนกและวาฬ ตำแหน่งมาจากเวลาอย่างเดียว
    fn wildlife(
        &self,
        w: &World,
        cam: &Camera,
        time: f32,
        over: &mut Vec<Quad>,
        seen: &impl Fn(f32, f32, f32) -> bool,
    ) {
        if cam.zoom < 7.0 {
            return;
        }
        let big = (22.0 / cam.zoom).clamp(1.0, 1.8);
        for k in 0..9 {
            let clock = time / 46.0 + k as f32 * 0.37;
            let trip = clock.floor() as i32;
            let h = |s: i32| hash2(400 + k as u64, trip, s);
            let right = h(1) > 0.5;
            let along = if right { clock.fract() } else { 1.0 - clock.fract() };
            let (x, y) =
                (along * (W as f32 + 30.0) - 15.0, h(2) * H as f32 + (clock.fract() * 5.0 + h(3) * 6.0).sin() * 6.0);
            if !seen(x, y, 5.0) {
                continue;
            }
            for b in -3..=3i32 {
                let back = b.abs() as f32 * 0.5 * if right { -1.0 } else { 1.0 };
                let frame = (time * 5.0 + b as f32 * 0.7) as usize % 2;
                let (bx, by) = (x + back * big, y + b as f32 * 0.36 * big);
                over.push(
                    Quad::new(self.art.shadow, bx, by + 0.9)
                        .centered()
                        .scale(0.18 * big)
                        .tint([20, 22, 30])
                        .alpha(0.22),
                );
                over.push(Quad::new(self.art.bird[frame], bx, by).lift(1.6).centered().scale(0.95 * big));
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
            if f > 0.5 || !seen(x, y, 2.0) || w.map.elev[(y as usize).min(H - 1) * W + (x as usize).min(W - 1)] > 0.33 {
                continue;
            }
            let up = (f * std::f32::consts::TAU).sin();
            let (left, swim) = (h(3) > 0.5, (f - 0.25) * 3.0);
            let x = if left { x - swim } else { x + swim };
            let q = Quad::new(self.art.whale, x, y).centered().scale(1.25 * big).flip(left);
            over.push(q.alpha(up * 0.95));
            for d in 0..7 {
                let t = (time * 1.3 + d as f32 * 0.14).fract();
                let spray =
                    Quad::new(self.art.puff, x + (d as f32 - 3.0) * 0.1 * t, y - 0.35 * big).centered().sway(1.0);
                over.push(spray.lift(t * (1.0 - t) * 4.0).scale(0.2).tint([230, 244, 252]).alpha(up * 0.7));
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
        zoom: f32,
        over: &mut Vec<Quad>,
    ) {
        let big = (74.0 / zoom).clamp(1.3, 4.0);
        let from = over.len();
        if high.is_none() {
            let halo = Quad::new(self.art.glow, x, y + 0.2 * big).centered().sway(1.0).scale(0.62 * big);
            over.push(halo.tint([255, 232, 150]).alpha(0.34));
        }
        let low = x - swing * 0.25 * big;
        over.push(
            Quad::new(self.art.shadow, low, y + 0.55 * big).centered().scale(0.5 * big).tint([20, 22, 30]).alpha(0.4),
        );
        let kick = (time * 9.0) as usize % 2;
        match what {
            Lifted::Folk(city, _) => {
                let color = w.city(city).map_or([255; 3], |c| w.nations[c.nation as usize].color);
                over.push(Quad::new(self.art.walker[kick], low, y + 0.6 * big).scale(1.15 * big).tint(color));
            }
            Lifted::Child(_) => over.push(Quad::new(self.art.child[kick], low, y + 0.6 * big).scale(1.0 * big)),
            Lifted::Foe(_) => {
                for k in 0..3 {
                    let q = Quad::new(
                        self.art.wolf[(kick + k) % 2],
                        low + (k as f32 - 1.0) * 0.44 * big,
                        y + (0.62 + (k % 2) as f32 * 0.2) * big,
                    );
                    over.push(q.scale(0.8 * big).flip(k == 1));
                }
            }
        }
        if let Some(high) = high {
            // เงาอยู่ที่พื้น ตัวลอยขึ้น
            over[from + 1..].iter_mut().for_each(|q| *q = q.lift(high));
            return;
        }
        over.push(Quad::new(self.art.hand, x + 0.1 * big, y + 0.16 * big).scale(0.8 * big));
    }

    /// จดหมายที่ลอยอยู่ใต้จุดนี้
    pub fn letter_at(&self, w: &World, zoom: f32, x: f32, y: f32) -> Option<u32> {
        let size = (30.0 / zoom).clamp(0.9, 3.8);
        let big = (13.0 / zoom).clamp(1.0, 2.0).min(1.4);
        w.life.letters.iter().find_map(|l| {
            let c = w.city(l.city)?;
            let top = (1.5 + w.nations[c.nation as usize].age as f32 * 0.16) * big + 0.1;
            let side = if c.prayer.is_some() { size * 0.85 } else { 0.0 };
            let (cx, cy) = (c.x as f32 + 0.5 + side, c.y as f32 + 0.5 - top - size * 0.5);
            ((cx - x).abs() < size * 0.65 && (cy - y).abs() < size * 0.75).then_some(l.id)
        })
    }

    /// คนที่ใกล้จุดนี้ที่สุด ใช้ตอนแตะหรือหยิบ
    pub fn walker_at(&self, w: &World, x: f32, y: f32, reach: f32, time: f32) -> Option<(u32, i32)> {
        let mut best = (reach, None);
        for c in w.cities.iter().filter(|c| (c.x as f32 - x).hypot(c.y as f32 - y) < 8.0) {
            for k in 0..folk::count(town::size(c.pop)) {
                let Some(s) = self.stroll(w, c, k, time) else { continue };
                let d = (s.x - x).hypot(s.y - 0.18 - y);
                if d < best.0 {
                    best = (d, Some((c.id, k)));
                }
            }
        }
        best.1
    }

    /// ชาวเมืองเดินไปมาระหว่างอาคาร ตำแหน่งคำนวณจากเวลาโดยตรง ไม่ต้องเก็บสถานะ
    pub fn stroll(&self, w: &World, c: &City, k: i32, time: f32) -> Option<Stroll> {
        let spots = self.spots.get(&c.id).filter(|s| !s.is_empty())?;
        let used = town::size(c.pop).min(spots.len());
        let farms = w.nations[c.nation as usize].age >= 1;
        let h = |s: i32| hash2(c.id as u64 * 31 + 5, k, s);
        let clock = time * (0.10 + h(1) * 0.07) + h(2) * 40.0;
        let leg = clock.floor() as i32;
        let goal = |leg: i32| {
            let s = spots[(hash2(c.id as u64 + 77, k, leg) * used as f32) as usize % used];
            (s.x + 0.12, s.y + 0.3)
        };
        let (a, b) = (goal(leg), goal(leg + 1));
        let f = (clock.fract() * 1.35).min(1.0);
        let (x, y) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
        let i = (y as usize).min(H - 1) * W + (x as usize).min(W - 1);
        let frame = if f < 1.0 { (time * 6.0 + h(3) * 2.0) as usize % 2 } else { 1 };
        w.map.is_land(i).then_some(Stroll { x, y, frame, tool: farms && h(4) > 0.6, left: b.0 < a.0 })
    }

    fn walkers(&self, w: &World, c: &City, color: [u8; 3], time: f32, lifted: Option<Lifted>, out: &mut Vec<Quad>) {
        let houses = self.spots.get(&c.id).map_or(0, |s| town::size(c.pop).min(s.len()));
        for k in 0..folk::count(houses) {
            if lifted == Some(Lifted::Folk(c.id, k)) {
                continue;
            }
            let Some(s) = self.stroll(w, c, k, time) else { continue };
            let set = if s.tool { &self.art.worker } else { &self.art.walker };
            out.push(Quad::new(set[s.frame], s.x, s.y).scale(0.62).tint(color).flip(s.left));
        }
    }
}
