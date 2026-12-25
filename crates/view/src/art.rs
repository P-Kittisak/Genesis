//! ภาพแบนของเอฟเฟกต์และป้ายลอย วาดด้วยสูตรระยะห่างแล้วเรียงลงแผ่นเดียว

use gw_world::rng::{fbm, hash2};
use std::f32::consts::TAU;

pub const SIZE: u16 = 1024;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Sprite {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    /// ความกว้างในโลกเมื่อขนาดเป็น 1 หน่วยช่อง
    pub wide: f32,
}

pub struct Art {
    pub size: u16,
    /// RGBA
    pub pixels: Vec<u8>,
    pub flame: [Sprite; 3],
    pub cloud: [Sprite; 2],
    pub drop: Sprite,
    pub spark: Sprite,
    pub puff: Sprite,
    pub glow: Sprite,
    pub star: Sprite,
    /// คำอธิษฐาน: ฝน รักษา ช่วยรบ แล้วตามด้วยจดหมาย คำสัญญา เด็กหลง และเตือนภัย
    pub bubble: [Sprite; 7],
    pub skull: Sprite,
    pub heart: Sprite,
    pub petal: Sprite,
    pub flake: Sprite,
    pub arrow: Sprite,
    pub ring: Sprite,
}

type Ink = [f32; 4];

struct Sheet {
    pixels: Vec<u8>,
    x: usize,
    y: usize,
    row: usize,
}

const CLEAR: Ink = [0.0; 4];

fn rgb(r: u8, g: u8, b: u8, a: f32) -> Ink {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a]
}
/// ทึบเมื่อระยะติดลบ ขอบนุ่มตาม `soft`
fn inside(d: f32, soft: f32) -> f32 {
    (0.5 - d / soft).clamp(0.0, 1.0)
}
fn over(a: Ink, b: Ink) -> Ink {
    let t = b[3] + a[3] * (1.0 - b[3]);
    if t <= 0.0 {
        return CLEAR;
    }
    let mix = |k: usize| (b[k] * b[3] + a[k] * a[3] * (1.0 - b[3])) / t;
    [mix(0), mix(1), mix(2), t]
}
fn boxed(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let (dx, dy) = (x.abs() - w + r, y.abs() - h + r);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
}
fn line(x: f32, y: f32, a: (f32, f32), b: (f32, f32), r: f32) -> f32 {
    let d = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * d.0 + (y - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
    (x - a.0 - d.0 * t).hypot(y - a.1 - d.1 * t) - r
}
/// จุดยอดอยู่ล่าง
fn heart(x: f32, y: f32) -> f32 {
    let (x, y) = (x.abs() * 1.12, 0.12 - y * 1.05);
    if x + y > 0.62 {
        (x - 0.31).hypot(y - 0.31) - 0.44
    } else {
        let m = (x + y + 0.62).max(0.0) * 0.5;
        x.hypot(y + 0.62).min((x - m).hypot(y + 0.62 - m)) * (x - y - 0.62).signum()
    }
}

impl Sheet {
    /// วาดในกรอบ -1..1 แกน y ชี้ลง
    fn put(&mut self, w: usize, h: usize, wide: f32, f: impl Fn(f32, f32) -> Ink) -> Sprite {
        const PAD: usize = 4;
        let size = SIZE as usize;
        if self.x + w + PAD > size {
            (self.x, self.y, self.row) = (PAD, self.y + self.row + PAD, 0);
        }
        assert!(self.y + h + PAD <= size, "แผ่นภาพเต็ม");
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0.0f32; 4];
                for s in 0..4 {
                    let (ox, oy) = ((s % 2) as f32 * 0.5 + 0.25, (s / 2) as f32 * 0.5 + 0.25);
                    let u = (x as f32 + ox) / w as f32 * 2.0 - 1.0;
                    let v = ((y as f32 + oy) / h as f32 * 2.0 - 1.0) * h as f32 / w as f32;
                    let c = f(u, v);
                    (0..3).for_each(|k| sum[k] += c[k] * c[3] / 4.0);
                    sum[3] += c[3] / 4.0;
                }
                let at = ((self.y + y) * size + self.x + x) * 4;
                let a = sum[3].max(1e-4);
                let c = [sum[0] / a, sum[1] / a, sum[2] / a, sum[3]];
                (0..4).for_each(|k| self.pixels[at + k] = (c[k].clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
        let s = Sprite { x: self.x as u16, y: self.y as u16, w: w as u16, h: h as u16, wide };
        self.x += w + PAD;
        self.row = self.row.max(h);
        s
    }
}

fn bubble(kind: usize, u: f32, v: f32) -> Ink {
    let v = v + 0.12;
    let body = boxed(u, v, 0.80, 0.80, 0.34);
    let tail = (u.abs() * 1.3 + v - 1.12).max(0.6 - v);
    let shape = body.min(tail);
    let rim =
        [[70, 150, 226], [226, 70, 70], [92, 104, 160], [206, 80, 62], [214, 150, 50], [230, 140, 50], [226, 44, 40]]
            [kind];
    let ink = |c: [u8; 3], a: f32| rgb(c[0], c[1], c[2], a);
    let mut c = rgb(30, 22, 26, inside(shape - 0.05, 0.10) * 0.55);
    c = over(c, ink(rim, inside(shape, 0.05)));
    c = over(c, rgb(255, 250, 238, inside(shape + 0.11, 0.05)));
    let art = |c: Ink, d: f32, i: [u8; 3]| over(c, ink(i, inside(d, 0.05)));
    match kind {
        0 => {
            let y = v + 0.05;
            let drop = if y < 0.1 { (u.abs() * 1.55 - (y + 0.52) * 0.88).max(-y - 0.52) * 0.6 } else { 9.0 };
            c = art(c, drop.min(u.hypot(y - 0.16) - 0.33), [66, 150, 230]);
            art(c, (u + 0.12).hypot(y - 0.12) - 0.08, [214, 238, 255])
        }
        1 => art(c, boxed(u, v, 0.15, 0.46, 0.04).min(boxed(u, v, 0.46, 0.15, 0.04)), [226, 62, 62]),
        2 => {
            let wide = 0.44 * (1.0 - ((v + 0.1).max(0.0) / 0.62).powi(2)).max(0.0).sqrt();
            let shield = (u.abs() - wide).max(-v - 0.46).max(v - 0.52);
            c = art(c, shield, [78, 98, 170]);
            art(c, boxed(u, v + 0.02, 0.06, 0.32, 0.02).min(boxed(u, v + 0.12, 0.26, 0.06, 0.02)), [250, 220, 120])
        }
        3 => {
            c = art(c, boxed(u, v, 0.56, 0.38, 0.05), [232, 196, 140]);
            c = art(c, boxed(u, v, 0.50, 0.32, 0.04), [255, 240, 208]);
            let flap = line(u.abs(), v, (0.0, 0.08), (0.5, -0.30), 0.035);
            c = art(c, flap, [190, 140, 90]);
            art(c, u.hypot(v - 0.08) - 0.14, [210, 60, 50])
        }
        4 => {
            c = art(c, boxed(u, v, 0.38, 0.46, 0.05), [250, 228, 176]);
            c = art(c, boxed(u, v.abs() - 0.46, 0.48, 0.09, 0.09), [206, 160, 90]);
            let d = (0..3).map(|k| boxed(u, v + 0.2 - k as f32 * 0.18, 0.24, 0.03, 0.01)).fold(9.0, f32::min);
            art(c, d, [150, 104, 64])
        }
        6 => {
            let bar = (u.abs() - 0.13 + (v + 0.5) * 0.09).max(-v - 0.52).max(v - 0.14);
            art(c, bar.min(u.hypot(v - 0.38) - 0.13), [226, 44, 40])
        }
        _ => {
            c = art(c, u.hypot(v + 0.22) - 0.24, [246, 196, 150]);
            c = art(c, (u.hypot(v + 0.28) - 0.26).max(v + 0.26), [120, 72, 44]);
            c = art(c, boxed(u, v - 0.28, 0.24, 0.26, 0.12), [240, 176, 60]);
            art(c, (u.abs() - 0.09).hypot(v + 0.18) - 0.035, [40, 30, 34])
        }
    }
}

impl Art {
    pub fn paint() -> Art {
        let mut s = Sheet { pixels: vec![0; SIZE as usize * SIZE as usize * 4], x: 4, y: 4, row: 0 };
        let mut art = Art {
            size: SIZE,
            pixels: Vec::new(),
            flame: [0, 1, 2].map(|k| {
                s.put(64, 96, 0.42, |u, v| {
                    let n = fbm(31 + k, u * 2.2 + k as f32 * 7.0, v * 1.8, 3) - 0.5;
                    let f = (1.05 - v) / 2.3;
                    let wide = 0.72 * (1.0 - f).max(0.0).powf(0.7) * (f * 5.0).clamp(0.25, 1.0);
                    let d = (u + n * 0.7 * f).abs() / wide.max(0.02);
                    let a = (1.25 - d).clamp(0.0, 1.0);
                    let hot = (1.0 - d).clamp(0.0, 1.0) * (1.0 - f * 0.8);
                    [1.0, 0.35 + hot * 0.65, 0.06 + hot * hot * 0.6, a * a]
                })
            }),
            cloud: [0, 1].map(|k| {
                s.put(256, 144, 1.9, |u, v| {
                    let mut d = 9.0f32;
                    for b in 0..7 {
                        let h = |i| hash2(60 + k, b, i);
                        let (x, r) = (
                            b as f32 / 6.0 * 1.3 - 0.65,
                            0.20 + h(1) * 0.12 + 0.12 * (1.0 - (b as f32 / 3.0 - 1.0).abs()),
                        );
                        d = d.min((u - x).hypot((v - 0.12 + h(2) * 0.16) * 1.1) - r);
                    }
                    let n = fbm(66 + k, u * 5.0, v * 5.0, 4) - 0.5;
                    let a = inside(d + n * 0.30 - 0.03, 0.30);
                    let l = (0.93 - v * 0.42 + n * 0.4).clamp(0.0, 1.0);
                    [l, l, (l * 1.04).min(1.0), a]
                })
            }),
            drop: s.put(12, 64, 0.035, |u, v| {
                let a = (1.0 - u * u).max(0.0) * (1.0 - (v / 5.4).powi(2)).max(0.0);
                [0.82, 0.92, 1.0, a * 0.9]
            }),
            spark: s.put(32, 32, 0.16, |u, v| {
                let d = u.hypot(v);
                [1.0, 1.0, 1.0, ((1.0 - d).max(0.0).powi(3) * 1.4 + inside(d - 0.3, 0.3)).min(1.0)]
            }),
            puff: s.put(128, 128, 1.0, |u, v| {
                let n = fbm(81, u * 2.6 + 9.0, v * 2.6 + 9.0, 4) - 0.5;
                let d = u.hypot(v) + n * 0.55;
                let l = (0.90 - v * 0.20 + n * 0.5).clamp(0.0, 1.0);
                [l, l, l, ((0.92 - d) * 1.7).clamp(0.0, 1.0) * (1.0 - u.hypot(v)).clamp(0.0, 0.2) * 5.0]
            }),
            glow: s.put(128, 128, 3.0, |u, v| {
                let f = (1.0 - u.hypot(v)).max(0.0);
                [1.0, 1.0, 1.0, f * f * (0.4 + 0.6 * f)]
            }),
            star: s.put(64, 64, 0.36, |u, v| {
                let ray = |a: f32, b: f32| (1.0 - a.abs()).max(0.0).powi(2) * (1.0 - b.abs() * 9.0).max(0.0);
                let core = (1.0 - u.hypot(v) * 2.4).max(0.0);
                [1.0, 1.0, 1.0, (ray(u, v) + ray(v, u) + core * core * 1.6).min(1.0)]
            }),
            bubble: [0, 1, 2, 3, 4, 5, 6].map(|k| s.put(128, 128, 0.8, move |u, v| bubble(k, u, v))),
            skull: s.put(64, 64, 0.44, |u, v| {
                let head = u.hypot((v + 0.16) * 1.08) - 0.62;
                let jaw = boxed(u, v - 0.5, 0.34, 0.26, 0.10);
                let mut c = rgb(40, 34, 44, inside(head.min(jaw) - 0.08, 0.08));
                c = over(c, rgb(246, 242, 232, inside(head.min(jaw), 0.06)));
                let eyes = (u.abs() - 0.26).hypot(v + 0.10) - 0.18;
                let nose = (u.abs() * 1.4 + (v - 0.18).abs()) - 0.10;
                let teeth = (u.abs() - 0.12).abs().max((v - 0.6).abs() * 0.2) - 0.025;
                over(c, rgb(40, 34, 44, inside(eyes.min(nose).min(teeth), 0.06)))
            }),
            heart: s.put(64, 64, 0.34, |u, v| {
                let d = heart(u, v);
                let mut c = rgb(150, 20, 50, inside(d - 0.06, 0.08));
                c = over(c, rgb(250, 74, 104, inside(d + 0.03, 0.06)));
                over(c, rgb(255, 196, 206, inside((u + 0.34).hypot(v + 0.32) - 0.13, 0.12) * 0.9))
            }),
            petal: s.put(32, 32, 0.12, |u, v| {
                let d = (u * 1.7).hypot(v) - 0.85;
                [1.0, 0.62 + v * 0.2, 0.76 + v * 0.1, inside(d, 0.12)]
            }),
            flake: s.put(32, 32, 0.16, |u, v| {
                let f = (1.0 - u.hypot(v)).max(0.0);
                [1.0, 1.0, 1.0, (f * 1.7).min(1.0)]
            }),
            arrow: s.put(128, 48, 0.9, |u, v| {
                let shaft = boxed(u, v, 0.72, 0.035, 0.0);
                let tip = heart(-(v) * 3.4, (0.80 - u) * -3.4 + 2.72 - 2.72) / 3.4;
                let fan = ((u + 0.78).abs() - 0.16).max(v.abs() - 0.18 + (u + 0.78) * 0.4);
                let mut c = rgb(142, 92, 56, inside(shaft, 0.04));
                c = over(c, rgb(250, 90, 120, inside(fan, 0.04)));
                over(c, rgb(255, 214, 110, inside(tip, 0.04)))
            }),
            ring: s.put(256, 256, 2.0, |u, v| {
                let (d, a) = (u.hypot(v), v.atan2(u));
                let n = fbm(91, a.cos() * 2.0 + 5.0, a.sin() * 2.0 + 5.0, 3);
                let f = 1.0 - ((d - 0.84) / (0.05 + n * 0.10)).abs();
                [1.0, 1.0, 1.0, f.clamp(0.0, 1.0) * (0.7 + 0.3 * (a * 12.0 / TAU).cos())]
            }),
        };
        art.pixels = s.pixels;
        art
    }

    pub fn all(&self) -> Vec<Sprite> {
        let mut v = [&self.flame[..], &self.cloud, &self.bubble].concat();
        v.extend([self.drop, self.spark, self.puff, self.glow, self.star, self.skull, self.heart]);
        v.extend([self.petal, self.flake, self.arrow, self.ring]);
        v
    }
}

/// ลายสุ่มต่อกันได้ทุกด้าน สี่ช่องคือสี่ลายต่างกัน ใช้แทนการคำนวณสุ่มบนการ์ดจอ
pub fn grit(size: usize) -> Vec<u8> {
    let mut out = vec![0u8; size * size * 4];
    for (channel, (cells, octaves)) in [(8, 5), (12, 5), (10, 4), (16, 4)].into_iter().enumerate() {
        let lattice = |o: usize, x: i32, y: i32, n: i32| {
            hash2(700 + channel as u64 * 10 + o as u64, x.rem_euclid(n), y.rem_euclid(n))
        };
        let mut raw = vec![0.0f32; size * size];
        let (mut n, mut gain) = (cells, 0.5f32);
        for o in 0..octaves {
            for y in 0..size {
                for x in 0..size {
                    let (fx, fy) = (x as f32 / size as f32 * n as f32, y as f32 / size as f32 * n as f32);
                    let (ix, iy) = (fx as i32, fy as i32);
                    let ease = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
                    let (tx, ty) = (ease(fx.fract()), ease(fy.fract()));
                    let a = lattice(o, ix, iy, n) * (1.0 - tx) + lattice(o, ix + 1, iy, n) * tx;
                    let b = lattice(o, ix, iy + 1, n) * (1.0 - tx) + lattice(o, ix + 1, iy + 1, n) * tx;
                    raw[y * size + x] += (a * (1.0 - ty) + b * ty) * gain;
                }
            }
            (n, gain) = (n * 2, gain * 0.55);
        }
        // ยืดให้ค่ากลางอยู่ครึ่งทางและใช้ช่วงเต็ม
        let mean = raw.iter().sum::<f32>() / raw.len() as f32;
        let wide = (raw.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / raw.len() as f32).sqrt();
        for (k, v) in raw.iter().enumerate() {
            out[k * 4 + channel] = ((0.5 + (v - mean) / wide * 0.16).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    out
}
