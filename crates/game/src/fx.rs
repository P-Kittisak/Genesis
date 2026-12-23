//! เอฟเฟกต์ของพลังพระเจ้าและบรรยากาศของเมือง

use crate::gl::Quad;
use gw_view::Camera;
use gw_view::art::{Art, Sprite};
use gw_world::rng::Rng;
use gw_world::{Power, World};
use std::f32::consts::TAU;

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

struct Show {
    power: Power,
    x: f32,
    y: f32,
    age: f32,
}

struct Bolt {
    points: Vec<(f32, f32, f32)>,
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
        self.shows.push(Show { power, x, y, age: 0.0 });
        if power == Power::Lightning {
            let mut points = vec![(x, y, 0.0)];
            let mut lean = 0.0;
            for k in 1..26 {
                lean += self.rng.between(-0.34, 0.34);
                points.push((x + lean, y, k as f32 * 0.42));
                if self.rng.chance(0.16) {
                    let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                    let base = (x + lean, k as f32 * 0.42);
                    points.extend((1..6).map(|b| (base.0 + side * b as f32 * 0.24, y, base.1 - b as f32 * 0.2)));
                }
            }
            self.bolts.push(Bolt { points, age: 0.0 });
            self.shake = self.shake.max(0.25);
        }
    }

    pub fn launch(&mut self, x: f32, y: f32, color: [u8; 3]) {
        self.launches.push(Launch { x, y, age: 0.0, color });
    }

    /// อุกกาบาตถึงพื้นแล้ว
    pub fn impact(&mut self, art: &Art, x: f32, y: f32) {
        self.shake = 1.0;
        self.burst(art.glow, x, y, 1, 0.0, 9.0, [255, 240, 200], 0.9, true);
        for _ in 0..170 {
            let (a, s) = (self.rng.between(0.0, TAU), self.rng.between(1.0, 8.0));
            let hot = self.rng.chance(0.55);
            let m = Mote {
                x,
                y,
                z: 0.2,
                v: [a.cos() * s, a.sin() * s * 0.7, self.rng.between(2.0, 9.0)],
                fall: 11.0,
                age: 0.0,
                life: self.rng.between(0.6, 1.7),
                size: self.rng.between(0.3, 0.9),
                grow: if hot { -0.2 } else { 0.7 },
                color: if hot { [255, 168, 70] } else { [96, 78, 72] },
                alpha: 0.9,
                sprite: art.puff,
                bright: hot,
            };
            self.push(m);
        }
        for _ in 0..90 {
            let (a, d) = (self.rng.between(0.0, TAU), self.rng.between(0.0, 5.0));
            let (sx, sy) = (x + a.cos() * d, y + a.sin() * d * 0.8);
            self.smoke(art, sx, sy, [70, 60, 60], 1.6, 3.4);
        }
    }

    fn push(&mut self, m: Mote) {
        if self.motes.len() < MOST {
            self.motes.push(m);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn burst(
        &mut self,
        s: Sprite,
        x: f32,
        y: f32,
        n: usize,
        speed: f32,
        size: f32,
        color: [u8; 3],
        life: f32,
        bright: bool,
    ) {
        for _ in 0..n {
            let a = self.rng.between(0.0, TAU);
            let k = self.rng.between(0.3, 1.0) * speed;
            let v = [a.cos() * k, a.sin() * k * 0.7, self.rng.between(0.2, 1.0) * speed];
            let life = life * self.rng.between(0.7, 1.2);
            self.push(Mote {
                x,
                y,
                z: 0.1,
                v,
                fall: speed * 1.2,
                age: 0.0,
                life,
                size,
                grow: 0.0,
                color,
                alpha: 1.0,
                sprite: s,
                bright,
            });
        }
    }

    fn smoke(&mut self, art: &Art, x: f32, y: f32, color: [u8; 3], size: f32, life: f32) {
        let v = [self.rng.between(0.05, 0.3), 0.0, self.rng.between(0.3, 0.8)];
        let life = life * self.rng.between(0.6, 1.1);
        self.push(Mote {
            x,
            y,
            z: 0.2,
            v,
            fall: 0.0,
            age: 0.0,
            life,
            size: size * 0.6,
            grow: size * 0.6,
            color,
            alpha: 0.62,
            sprite: art.puff,
            bright: false,
        });
    }

    pub fn update(&mut self, dt: f32, art: &Art) {
        self.shake = (self.shake - dt * 1.1).max(0.0);
        for m in &mut self.motes {
            m.age += dt;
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
            let first = s.age == 0.0;
            s.age += dt;
            self.perform(s, first, dt, art);
        }
        shows.retain(|s| s.age < if s.power == Power::Rain { 3.4 } else { 1.8 });
        self.shows.append(&mut shows);

        let mut launches = std::mem::take(&mut self.launches);
        for l in &mut launches {
            l.age += dt;
            let z = rocket_height(l.age);
            for _ in 0..self.count(90.0 * dt) {
                let (dx, dy) = (self.rng.between(-0.12, 0.12), self.rng.between(-0.7, 0.7));
                self.push(Mote {
                    x: l.x + dx,
                    y: l.y,
                    z: (z - 0.2).max(0.0),
                    v: [dy, dy * 0.4, -0.6],
                    fall: 0.0,
                    age: 0.0,
                    life: 1.5,
                    size: 0.5,
                    grow: 0.8,
                    color: [236, 226, 214],
                    alpha: 0.6,
                    sprite: art.puff,
                    bright: false,
                });
            }
        }
        launches.retain(|l| l.age < 9.0);
        self.launches.append(&mut launches);
    }

    /// แปลงอัตราต่อวินาทีเป็นจำนวนในเฟรมนี้ ถูกต้องที่ทุกอัตราภาพ
    fn count(&mut self, expected: f32) -> usize {
        (expected + self.rng.f32()) as usize
    }

    fn perform(&mut self, s: &Show, first: bool, dt: f32, art: &Art) {
        let r = s.power.radius();
        let (x, y) = (s.x, s.y);
        match s.power {
            Power::Rain => {
                if s.age < 2.6 {
                    for _ in 0..self.count(760.0 * dt) {
                        let (dx, dy) = self.inside(r);
                        self.push(Mote {
                            x: x + dx + 0.6,
                            y: y + dy,
                            z: 5.0,
                            v: [-0.8, 0.0, -11.0],
                            fall: 0.1,
                            age: 0.0,
                            life: 0.5,
                            size: 1.5,
                            grow: 0.0,
                            color: [224, 240, 255],
                            alpha: 1.0,
                            sprite: art.drop,
                            bright: false,
                        });
                    }
                }
                if first {
                    for k in 0..16 {
                        let (dx, dy) = self.inside(r);
                        let (high, size) = (self.rng.f32(), self.rng.between(1.2, 2.2));
                        self.push(Mote {
                            x: x + dx - 1.0,
                            y: y + dy * 0.8,
                            z: 4.8 + high,
                            v: [0.6, 0.0, 0.0],
                            fall: 0.0,
                            age: -0.03 * k as f32,
                            life: 3.2,
                            size,
                            grow: 0.1,
                            color: [178, 188, 208],
                            alpha: 0.85,
                            sprite: art.cloud[k % 2],
                            bright: false,
                        });
                    }
                }
            }
            Power::Bless => {
                if first {
                    self.burst(art.glow, x, y, 1, 0.0, r * 0.75, [255, 226, 140], 1.6, true);
                }
                if s.age < 1.3 {
                    for _ in 0..self.count(130.0 * dt) {
                        let (dx, dy) = self.inside(r);
                        self.rise(art.star, x + dx, y + dy, [255, 234, 150], 0.5);
                    }
                }
            }
            Power::Inspire => {
                if first {
                    self.burst(art.glow, x, y, 1, 0.0, 3.0, [150, 200, 255], 1.6, true);
                    self.burst(art.star, x, y, 26, 2.6, 0.6, [190, 224, 255], 1.2, true);
                }
                for _ in 0..self.count(120.0 * dt) {
                    let (dx, dy) = self.inside(0.8);
                    self.rise(art.spark, x + dx, y + dy, [190, 224, 255], 0.9);
                }
            }
            Power::Raise | Power::Lower => {
                if first {
                    self.shake = self.shake.max(0.12);
                    for _ in 0..42 {
                        let (dx, dy) = self.inside(r);
                        let c = if s.power == Power::Raise { [176, 148, 112] } else { [196, 222, 234] };
                        self.smoke(art, x + dx, y + dy, c, 1.9, 1.3);
                    }
                }
            }
            Power::Lightning => {
                if first {
                    self.burst(art.glow, x, y, 1, 0.0, 6.0, [214, 226, 255], 0.35, true);
                    self.burst(art.spark, x, y, 40, 5.0, 0.8, [255, 240, 180], 0.7, true);
                }
                if s.age < 1.6 {
                    for _ in 0..self.count(26.0 * dt) {
                        let (dx, dy) = self.inside(r * 0.8);
                        self.fire(art, x + dx, y + dy);
                    }
                }
            }
            Power::Plague => {
                if s.age < 1.4 {
                    for _ in 0..self.count(60.0 * dt) {
                        let (dx, dy) = self.inside(2.4);
                        self.smoke(art, x + dx, y + dy, [134, 188, 60], 2.0, 2.2);
                    }
                    for _ in 0..self.count(7.0 * dt) {
                        let (dx, dy) = self.inside(2.0);
                        self.rise(art.skull, x + dx, y + dy, [255, 255, 255], 0.8);
                    }
                }
            }
            Power::Quake => {
                if s.age < 1.3 {
                    self.shake = self.shake.max(0.85);
                    for _ in 0..self.count(150.0 * dt) {
                        let (dx, dy) = self.inside(r);
                        self.smoke(art, x + dx, y + dy, [186, 160, 126], 1.7, 1.4);
                    }
                }
            }
            Power::Meteor => {
                if s.age < METEOR_FALL {
                    let f = s.age / METEOR_FALL;
                    let (mx, mz) = (x + (1.0 - f) * 9.0, (1.0 - f) * 17.0);
                    for _ in 0..self.count(200.0 * dt) {
                        let (dx, dy) = self.inside(0.4);
                        let hot = self.rng.chance(0.7);
                        self.push(Mote {
                            x: mx + dx,
                            y,
                            z: mz + dy + 0.4,
                            v: [1.4, 0.0, 2.2],
                            fall: 0.0,
                            age: 0.0,
                            life: if hot { 0.4 } else { 0.9 },
                            size: 1.2,
                            grow: if hot { -1.0 } else { 0.8 },
                            color: if hot { [255, 172, 72] } else { [120, 104, 100] },
                            alpha: 0.7,
                            sprite: art.puff,
                            bright: hot,
                        });
                    }
                }
            }
        }
    }

    fn inside(&mut self, r: f32) -> (f32, f32) {
        let (a, d) = (self.rng.between(0.0, TAU), self.rng.f32().sqrt() * r);
        (a.cos() * d, a.sin() * d)
    }
    fn rise(&mut self, sprite: Sprite, x: f32, y: f32, color: [u8; 3], size: f32) {
        let v = [0.0, 0.0, self.rng.between(0.9, 2.4)];
        let life = self.rng.between(0.6, 1.3);
        self.push(Mote {
            x,
            y,
            z: 0.1,
            v,
            fall: 0.0,
            age: 0.0,
            life,
            size,
            grow: 0.0,
            color,
            alpha: 1.0,
            sprite,
            bright: false,
        });
    }
    fn fire(&mut self, art: &Art, x: f32, y: f32) {
        let k = self.rng.range(0, 3) as usize;
        self.push(Mote {
            x,
            y,
            z: 0.1,
            v: [0.0, 0.0, 0.25],
            fall: 0.0,
            age: 0.0,
            life: 0.7,
            size: 0.8,
            grow: -0.4,
            color: [255; 3],
            alpha: 1.0,
            sprite: art.flame[k],
            bright: false,
        });
        self.smoke(art, x, y, [80, 72, 72], 0.6, 1.4);
    }

    /// ควันโรงงาน โรค และไฟสงครามในเมืองที่มองเห็น
    pub fn ambient(&mut self, w: &World, cam: &Camera, dt: f32, art: &Art) {
        let (x0, y0) = cam.to_world(0.0, 0.0);
        let (x1, y1) = cam.to_world(cam.width, cam.height);
        for c in &w.cities {
            let (x, y) = (c.x as f32 + 0.5, c.y as f32 + 0.5);
            if x < x0 - 4.0 || x > x1 + 4.0 || y < y0 - 4.0 || y > y1 + 4.0 {
                continue;
            }
            let age = w.nations[c.nation as usize].age;
            if c.plague > 0.1 && self.rng.chance(dt * 5.0 * c.plague) {
                let (dx, dy) = self.inside(1.6);
                self.smoke(art, x + dx, y + dy, [128, 166, 70], 1.3, 2.2);
            }
            if c.walls < 0.75 && self.rng.chance(dt * 7.0 * (1.0 - c.walls)) {
                let (dx, dy) = self.inside(1.6);
                self.fire(art, x + dx, y + dy);
            }
            if cam.zoom > 15.0 {
                let rate = if age == 6 { 2.6 } else { 0.5 };
                if self.rng.chance(dt * rate) {
                    let (dx, dy) = self.inside(1.5);
                    let soot = if age == 6 { [92, 88, 92] } else { [206, 204, 204] };
                    self.smoke(art, x + dx, y + dy - 0.3, soot, if age == 6 { 0.8 } else { 0.4 }, 2.6);
                }
            }
        }
    }

    pub fn draw(&self, art: &Art, over: &mut Vec<Quad>, bright: &mut Vec<Quad>) {
        for m in self.motes.iter().filter(|m| m.age >= 0.0) {
            let f = m.age / m.life;
            let fade = (f * 8.0).min(1.0) * (1.0 - f).min(0.4) / 0.4;
            let q = Quad::new(m.sprite, m.x, m.y).lift(m.z).scale((m.size + m.grow * f).max(0.02));
            let soft = m.sprite == art.puff || m.sprite == art.glow;
            let q = q.tint(m.color).alpha(m.alpha * fade).centered().sway(soft as u8 as f32);
            if m.bright { bright.push(q) } else { over.push(q) }
        }
        for b in self.bolts.iter() {
            let flicker = if (b.age * 40.0) as i32 % 3 == 1 { 0.35 } else { 1.0 };
            let a = (1.0 - b.age / 0.34) * flicker;
            for &(x, y, z) in &b.points {
                let q = Quad::new(art.puff, x, y).lift(z).centered();
                bright.push(q.sway(1.0).tint([130, 160, 255]).alpha(a * 0.6));
                over.push(Quad::new(art.spark, x, y).lift(z).centered().scale(1.5).alpha(a));
                over.push(Quad::new(art.spark, x, y).lift(z + 0.2).centered().scale(1.2).alpha(a));
            }
        }
        for s in self.shows.iter().filter(|s| s.power == Power::Meteor && s.age < METEOR_FALL) {
            let f = s.age / METEOR_FALL;
            let q = Quad::new(art.meteor, s.x + (1.0 - f) * 9.0, s.y).lift((1.0 - f) * 17.0).centered();
            over.push(q.scale(1.8));
        }
        for l in &self.launches {
            let z = rocket_height(l.age);
            over.push(Quad::new(art.rocket, l.x, l.y).lift(z).scale(1.1).tint(l.color));
            if l.age > 0.6 {
                bright
                    .push(Quad::new(art.glow, l.x, l.y).lift(z).centered().sway(1.0).scale(0.9).tint([255, 190, 110]));
            }
        }
    }
}

fn rocket_height(age: f32) -> f32 {
    let t = (age - 0.9).max(0.0);
    0.55 * t * t + 0.05 * t * t * t
}
