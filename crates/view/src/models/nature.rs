//! ต้นไม้ หิน พุ่มไม้ และแร่

use crate::mesh::{Build, Mat, Mesh, Rgb, Rig, blend, shade, v};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

const BARK: Rgb = [112, 78, 52];

fn grown(seed: i32) -> Build {
    let mut b = Build::new();
    b.seed(seed).rig(Rig::Sway);
    b
}

fn trunk(b: &mut Build, bark: Rgb, h: f32, r: f32, lean: f32) -> Vec3 {
    let top = v(lean, h, lean * 0.4);
    b.ink(Mat::Wood, bark);
    b.tube(
        &[
            (v(0.0, -0.3, 0.0), r * 1.9),
            (v(0.0, 0.12, 0.0), r * 1.35),
            (v(lean * 0.3, h * 0.5, 0.0), r),
            (top, r * 0.7),
        ],
        7,
    );
    b.fine(|b| {
        for k in 0..4 {
            let a = k as f32 * 1.7 + 0.4;
            b.log(
                v(a.cos() * r * 2.6, -0.1, a.sin() * r * 2.6),
                v(a.cos() * r * 0.4, h * 0.2, a.sin() * r * 0.4),
                r * 0.42,
                5,
            );
        }
    });
    top
}

/// พุ่มใบ: ก้อนทึบด้านในกับแผ่นใบรอบนอก
fn crown(b: &mut Build, c: Vec3, r: Vec3, color: Rgb, cards: usize, size: f32) {
    b.ink(Mat::Leaf, shade(color, 0.80)).ball(c, r * 0.9, 5, 0.34);
    b.ink(Mat::Leaf, color);
    b.fine(|b| {
        b.leaves(c, r, cards, size);
    });
}

pub fn oak(seed: i32, color: Rgb) -> Mesh {
    let mut b = grown(seed);
    let h = 1.7 + b.luck() * 0.5;
    let lean = b.between(-0.2, 0.2);
    let top = trunk(&mut b, BARK, h, 0.17, lean);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + seed as f32;
        let out = top + v(a.cos() * 0.95, 0.35 + b.luck() * 0.4, a.sin() * 0.95);
        b.ink(Mat::Wood, BARK).log(top - v(0.0, 0.45, 0.0), out, 0.09, 5);
        let r = b.between(0.8, 1.05);
        crown(&mut b, out, v(r, r * 0.82, r), shade(color, 0.93), 34, 0.72);
    }
    let r = 1.12 + b.luck() * 0.25;
    crown(&mut b, top + v(0.0, 1.15, 0.0), v(r, r * 0.86, r), color, 52, 0.78);
    b.done()
}

pub fn birch(seed: i32) -> Mesh {
    let mut b = grown(seed);
    let top = trunk(&mut b, [226, 222, 210], 2.5, 0.11, 0.2);
    b.fine(|b| {
        b.ink(Mat::Plain, [52, 46, 44]);
        for k in 0..7 {
            let a = k as f32 * 2.1;
            b.slab(v(a.cos() * 0.1 + 0.04, 0.4 + k as f32 * 0.29, a.sin() * 0.1), 0.09, 0.045, 0.09);
        }
    });
    for (k, y) in [(0, 0.0), (1, 0.75), (2, -0.6)] {
        let r = [0.86, 0.62, 0.55][k];
        let side = [0.0, 0.1, 0.45][k];
        crown(&mut b, top + v(side, y, side * -0.6), v(r, r * 1.05, r), [168, 178, 62], 32, 0.55);
    }
    b.done()
}

/// สนชั้นๆ กิ่งห้อยเป็นแฉก
pub fn pine(seed: i32, color: Rgb, tall: f32) -> Mesh {
    let mut b = grown(seed);
    trunk(&mut b, [104, 70, 48], tall * 0.5, 0.14, 0.0);
    let tiers = 5;
    for t in 0..tiers {
        let f = t as f32 / tiers as f32;
        let (y, r) = (0.75 + f * (tall - 1.1), (1.0 - f).powf(0.85) * 1.22 + 0.16);
        let c = shade(color, 0.80 + f * 0.34);
        let drop = 0.75 * (1.0 - f * 0.4);
        b.ink(Mat::Leaf, shade(c, 0.86));
        b.lathe(v(0.0, y, 0.0), &[(0.0, 0.05), (r * 0.8, -0.12), (0.0, drop + 0.35)], 8);
        b.fine(|b| {
            let n = 11 - t;
            for k in 0..n {
                let a = (k as f32 + t as f32 * 0.5) / n as f32 * TAU;
                let r = r * b.between(0.92, 1.16);
                let c = shade(c, b.between(0.92, 1.12));
                b.ink(Mat::Leaf, c);
                let dir = v(a.cos(), 0.0, a.sin());
                let side = v(-a.sin(), 0.0, a.cos()) * (r * 0.36);
                let root = v(0.0, y + drop * 0.62, 0.0) + dir * 0.06;
                let mid = v(0.0, y + drop * 0.16, 0.0) + dir * r * 0.62;
                let tip = v(0.0, y - 0.22 - b.luck() * 0.12, 0.0) + dir * r;
                b.face(&[root, mid + side, mid + v(0.0, 0.1, 0.0)]).face(&[root, mid + v(0.0, 0.1, 0.0), mid - side]);
                b.face(&[mid + v(0.0, 0.1, 0.0), mid + side, tip]).face(&[mid + v(0.0, 0.1, 0.0), tip, mid - side]);
                b.ink(Mat::Leaf, shade(c, 0.62));
                b.face(&[tip, mid + side, root - v(0.0, 0.2, 0.0)]).face(&[mid - side, tip, root - v(0.0, 0.2, 0.0)]);
            }
        });
    }
    b.ink(Mat::Leaf, shade(color, 1.16)).cone(v(0.0, tall - 0.25, 0.0), 0.2, 0.6, 6);
    b.done()
}

pub fn jungle(seed: i32, color: Rgb) -> Mesh {
    let mut b = grown(seed);
    let top = trunk(&mut b, [122, 94, 66], 3.2, 0.2, 0.25);
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + seed as f32;
        let out = top + v(a.cos() * 1.05, -0.05 + b.luck() * 0.35, a.sin() * 1.05);
        b.ink(Mat::Wood, [122, 94, 66]).log(top - v(0.0, 0.7, 0.0), out, 0.08, 5);
        crown(&mut b, out, v(0.92, 0.5, 0.92), shade(color, 0.92), 26, 0.8);
    }
    crown(&mut b, top + v(0.0, 0.5, 0.0), v(1.15, 0.62, 1.15), color, 34, 0.85);
    b.fine(|b| {
        b.ink(Mat::Leaf, shade(color, 0.7));
        for k in 0..5 {
            let a = k as f32 * 1.3;
            let p = top + v(a.cos() * 1.1, -0.1, a.sin() * 1.1);
            b.arc(p, p + v(0.1, -0.7, 0.05), p + v(-0.05, -1.4, 0.0), (0.03, 0.015), 4, 3);
        }
    });
    b.done()
}

pub fn palm(seed: i32) -> Mesh {
    let mut b = grown(seed);
    let lean = 0.6 + b.luck() * 0.5;
    b.ink(Mat::Wood, [150, 118, 80]);
    b.arc(v(0.0, -0.2, 0.0), v(0.1, 1.8, 0.0), v(lean, 3.1, 0.0), (0.17, 0.1), 7, 7);
    let top = v(lean, 3.1, 0.0);
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU + 0.2;
        let (dir, side) = (v(a.cos(), 0.0, a.sin()), v(-a.sin(), 0.0, a.cos()));
        b.ink(Mat::Leaf, shade([88, 160, 60], 0.85 + (k % 3) as f32 * 0.12));
        let spine = |f: f32| top + dir * (f * 1.55) + v(0.0, 0.42 * (f * PI).sin() - f * f * 0.8, 0.0);
        for s in 0..4 {
            let (f, g) = (s as f32 / 4.0, (s + 1) as f32 / 4.0);
            let w = |f: f32| side * (0.26 * (f * PI * 0.92 + 0.12).sin());
            let droop = v(0.0, -0.13, 0.0);
            b.sheet(&[spine(f), spine(f) + w(f) + droop, spine(g) + w(g) + droop, spine(g)]);
            b.sheet(&[spine(f), spine(g), spine(g) - w(g) + droop, spine(f) - w(f) + droop]);
        }
    }
    b.fine(|b| {
        b.ink(Mat::Plain, [122, 76, 40]);
        for k in 0..3 {
            let a = k as f32 * 2.1;
            b.ball(top + v(a.cos() * 0.16, -0.14, a.sin() * 0.16), Vec3::splat(0.11), 4, 0.0);
        }
    });
    b.done()
}

pub fn acacia(seed: i32) -> Mesh {
    let mut b = grown(seed);
    b.ink(Mat::Wood, [128, 98, 68]);
    b.arc(v(0.0, -0.2, 0.0), v(0.1, 0.9, 0.0), v(0.5, 1.9, 0.1), (0.15, 0.08), 4, 6);
    b.arc(v(0.05, 0.6, 0.0), v(-0.4, 1.2, 0.1), v(-0.7, 1.95, -0.1), (0.1, 0.06), 4, 5);
    for (p, r) in [(v(0.55, 2.1, 0.1), 1.15), (v(-0.75, 2.15, -0.1), 0.95), (v(0.0, 2.35, 0.35), 0.8)] {
        crown(&mut b, p, v(r, 0.26, r), [146, 160, 62], 30, 0.62);
    }
    b.done()
}

pub fn cactus(k: i32) -> Mesh {
    let mut b = grown(k);
    b.rig(Rig::Still).ink(Mat::Leaf, [86, 142, 78]);
    let body = |b: &mut Build, p: Vec3, r: f32, h: f32| {
        b.lathe(p, &[(r * 0.86, -0.1), (r, h * 0.4), (r * 0.92, h * 0.85), (r * 0.55, h * 0.97), (0.0, h)], 9);
    };
    if k == 0 {
        body(&mut b, Vec3::ZERO, 0.2, 1.9);
        for (s, y) in [(1.0, 0.7), (-1.0, 1.0)] {
            b.arc(v(0.1 * s, y, 0.0), v(0.55 * s, y, 0.0), v(0.55 * s, y + 0.5, 0.0), (0.12, 0.13), 5, 8);
            body(&mut b, v(0.55 * s, y + 0.4, 0.0), 0.13, 0.42);
        }
    } else {
        for (x, z, r, h) in [(0.0, 0.0, 0.34, 0.6), (0.42, 0.16, 0.24, 0.42), (-0.32, 0.26, 0.2, 0.34)] {
            body(&mut b, v(x, 0.0, z), r, h);
            b.ink(Mat::Plain, [240, 120, 150]).ball(v(x, h, z), v(0.09, 0.06, 0.09), 3, 0.3);
            b.ink(Mat::Leaf, [104, 152, 84]);
        }
    }
    b.done()
}

pub fn bush(seed: i32, color: Rgb, flower: Option<Rgb>) -> Mesh {
    let mut b = grown(seed);
    for (x, z, r) in [(0.0, 0.0, 0.46), (0.42, 0.14, 0.32), (-0.34, 0.24, 0.34)] {
        crown(&mut b, v(x, r * 0.6, z), v(r, r * 0.85, r), color, 20, 0.42);
    }
    if let Some(c) = flower {
        b.fine(|b| {
            b.ink(Mat::Plain, c);
            for k in 0..12 {
                let a = k as f32 * 2.4;
                let r = 0.2 + (k % 4) as f32 * 0.12;
                b.ball(v(a.cos() * r, 0.66 - r * 0.5, a.sin() * r + 0.1), v(0.07, 0.05, 0.07), 3, 0.0);
            }
        });
    }
    b.done()
}

pub fn flowers(seed: i32, colors: [Rgb; 2]) -> Mesh {
    let mut b = grown(seed);
    for k in 0..9 {
        let (a, r) = (k as f32 * 2.4, 0.08 + (k as f32 * 0.02) + b.luck() * 0.3);
        let h = b.between(0.16, 0.34);
        let p = v(a.cos() * r, 0.0, a.sin() * r);
        b.ink(Mat::Leaf, [84, 144, 56]).log(p, p + v(0.02, h, 0.0), 0.012, 3);
        b.ink(Mat::Plain, colors[k % 2]);
        for q in 0..5 {
            let t = q as f32 / 5.0 * TAU;
            let (x, z) = (t.cos() * 0.075, t.sin() * 0.075);
            let up = p + v(0.02, h, 0.0);
            b.face(&[up, up + v(x - z * 0.6, 0.03, z + x * 0.6), up + v(x + z * 0.6, 0.03, z - x * 0.6)]);
        }
        b.ink(Mat::Plain, [255, 214, 80]).ball(p + v(0.02, h + 0.02, 0.0), v(0.03, 0.02, 0.03), 3, 0.0);
    }
    b.done()
}

/// กลุ่มโขดหิน
pub fn rocks(seed: i32, color: Rgb, big: f32) -> Mesh {
    let mut b = Build::new();
    b.seed(seed);
    b.ink(Mat::Stone, color).rock(Vec3::ZERO, v(1.45, 1.2, 1.25) * big);
    b.ink(Mat::Stone, shade(color, 0.94)).rock(v(-0.45, 0.0, 0.3) * big, v(1.2, 0.7, 1.0) * big);
    for k in 0..4 {
        let a = k as f32 * 1.7 + seed as f32;
        let r = b.between(0.62, 0.95) * big;
        let s = b.between(0.32, 0.8) * big;
        let c = shade(color, b.between(0.88, 1.08));
        b.ink(Mat::Stone, c).rock(v(a.cos() * r, 0.0, a.sin() * r), v(s, s * 0.85, s * 1.1));
    }
    b.done()
}

/// แท่งหินสูงแบบทะเลทราย
pub fn pillars(seed: i32, color: Rgb) -> Mesh {
    let mut b = Build::new();
    b.seed(seed);
    for k in 0..5 {
        let a = k as f32 * 1.35 + seed as f32;
        let h = [3.4, 2.5, 2.1, 1.5, 1.0][k];
        let r = if k == 0 { 0.0 } else { 0.75 + k as f32 * 0.09 };
        let c = shade(color, b.between(0.9, 1.08));
        b.ink(Mat::Stone, c).rock(v(a.cos() * r, 0.0, a.sin() * r), v(1.15, h, 1.05));
    }
    b.done()
}

pub fn ore(kind: usize) -> Mesh {
    let mut b = Build::new();
    b.seed(70 + kind as i32);
    let gem: Rgb = [[222, 124, 74], [150, 158, 176], [44, 42, 50], [34, 28, 36], [150, 100, 60], [255, 206, 74]][kind];
    match kind {
        3 => {
            b.ink(Mat::Stone, [128, 116, 104]).rock(v(0.0, 0.0, 0.0), v(1.6, 0.3, 1.5));
            b.ink(Mat::Metal, gem).lathe(v(0.0, 0.18, 0.0), &[(0.55, 0.0), (0.5, 0.03), (0.0, 0.03)], 12);
        }
        4 => {
            // ม้าป่ายืนกินหญ้า
            for (x, z, a) in [(0.0, 0.0, 0.4), (1.1, 0.7, 2.2)] {
                b.turned(v(x, 0.0, z), a, |b| super::folk::horse_body(b, [146, 98, 62]));
            }
        }
        _ => {
            b.ink(Mat::Stone, blend([136, 130, 126], gem, 0.12)).rock(Vec3::ZERO, v(1.5, 1.05, 1.3));
            b.rock(v(0.8, 0.0, 0.4), v(0.8, 0.6, 0.8));
            b.ink(if kind == 2 { Mat::Stone } else { Mat::Metal }, gem);
            for k in 0..9 {
                let a = k as f32 * 2.4;
                let q = Quat::from_rotation_y(a) * Quat::from_rotation_x(0.8 + (k % 3) as f32 * 0.25);
                b.posed(v(a.cos() * 0.4, 0.45 + (k % 3) as f32 * 0.12, a.sin() * 0.36), q, |b| {
                    b.lathe(Vec3::ZERO, &[(0.09, 0.0), (0.11, 0.2), (0.0, 0.36)], 5);
                });
            }
        }
    }
    b.done()
}

/// ต้นไม้ต่างดาว: ลำต้นเอียงกับลูกกลมลายจุด
pub fn lolli(seed: i32, color: Rgb, spot: Rgb) -> Mesh {
    let mut b = grown(seed);
    let lean = b.between(-0.5, 0.5);
    let h = b.between(1.8, 2.8);
    b.ink(Mat::Wood, [54, 128, 112]);
    b.arc(v(0.0, -0.2, 0.0), v(0.0, h * 0.6, 0.0), v(lean, h, 0.1), (0.13, 0.06), 5, 6);
    let c = v(lean, h + 0.55, 0.1);
    b.ink(Mat::Leaf, color).ball(c, v(0.62, 0.74, 0.62), 7, 0.05);
    b.fine(|b| {
        for k in 0..26 {
            let (up, a) = (1.0 - (k as f32 + 0.5) / 13.0, k as f32 * 2.4);
            let f = (1.0 - up * up).sqrt();
            let n = v(a.cos() * f, up, a.sin() * f);
            b.ink(Mat::Glow, spot).ball(c + n * v(0.62, 0.74, 0.62), Vec3::splat(0.075), 3, 0.0);
        }
    });
    b.done()
}

/// หนามยักษ์ต่างดาว
pub fn spikes(seed: i32, low: Rgb, high: Rgb) -> Mesh {
    let mut b = grown(seed);
    for k in 0..4 {
        let a = k as f32 * 1.9 + seed as f32;
        let h = b.between(1.6, 3.6);
        let out = v(a.cos(), 0.0, a.sin());
        let foot = out * 0.35;
        let top = foot + out * h * 0.3 + v(0.0, h, 0.0);
        let mid = foot.lerp(top, 0.45);
        b.ink(Mat::Wood, low).tube(&[(foot - v(0.0, 0.2, 0.0), 0.22), (foot + v(0.0, 0.1, 0.0), 0.15), (mid, 0.1)], 6);
        b.ink(Mat::Wood, high).tube(&[(mid, 0.1), (top, 0.012)], 6);
        b.fine(|b| {
            for t in 0..3 {
                let p = foot.lerp(top, 0.3 + t as f32 * 0.2);
                b.log(p, p + v((a + 2.0 + t as f32).cos() * 0.3, 0.16, (a + t as f32).sin() * 0.3), 0.03, 4);
            }
        });
    }
    b.done()
}

/// ต้นไม้ไหม้มีถ่านแดง ของดาวลาวา
pub fn ember(seed: i32) -> Mesh {
    let mut b = grown(seed);
    let top = trunk(&mut b, [58, 44, 44], 1.8, 0.17, 0.2);
    for k in 0..6 {
        let a = k as f32 * 1.1 + seed as f32;
        let from = v(top.x * 0.6, 0.9 + k as f32 * 0.17, 0.0);
        let to = from + v(a.cos() * 0.9, 0.7, a.sin() * 0.9);
        b.ink(Mat::Wood, [58, 44, 44]).tube(&[(from, 0.08), (from.lerp(to, 0.6), 0.055), (to, 0.02)], 5);
        b.ink(Mat::Leaf, [196, 74, 40]).ball(to, v(0.4, 0.3, 0.4), 4, 0.5);
        b.fine(|b| {
            b.ink(Mat::Leaf, [240, 118, 50]).leaves(to, v(0.46, 0.36, 0.46), 14, 0.36);
        });
    }
    b.done()
}

/// ต้นไม้ที่มองจากไกลมาก ย้อมสีตามชนิด
pub fn far_round() -> Mesh {
    let mut b = Build::new();
    b.ink(Mat::Wood, BARK).lathe(Vec3::ZERO, &[(0.2, -0.1), (0.14, 1.6)], 4);
    b.dye(Mat::Leaf, 255).ball(v(0.0, 2.5, 0.0), v(1.45, 1.35, 1.45), 4, 0.2);
    b.done()
}
pub fn far_cone() -> Mesh {
    let mut b = Build::new();
    b.dye(Mat::Leaf, 255).lathe(Vec3::ZERO, &[(1.15, 0.6), (0.0, 4.3)], 6);
    b.ink(Mat::Wood, BARK).lathe(Vec3::ZERO, &[(0.18, -0.1), (0.14, 0.9)], 4);
    b.done()
}

/// กอหญ้าหนึ่งกอ
pub fn tuft() -> Mesh {
    let mut b = grown(5);
    for k in 0..7 {
        let a = k as f32 * 2.4;
        let foot = v(a.cos() * 0.08, 0.0, a.sin() * 0.08);
        let (side, out) = (v(-a.sin(), 0.0, a.cos()) * 0.026, v(a.cos(), 0.0, a.sin()));
        let h = b.between(0.2, 0.4);
        let (mid, tip) = (foot + out * 0.05 + v(0.0, h * 0.6, 0.0), foot + out * 0.16 + v(0.0, h, 0.0));
        b.ink(Mat::Leaf, [120, 178, 64]);
        b.sheet(&[foot - side, foot + side, mid + side * 0.7, mid - side * 0.7]);
        b.sheet(&[mid - side * 0.7, mid + side * 0.7, tip]);
    }
    b.done()
}
