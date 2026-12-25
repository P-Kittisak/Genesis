//! เอฟเฟกต์ของพลังพระเจ้าและบรรยากาศของเมือง

#![allow(clippy::too_many_arguments)]

use crate::gl::Quad;
use crate::scene::Vent;
use crate::stage::{Cast, Inst};
use gw_view::art::{Art, Sprite};
use gw_view::models::Kit;
use gw_view::{Camera, Relief};
use gw_world::rng::Rng;
use gw_world::{Charm, FoeKind, Power, SeasonKind, World};
use std::f32::consts::TAU;

/// ละอองหนึ่งเม็ด อายุติดลบคือยังไม่ถึงเวลาปรากฏ
#[derive(Clone, Copy)]
struct Mote {
    x: f32,
    y: f32,
    z: f32,
    v: [f32; 3],
    fall: f32,
    age: f32,
    life: f32,
    size: f32,
    grow: f32,
    color: [u8; 3],
    alpha: f32,
    sprite: Sprite,
    bright: bool,
}

impl Mote {
    fn new(sprite: Sprite, x: f32, y: f32, z: f32) -> Mote {
        Mote {
            x,
            y,
            z,
            v: [0.0; 3],
            fall: 0.0,
            age: 0.0,
            life: 1.0,
            size: 1.0,
            grow: 0.0,
            color: [255; 3],
            alpha: 1.0,
            sprite,
            bright: false,
        }
    }
    fn fly(mut self, v: [f32; 3], fall: f32) -> Mote {
        (self.v, self.fall) = (v, fall);
        self
    }
    fn after(mut self, wait: f32) -> Mote {
        self.age = -wait;
        self
    }
    fn life(mut self, life: f32) -> Mote {
        self.life = life;
        self
    }
    fn size(mut self, size: f32, grow: f32) -> Mote {
        (self.size, self.grow) = (size, grow);
        self
    }
    fn color(mut self, color: [u8; 3], alpha: f32) -> Mote {
        (self.color, self.alpha) = (color, alpha);
        self
    }
    fn bright(mut self, on: bool) -> Mote {
        self.bright = on;
        self
    }
}

struct Show {
    power: Power,
    x: f32,
    y: f32,
    age: f32,
    /// ผลที่ตามมา ณ จุดอื่น เช่นเมืองอื่นของอาณาจักรเดียวกัน หรือช่องที่ไฟลามไปถึง
    echo: bool,
}

struct Bolt {
    /// เส้นหักจากจุดหนึ่งไปอีกจุด (ระยะข้าง, ความสูง)
    lines: Vec<[(f32, f32); 2]>,
    x: f32,
    y: f32,
    age: f32,
}

struct Launch {
    x: f32,
    y: f32,
    age: f32,
    color: [u8; 3],
}

const MOST: usize = 5000;
/// วินาทีที่อุกกาบาตใช้ตกถึงพื้น
pub const METEOR_FALL: f32 = 1.15;
const ECLIPSE: f32 = 5.5;
const GOLD: [u8; 3] = [255, 226, 140];
const EMBER: [u8; 3] = [255, 168, 70];
const FOAM: [u8; 3] = [226, 242, 250];

/// วินาทีที่แต่ละพลังแสดงผล
fn length(p: Power) -> f32 {
    match p {
        Power::Eclipse => ECLIPSE,
        Power::Volcano => 4.0,
        Power::Rain | Power::Storm | Power::Locusts => 3.4,
        Power::Appear | Power::Drought | Power::Fire => 2.8,
        Power::Manna | Power::Chill | Power::Warmth => 2.2,
        _ => 1.8,
    }
}

pub struct Fx {
    motes: Vec<Mote>,
    shows: Vec<Show>,
    bolts: Vec<Bolt>,
    launches: Vec<Launch>,
    rng: Rng,
    pub shake: f32,
}

impl Fx {
    pub fn new() -> Fx {
        Fx { motes: vec![], shows: vec![], bolts: vec![], launches: vec![], rng: Rng::new(1), shake: 0.0 }
    }
    pub fn clear(&mut self) {
        *self = Fx::new();
    }

    pub fn cast(&mut self, power: Power, x: f32, y: f32) {
        self.shows.push(Show { power, x, y, age: 0.0, echo: false });
        if power == Power::Lightning {
            let mut lines = vec![];
            let mut at = (0.0f32, 0.0f32);
            for _ in 0..22 {
                let next = (at.0 + self.rng.between(-0.30, 0.30), at.1 + self.rng.between(0.28, 0.5));
                lines.push([at, next]);
                if self.rng.chance(0.22) {
                    let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                    let mut arm = next;
                    for _ in 0..4 {
                        let to = (arm.0 + side * self.rng.between(0.12, 0.34), arm.1 - self.rng.between(0.05, 0.3));
                        lines.push([arm, to]);
                        arm = to;
                    }
                }
                at = next;
            }
            self.bolts.push(Bolt { lines, x, y, age: 0.0 });
            self.shake = self.shake.max(0.25);
        }
    }

    /// แสดงผลที่ตามมา ณ จุดอื่น หลังรอ `wait` วินาที
    pub fn echo(&mut self, power: Power, x: f32, y: f32, wait: f32) {
        self.shows.push(Show { power, x, y, age: -wait, echo: true });
    }

    /// คลื่นซัดจากช่องทะเลไปในทิศที่กำหนด
    pub fn wave(&mut self, art: &Art, x: f32, y: f32, toward: (f32, f32)) {
        for k in 0..5 {
            let (dx, dy) = self.inside(0.6);
            let (speed, wait) = (self.rng.between(2.2, 3.4), k as f32 * 0.16 + self.rng.f32() * 0.2);
            let from = (x + dx - toward.0 * 1.6, y + dy - toward.1 * 1.6);
            let m = Mote::new(art.puff, from.0, from.1, 0.3).fly([toward.0 * speed, toward.1 * speed, 0.9], 1.4);
            let color = if k % 2 == 0 { FOAM } else { [122, 186, 224] };
            self.push(m.after(wait).life(1.3).size(0.9, 0.9).color(color, 0.85));
        }
    }

    pub fn launch(&mut self, x: f32, y: f32, color: [u8; 3]) {
        self.launches.push(Launch { x, y, age: 0.0, color });
    }

    /// อุกกาบาตถึงพื้นแล้ว
    pub fn impact(&mut self, art: &Art, x: f32, y: f32) {
        self.shake = 1.0;
        self.flash(art, x, y, 9.0, [255, 240, 200], 0.9);
        for _ in 0..170 {
            let (a, s) = (self.rng.between(0.0, TAU), self.rng.between(1.0, 8.0));
            let hot = self.rng.chance(0.55);
            let v = [a.cos() * s, a.sin() * s * 0.7, self.rng.between(2.0, 9.0)];
            let (life, size) = (self.rng.between(0.6, 1.7), self.rng.between(0.3, 0.9));
            let m = Mote::new(art.puff, x, y, 0.2).fly(v, 11.0).life(life).size(size, if hot { -0.2 } else { 0.7 });
            self.push(m.color(if hot { EMBER } else { [96, 78, 72] }, 0.9).bright(hot));
        }
        for _ in 0..90 {
            let (a, d) = (self.rng.between(0.0, TAU), self.rng.between(0.0, 5.0));
            self.smoke(art, x + a.cos() * d, y + a.sin() * d * 0.8, [70, 60, 60], 1.6, 3.4);
        }
    }

    /// หัวใจลอยขึ้นรอบจุดหนึ่ง
    pub fn hearts(&mut self, art: &Art, x: f32, y: f32, n: usize, wait: f32) {
        for _ in 0..n {
            let (dx, dy) = self.inside(1.5);
            let v = [self.rng.between(-0.2, 0.2), 0.0, self.rng.between(0.8, 2.0)];
            let (late, life) = (wait + self.rng.between(0.0, 0.7), self.rng.between(0.9, 1.7));
            let m = Mote::new(art.heart, x + dx, y + dy, 0.4).fly(v, 0.0).after(late).life(life);
            self.push(m.size(0.8, 0.3));
        }
    }

    /// ศรกามเทพปักลงสองเมือง
    pub fn cupid(&mut self, art: &Art, spots: &[(f32, f32)]) {
        for (k, &(x, y)) in spots.iter().enumerate() {
            let wait = k as f32 * 0.35;
            for back in 0..6 {
                let late = wait + back as f32 * 0.03;
                let m = Mote::new(art.arrow, x - 7.0, y, 5.0).fly([10.0, 0.0, -7.0], 0.0).after(late).life(0.7);
                self.push(m.size(1.3 - back as f32 * 0.2, 0.0).color([255; 3], 1.0 - back as f32 * 0.15));
            }
            self.hearts(art, x, y, 26, wait + 0.65);
            let m = Mote::new(art.glow, x, y, 0.4).after(wait + 0.65).life(1.4).size(2.2, 0.6);
            self.push(m.color([255, 130, 170], 0.9).bright(true));
        }
    }

    pub fn splash(&mut self, art: &Art, x: f32, y: f32, hot: bool) {
        let color = if hot { [255, 150, 60] } else { [200, 232, 250] };
        self.burst(art.puff, (x, y), 34, 3.6, 0.35, color, 0.9);
        for k in 0..14 {
            let a = k as f32 / 14.0 * TAU;
            let m = Mote::new(art.puff, x, y, 0.05).fly([a.cos() * 1.5, a.sin(), 0.0], 0.0).life(0.9);
            self.push(m.size(0.4, 0.4).color(if hot { EMBER } else { FOAM }, 0.8));
        }
    }

    /// ฝุ่นตอนวางหรือกระแทกพื้น
    pub fn thud(&mut self, art: &Art, x: f32, y: f32, hard: bool) {
        let n = if hard { 22 } else { 8 };
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU;
            let speed = if hard { 2.4 } else { 1.0 };
            let m = Mote::new(art.puff, x, y, 0.05).fly([a.cos() * speed, a.sin() * speed * 0.7, 0.3], 0.0);
            self.push(m.life(0.6).size(0.35, 0.5).color([206, 186, 150], 0.7));
        }
        if hard {
            self.shake = self.shake.max(0.2);
        }
    }

    /// พลุเหนือเมือง `n` ลูก
    pub fn fireworks(&mut self, art: &Art, x: f32, y: f32, n: usize) {
        const COLORS: [[u8; 3]; 6] =
            [[255, 214, 90], [255, 110, 110], [120, 210, 255], [170, 255, 150], [255, 150, 230], [255, 255, 255]];
        for k in 0..n {
            let (dx, dy) = self.inside(3.0);
            let (wait, high) = (k as f32 * 0.34 + self.rng.f32() * 0.2, self.rng.between(3.6, 6.4));
            let color = COLORS[self.rng.range(0, 6) as usize];
            for t in 0..9 {
                let z = high * t as f32 / 9.0;
                let m = Mote::new(art.spark, x + dx, y + dy, z).after(wait + t as f32 * 0.05).life(0.3);
                self.push(m.size(0.7, -0.4).color([255, 230, 170], 1.0).bright(true));
            }
            for b in 0..44 {
                let a = b as f32 / 44.0 * TAU;
                let speed = self.rng.between(1.6, 3.4);
                let v = [a.cos() * speed, 0.0, a.sin() * speed];
                let m = Mote::new(art.spark, x + dx, y + dy, high).fly(v, 1.6).after(wait + 0.45);
                let life = self.rng.between(0.8, 1.5);
                self.push(m.life(life).size(0.9, -0.4).color(color, 1.0).bright(true));
            }
            let m = Mote::new(art.glow, x + dx, y + dy, high).after(wait + 0.45).life(0.5).size(2.4, 0.5);
            self.push(m.color(color, 0.7).bright(true));
        }
    }

    /// สัตว์ร้ายสิ้นฤทธิ์
    pub fn crash(&mut self, art: &Art, x: f32, y: f32, color: [u8; 3]) {
        self.shake = self.shake.max(0.5);
        self.flash(art, x, y, 3.4, color, 0.7);
        self.burst(art.spark, (x, y), 60, 5.0, 1.0, color, 1.1);
        self.smokes(art, (x, y), 1.2, 26, [84, 76, 84], 1.4, 2.4);
    }

    /// หิมะหรือกลีบดอกไม้โปรยรอบกล้อง ขนาดบนจอใกล้เคียงกันทุกระยะซูม
    pub fn weather(&mut self, art: &Art, cam: &Camera, kind: SeasonKind, dt: f32) {
        let snow = kind == SeasonKind::Winter;
        let dist = cam.dist().min(60.0);
        let wide = (cam.width / cam.height).max(0.8);
        let size = dist * if snow { 0.055 } else { 0.042 };
        for _ in 0..self.count(dt * if snow { 260.0 } else { 46.0 }) {
            let (a, b) = (self.rng.between(-0.75, 0.75) * dist * wide, self.rng.between(-0.7, 0.8) * dist);
            let (r, s) = (cam.right(), cam.yaw.sin_cos());
            let (x, y) = (cam.x + r.x * a + s.0 * b, cam.y + r.z * a + s.1 * b);
            let high = self.rng.between(0.1, 0.62) * dist;
            let v = [dist * self.rng.between(0.01, 0.05), dist * 0.01, -dist * if snow { 0.13 } else { 0.07 }];
            let life = self.rng.between(2.0, 3.4);
            let sprite = if snow { art.flake } else { art.petal };
            let m = Mote::new(sprite, x, y, high).fly(v, 0.0).life(life);
            let size = size * self.rng.between(0.6, 1.5);
            self.push(m.size(size, 0.0).color([255; 3], 0.9));
        }
    }

    fn push(&mut self, m: Mote) {
        if self.motes.len() < MOST {
            self.motes.push(m);
        }
    }

    /// แสงวาบอยู่กับที่
    fn flash(&mut self, art: &Art, x: f32, y: f32, size: f32, color: [u8; 3], life: f32) {
        self.push(Mote::new(art.glow, x, y, 0.1).life(life).size(size * 0.72, 0.0).color(color, 0.8).bright(true));
    }

    /// กระจายออกรอบจุดแล้วตกลงพื้น
    fn burst(&mut self, s: Sprite, (x, y): (f32, f32), n: usize, speed: f32, size: f32, color: [u8; 3], life: f32) {
        for _ in 0..n {
            let a = self.rng.between(0.0, TAU);
            let k = self.rng.between(0.3, 1.0) * speed;
            let v = [a.cos() * k, a.sin() * k * 0.7, self.rng.between(0.2, 1.0) * speed];
            let life = life * self.rng.between(0.7, 1.2);
            let m = Mote::new(s, x, y, 0.1).fly(v, speed * 1.2);
            self.push(m.life(life).size(size, 0.0).color(color, 1.0).bright(true));
        }
    }

    fn smoke(&mut self, art: &Art, x: f32, y: f32, color: [u8; 3], size: f32, life: f32) {
        let v = [self.rng.between(0.05, 0.3), 0.0, self.rng.between(0.3, 0.8)];
        let life = life * self.rng.between(0.6, 1.1);
        let m = Mote::new(art.puff, x, y, 0.2).fly(v, 0.0).life(life);
        self.push(m.size(size * 0.6, size * 0.6).color(color, 0.62));
    }

    fn rise(&mut self, sprite: Sprite, x: f32, y: f32, color: [u8; 3], size: f32) {
        let v = [0.0, 0.0, self.rng.between(0.9, 2.4)];
        let life = self.rng.between(0.6, 1.3);
        self.push(Mote::new(sprite, x, y, 0.1).fly(v, 0.0).life(life).size(size, 0.0).color(color, 1.0));
    }

    fn fire(&mut self, art: &Art, x: f32, y: f32) {
        let k = self.rng.range(0, 3) as usize;
        self.push(Mote::new(art.flame[k], x, y, 0.1).fly([0.0, 0.0, 0.25], 0.0).life(0.7).size(0.8, -0.4));
        self.smoke(art, x, y, [80, 72, 72], 0.6, 1.4);
    }

    pub fn update(&mut self, dt: f32, art: &Art) {
        self.shake = (self.shake - dt * 1.1).max(0.0);
        for m in &mut self.motes {
            m.age += dt;
            if m.age < 0.0 {
                continue;
            }
            m.v[2] -= m.fall * dt;
            m.x += m.v[0] * dt;
            m.y += m.v[1] * dt;
            m.z += m.v[2] * dt;
            if m.z < 0.0 && m.fall > 0.0 {
                (m.z, m.v) = (0.0, [0.0; 3]);
            }
        }
        self.motes.retain(|m| m.age < m.life);
        self.bolts.iter_mut().for_each(|b| b.age += dt);
        self.bolts.retain(|b| b.age < 0.34);

        let mut shows = std::mem::take(&mut self.shows);
        for s in &mut shows {
            let first = s.age <= 0.0;
            s.age += dt;
            if s.age > 0.0 {
                if s.echo { self.answer(s, first, dt, art) } else { self.perform(s, first, dt, art) }
            }
        }
        shows.retain(|s| s.age < if s.echo { 1.6 } else { length(s.power) });
        self.shows.append(&mut shows);

        let mut launches = std::mem::take(&mut self.launches);
        for l in &mut launches {
            l.age += dt;
            let z = rocket_height(l.age);
            for _ in 0..self.count(90.0 * dt) {
                let (dx, dy) = (self.rng.between(-0.12, 0.12), self.rng.between(-0.7, 0.7));
                let m = Mote::new(art.puff, l.x + dx, l.y, (z - 0.2).max(0.0)).fly([dy, dy * 0.4, -0.6], 0.0);
                self.push(m.life(1.5).size(0.5, 0.8).color([236, 226, 214], 0.6));
            }
        }
        launches.retain(|l| l.age < 9.0);
        self.launches.append(&mut launches);
    }

    /// แปลงอัตราต่อวินาทีเป็นจำนวนในเฟรมนี้ ถูกต้องที่ทุกอัตราภาพ
    fn count(&mut self, expected: f32) -> usize {
        (expected + self.rng.f32()) as usize
    }

    fn inside(&mut self, r: f32) -> (f32, f32) {
        let (a, d) = (self.rng.between(0.0, TAU), self.rng.f32().sqrt() * r);
        (a.cos() * d, a.sin() * d)
    }

    /// ก้อนเมฆลอยอยู่เหนือวงรัศมี
    fn clouds(&mut self, art: &Art, (x, y): (f32, f32), r: f32, n: usize, color: [u8; 3], life: f32) {
        for k in 0..n {
            let (dx, dy) = self.inside(r);
            let (high, size) = (self.rng.f32(), self.rng.between(0.8, 1.5));
            let m = Mote::new(art.cloud[k % 2], x + dx - 1.0, y + dy, 3.4 + high * 0.8).fly([0.6, 0.0, 0.0], 0.0);
            self.push(m.after(0.03 * k as f32).life(life).size(size, 0.1).color(color, 0.7));
        }
    }

    /// ของที่โปรยช้าๆ จากฟ้า
    fn sprinkle(&mut self, s: Sprite, (x, y): (f32, f32), r: f32, n: usize, color: [u8; 3], size: f32) {
        for _ in 0..n {
            let (dx, dy) = self.inside(r);
            let v = [self.rng.between(-0.5, 0.5), 0.0, -self.rng.between(2.2, 3.4)];
            self.push(Mote::new(s, x + dx, y + dy, 3.6).fly(v, 0.05).life(1.3).size(size, 0.0).color(color, 1.0));
        }
    }

    /// ของที่ลอยขึ้นทั่ววง
    fn lifts(&mut self, s: Sprite, (x, y): (f32, f32), r: f32, n: usize, color: [u8; 3], size: f32) {
        for _ in 0..n {
            let (dx, dy) = self.inside(r);
            self.rise(s, x + dx, y + dy, color, size);
        }
    }

    fn smokes(&mut self, art: &Art, (x, y): (f32, f32), r: f32, n: usize, color: [u8; 3], size: f32, life: f32) {
        for _ in 0..n {
            let (dx, dy) = self.inside(r);
            self.smoke(art, x + dx, y + dy, color, size, life);
        }
    }

    /// ลำแสงจากฟ้าลงพื้น
    fn beam(&mut self, art: &Art, (x, y): (f32, f32), width: f32, color: [u8; 3], life: f32) {
        for k in 0..12 {
            let m = Mote::new(art.glow, x, y, k as f32 * 0.6).life(life).size(width * (0.34 + k as f32 * 0.03), 0.0);
            self.push(m.color(color, 0.40).bright(true));
        }
    }

    fn perform(&mut self, s: &Show, first: bool, dt: f32, art: &Art) {
        let r = s.power.radius();
        let at = (s.x, s.y);
        let (x, y) = at;
        // พลังส่วนใหญ่ปล่อยละอองช่วงแรกแล้วปล่อยให้จางเอง
        let live = s.age < length(s.power) - 0.6;
        let go = if live { dt } else { 0.0 };
        let n = |fx: &mut Fx, rate: f32| fx.count(rate * go);
        match s.power {
            Power::Rain => {
                if first {
                    self.clouds(art, at, r, 16, [178, 188, 208], 3.2);
                }
                for _ in 0..n(self, 760.0) {
                    let (dx, dy) = self.inside(r);
                    let m = Mote::new(art.drop, x + dx + 0.3, y + dy, 3.6).fly([-0.5, 0.0, -9.0], 0.1);
                    self.push(m.life(0.4).size(1.5, 0.0).color([224, 240, 255], 1.0));
                }
            }
            Power::Lightning => {
                if first {
                    self.flash(art, x, y, 2.4, [214, 226, 255], 0.35);
                    self.burst(art.spark, at, 40, 5.0, 0.8, [255, 240, 180], 0.7);
                }
                for _ in 0..n(self, 30.0) {
                    let (dx, dy) = self.inside(r * 0.8);
                    self.fire(art, x + dx, y + dy);
                }
            }
            Power::Drought => {
                if first {
                    self.flash(art, x, y, r * 0.8, [255, 178, 84], 2.6);
                }
                let k = n(self, 90.0);
                self.lifts(art.spark, at, r, k, [255, 214, 130], 0.7);
                let k = n(self, 40.0);
                self.smokes(art, at, r, k, [214, 178, 120], 1.2, 1.6);
            }
            Power::Storm => {
                if first {
                    self.clouds(art, at, r, 7, [132, 140, 158], 3.2);
                }
                self.shake = self.shake.max(if live { 0.2 } else { 0.0 });
                // ฝุ่นหมุนรอบแกน ยิ่งสูงยิ่งกว้าง และทั้งกรวยเดินวนไปด้วย
                let (cx, cy) = (x + (s.age * 1.7).cos() * r * 0.4, y + (s.age * 1.7).sin() * r * 0.4);
                for _ in 0..n(self, 420.0) {
                    let (h, a) = (self.rng.f32(), self.rng.between(0.0, TAU));
                    let wide = 0.25 + h * h * 2.4;
                    let spin = 5.0 + 5.0 * (1.0 - h);
                    let m = Mote::new(art.puff, cx + a.cos() * wide, cy + a.sin() * wide, 0.05 + h * 4.6);
                    let v = [-a.sin() * spin * wide.min(1.0), a.cos() * spin * wide.min(1.0), 0.8];
                    let c = if self.rng.chance(0.5) { [168, 174, 188] } else { [122, 126, 140] };
                    self.push(m.fly(v, 0.0).life(0.42).size(0.55 + h * 1.0, 0.1).color(c, 0.9));
                }
            }
            Power::Tsunami => {
                self.shake = self.shake.max(if live { 0.35 } else { 0.0 });
            }
            Power::Chill => {
                let k = n(self, 190.0);
                self.sprinkle(art.star, at, r, k, [226, 242, 255], 0.55);
                if first {
                    self.flash(art, x, y, r * 0.7, [120, 170, 230], 1.6);
                }
            }
            Power::Warmth => {
                if first {
                    self.flash(art, x, y, r * 0.75, [255, 160, 90], 1.8);
                }
                let k = n(self, 90.0);
                self.lifts(art.spark, at, r, k, [255, 190, 110], 0.8);
            }
            // วาดท้องฟ้ามืดใน draw
            Power::Eclipse => {}
            Power::Raise | Power::Lower | Power::Level => {
                if first {
                    self.shake = self.shake.max(0.12);
                    let c = if s.power == Power::Lower { [196, 222, 234] } else { [176, 148, 112] };
                    self.smokes(art, at, r, 42, c, 1.9, 1.3);
                }
            }
            Power::Forest => {
                if first {
                    self.smokes(art, at, r, 20, [120, 164, 84], 1.4, 1.0);
                }
                let k = n(self, 110.0);
                self.lifts(art.spark, at, r, k, [176, 230, 110], 0.8);
            }
            Power::River => {
                if first {
                    self.burst(art.drop, at, 50, 4.0, 1.3, [150, 214, 255], 1.0);
                }
            }
            Power::Ore => {
                if first {
                    self.shake = self.shake.max(0.1);
                    self.smokes(art, at, r, 16, [150, 132, 118], 1.2, 1.0);
                    self.burst(art.star, at, 24, 3.0, 0.6, [170, 226, 255], 1.1);
                }
                let k = n(self, 30.0);
                self.lifts(art.star, at, r, k, [255, 236, 160], 0.5);
            }
            Power::Quake => {
                self.shake = self.shake.max(if live { 0.85 } else { 0.0 });
                let k = n(self, 150.0);
                self.smokes(art, at, r, k, [186, 160, 126], 1.7, 1.4);
            }
            Power::Volcano => {
                if first {
                    self.flash(art, x, y, 7.0, [255, 190, 110], 0.8);
                }
                self.shake = self.shake.max(if live { 0.45 } else { 0.0 });
                for _ in 0..n(self, 150.0) {
                    let (a, k) = (self.rng.between(0.0, TAU), self.rng.between(0.4, 2.8));
                    let v = [a.cos() * k, a.sin() * k * 0.7, self.rng.between(4.0, 8.5)];
                    let (size, green) = (self.rng.between(0.35, 0.8), self.rng.range(90, 190) as u8);
                    let m = Mote::new(art.puff, x, y, 1.0).fly(v, 9.0).life(1.5).size(size, -0.25);
                    self.push(m.color([255, green, 50], 0.95).bright(true));
                }
                for _ in 0..n(self, 34.0) {
                    let v = [self.rng.between(0.2, 0.9), 0.0, self.rng.between(1.4, 2.6)];
                    let m = Mote::new(art.puff, x, y, 1.6).fly(v, 0.0).life(2.4).size(1.0, 2.6);
                    self.push(m.color([72, 64, 66], 0.7));
                }
            }
            Power::Bless => {
                if first {
                    self.flash(art, x, y, r * 0.75, GOLD, 1.6);
                }
                let k = n(self, 130.0);
                self.lifts(art.star, at, r, k, [255, 234, 150], 0.5);
            }
            Power::Manna => {
                if first {
                    self.flash(art, x, y, r * 0.7, [255, 214, 130], 1.8);
                }
                let k = n(self, 130.0);
                self.sprinkle(art.spark, at, r, k, [255, 224, 140], 1.3);
            }
            Power::Elixir => {
                if first {
                    self.flash(art, x, y, r * 0.55, [110, 230, 180], 1.6);
                    self.burst(art.drop, at, 40, 4.4, 1.2, [150, 255, 210], 1.0);
                }
                let k = n(self, 130.0);
                self.lifts(art.star, at, r, k, [160, 255, 214], 0.5);
            }
            Power::Ward => {
                // โดมแสงครอบเมือง
                if first {
                    for k in 0..90 {
                        let (a, h) = (k as f32 * 2.399_963, (k as f32 + 0.5) / 90.0);
                        let wide = (1.0 - h * h).sqrt() * 2.6;
                        let m = Mote::new(art.star, x + a.cos() * wide, y + a.sin() * wide, h * 2.2);
                        self.push(m.after(h * 0.5).life(1.3).size(0.55, 0.0).color([200, 226, 255], 1.0).bright(true));
                    }
                    self.flash(art, x, y, 2.6, GOLD, 1.5);
                }
            }
            Power::Tribe => {
                if first {
                    self.beam(art, at, 1.4, GOLD, 1.5);
                    self.burst(art.star, at, 30, 2.4, 0.6, GOLD, 1.2);
                }
                let k = n(self, 40.0);
                self.lifts(art.heart, at, 1.2, k / 2, [255; 3], 0.6);
            }
            Power::Guide => {
                if first {
                    self.beam(art, at, 0.9, [190, 224, 255], 1.7);
                    self.flash(art, x, y, 1.6, [230, 240, 255], 1.7);
                }
                let k = n(self, 40.0);
                self.sprinkle(art.star, at, r * 0.6, k, [240, 246, 255], 0.6);
            }
            Power::Prophet => {
                if first {
                    self.beam(art, at, 1.1, GOLD, 1.6);
                }
                let k = n(self, 70.0);
                self.lifts(art.star, at, 1.6, k, [255, 240, 190], 0.6);
            }
            Power::Appear => {
                if first {
                    self.beam(art, at, 2.8, [255, 236, 180], 2.7);
                    self.flash(art, x, y, r * 0.8, GOLD, 2.6);
                }
                let k = n(self, 160.0);
                self.sprinkle(art.star, at, r * 0.8, k, [255, 244, 200], 0.6);
            }
            Power::Inspire => {
                if first {
                    self.flash(art, x, y, 3.0, [150, 200, 255], 1.6);
                    self.burst(art.star, at, 26, 2.6, 0.6, [190, 224, 255], 1.2);
                }
                let k = n(self, 120.0);
                self.lifts(art.spark, at, 0.8, k, [190, 224, 255], 0.9);
            }
            Power::Sage => self.realm(first, at, 70.0 * go, art, art.star, [255, 214, 90], 0.7),
            Power::Soothe => self.realm(first, at, 60.0 * go, art, art.star, [150, 206, 255], 0.5),
            Power::Embolden => self.realm(first, at, 90.0 * go, art, art.spark, [255, 116, 84], 1.1),
            Power::Friendship => self.realm(first, at, 26.0 * go, art, art.heart, [255; 3], 0.9),
            Power::Peace => self.realm(first, at, 60.0 * go, art, art.star, [255; 3], 0.6),
            Power::Provoke => {
                if first {
                    self.flash(art, x, y, 2.6, [255, 70, 50], 1.4);
                }
                let k = n(self, 60.0);
                self.smokes(art, at, 1.8, k, [176, 48, 40], 1.6, 1.6);
            }
            Power::Revolt => {
                if first {
                    self.burst(art.spark, at, 36, 3.6, 1.0, [255, 140, 90], 1.0);
                }
                for _ in 0..n(self, 26.0) {
                    let (dx, dy) = self.inside(1.8);
                    self.fire(art, x + dx, y + dy);
                }
            }
            Power::Plague => {
                let k = n(self, 60.0);
                self.smokes(art, at, 2.4, k, [134, 188, 60], 2.0, 2.2);
                let k = n(self, 7.0);
                self.lifts(art.skull, at, 2.0, k, [255; 3], 0.8);
            }
            Power::Locusts => {
                for _ in 0..n(self, 620.0) {
                    let (dx, dy) = self.inside(r);
                    let v = [self.rng.between(3.0, 6.5), self.rng.between(-1.4, 1.4), self.rng.between(-0.8, 0.8)];
                    let high = self.rng.between(0.2, 1.8);
                    let c = if self.rng.chance(0.4) { [104, 116, 40] } else { [44, 42, 22] };
                    self.push(Mote::new(art.spark, x + dx - 2.0, y + dy, high).fly(v, 0.0).life(0.7).color(c, 1.0));
                }
            }
            Power::Fire => {
                if first {
                    self.flash(art, x, y, 4.0, [255, 150, 70], 0.9);
                    self.burst(art.spark, at, 40, 4.0, 1.0, EMBER, 0.9);
                }
                for _ in 0..n(self, 60.0) {
                    let (dx, dy) = self.inside(r);
                    self.fire(art, x + dx, y + dy);
                }
            }
            Power::Curse => {
                if first {
                    self.flash(art, x, y, 2.6, [150, 70, 220], 1.6);
                }
                let k = n(self, 50.0);
                self.smokes(art, at, 2.0, k, [92, 48, 132], 1.8, 1.8);
                let k = n(self, 6.0);
                self.lifts(art.skull, at, 1.6, k, [214, 176, 255], 0.7);
            }
            Power::Darkness => {
                let k = n(self, 90.0);
                self.smokes(art, at, 3.0, k, [22, 16, 34], 2.6, 2.2);
            }
            Power::Dragon => {
                if first {
                    self.shake = self.shake.max(0.5);
                    self.flash(art, x, y, 5.0, [255, 120, 60], 1.0);
                    self.burst(art.puff, at, 70, 5.0, 0.6, [255, 130, 50], 1.1);
                    self.smokes(art, at, r, 40, [66, 52, 52], 2.0, 2.0);
                }
            }
            Power::Meteor => {
                if s.age < METEOR_FALL {
                    let f = s.age / METEOR_FALL;
                    let (mx, mz) = (x + (1.0 - f) * 9.0, (1.0 - f) * 17.0);
                    for _ in 0..self.count(200.0 * dt) {
                        let (dx, dy) = self.inside(0.4);
                        let hot = self.rng.chance(0.7);
                        let m = Mote::new(art.puff, mx + dx, y, mz + dy + 0.4).fly([1.4, 0.0, 2.2], 0.0);
                        let m = m.life(if hot { 0.4 } else { 0.9 }).size(1.2, if hot { -1.0 } else { 0.8 });
                        self.push(m.color(if hot { [255, 172, 72] } else { [120, 104, 100] }, 0.7).bright(hot));
                    }
                }
            }
            Power::Judgement => {
                if first {
                    self.shake = 0.8;
                }
            }
        }
    }

    /// พลังที่ลงกับทั้งอาณาจักร เริ่มจากเมืองที่เลือก
    fn realm(&mut self, first: bool, at: (f32, f32), expected: f32, art: &Art, s: Sprite, color: [u8; 3], size: f32) {
        if first {
            let glow = if s == art.heart { [255, 130, 160] } else { color };
            self.flash(art, at.0, at.1, 2.4, glow, 1.5);
            self.burst(art.star, at, 20, 2.4, 0.5, glow, 1.1);
        }
        let n = self.count(expected);
        self.lifts(s, at, 1.7, n, color, size);
    }

    fn answer(&mut self, s: &Show, first: bool, dt: f32, art: &Art) {
        let at = (s.x, s.y);
        let live = s.age < 1.1;
        let n = |fx: &mut Fx, rate: f32| if live { fx.count(rate * dt) } else { 0 };
        let (sprite, color, size) = match s.power {
            Power::Fire => {
                for _ in 0..n(self, 4.0) {
                    let (dx, dy) = self.inside(0.5);
                    self.fire(art, s.x + dx, s.y + dy);
                }
                return;
            }
            Power::River => {
                if first {
                    self.burst(art.drop, at, 5, 2.0, 1.1, [150, 214, 255], 0.8);
                }
                return;
            }
            Power::Judgement => {
                if first {
                    self.beam(art, at, 0.9, [255, 84, 60], 1.3);
                    self.smokes(art, at, 1.2, 6, [60, 44, 44], 1.4, 1.8);
                }
                return;
            }
            Power::Bless => {
                if first {
                    self.beam(art, at, 0.9, GOLD, 1.3);
                }
                (art.star, GOLD, 0.5)
            }
            Power::Darkness | Power::Provoke => {
                let c = if s.power == Power::Provoke { [176, 48, 40] } else { [22, 16, 34] };
                let k = n(self, 14.0);
                self.smokes(art, at, 1.6, k, c, 1.6, 1.6);
                return;
            }
            Power::Revolt => (art.spark, [255, 140, 90], 1.0),
            Power::Embolden => (art.spark, [255, 116, 84], 1.0),
            Power::Friendship => (art.heart, [255; 3], 0.8),
            Power::Soothe => (art.star, [150, 206, 255], 0.5),
            Power::Peace => (art.star, [255; 3], 0.6),
            _ => (art.star, [255, 214, 90], 0.6),
        };
        let k = n(self, if sprite == art.heart { 9.0 } else { 24.0 });
        self.lifts(sprite, at, 1.4, k, color, size);
    }

    /// ควันโรงงาน โรค คำสาป เกราะ และไฟในเมืองที่มองเห็น
    pub fn ambient(&mut self, w: &World, cam: &Camera, land: &Relief, vents: &[Vent], dt: f32, art: &Art) {
        let css = cam.zoom / cam.ratio;
        let near = |x: f32, y: f32, far: f32| (x - cam.x).hypot(y - cam.y) < far;
        let reach = cam.dist() * 2.2 + 3.0;
        for c in &w.cities {
            let (x, y) = (c.x as f32 + 0.5, c.y as f32 + 0.5);
            if !near(x, y, reach) {
                continue;
            }
            if c.plague > 0.1 && self.rng.chance(dt * 5.0 * c.plague) {
                self.smokes(art, (x, y), 1.6, 1, [128, 166, 70], 0.9, 2.2);
            }
            if c.walls < 0.75 && self.rng.chance(dt * 9.0 * (1.0 - c.walls)) {
                let (dx, dy) = self.inside(1.8);
                self.fire(art, x + dx, y + dy);
            }
        }
        if css > 14.0 {
            for v in vents.iter().filter(|v| near(v.x, v.y, reach.min(26.0))) {
                let rate = [7.0, 1.8, 8.0][v.kind as usize];
                if !self.rng.chance(dt * rate) {
                    continue;
                }
                let high = v.high - land.ground(v.x, v.y);
                let drift = [self.rng.between(0.06, 0.16), self.rng.between(-0.05, 0.03)];
                if v.kind == 0 {
                    let k = self.rng.range(0, 3) as usize;
                    let m = Mote::new(art.flame[k], v.x, v.y, high + 0.03).fly([0.0, 0.0, 0.10], 0.0);
                    self.push(m.life(0.45).size(0.26, -0.12).color([255; 3], 0.9).bright(true));
                    if self.rng.chance(0.3) {
                        let m = Mote::new(art.puff, v.x, v.y, high + 0.1).fly([drift[0], drift[1], 0.22], 0.0);
                        self.push(m.life(2.4).size(0.08, 0.26).color([190, 186, 182], 0.4));
                    }
                    continue;
                }
                let soot = if v.kind == 2 { [112, 104, 106] } else { [206, 202, 198] };
                let (size, grow, life) = if v.kind == 2 { (0.13, 0.75, 4.4) } else { (0.06, 0.24, 2.8) };
                let m = Mote::new(art.puff, v.x, v.y, high).fly([drift[0], drift[1], 0.26], 0.0).life(life);
                self.push(m.size(size, grow).color(soot, if v.kind == 2 { 0.46 } else { 0.40 }));
            }
        }
        for s in &w.spells {
            let Some(c) = w.city(s.city) else { continue };
            let at = (c.x as f32 + 0.5, c.y as f32 + 0.5);
            match s.charm {
                Charm::Ward => {
                    let k = self.count(dt * 5.0);
                    self.lifts(art.star, at, 1.9, k, [206, 228, 255], 0.45);
                }
                Charm::Curse => {
                    let k = self.count(dt * 4.0);
                    self.smokes(art, at, 1.6, k, [92, 48, 132], 1.2, 1.8);
                }
            }
        }
        for f in w.life.foes.iter().filter(|f| f.kind == FoeKind::Vine) {
            let k = self.count(dt * 7.0);
            self.smokes(art, (f.x, f.y), 1.1, k, [150, 124, 100], 0.9, 1.2);
        }
        // มังกรที่อยู่เหนือเมืองพ่นไฟต่อเนื่อง
        for b in w.beasts.iter().filter(|b| b.last.is_some()) {
            let home = b
                .last
                .and_then(|id| w.city(id))
                .is_some_and(|c| (c.x as f32 + 0.5 - b.x).hypot(c.y as f32 + 0.5 - b.y) < 0.1);
            for _ in 0..if home { self.count(dt * 22.0) } else { 0 } {
                let (dx, dy) = self.inside(1.8);
                self.fire(art, b.x + dx, b.y + dy);
            }
        }
    }

    /// ฟ้ามืดแค่ไหนตอนนี้ 0..1
    pub fn eclipse(&self) -> f32 {
        let show = self.shows.iter().find(|s| s.power == Power::Eclipse);
        show.map_or(0.0, |s| ((s.age * 1.2).min(1.0) * ((ECLIPSE - s.age) * 0.8).min(1.0)).max(0.0))
    }

    /// แสงวาบทั้งจอจากฟ้าผ่า
    pub fn flashing(&self) -> f32 {
        self.bolts.iter().map(|b| (1.0 - b.age / 0.12).max(0.0) * 0.22).fold(0.0, f32::max)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        (kit, art): (&Kit, &Art),
        cam: &Camera,
        land: &Relief,
        out: &mut Cast,
        over: &mut Vec<Quad>,
        bright: &mut Vec<Quad>,
    ) {
        for m in self.motes.iter().filter(|m| m.age >= 0.0) {
            let f = m.age / m.life;
            let fade = (f * 8.0).min(1.0) * (1.0 - f).min(0.4) / 0.4;
            let q = Quad::new(m.sprite, m.x, m.y).lift(m.z).scale((m.size + m.grow * f).max(0.02));
            let q = q.tint(m.color).alpha(m.alpha * fade).centered();
            // ควันแต่ละก้อนหมุนช้าๆ คนละทาง
            let q = if m.sprite == art.puff { q.lean(m.x * 17.0 + m.life * 9.0 + m.age * 0.5) } else { q };
            if m.bright { bright.push(q) } else { over.push(q) }
        }
        // ไกลอยู่หลัง ใกล้อยู่หน้า
        let eye = cam.eye();
        let away = |q: &Quad| (q.x - eye.x).powi(2) + (q.y - eye.z).powi(2);
        over.sort_by(|a, b| away(b).total_cmp(&away(a)));
        let side = cam.right();
        for b in self.bolts.iter() {
            let flicker = if (b.age * 40.0) as i32 % 3 == 1 { 0.35 } else { 1.0 };
            let a = (1.0 - b.age / 0.34) * flicker;
            for [p, q] in &b.lines {
                for k in 0..6 {
                    let f = k as f32 / 6.0;
                    let (s, z) = (p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f);
                    let (x, y) = (b.x + side.x * s, b.y + side.z * s);
                    let dot = |sprite, size: f32| Quad::new(sprite, x, y).lift(z).centered().scale(size);
                    bright.push(dot(art.glow, 0.16).tint([120, 150, 255]).alpha(a * 0.5));
                    bright.push(dot(art.spark, 0.9).tint([236, 242, 255]).alpha(a));
                }
            }
        }
        for s in self.shows.iter().filter(|s| s.power == Power::Meteor && s.age < METEOR_FALL) {
            let f = s.age / METEOR_FALL;
            let (x, high) = (s.x + (1.0 - f) * 9.0, (1.0 - f) * 17.0 + 0.3);
            out.push(kit.meteor, Inst::new(x, land.ground(s.x, s.y) + high, s.y, 1.5).yaw(s.age * 3.0));
            let q = Quad::new(art.glow, x, s.y).lift(high + land.ground(s.x, s.y) - land.ground(x, s.y)).centered();
            bright.push(q.scale(1.5).tint([255, 150, 60]));
        }
        for l in &self.launches {
            let z = rocket_height(l.age);
            out.push(kit.rocket, Inst::new(l.x, land.ground(l.x, l.y) + z, l.y, 1.25).tint(l.color));
            if l.age > 0.6 {
                let q = Quad::new(art.glow, l.x, l.y).lift(z).centered();
                bright.push(q.scale(0.5).tint([255, 170, 80]));
            }
        }
    }
}

fn rocket_height(age: f32) -> f32 {
    let t = (age - 0.9).max(0.0);
    0.55 * t * t + 0.05 * t * t * t
}
