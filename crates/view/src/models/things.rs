//! ของประกอบฉากและยานพาหนะ

use crate::mesh::{Build, Mat, Mesh, Rgb, Rig, shade, v};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

pub(super) fn pot(b: &mut Build, p: Vec3, r: f32, c: Rgb) {
    b.ink(Mat::Plain, c).lathe(
        p,
        &[(r * 0.6, 0.0), (r, r * 0.8), (r * 0.62, r * 1.6), (r * 0.78, r * 1.75), (r * 0.5, r * 1.75)],
        9,
    );
}
pub(super) fn barrel(b: &mut Build, p: Vec3, r: f32) {
    b.ink(Mat::Wood, [150, 104, 64]).lathe(p, &[(r * 0.8, 0.0), (r, r * 1.2), (r * 0.8, r * 2.4), (0.0, r * 2.4)], 10);
    b.ink(Mat::Metal, [90, 90, 98]).lathe(p, &[(r * 0.95, r * 0.6), (r * 0.99, r * 0.8)], 10).lathe(
        p,
        &[(r * 0.99, r * 1.6), (r * 0.95, r * 1.8)],
        10,
    );
}
pub(super) fn crate_box(b: &mut Build, p: Vec3, s: f32) {
    b.ink(Mat::Wood, [178, 134, 84]).block(p, Vec3::splat(s), 0.02);
    b.ink(Mat::Wood, [136, 96, 60]);
    for x in [-1.0, 1.0] {
        b.slab(p + v(x * s * 0.42, 0.0, 0.0), s * 0.14, s * 1.03, s * 1.05);
    }
}
pub(super) fn lantern(b: &mut Build, p: Vec3, c: Rgb) {
    b.ink(Mat::Glow, c).ball(p, v(0.12, 0.13, 0.12), 6, 0.0);
    b.ink(Mat::Metal, [226, 180, 80]).drum(p + v(0.0, 0.11, 0.0), 0.06, 0.06, 0.04, 7).drum(
        p - v(0.0, 0.15, 0.0),
        0.05,
        0.06,
        0.04,
        7,
    );
}
pub(super) fn tusk(b: &mut Build, p: Vec3, lean: f32, h: f32) {
    b.ink(Mat::Plain, [242, 232, 208]).arc(
        p - v(0.0, 0.1, 0.0),
        p + v(lean * 0.7, h * 0.6, 0.0),
        p + v(lean * 0.1, h * 1.05, 0.0),
        (0.1 * h.sqrt(), 0.012),
        7,
        7,
    );
}
pub(super) fn vent(b: &mut Build, p: Vec3, r: f32) {
    b.ink(Mat::Metal, [170, 176, 188]).block(p, v(r * 2.0, r * 1.1, r * 1.6), 0.03);
    b.ink(Mat::Plain, [50, 54, 66]).lathe(
        p + v(0.0, r * 1.1, 0.0),
        &[(r * 0.66, 0.0), (r * 0.66, 0.03), (0.0, 0.03)],
        10,
    );
}
pub(super) fn flagpole(b: &mut Build, p: Vec3, h: f32) {
    b.ink(Mat::Wood, [150, 120, 84]).log(p, p + v(0.0, h, 0.0), 0.028, 5);
    b.dye(Mat::Cloth, 250).drape(
        [
            p + v(0.02, h * 0.62, 0.0),
            p + v(h * 0.36, h * 0.6, 0.06),
            p + v(h * 0.36, h * 0.9, 0.02),
            p + v(0.02, h * 0.95, 0.0),
        ],
        -0.04,
        4,
    );
    b.ink(Mat::Metal, [244, 200, 90]).ball(p + v(0.0, h, 0.0), Vec3::splat(0.05), 4, 0.0);
}
pub(super) fn street_lamp(b: &mut Build, p: Vec3, h: f32, c: Rgb) {
    b.ink(Mat::Metal, [48, 50, 58]).lathe(p, &[(0.1, 0.0), (0.04, 0.2), (0.03, h - 0.3), (0.08, h - 0.24)], 7);
    b.ink(Mat::Glow, c).lathe(p + v(0.0, h - 0.24, 0.0), &[(0.07, 0.0), (0.12, 0.24)], 6);
    b.ink(Mat::Metal, [48, 50, 58]).cone(p + v(0.0, h, 0.0), 0.16, 0.14, 6);
}

fn fresh(seed: i32) -> Build {
    let mut b = Build::new();
    b.seed(seed);
    b
}

/// กองไฟมีหม้อแขวน
pub fn campfire() -> Mesh {
    let mut b = fresh(20);
    b.ink(Mat::Stone, [160, 152, 142]).around(9, 0.42, |b, k| {
        b.rock(v(0.0, -0.05, 0.0), Vec3::splat(0.22 + (k % 3) as f32 * 0.05));
    });
    b.ink(Mat::Wood, [96, 64, 44]);
    for k in 0..5 {
        let a = k as f32 * 1.26;
        b.log(v(a.cos() * 0.34, 0.02, a.sin() * 0.34), v(-a.cos() * 0.04, 0.32, -a.sin() * 0.04), 0.05, 5);
    }
    b.ink(Mat::Glow, [255, 146, 44]).cone(v(0.0, 0.06, 0.0), 0.24, 0.62, 7);
    b.ink(Mat::Glow, [255, 220, 110]).cone(v(0.02, 0.08, 0.02), 0.13, 0.4, 6);
    b.ink(Mat::Wood, [132, 98, 66]);
    for s in [1.0, -1.0] {
        b.log(v(0.85 * s, -0.1, 0.2), v(0.7 * s, 1.15, 0.0), 0.035, 5).log(
            v(0.85 * s, -0.1, -0.2),
            v(0.7 * s, 1.15, 0.0),
            0.035,
            5,
        );
    }
    b.log(v(-0.85, 1.08, 0.0), v(0.85, 1.08, 0.0), 0.03, 5);
    b.ink(Mat::Plain, [186, 92, 70]);
    for x in [-0.4, 0.42] {
        b.tube(
            &[(v(x, 1.05, 0.0), 0.02), (v(x, 0.92, 0.0), 0.06), (v(x, 0.7, 0.02), 0.09), (v(x, 0.6, 0.02), 0.05)],
            6,
        );
    }
    b.done()
}

/// ป้ายผ้าขึงสีเผ่า
pub fn banner() -> Mesh {
    let mut b = fresh(21);
    b.ink(Mat::Wood, [128, 94, 62]);
    for s in [1.0, -1.0] {
        b.log(v(0.95 * s, -0.2, 0.0), v(1.02 * s, 1.75, 0.0), 0.055, 6);
        b.ink(Mat::Plain, [242, 232, 208]).cone(v(1.03 * s, 1.7, 0.0), 0.08, 0.3, 5);
        b.dye(Mat::Cloth, 220).lathe(v(0.98 * s, 1.3, 0.0), &[(0.08, 0.0), (0.08, 0.14)], 6);
        b.ink(Mat::Wood, [128, 94, 62]);
    }
    b.dye(Mat::Cloth, 240).drape(
        [v(-0.98, 0.5, 0.0), v(0.98, 0.42, 0.0), v(1.0, 1.45, 0.0), v(-1.0, 1.5, 0.0)],
        0.1,
        6,
    );
    b.ink(Mat::Cloth, [250, 246, 236]);
    for z in [0.02, -0.02] {
        b.slab(v(0.0, 0.72, z), 0.5, 0.09, 0.01)
            .slab(v(-0.2, 0.78, z), 0.09, 0.4, 0.01)
            .slab(v(0.12, 0.95, z), 0.09, 0.24, 0.01)
            .slab(v(0.0, 1.14, z), 0.32, 0.08, 0.01);
    }
    b.done()
}

/// หอคอยไม้
pub fn watchtower() -> Mesh {
    let mut b = fresh(22);
    let foot = |s: f32, t: f32, y: f32| v(s * (0.85 - y * 0.1), y, t * (0.85 - y * 0.1));
    b.ink(Mat::Wood, [140, 104, 68]);
    for (s, t) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        b.log(foot(s, t, -0.2), foot(s, t, 4.4), 0.075, 6);
    }
    for y in [1.2, 2.5] {
        for (a, c) in [
            ((1.0, 1.0), (-1.0, 1.0)),
            ((-1.0, 1.0), (-1.0, -1.0)),
            ((-1.0, -1.0), (1.0, -1.0)),
            ((1.0, -1.0), (1.0, 1.0)),
        ] {
            b.log(foot(a.0, a.1, y), foot(c.0, c.1, y + 0.9), 0.04, 5);
        }
    }
    b.block(v(0.0, 3.35, 0.0), v(1.7, 0.12, 1.7), 0.02);
    b.fine(|b| {
        for k in 0..9 {
            b.slab(v(0.0, 0.2 + k as f32 * 0.36, 0.92 - k as f32 * 0.03), 0.5, 0.05, 0.05);
        }
        b.sides(1.6, 1.6, |b, w| {
            b.slab(v(0.0, 3.85, 0.0), w, 0.06, 0.06);
        });
    });
    b.dye(Mat::Cloth, 240).hip(v(0.0, 4.3, 0.0), 1.9, 1.9, 0.8, 0.0, 0.0);
    flagpole(&mut b, v(0.0, 5.0, 0.0), 1.3);
    b.done()
}

pub fn well() -> Mesh {
    let mut b = fresh(23);
    b.ink(Mat::Stone, [172, 166, 156]).lathe(
        v(0.0, -0.3, 0.0),
        &[(0.55, 0.0), (0.52, 0.8), (0.4, 0.8), (0.4, 0.55)],
        12,
    );
    b.ink(Mat::Glass, [50, 120, 160]).lathe(v(0.0, 0.3, 0.0), &[(0.4, 0.0), (0.0, 0.01)], 12);
    b.ink(Mat::Wood, [130, 94, 62])
        .slab(v(0.5, 0.0, 0.0), 0.09, 1.5, 0.09)
        .slab(v(-0.5, 0.0, 0.0), 0.09, 1.5, 0.09)
        .log(v(-0.55, 1.15, 0.0), v(0.55, 1.15, 0.0), 0.05, 6);
    b.dye(Mat::Tile, 225).gable(v(0.0, 1.45, 0.0), 1.35, 1.0, 0.45, 0.0);
    b.done()
}

pub fn stall(k: usize) -> Mesh {
    let mut b = fresh(24 + k as i32);
    b.ink(Mat::Wood, [140, 100, 64]);
    for (x, z) in [(0.8, 0.5), (-0.8, 0.5), (0.8, -0.5), (-0.8, -0.5)] {
        b.log(v(x, -0.1, z), v(x, if z > 0.0 { 1.25 } else { 1.6 }, z), 0.045, 5);
    }
    b.slab(v(0.0, 0.5, 0.25), 1.7, 0.08, 0.7);
    for s in 0..5 {
        let x = -0.9 + s as f32 * 0.36;
        if s % 2 == 0 {
            b.dye(Mat::Cloth, 245)
        } else {
            b.ink(Mat::Cloth, [250, 246, 236])
        };
        b.sheet(&[v(x, 1.18, 0.72), v(x + 0.36, 1.18, 0.72), v(x + 0.36, 1.62, -0.6), v(x, 1.62, -0.6)]);
    }
    let goods: [[Rgb; 3]; 2] =
        [[[226, 74, 54], [246, 180, 60], [120, 176, 70]], [[206, 164, 110], [240, 226, 200], [150, 96, 60]]];
    for t in 0..12 {
        let c = goods[k % 2][t / 4];
        b.ink(Mat::Plain, c).ball(
            v(-0.62 + (t / 4) as f32 * 0.56 + (t % 2) as f32 * 0.18, 0.65, 0.1 + (t % 4 / 2) as f32 * 0.24),
            Vec3::splat(0.1),
            4,
            0.1,
        );
    }
    crate_box(&mut b, v(-0.5, 0.0, -0.2), 0.36);
    b.done()
}

pub fn haystack() -> Mesh {
    let mut b = fresh(26);
    b.ink(Mat::Thatch, [226, 190, 96]).lathe(
        v(0.0, -0.1, 0.0),
        &[(0.72, 0.0), (0.8, 0.5), (0.5, 1.05), (0.0, 1.35)],
        12,
    );
    b.ink(Mat::Wood, [130, 94, 62]).log(v(0.0, 1.0, 0.0), v(0.03, 1.7, 0.0), 0.03, 5);
    b.done()
}

pub fn fence() -> Mesh {
    let mut b = fresh(27);
    b.ink(Mat::Wood, [146, 110, 74]);
    for k in 0..6 {
        let x = -1.5 + k as f32 * 0.6;
        b.log(v(x, -0.2, 0.0), v(x + 0.03, 0.62 + (k % 2) as f32 * 0.08, 0.0), 0.045, 5);
    }
    for y in [0.24, 0.46] {
        b.log(v(-1.6, y, 0.02), v(1.6, y + 0.03, -0.02), 0.032, 5);
    }
    b.done()
}

/// ราวตากหนังและเนื้อ
pub fn rack() -> Mesh {
    let mut b = fresh(28);
    b.ink(Mat::Wood, [136, 100, 66])
        .log(v(-0.9, -0.1, 0.0), v(-0.85, 1.35, 0.0), 0.045, 5)
        .log(v(0.9, -0.1, 0.0), v(0.85, 1.35, 0.0), 0.045, 5)
        .log(v(-1.05, 1.28, 0.0), v(1.05, 1.28, 0.0), 0.035, 5);
    b.ink(Mat::Cloth, [196, 150, 100]).sheet(&[
        v(-0.7, 0.35, 0.03),
        v(-0.1, 0.3, 0.05),
        v(-0.05, 1.25, 0.0),
        v(-0.75, 1.25, 0.0),
    ]);
    b.ink(Mat::Plain, [178, 70, 58]);
    for x in [0.2, 0.42, 0.64] {
        b.tube(
            &[(v(x, 1.26, 0.0), 0.02), (v(x, 1.1, 0.0), 0.06), (v(x, 0.82, 0.02), 0.085), (v(x, 0.7, 0.02), 0.04)],
            6,
        );
    }
    b.done()
}

pub fn lamp(neon: bool) -> Mesh {
    let mut b = fresh(29);
    if neon {
        b.ink(Mat::Plain, [230, 234, 242]).arc(
            v(0.0, -0.1, 0.0),
            v(0.0, 2.6, 0.0),
            v(0.7, 2.5, 0.0),
            (0.07, 0.04),
            7,
            7,
        );
        b.ink(Mat::Glow, [120, 240, 255]).block(v(0.72, 2.4, 0.0), v(0.5, 0.07, 0.16), 0.02);
    } else {
        street_lamp(&mut b, Vec3::ZERO, 1.9, [255, 214, 130]);
    }
    b.done()
}

pub fn bench() -> Mesh {
    let mut b = fresh(30);
    b.ink(Mat::Wood, [168, 116, 70]).slab(v(0.0, 0.26, 0.0), 1.1, 0.06, 0.34).posed(
        v(0.0, 0.36, -0.18),
        Quat::from_rotation_x(-0.2),
        |b| {
            b.slab(Vec3::ZERO, 1.1, 0.3, 0.05);
        },
    );
    b.ink(Mat::Metal, [54, 56, 64]).slab(v(0.45, 0.0, 0.0), 0.06, 0.28, 0.32).slab(
        v(-0.45, 0.0, 0.0),
        0.06,
        0.28,
        0.32,
    );
    b.done()
}

pub fn fountain() -> Mesh {
    let mut b = fresh(31);
    b.ink(Mat::Stone, [206, 200, 188]).lathe(
        v(0.0, -0.3, 0.0),
        &[(1.25, 0.0), (1.25, 0.62), (1.05, 0.62), (1.05, 0.45)],
        18,
    );
    b.ink(Mat::Glass, [70, 170, 200]).lathe(v(0.0, 0.2, 0.0), &[(1.06, 0.0), (0.0, 0.01)], 18);
    b.ink(Mat::Stone, [214, 208, 196]).lathe(
        v(0.0, 0.1, 0.0),
        &[(0.26, 0.0), (0.15, 0.7), (0.6, 0.95), (0.55, 1.0), (0.12, 0.95), (0.1, 1.4), (0.0, 1.5)],
        14,
    );
    b.ink(Mat::Glass, [150, 220, 236]).lathe(v(0.0, 0.0, 0.0), &[(0.72, 0.25), (0.62, 1.02)], 14);
    b.done()
}

pub fn balloon() -> Mesh {
    let mut b = fresh(32);
    b.rig(Rig::Hover);
    let c = v(0.0, 3.0, 0.0);
    for k in 0..12 {
        let (a0, a1) = (k as f32 / 12.0 * TAU, (k + 1) as f32 / 12.0 * TAU);
        let colors: [Rgb; 4] = [[240, 90, 80], [250, 200, 80], [90, 180, 210], [150, 90, 190]];
        if k % 2 == 0 {
            b.dye(Mat::Cloth, 245)
        } else {
            b.ink(Mat::Cloth, colors[k / 2 % 4])
        };
        let ring = |r: usize, a: f32| {
            let f = r as f32 / 9.0;
            let t = f * PI * 0.88;
            let rad = 1.35 * t.sin() * (1.0 - 0.1 * f);
            c + v(a.cos() * rad, 1.35 * t.cos() - f * f * 0.45, a.sin() * rad)
        };
        for r in 0..9 {
            b.face(&[ring(r, a1), ring(r, a0), ring(r + 1, a0), ring(r + 1, a1)]);
        }
    }
    b.ink(Mat::Wood, [170, 122, 74]).block(v(0.0, 0.0, 0.0), v(0.6, 0.46, 0.6), 0.05);
    for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        b.log(v(x * 0.26, 0.42, z * 0.26), v(x * 0.36, 1.4, z * 0.36), 0.014, 4);
    }
    b.ink(Mat::Glow, [255, 170, 70]).cone(v(0.0, 0.8, 0.0), 0.09, 0.32, 6);
    b.done()
}

/// รถลอย หันหน้าไป +z
pub fn hover_car(k: usize) -> Mesh {
    let mut b = fresh(33 + k as i32);
    b.rig(Rig::Hover);
    let c: Rgb = [[244, 106, 168], [250, 190, 50], [70, 210, 180]][k % 3];
    b.ink(Mat::Plain, c).block(v(0.0, 0.2, 0.0), v(0.62, 0.26, 1.5), 0.1);
    b.tube(&[(v(0.0, 0.3, 0.6), 0.27), (v(0.0, 0.27, 1.05), 0.08)], 8);
    b.ink(Mat::Glass, [26, 30, 46]).ball(v(0.0, 0.45, 0.05), v(0.25, 0.2, 0.5), 7, 0.0);
    for s in [1.0, -1.0] {
        b.ink(Mat::Plain, shade(c, 0.8)).block(v(0.45 * s, 0.14, -0.42), v(0.24, 0.24, 0.7), 0.08);
        b.ink(Mat::Glow, [130, 246, 255]).block(v(0.45 * s, 0.18, -0.8), v(0.16, 0.14, 0.05), 0.02);
        b.ink(Mat::Glow, [255, 246, 210]).ball(v(0.2 * s, 0.33, 0.8), v(0.06, 0.04, 0.05), 4, 0.0);
    }
    b.ink(Mat::Glow, [60, 236, 226]).slab(v(0.0, 0.17, 0.0), 0.4, 0.03, 1.2);
    b.done()
}

fn wheel(b: &mut Build, p: Vec3, r: f32, c: Rgb) {
    b.posed(p, Quat::from_rotation_z(PI / 2.0), |b| {
        b.ink(Mat::Wood, c).lathe(v(0.0, -0.04, 0.0), &[(r * 0.78, 0.0), (r, 0.0), (r, 0.08), (r * 0.78, 0.08)], 12);
        b.lathe(v(0.0, -0.05, 0.0), &[(0.0, 0.0), (r * 0.2, 0.0), (r * 0.2, 0.1), (0.0, 0.1)], 6);
        for k in 0..3 {
            let a = k as f32 * PI / 3.0;
            b.log(
                v(a.cos() * r * 0.8, 0.0, a.sin() * r * 0.8),
                v(-a.cos() * r * 0.8, 0.0, -a.sin() * r * 0.8),
                0.025,
                4,
            );
        }
    });
}

/// 0 คาราวาน 1 เกวียนผู้อพยพ 2 รถบรรทุก 3 รถไถอวกาศ
pub fn wagon(k: usize) -> Mesh {
    let mut b = fresh(40 + k as i32);
    match k {
        0 | 1 => {
            b.ink(Mat::Wood, [150, 106, 66]).block(v(0.0, 0.42, -0.4), v(0.85, 0.34, 1.4), 0.04);
            for (x, z) in [(0.5, 0.05), (-0.5, 0.05), (0.5, -0.85), (-0.5, -0.85)] {
                wheel(&mut b, v(x, 0.33, z), 0.33, [120, 82, 54]);
            }
            if k == 1 {
                b.dye(Mat::Cloth, 248).posed(v(0.0, 0.74, -0.4), Quat::from_rotation_x(PI / 2.0), |b| {
                    b.lathe(v(0.0, -0.72, 0.0), &[(0.0, 0.0), (0.46, 0.0), (0.5, 0.7), (0.46, 1.44), (0.0, 1.44)], 12);
                });
            } else {
                barrel(&mut b, v(0.2, 0.76, -0.1), 0.2);
                crate_box(&mut b, v(-0.18, 0.76, -0.15), 0.36);
                crate_box(&mut b, v(0.0, 0.76, -0.72), 0.44);
                b.dye(Mat::Cloth, 240).block(v(0.0, 1.18, -0.72), v(0.5, 0.1, 0.5), 0.04);
            }
            b.ink(Mat::Wood, [120, 82, 54]).log(v(0.22, 0.52, 0.3), v(0.2, 0.62, 1.3), 0.025, 4).log(
                v(-0.22, 0.52, 0.3),
                v(-0.2, 0.62, 1.3),
                0.025,
                4,
            );
            b.at(v(0.0, 0.0, 1.15), |b| super::folk::horse_body(b, [150, 104, 68]));
        }
        2 => {
            b.ink(Mat::Metal, [60, 62, 70]).block(v(0.0, 0.26, 0.0), v(0.8, 0.14, 2.2), 0.03);
            b.dye(Mat::Plain, 235).block(v(0.0, 0.4, 0.75), v(0.8, 0.7, 0.62), 0.1);
            b.block(v(0.0, 0.4, 1.15), v(0.66, 0.36, 0.4), 0.08);
            b.ink(Mat::Glass, [80, 110, 130]).block(v(0.0, 0.76, 0.78), v(0.7, 0.26, 0.64), 0.03);
            b.ink(Mat::Wood, [156, 112, 72]).block(v(0.0, 0.4, -0.4), v(0.86, 0.36, 1.5), 0.03);
            for k in 0..3 {
                crate_box(&mut b, v((k % 2) as f32 * 0.3 - 0.15, 0.7, -0.9 + k as f32 * 0.42), 0.4);
            }
            for (x, z) in [(0.42, 0.95), (-0.42, 0.95), (0.42, -0.7), (-0.42, -0.7)] {
                wheel(&mut b, v(x, 0.22, z), 0.22, [40, 40, 46]);
            }
            b.ink(Mat::Glow, [255, 240, 180]).ball(v(0.22, 0.6, 1.36), Vec3::splat(0.06), 4, 0.0).ball(
                v(-0.22, 0.6, 1.36),
                Vec3::splat(0.06),
                4,
                0.0,
            );
        }
        _ => return hover_car(1),
    }
    b.done()
}

/// เรือ 0 เรือใบ 1 เรือสำเภาใหญ่ 2 เรือกลไฟ
pub fn boat(k: usize) -> Mesh {
    let mut b = fresh(50 + k as i32);
    b.rig(Rig::Hover);
    let long = [1.5, 2.2, 2.5][k];
    let hull = |b: &mut Build, c: Rgb, y0: f32, y1: f32, wide: f32| {
        let row = |y: f32, w: f32| -> Vec<Vec3> {
            (0..=8)
                .map(|t| {
                    let f = t as f32 / 8.0 * 2.0 - 1.0;
                    v(w * (1.0 - f.abs().powf(2.4)).max(0.0), y + f.abs().powi(3) * 0.28, f * long)
                })
                .collect()
        };
        b.ink(Mat::Wood, c);
        let (low, top) = (row(y0, wide * 0.62), row(y1, wide));
        for s in [1.0f32, -1.0] {
            for t in 0..8 {
                let m = |p: Vec3| v(p.x * s, p.y, p.z);
                let mut q = [m(low[t]), m(low[t + 1]), m(top[t + 1]), m(top[t])];
                if s > 0.0 {
                    q.swap(0, 1);
                    q.swap(2, 3);
                }
                b.face(&q);
            }
        }
        for t in 0..8 {
            let d = |p: Vec3, s: f32| v(p.x * s * 0.96, p.y - 0.05, p.z);
            b.face(&[d(top[t], -1.0), d(top[t + 1], -1.0), d(top[t + 1], 1.0), d(top[t], 1.0)]);
        }
    };
    let mast = |b: &mut Build, z: f32, h: f32, w: f32| {
        b.ink(Mat::Wood, [136, 98, 64]).log(v(0.0, 0.2, z), v(0.0, h, z), 0.05, 6).log(
            v(-w / 2.0, h * 0.92, z),
            v(w / 2.0, h * 0.92, z),
            0.03,
            5,
        );
        b.dye(Mat::Cloth, 250).drape(
            [
                v(-w / 2.0, h * 0.4, z + 0.12),
                v(w / 2.0, h * 0.4, z + 0.12),
                v(w / 2.0, h * 0.91, z + 0.03),
                v(-w / 2.0, h * 0.91, z + 0.03),
            ],
            -0.18,
            5,
        );
    };
    match k {
        0 => {
            hull(&mut b, [156, 106, 66], -0.3, 0.32, 0.52);
            mast(&mut b, 0.1, 2.2, 1.4);
        }
        1 => {
            hull(&mut b, [132, 84, 54], -0.4, 0.55, 0.75);
            b.ink(Mat::Wood, [160, 108, 66]).block(v(0.0, 0.5, -1.5), v(1.0, 0.6, 0.9), 0.06);
            for (z, h) in [(1.1, 2.7), (0.0, 3.3), (-1.0, 2.6)] {
                mast(&mut b, z, h, 1.5);
            }
            b.ink(Mat::Glow, [255, 214, 130]).ball(v(0.0, 1.2, -1.95), Vec3::splat(0.08), 4, 0.0);
        }
        _ => {
            hull(&mut b, [70, 76, 92], -0.4, 0.5, 0.75);
            b.ink(Mat::Plain, [240, 240, 236]).block(v(0.0, 0.45, -0.3), v(0.9, 0.5, 2.2), 0.05).block(
                v(0.0, 0.92, 0.1),
                v(0.7, 0.36, 1.1),
                0.05,
            );
            b.dye(Mat::Metal, 235).drum(v(0.0, 1.2, -0.1), 0.2, 0.19, 0.8, 10).drum(
                v(0.0, 1.2, -0.75),
                0.2,
                0.19,
                0.7,
                10,
            );
            b.ink(Mat::Plain, [30, 30, 36]).drum(v(0.0, 1.98, -0.1), 0.21, 0.21, 0.12, 10);
            b.ink(Mat::Glass, [80, 120, 150]).slab(v(0.0, 1.02, 0.66), 0.6, 0.16, 0.02);
        }
    }
    b.done()
}

pub fn tank() -> Mesh {
    let mut b = fresh(60);
    b.ink(Mat::Metal, [98, 108, 82]).block(v(0.0, 0.25, 0.0), v(0.85, 0.36, 1.7), 0.08);
    b.dye(Mat::Metal, 190).block(v(0.0, 0.58, -0.1), v(0.62, 0.3, 0.8), 0.1);
    b.ink(Mat::Metal, [80, 88, 70]).log(v(0.0, 0.74, 0.2), v(0.0, 0.82, 1.35), 0.055, 7);
    for s in [1.0, -1.0] {
        b.ink(Mat::Metal, [52, 52, 56]).block(v(0.48 * s, 0.0, 0.0), v(0.24, 0.42, 1.8), 0.14);
    }
    b.done()
}

pub fn flag() -> Mesh {
    let mut b = fresh(61);
    b.rig(Rig::Flag);
    b.ink(Mat::Wood, [140, 104, 70]).log(v(0.0, -0.2, 0.0), v(0.0, 3.4, 0.0), 0.05, 6);
    b.ink(Mat::Metal, [244, 200, 90]).cone(v(0.0, 3.36, 0.0), 0.09, 0.3, 6);
    b.joint(1, v(0.0, 2.8, 0.0), |b| {
        b.dye(Mat::Cloth, 250).drape(
            [v(0.04, 2.35, 0.0), v(1.5, 2.35, 0.0), v(1.5, 3.25, 0.0), v(0.04, 3.25, 0.0)],
            0.0,
            9,
        );
    });
    b.done()
}

pub fn snowman() -> Mesh {
    let mut b = fresh(62);
    let snow: Rgb = [244, 248, 252];
    b.ink(Mat::Plain, snow)
        .ball(v(0.0, 0.3, 0.0), v(0.38, 0.34, 0.38), 7, 0.05)
        .ball(v(0.0, 0.76, 0.0), v(0.27, 0.25, 0.27), 7, 0.05)
        .ball(v(0.0, 1.1, 0.0), v(0.2, 0.19, 0.2), 7, 0.0);
    b.ink(Mat::Plain, [240, 130, 50]).posed(v(0.0, 1.1, 0.18), Quat::from_rotation_x(PI / 2.0), |b| {
        b.cone(Vec3::ZERO, 0.04, 0.22, 5);
    });
    b.dye(Mat::Cloth, 235).lathe(v(0.0, 0.9, 0.0), &[(0.21, 0.0), (0.23, 0.05), (0.2, 0.1)], 10);
    b.ink(Mat::Plain, [34, 32, 40]).drum(v(0.0, 1.26, 0.0), 0.24, 0.24, 0.03, 10).drum(
        v(0.0, 1.28, 0.0),
        0.15,
        0.14,
        0.24,
        10,
    );
    for s in [1.0, -1.0] {
        b.ball(v(0.07 * s, 1.15, 0.18), Vec3::splat(0.025), 3, 0.0);
        b.ink(Mat::Wood, [110, 78, 52]).log(v(0.22 * s, 0.82, 0.0), v(0.6 * s, 1.05, 0.1), 0.02, 4);
        b.ink(Mat::Plain, [34, 32, 40]);
    }
    b.done()
}

pub fn meteor() -> Mesh {
    let mut b = fresh(63);
    b.ink(Mat::Stone, [92, 62, 54]).ball(Vec3::ZERO, Vec3::splat(3.2), 8, 0.3);
    b.ink(Mat::Glow, [255, 130, 40]);
    for k in 0..16 {
        let (up, a) = (1.0 - (k as f32 + 0.5) / 8.0, k as f32 * 2.4);
        let f = (1.0 - up * up).sqrt();
        b.ball(v(a.cos() * f, up, a.sin() * f) * 2.9, Vec3::splat(0.55), 4, 0.4);
    }
    b.done()
}

/// กองวัสดุของเมืองอุตสาหกรรม
pub fn yard() -> Mesh {
    let mut b = fresh(64);
    for (x, z) in [(-0.6, 0.3), (0.0, 0.4), (-0.3, -0.2)] {
        barrel(&mut b, v(x, 0.0, z), 0.24);
    }
    crate_box(&mut b, v(0.6, 0.0, -0.1), 0.5);
    crate_box(&mut b, v(0.62, 0.5, -0.12), 0.36);
    b.ink(Mat::Metal, [196, 92, 60]);
    for k in 0..5 {
        b.log(
            v(-1.0 + (k % 3) as f32 * 0.2 + (k / 3) as f32 * 0.1, 0.1 + (k / 3) as f32 * 0.17, -1.0),
            v(-1.0 + (k % 3) as f32 * 0.2 + (k / 3) as f32 * 0.1, 0.1 + (k / 3) as f32 * 0.17, 0.0),
            0.09,
            7,
        );
    }
    b.done()
}
