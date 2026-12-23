//! แปลงสถานะโลกเป็นรายการภาพ: ธรรมชาติ เมือง ผู้คน และหน่วยที่เดินทาง

use crate::gl::Quad;
use gw_view::Camera;
use gw_view::art::Art;
use gw_view::town::{self, Spot};
use gw_world::map::{Biome, H, Res, W};
use gw_world::rng::hash2;
use gw_world::{City, Prayer, UnitKind, World};
use std::collections::HashMap;

/// อาคารมากสุดต่อเมือง
const MOST: usize = 72;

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
        for c in &w.cities {
            let n = &w.nations[c.nation as usize];
            let age = n.age as usize;
            let count = town::size(c.pop).min(MOST);
            let capital = n.capital == c.id;
            for (order, s) in self.spots[&c.id].iter().take(count).enumerate() {
                self.built[s.y as usize * W + s.x as usize] = true;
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
        for y in 0..H {
            for x in 0..W {
                let i = y * W + x;
                if !map.is_land(i) || self.built[i] {
                    continue;
                }
                let r = |k: u64| hash2(900 + k, x as i32, y as i32);
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                match map.biome[i] {
                    Biome::Mountain if r(1) > 0.5 => {
                        let snow = map.warmth(i) < 0.34 || map.elev[i] > 0.9;
                        let k = (r(2) * 3.99) as usize;
                        let s = if snow { art.snow_mountain[k] } else { art.mountain[k] };
                        let q = Quad::new(s, cx + r(3) * 0.5 - 0.25, cy + r(4) * 0.4 + 0.2);
                        out.push(q.scale(0.85 + r(5) * 0.45));
                        continue;
                    }
                    Biome::Mountain => continue,
                    Biome::Hill if r(1) > 0.62 && map.land_use[i] == 0 => {
                        out.push(Quad::new(art.hill[(r(2) * 2.99) as usize], cx, cy + 0.2).scale(0.8 + r(3) * 0.4));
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
                        Biome::Taiga | Biome::Tundra | Biome::Hill => art.pine[pick(3)],
                        Biome::Jungle => art.jungle[pick(3)],
                        Biome::Savanna => art.acacia[pick(2)],
                        Biome::Desert => art.cactus[pick(2)],
                        Biome::Grass if h(4) > 0.55 => art.bush[pick(2)],
                        _ if map.warmth(i) < 0.5 && h(4) > 0.5 => art.pine[pick(3)],
                        _ => art.oak[pick(4)],
                    };
                    let q = Quad::new(s, x as f32 + h(1), y as f32 + h(2)).scale(0.62 + h(5) * 0.26);
                    out.push(q.sway(0.5).flip(h(6) > 0.5));
                }
            }
        }
    }

    pub fn people(&self, w: &World, cam: &Camera, time: f32, part: f32, out: &mut Vec<Quad>, over: &mut Vec<Quad>) {
        let (x0, y0) = cam.to_world(0.0, 0.0);
        let (x1, y1) = cam.to_world(cam.width, cam.height);
        let seen = |x: f32, y: f32, pad: f32| x > x0 - pad && x < x1 + pad && y > y0 - pad && y < y1 + pad;
        let close = cam.zoom > 15.0;
        let big = (13.0 / cam.zoom).clamp(1.0, 2.0);
        for c in w.cities.iter().filter(|c| seen(c.x as f32, c.y as f32, 6.0)) {
            let n = &w.nations[c.nation as usize];
            if close {
                self.walkers(w, c, n.color, time, out);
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

    /// ชาวเมืองเดินไปมาระหว่างอาคาร ตำแหน่งคำนวณจากเวลาโดยตรง ไม่ต้องเก็บสถานะ
    fn walkers(&self, w: &World, c: &City, color: [u8; 3], time: f32, out: &mut Vec<Quad>) {
        let Some(spots) = self.spots.get(&c.id).filter(|s| !s.is_empty()) else { return };
        let used = town::size(c.pop).min(spots.len());
        let farms = w.nations[c.nation as usize].age >= 1;
        for k in 0..(used as f32 * 0.8) as i32 + 3 {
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
            if !w.map.is_land(i) {
                continue;
            }
            let frame = if f < 1.0 { (time * 6.0 + h(3) * 2.0) as usize % 2 } else { 1 };
            let set = if farms && h(4) > 0.6 { &self.art.worker } else { &self.art.walker };
            out.push(Quad::new(set[frame], x, y).scale(0.62).tint(color).flip(b.0 < a.0));
        }
    }
}
