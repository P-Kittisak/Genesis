//! อาคารใจกลางเมือง วัด โรงงาน และสิ่งก่อสร้างใหญ่

use super::homes::{LOOKS, plinth, roof};
use super::things::{flagpole, lantern, tusk, vent};
use crate::mesh::{Build, Mat, Mesh, Rgb, Rig, blend, shade, v};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

fn based(seed: i32) -> Build {
    let mut b = Build::new();
    b.seed(seed);
    b
}

/// แท่นบูชายุคหิน ซี่โครงยักษ์พาดหินตั้ง
fn stone_shrine() -> Mesh {
    let mut b = based(50);
    let rock: Rgb = [188, 178, 160];
    let bone: Rgb = [242, 234, 214];
    b.ink(Mat::Stone, rock).rock(v(-1.9, -0.2, -0.4), v(1.5, 1.7, 1.4)).rock(v(1.9, -0.2, -0.5), v(1.4, 1.5, 1.4));
    b.rock(v(0.0, -0.2, -1.6), v(2.4, 1.6, 1.5));
    b.block(v(1.55, 0.6, -0.5), v(0.75, 3.0, 0.7), 0.16);
    for (z, h) in [(0.35, 4.4), (-0.45, 3.9)] {
        b.ink(Mat::Plain, bone).arc(v(-2.5, 0.6, z), v(-1.4, h + 1.6, z), v(2.2, h - 0.7, z - 0.3), (0.32, 0.2), 10, 9);
    }
    b.ink(Mat::Plain, bone).ball(v(2.45, 3.4, -0.1), v(0.5, 0.42, 0.42), 6, 0.1);
    b.dye(Mat::Cloth, 245).drape(
        [v(-1.0, 0.7, 0.85), v(1.0, 0.7, 0.85), v(0.95, 2.1, 0.4), v(-0.95, 2.1, 0.4)],
        -0.08,
        5,
    );
    b.ink(Mat::Cloth, [250, 246, 236]).posed(v(0.0, 1.42, 0.72), Quat::from_rotation_x(-0.3), |b| {
        // ตะวันแปดแฉก
        b.posed(Vec3::ZERO, Quat::from_rotation_x(PI / 2.0), |b| {
            b.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.2, 0.0), (0.2, 0.02), (0.0, 0.02)], 12);
        });
        for k in 0..8 {
            b.posed(Vec3::ZERO, Quat::from_rotation_z(k as f32 * PI / 4.0), |b| {
                b.block(v(0.0, 0.26, 0.0), v(0.09, 0.18, 0.02), 0.0);
            });
        }
    });
    b.ink(Mat::Wood, [132, 96, 62]);
    b.log(v(-1.05, -0.2, 0.9), v(-1.0, 2.4, 0.35), 0.09, 6).log(v(1.05, -0.2, 0.9), v(1.0, 2.4, 0.35), 0.09, 6).log(
        v(-1.2, 2.25, 0.4),
        v(1.2, 2.25, 0.4),
        0.08,
        6,
    );
    b.fine(|b| {
        b.ink(Mat::Wood, [150, 112, 74]);
        b.posed(v(1.5, 2.2, -0.1), Quat::from_rotation_x(PI / 2.0), |b| {
            b.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.42, 0.0), (0.42, 0.1), (0.0, 0.12)], 14);
        });
        b.ink(Mat::Stone, [150, 142, 132]).lathe(v(0.0, 0.5, -1.4), &[(0.4, 0.4), (0.62, 0.7), (0.5, 0.72)], 9);
        b.ink(Mat::Glow, [255, 120, 180]).cone(v(0.0, 1.1, -1.4), 0.34, 0.8, 6);
        for s in [1.0, -1.0] {
            tusk(b, v(2.3 * s, 0.0, 1.0), 0.8 * s, 1.5);
            b.ink(Mat::Plain, bone).ball(v(1.02 * s, 2.55, 0.35), v(0.17, 0.16, 0.2), 5, 0.1);
        }
    });
    b.done()
}

/// พีระมิดขั้นบันได
fn pyramid(b: &mut Build, tiers: usize, wide: f32, stone: Rgb, trim: Rgb) -> f32 {
    let mut y = -0.5;
    for t in 0..tiers {
        let w = wide * (1.0 - t as f32 * 0.72 / tiers as f32);
        let h = if t == 0 { 1.15 } else { 0.72 };
        b.ink(Mat::Stone, shade(stone, 0.92 + t as f32 * 0.03)).block(v(0.0, y, 0.0), v(w, h, w), 0.05);
        b.fine(|b| {
            b.ink(Mat::Plaster, trim).sides(w, w, |b, wide| {
                b.slab(v(0.0, y + h - 0.16, 0.0), wide * 0.98, 0.09, 0.05);
            });
        });
        y += h;
    }
    b.ink(Mat::Stone, shade(stone, 1.1));
    let n = 10;
    for k in 0..n {
        let f = k as f32 / n as f32;
        let z = wide / 2.0 * (1.0 - f * 0.66) + 0.22;
        b.slab(v(0.0, -0.3, z), 1.1, 0.3 + y * (f + 0.1), 0.28);
    }
    y
}

fn columns(b: &mut Build, w: f32, d: f32, y: f32, h: f32, n: usize, c: Rgb) {
    let col = |b: &mut Build, x: f32, z: f32| {
        b.ink(Mat::Plaster, c).lathe(
            v(x, y, z),
            &[(0.2, 0.0), (0.2, 0.08), (0.15, 0.14), (0.125, h - 0.16), (0.2, h - 0.08), (0.2, h)],
            8,
        );
        // เสาไม้ทาสีเรียบ มีแต่เสาหินที่มีฐานกับร่อง
        if c[2] < 150 {
            return;
        }
        b.tiny(|b| {
            b.ink(Mat::Plaster, shade(c, 0.93));
            b.slab(v(x, y - 0.01, z), 0.46, 0.07, 0.46).slab(v(x, y + h - 0.05, z), 0.46, 0.07, 0.46);
            // ร่องเสา
            b.ink(Mat::Plaster, shade(c, 0.84));
            for j in 0..6 {
                let a = j as f32 / 6.0 * TAU;
                let (p, q) = (v(a.cos(), 0.0, a.sin()) * 0.148, v(a.cos(), 0.0, a.sin()) * 0.128);
                b.log(v(x, y + 0.18, z) + p, v(x, y + h - 0.2, z) + q, 0.011, 3);
            }
        });
    };
    for k in 0..n {
        let x = (k as f32 / (n - 1) as f32 - 0.5) * w;
        col(b, x, d / 2.0);
        col(b, x, -d / 2.0);
    }
    for k in 1..n - 1 {
        let z = (k as f32 / (n - 1) as f32 - 0.5) * d;
        col(b, w / 2.0, z);
        col(b, -w / 2.0, z);
    }
}

/// ปรางค์และเจดีย์ `kind` 0 ปรางค์ 1 เจดีย์ทอง
fn spire(b: &mut Build, p: Vec3, s: f32, kind: usize) {
    if kind == 0 {
        b.ink(Mat::Plaster, [226, 208, 172]);
        for t in 0..7 {
            let f = t as f32 / 7.0;
            let r = 0.75 * (1.0 - f * f * 0.75) * s;
            b.lathe(p + v(0.0, f * 3.0 * s, 0.0), &[(r * 1.06, 0.0), (r, 0.12 * s), (r * 0.95, 0.43 * s)], 8);
        }
        b.ink(Mat::Metal, [240, 196, 84]).cone(p + v(0.0, 2.95 * s, 0.0), 0.2 * s, 0.9 * s, 7);
    } else {
        b.ink(Mat::Metal, [244, 196, 78]).lathe(
            p,
            &[
                (1.0 * s, 0.0),
                (1.0 * s, 0.2 * s),
                (0.86 * s, 0.22 * s),
                (0.86 * s, 0.4 * s),
                (0.74 * s, 0.42 * s),
                (0.8 * s, 0.7 * s),
                (0.62 * s, 1.15 * s),
                (0.3 * s, 1.45 * s),
                (0.34 * s, 1.5 * s),
                (0.34 * s, 1.62 * s),
                (0.2 * s, 1.7 * s),
                (0.14 * s, 2.1 * s),
                (0.05 * s, 2.9 * s),
                (0.0, 3.4 * s),
            ],
            11,
        );
    }
}

fn walls(b: &mut Build, r: f32, h: f32, stone: Rgb, tower: f32) {
    let n = 6;
    for k in 0..n {
        let (a, c) = (k as f32 / n as f32 * TAU + 0.52, (k + 1) as f32 / n as f32 * TAU + 0.52);
        let (p, q) = (v(a.cos() * r, 0.0, a.sin() * r), v(c.cos() * r, 0.0, c.sin() * r));
        let mid = (p + q) / 2.0;
        let yaw = -(q - p).z.atan2((q - p).x);
        let gate = k == 0;
        b.turned(mid, yaw, |b| {
            let long = (q - p).length();
            b.ink(Mat::Stone, stone).slab(v(0.0, -0.6, 0.0), long, h + 0.6, 0.3);
            b.fine(|b| {
                b.ink(Mat::Stone, shade(stone, 1.06));
                for t in 0..7 {
                    b.slab(v((t as f32 / 6.0 - 0.5) * long * 0.86, h, 0.0), 0.2, 0.22, 0.34);
                }
            });
            if gate {
                b.ink(Mat::Plain, [44, 34, 34]).block(v(0.0, 0.0, 0.0), v(0.8, 1.0, 0.42), 0.1);
            }
        });
        b.ink(Mat::Stone, shade(stone, 0.95)).lathe(
            p,
            &[(0.44, -0.6), (0.38, tower), (0.5, tower + 0.12), (0.5, tower + 0.42), (0.0, tower + 0.42)],
            10,
        );
    }
}

/// อาคารหลักยุค 1 ถึง 5 ตามวัฒนธรรม
fn palace(style: usize, age: usize) -> Mesh {
    let mut b = based(500 + style as i32 * 31 + age as i32);
    let look = LOOKS[style];
    let grand = age as f32 / 5.0;
    let gold: Rgb = [244, 196, 78];
    match (style, age) {
        // ไทย: มณฑปและปรางค์
        (0, 1) => {
            plinth(&mut b, 4.4, 3.4, 0.3, [170, 150, 124]);
            b.ink(Mat::Wood, look.wall).slab(v(0.0, 0.3, 0.0), 3.2, 1.5, 2.2);
            let mut l = look;
            (l.roof, l.roof_mat) = ([202, 164, 92], Mat::Thatch);
            roof(&mut b, &l, v(0.0, 1.8, 0.0), 3.2, 2.2);
        }
        (0, _) => {
            for t in 0..2 + age / 4 {
                let w = 5.4 - t as f32 * 0.8;
                b.ink(Mat::Plaster, shade([236, 226, 208], 1.0 - t as f32 * 0.04));
                b.block(v(0.0, -0.6 + t as f32 * 0.45, 0.0), v(w, 1.0, w * 0.86), 0.06);
            }
            let y = 0.4 + (1 + age / 4) as f32 * 0.45;
            b.ink(Mat::Plaster, [246, 238, 222]).slab(v(0.0, y, 0.0), 2.9, 1.5, 1.9);
            columns(&mut b, 3.4, 2.5, y, 1.5, 5, [226, 64, 52]);
            let mut l = look;
            l.roof = [206, 82, 38];
            roof(&mut b, &l, v(0.0, y + 1.5, 0.0), 3.4, 2.4);
            b.at(v(0.0, y, 0.95), |b| {
                b.door(Vec3::ZERO, 0.7, 1.15, [150, 34, 34], gold);
            });
            if age >= 3 {
                for (x, z) in [(2.15, 1.75), (-2.15, 1.75), (2.15, -1.75), (-2.15, -1.75)] {
                    spire(&mut b, v(x, 0.4, z), if age >= 4 { 0.62 } else { 0.46 }, usize::from(age != 3));
                }
            }
            if age == 5 {
                spire(&mut b, v(0.0, y + 3.0, 0.0), 0.7, 1);
            }
        }
        // กรีก: วิหารเสาหินอ่อน แล้วเป็นโดม
        (1, 5) => {
            plinth(&mut b, 5.2, 4.6, 0.4, [214, 206, 190]);
            b.ink(Mat::Plaster, [244, 236, 218]).slab(v(0.0, 0.4, 0.0), 4.2, 2.0, 3.4);
            b.ink(Mat::Plaster, [226, 212, 186]).slab(v(0.0, 2.4, 0.0), 4.5, 0.2, 3.7);
            b.sides(4.2, 3.4, |b, wide| {
                for x in [-0.32, 0.0, 0.32] {
                    b.window(v(x * wide, 1.05, 0.0), 0.4, 0.8, [226, 212, 186]);
                }
            });
            b.ink(Mat::Plaster, [244, 236, 218]).lathe(v(0.0, 2.6, 0.0), &[(1.45, 0.0), (1.45, 0.9), (1.6, 1.0)], 18);
            b.fine(|b| {
                b.around(12, 1.46, |b, _| {
                    b.ink(Mat::Glass, [70, 96, 118]).slab(v(0.0, 2.75, 0.0), 0.24, 0.55, 0.04);
                });
            });
            b.dye(Mat::Tile, 235).dome(v(0.0, 3.6, 0.0), 1.55, 1.6, 18);
            b.ink(Mat::Plaster, [244, 236, 218]).lathe(v(0.0, 5.1, 0.0), &[(0.34, 0.0), (0.3, 0.5), (0.36, 0.55)], 10);
            b.ink(Mat::Metal, gold).cone(v(0.0, 5.65, 0.0), 0.3, 0.8, 8);
            b.at(v(0.0, 0.0, 0.0), |b| columns(b, 3.4, 4.4, 0.4, 1.9, 5, [246, 240, 226]));
        }
        (1, _) => {
            let c: Rgb = if age == 1 { [206, 172, 126] } else { [244, 238, 224] };
            let w = 3.6 + grand * 1.4;
            for t in 0..3 {
                b.ink(Mat::Stone, shade(c, 0.92)).slab(
                    v(0.0, -0.6 + t as f32 * 0.17, 0.0),
                    w + 1.0 - t as f32 * 0.3,
                    0.75,
                    w * 0.72 + 1.0 - t as f32 * 0.3,
                );
            }
            let (y, h) = (0.49, 1.6 + grand * 0.8);
            b.ink(Mat::Plaster, shade(c, 0.9)).slab(v(0.0, y, 0.0), w * 0.66, h, w * 0.4);
            columns(&mut b, w, w * 0.68, y, h, if age >= 3 { 6 } else { 4 }, c);
            b.ink(Mat::Plaster, c).slab(v(0.0, y + h, 0.0), w + 0.5, 0.3, w * 0.68 + 0.5);
            b.dye(Mat::Plain, 235).slab(v(0.0, y + h + 0.08, 0.0), w + 0.53, 0.12, w * 0.68 + 0.53);
            b.ink(Mat::Plaster, shade(c, 0.94)).gable_walls(v(0.0, y + h + 0.3, 0.0), w + 0.3, w * 0.68 + 0.3, 0.95);
            b.ink(Mat::Tile, look.roof).gable(v(0.0, y + h + 0.3, 0.0), w + 0.7, w * 0.68 + 0.8, 1.1, 0.0);
            b.fine(|b| {
                b.at(v(0.0, y, w * 0.2), |b| {
                    b.door(Vec3::ZERO, 0.8, 1.35, [96, 66, 48], look.trim);
                });
                for x in [-1.0, 1.0] {
                    b.ink(Mat::Metal, gold).cone(v(x * (w / 2.0 + 0.3), y + h + 1.36, 0.0), 0.1, 0.4, 5);
                }
            });
        }
        // ทุ่งหญ้า: กระโจมใหญ่ยอดทอง
        (2, _) => {
            let r = 1.9 + grand * 0.7;
            b.ink(Mat::Stone, [168, 156, 138]).lathe(
                v(0.0, -0.6, 0.0),
                &[(r + 0.9, 0.0), (r + 0.8, 0.85), (0.0, 0.88)],
                18,
            );
            let y = 0.26;
            b.ink(Mat::Cloth, [246, 240, 226]).lathe(
                v(0.0, y, 0.0),
                &[(r, 0.0), (r * 1.02, 1.35), (r * 1.08, 1.42), (0.5, 2.6 + grand)],
                20,
            );
            b.dye(Mat::Cloth, 240).lathe(v(0.0, y, 0.0), &[(r * 1.035, 1.0), (r * 1.045, 1.34)], 20);
            b.dye(Mat::Cloth, 250).lathe(
                v(0.0, y + 0.04, 0.0),
                &[(r * 0.66, 2.0 + grand * 0.5), (0.52, 2.62 + grand)],
                20,
            );
            b.ink(Mat::Metal, gold).lathe(
                v(0.0, y + 2.55 + grand, 0.0),
                &[(0.55, 0.0), (0.45, 0.2), (0.2, 0.3), (0.26, 0.6), (0.0, 1.5)],
                10,
            );
            b.at(v(0.0, y, r), |b| {
                b.door(Vec3::ZERO, 0.8, 1.15, [176, 54, 40], gold);
                b.ink(Mat::Wood, [186, 74, 46]).slab(v(0.55, 0.0, 0.5), 0.12, 1.5, 0.12).slab(
                    v(-0.55, 0.0, 0.5),
                    0.12,
                    1.5,
                    0.12,
                );
                b.dye(Mat::Cloth, 245).drape(
                    [v(-0.8, 1.45, 0.7), v(0.8, 1.45, 0.7), v(0.8, 1.7, 0.0), v(-0.8, 1.7, 0.0)],
                    0.05,
                    4,
                );
            });
            let n = 2 + age;
            for k in 0..n {
                let a = (k as f32 + 0.5) / n as f32 * TAU + PI / 2.0;
                let p = v(a.cos() * (r + 0.6), y, a.sin() * (r + 0.6));
                b.ink(Mat::Wood, [120, 80, 52]).log(p, p + v(0.0, 2.4, 0.0), 0.05, 5);
                b.dye(Mat::Cloth, 250).sheet(&[p + v(0.0, 1.5, 0.0), p + v(0.62, 1.62, 0.0), p + v(0.0, 2.3, 0.0)]);
            }
            if age >= 4 {
                walls(&mut b, 3.75, 1.1, [196, 172, 134], 1.6);
            }
        }
        // นอร์ดิก: โถงไม้ แล้วเป็นปราสาทหิน
        (3, 1..=3) => {
            let w = 4.2 + grand;
            plinth(&mut b, w + 0.4, 3.0, 0.3, [140, 136, 130]);
            b.ink(Mat::Wood, [132, 88, 58]).slab(v(0.0, 0.3, 0.0), w, 1.3, 2.4);
            let mut l = look;
            if age > 1 {
                (l.roof, l.roof_mat) = ([92, 78, 66], Mat::Tile);
            }
            roof(&mut b, &l, v(0.0, 1.6, 0.0), w, 2.5);
            if age >= 2 {
                b.ink(Mat::Wood, [120, 80, 54]).slab(v(0.0, 3.1, 0.0), 1.5, 1.2, 1.4);
                roof(&mut b, &l, v(0.0, 4.2, 0.0), 1.5, 1.4);
            }
            b.fine(|b| {
                for s in [1.0f32, -1.0] {
                    let p = v(s * (w / 2.0 + 0.25), 4.1, 0.0);
                    b.ink(Mat::Wood, [96, 60, 42]).arc(
                        p,
                        p + v(0.3 * s, 0.6, 0.0),
                        p + v(0.75 * s, 0.5, 0.0),
                        (0.1, 0.05),
                        5,
                        5,
                    );
                }
                for x in [-0.4, 0.4] {
                    b.posed(v(x * w, 0.95, 1.24), Quat::from_rotation_x(PI / 2.0), |b| {
                        b.dye(Mat::Metal, 250).lathe(
                            Vec3::ZERO,
                            &[(0.0, 0.0), (0.3, 0.0), (0.26, 0.07), (0.0, 0.1)],
                            12,
                        );
                    });
                }
            });
            b.at(v(0.0, 0.3, 1.2), |b| {
                b.door(Vec3::ZERO, 0.8, 1.0, [92, 54, 38], [226, 206, 168]);
            });
        }
        // จีน: หอหลายชั้น
        (4, _) => {
            let tiers = [1, 1, 2, 2, 3, 3][age];
            plinth(&mut b, 5.0, 4.2, 0.55, [206, 198, 186]);
            b.fine(|b| {
                b.ink(Mat::Plaster, [246, 240, 230]).sides(5.0, 4.2, |b, wide| {
                    for k in 0..8 {
                        b.slab(v((k as f32 / 7.0 - 0.5) * wide * 0.96, 0.55, -0.08), 0.1, 0.36, 0.1);
                    }
                });
            });
            let (mut y, mut w, mut d) = (0.55, 3.6, 2.7);
            let mut l = look;
            l.roof = if age >= 4 { [222, 160, 46] } else { look.roof };
            for t in 0..tiers {
                let h = 1.35 - t as f32 * 0.14;
                b.ink(Mat::Plaster, [178, 52, 40]).slab(v(0.0, y, 0.0), w * 0.84, h, d * 0.8);
                columns(&mut b, w, d, y, h, 5, [196, 46, 36]);
                b.sides(w * 0.84, d * 0.8, |b, wide| {
                    for x in [-0.3, 0.3] {
                        b.window(v(x * wide, y + 0.35, 0.0), 0.5, 0.6, [240, 200, 110]);
                    }
                });
                roof(&mut b, &l, v(0.0, y + h, 0.0), w, d);
                y += h + d * 0.36;
                (w, d) = (w * 0.74, d * 0.74);
            }
            b.ink(Mat::Metal, gold).lathe(
                v(0.0, y + d * 0.42, 0.0),
                &[(0.14, 0.0), (0.2, 0.14), (0.05, 0.3), (0.12, 0.42), (0.0, 0.85)],
                8,
            );
            b.fine(|b| {
                for s in [1.0, -1.0] {
                    lantern(b, v(1.3 * s, 1.35, 1.75), [255, 96, 60]);
                }
            });
        }
        // มายา: พีระมิดขั้นบันได
        (5, _) => {
            let tiers = [2, 2, 3, 4, 5, 5][age];
            let stone: Rgb = if age >= 4 { [228, 196, 156] } else { [206, 188, 154] };
            let y = pyramid(&mut b, tiers, 5.2 + grand * 0.6, stone, [204, 74, 54]);
            b.ink(Mat::Plaster, if age >= 3 { [214, 92, 66] } else { [222, 200, 162] }).slab(
                v(0.0, y, 0.0),
                1.5,
                1.0,
                1.2,
            );
            b.at(v(0.0, y, 0.6), |b| {
                b.door(Vec3::ZERO, 0.46, 0.75, [44, 34, 34], [44, 158, 150]);
            });
            b.dye(Mat::Plaster, 240).block(v(0.0, y + 1.0, 0.0), v(1.7, 0.2, 1.4), 0.04);
            b.ink(Mat::Stone, stone).block(v(0.0, y + 1.2, -0.1), v(1.2, 0.85, 0.3), 0.06);
            b.fine(|b| {
                b.ink(Mat::Metal, [40, 190, 170]).posed(v(0.0, y + 1.62, 0.08), Quat::from_rotation_x(PI / 2.0), |b| {
                    b.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.3, 0.0), (0.22, 0.08), (0.0, 0.1)], 12);
                });
                for s in [1.0, -1.0] {
                    b.ink(Mat::Stone, [188, 172, 144]).block(v(0.85 * s, -0.1, 2.9), v(0.42, 0.7, 0.42), 0.06);
                    b.ink(Mat::Glow, [255, 150, 60]).cone(v(0.85 * s, 0.6, 2.9), 0.17, 0.42, 6);
                }
            });
        }
        // ปราสาทหินของนอร์ดิกยุคหลัง
        _ => {
            let stone: Rgb = [170, 168, 166];
            walls(&mut b, 3.55, 1.5, stone, 2.3);
            b.ink(Mat::Stone, shade(stone, 1.05)).block(v(0.0, -0.5, -0.3), v(2.5, 3.6, 2.1), 0.05);
            for (x, z, h) in [(1.25, 0.75, 4.4), (-1.25, 0.75, 3.8), (-1.2, -1.3, 5.2)] {
                b.ink(Mat::Stone, stone).lathe(
                    v(x, -0.5, z),
                    &[(0.55, 0.0), (0.5, h), (0.62, h + 0.15), (0.62, h + 0.4)],
                    12,
                );
                b.dye(Mat::Tile, 220).cone(v(x, h - 0.1, z), 0.8, 1.7, 12);
                b.fine(|b| {
                    b.ink(Mat::Glass, [70, 90, 110]).slab(v(x, h - 1.4, z + 0.51), 0.14, 0.42, 0.04);
                    flagpole(b, v(x, h + 1.5, z), 0.7);
                });
            }
            b.ink(Mat::Tile, [86, 92, 112]).hip(v(0.0, 3.1, -0.3), 2.7, 2.3, 1.5, 0.0, 0.0);
            b.at(v(0.0, 0.0, 0.75), |b| {
                b.door(Vec3::ZERO, 0.8, 1.2, [92, 60, 42], [206, 200, 190]);
                for x in [-0.7, 0.7] {
                    b.window(v(x, 1.8, 0.0), 0.32, 0.7, [206, 200, 190]);
                }
            });
            if age == 5 {
                b.ink(Mat::Plaster, [240, 226, 196]).block(v(0.0, 3.0, -0.3), v(1.2, 2.2, 1.2), 0.05);
                b.dye(Mat::Tile, 230).cone(v(0.0, 5.2, -0.3), 1.0, 2.2, 8);
            }
        }
    }
    b.fine(|b| {
        for s in [1.0, -1.0] {
            flagpole(b, v(1.9 * s, 0.2, if style == 5 { 3.0 } else { 2.35 }), 2.4);
        }
    });
    b.done()
}

/// ศาลาว่าการหอนาฬิกา
fn clock_hall() -> Mesh {
    let mut b = based(66);
    let (stone, trim): (Rgb, Rgb) = ([224, 206, 172], [246, 238, 220]);
    plinth(&mut b, 5.6, 4.2, 0.3, [150, 144, 138]);
    b.ink(Mat::Brick, [188, 104, 78]).slab(v(0.0, 0.3, 0.0), 5.0, 2.6, 3.4);
    b.ink(Mat::Plaster, trim).slab(v(0.0, 1.5, 0.0), 5.1, 0.12, 3.5).slab(v(0.0, 2.9, 0.0), 5.3, 0.2, 3.7);
    b.sides(5.0, 3.4, |b, wide| {
        for k in 0..4 {
            let x = (k as f32 / 3.0 - 0.5) * wide * 0.78;
            b.window(v(x, 0.62, 0.0), 0.42, 0.7, trim);
            b.window(v(x, 1.86, 0.0), 0.42, 0.7, trim);
        }
    });
    b.ink(Mat::Tile, [86, 104, 112]).hip(v(0.0, 3.1, 0.0), 5.1, 3.5, 1.1, 0.0, 0.42);
    b.ink(Mat::Plaster, stone).block(v(0.0, 0.3, 1.0), v(1.5, 5.4, 1.5), 0.05);
    b.ink(Mat::Plaster, trim).block(v(0.0, 5.6, 1.0), v(1.75, 0.22, 1.75), 0.04);
    b.at(v(0.0, 0.0, 1.0), |b| {
        b.sides(1.5, 1.5, |b, _| {
            b.posed(v(0.0, 5.0, 0.03), Quat::from_rotation_x(PI / 2.0), |b| {
                b.ink(Mat::Metal, [214, 170, 84]).lathe(
                    Vec3::ZERO,
                    &[(0.0, 0.0), (0.56, 0.0), (0.56, 0.05), (0.0, 0.05)],
                    20,
                );
                b.ink(Mat::Glow, [255, 246, 220]).lathe(
                    v(0.0, 0.03, 0.0),
                    &[(0.0, 0.0), (0.47, 0.0), (0.47, 0.04), (0.0, 0.04)],
                    20,
                );
            });
            b.ink(Mat::Plain, [30, 28, 34]).slab(v(0.0, 5.0, 0.11), 0.05, 0.36, 0.02).slab(
                v(0.12, 4.98, 0.11),
                0.26,
                0.05,
                0.02,
            );
        });
        b.ink(Mat::Plaster, stone).block(v(0.0, 5.8, 0.0), v(1.2, 0.8, 1.2), 0.04);
        b.dye(Mat::Tile, 235).hip(v(0.0, 6.6, 0.0), 1.6, 1.6, 2.0, 0.0, 0.0);
        b.ink(Mat::Metal, [240, 196, 84]).cone(v(0.0, 8.5, 0.0), 0.07, 0.8, 5);
        b.at(v(0.0, 0.3, 0.75), |b| {
            b.door(Vec3::ZERO, 0.8, 1.2, [70, 48, 40], trim);
        });
    });
    b.fine(|b| {
        for s in [1.0, -1.0] {
            super::things::street_lamp(b, v(1.5 * s, 0.0, 2.6), 1.7, [255, 220, 140]);
            flagpole(b, v(2.2 * s, 3.8, 0.0), 1.5);
        }
    });
    b.tiny(|b| {
        // บัวฟันปลา หินมุม และหน้าต่างหอนาฬิกา
        b.ink(Mat::Plaster, shade(trim, 0.92)).sides(5.0, 3.4, |b, wide| {
            let n = (wide / 0.5) as usize;
            for j in 0..n {
                b.slab(v(((j as f32 + 0.5) / n as f32 - 0.5) * wide, 2.76, 0.07), 0.22, 0.14, 0.14);
            }
            for j in 0..5 {
                b.slab(v((j as f32 / 4.0 - 0.5) * wide * 0.98, 0.3, 0.02), 0.13, 2.6, 0.06);
            }
        });
        b.at(v(0.0, 0.0, 1.0), |b| {
            for (x, z) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                for j in 0..9 {
                    let long = if j % 2 == 0 { 0.3 } else { 0.2 };
                    let p = v(x * (0.77 - long / 2.0), 0.32 + j as f32 * 0.58, z * 0.68);
                    b.ink(Mat::Plaster, shade(stone, 0.92)).slab(p, long, 0.28, 0.2);
                }
                b.ink(Mat::Metal, [240, 196, 84]).cone(v(x * 0.78, 5.82, z * 0.78), 0.09, 0.42, 7);
            }
            b.sides(1.5, 1.5, |b, _| {
                b.ink(Mat::Glass, [70, 96, 118]).slab(v(0.0, 3.2, 0.0), 0.34, 0.8, 0.05);
                b.ink(Mat::Plain, [60, 52, 50]);
                for j in 0..12 {
                    let a = j as f32 / 12.0 * TAU;
                    let c = v(a.sin() * 0.4, 5.0 + a.cos() * 0.4, 0.115);
                    let q =
                        [v(-0.013, -0.025, 0.0), v(0.013, -0.025, 0.0), v(0.013, 0.025, 0.0), v(-0.013, 0.025, 0.0)];
                    b.face(&q.map(|p| c + p));
                }
            });
        });
    });
    b.done()
}

/// หอยอดแหลมยุคอวกาศ
fn needle() -> Mesh {
    let mut b = based(67);
    let white: Rgb = [232, 236, 244];
    b.ink(Mat::Plain, [110, 114, 130]).lathe(
        v(0.0, -0.6, 0.0),
        &[(3.1, 0.0), (3.0, 0.7), (2.7, 0.76), (0.0, 0.78)],
        24,
    );
    b.ink(Mat::Glow, [60, 236, 226]).lathe(v(0.0, 0.0, 0.0), &[(2.8, 0.14), (2.66, 0.175)], 24);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.5;
        let d = v(a.cos(), 0.0, a.sin());
        b.ink(Mat::Plain, white).arc(
            d * 2.3,
            d * 0.9 + v(0.0, 3.0, 0.0),
            d * 0.55 + v(0.0, 8.5, 0.0),
            (0.42, 0.16),
            9,
            8,
        );
        b.fine(|b| {
            b.ink(Mat::Glow, [240, 84, 224]).arc(
                d * 2.74 + v(0.0, 0.1, 0.0),
                d * 1.16 + v(0.0, 3.0, 0.0),
                d * 0.7 + v(0.0, 8.0, 0.0),
                (0.05, 0.03),
                9,
                5,
            );
        });
    }
    b.ink(Mat::Windows, [30, 120, 150]).lathe(
        v(0.0, 0.1, 0.0),
        &[(1.3, 0.0), (0.95, 2.8), (0.72, 6.0), (0.66, 8.6)],
        18,
    );
    b.ink(Mat::Plain, white).lathe(v(0.0, 8.4, 0.0), &[(0.7, 0.0), (1.9, 0.5), (2.0, 0.66), (1.8, 0.8)], 24);
    b.dye(Mat::Glass, 230).lathe(v(0.0, 9.2, 0.0), &[(1.72, 0.0), (1.62, 0.5)], 24);
    b.ink(Mat::Plain, white).lathe(
        v(0.0, 9.7, 0.0),
        &[(1.76, 0.0), (1.4, 0.24), (0.4, 0.5), (0.3, 1.0), (0.0, 3.2)],
        24,
    );
    b.ink(Mat::Glow, [60, 236, 226]).lathe(v(0.0, 8.4, 0.0), &[(2.0, 0.58), (2.03, 0.62), (2.0, 0.68)], 24);
    b.ink(Mat::Glow, [255, 80, 80]).ball(v(0.0, 12.9, 0.0), Vec3::splat(0.1), 5, 0.0);
    b.tiny(|b| {
        // ครีบรอบหอ ซี่กระจกดาดฟ้า และวงแหวนเสาสัญญาณ
        b.ink(Mat::Metal, [206, 212, 226]);
        for j in 0..18 {
            let a = j as f32 / 18.0 * TAU;
            let d = v(a.cos(), 0.0, a.sin());
            b.tube(
                &[
                    (d * 1.31 + v(0.0, 0.1, 0.0), 0.022),
                    (d * 0.97 + v(0.0, 2.9, 0.0), 0.02),
                    (d * 0.74 + v(0.0, 6.1, 0.0), 0.018),
                    (d * 0.68 + v(0.0, 8.6, 0.0), 0.016),
                ],
                4,
            );
        }
        b.around(26, 1.7, |b, _| {
            b.slab(v(0.0, 9.2, 0.0), 0.03, 0.52, 0.05);
        });
        b.around(20, 1.86, |b, _| {
            b.slab(v(0.0, 9.18, 0.0), 0.018, 0.2, 0.018);
        });
        for (y, r) in [(1.5f32, 1.16f32), (3.0, 0.96), (4.5, 0.86), (6.0, 0.75), (7.4, 0.71)] {
            b.ink(Mat::Plain, white).lathe(
                v(0.0, y, 0.0),
                &[(r, 0.0), (r + 0.06, 0.03), (r + 0.06, 0.08), (r, 0.11)],
                18,
            );
        }
        for y in [10.9, 11.3, 11.7] {
            b.ink(Mat::Metal, [150, 154, 172]).lathe(v(0.0, y, 0.0), &[(0.12, 0.0), (0.2, 0.03), (0.12, 0.06)], 12);
        }
        b.ink(Mat::Leaf, [84, 170, 96]).around(9, 2.35, |b, j| {
            if j % 3 != 0 {
                b.leaves(v(0.0, 0.32, 0.0), v(0.2, 0.15, 0.2), 9, 0.2);
                b.ink(Mat::Leaf, [84, 170, 96]);
            }
        });
    });
    b.done()
}

pub fn hall(style: usize, age: usize) -> Mesh {
    match age {
        0 => stone_shrine(),
        1..=5 => palace(style, age),
        6 => clock_hall(),
        _ => needle(),
    }
}

/// ศาสนสถาน 0 วงหินตั้ง 1 หอระฆัง 2 โบสถ์กระจกสี
pub fn temple(k: usize) -> Mesh {
    let mut b = based(700 + k as i32);
    match k {
        0 => {
            b.ink(Mat::Stone, [190, 184, 172]);
            b.around(8, 1.75, |b, k| {
                b.block(v(0.0, -0.3, 0.0), v(0.5, 1.7 + (k % 3) as f32 * 0.2, 0.32), 0.1);
            });
            for k in [0, 2, 4] {
                b.turned(Vec3::ZERO, k as f32 / 8.0 * TAU + TAU / 16.0, |b| {
                    b.block(v(0.0, 1.45, 1.62), v(1.75, 0.3, 0.42), 0.08);
                });
            }
            b.rock(v(0.0, -0.1, 0.0), v(1.1, 0.7, 0.8));
            b.ink(Mat::Glow, [120, 240, 210]).ball(v(0.0, 0.72, 0.0), Vec3::splat(0.17), 6, 0.0);
        }
        1 => {
            plinth(&mut b, 3.2, 3.2, 0.3, [186, 180, 168]);
            b.ink(Mat::Plaster, [244, 236, 220]).block(v(0.0, 0.3, 0.0), v(2.3, 1.5, 2.3), 0.05);
            b.dye(Mat::Tile, 225).hip(v(0.0, 1.8, 0.0), 3.0, 3.0, 0.8, 0.6, 0.45);
            b.ink(Mat::Plaster, [244, 236, 220]).lathe(v(0.0, 2.4, 0.0), &[(0.8, 0.0), (0.75, 1.0)], 8);
            b.ink(Mat::Metal, [244, 196, 78]).lathe(
                v(0.0, 3.4, 0.0),
                &[(0.95, 0.0), (1.0, 0.25), (0.85, 0.75), (0.4, 1.15), (0.16, 1.35), (0.12, 1.7), (0.0, 2.4)],
                14,
            );
            b.at(v(0.0, 0.3, 1.15), |b| {
                b.door(Vec3::ZERO, 0.6, 1.0, [150, 44, 40], [244, 196, 78]);
            });
        }
        _ => {
            plinth(&mut b, 3.0, 4.6, 0.3, [160, 156, 152]);
            b.ink(Mat::Stone, [220, 212, 198]).slab(v(0.0, 0.3, -0.3), 2.0, 2.2, 3.6);
            b.turned(v(0.0, 2.5, -0.3), PI / 2.0, |b| {
                b.ink(Mat::Stone, [220, 212, 198]).gable_walls(Vec3::ZERO, 3.6, 2.0, 1.4);
                b.dye(Mat::Tile, 200).gable(Vec3::ZERO, 3.8, 2.4, 1.5, 0.0);
            });
            b.ink(Mat::Stone, [228, 220, 206]).block(v(0.0, 0.3, 1.7), v(1.3, 4.3, 1.3), 0.04);
            b.dye(Mat::Tile, 220).hip(v(0.0, 4.6, 1.7), 1.6, 1.6, 2.7, 0.0, 0.0);
            b.ink(Mat::Metal, [244, 200, 90]).slab(v(0.0, 7.2, 1.7), 0.07, 0.8, 0.07);
            b.at(v(0.0, 0.0, 2.35), |b| {
                b.door(v(0.0, 0.3, 0.0), 0.7, 1.1, [112, 66, 46], [206, 196, 178]);
                b.posed(v(0.0, 2.5, 0.02), Quat::from_rotation_x(PI / 2.0), |b| {
                    b.ink(Mat::Glow, [120, 150, 255]).lathe(
                        Vec3::ZERO,
                        &[(0.0, 0.0), (0.4, 0.0), (0.4, 0.04), (0.0, 0.04)],
                        12,
                    );
                    b.ink(Mat::Glow, [255, 120, 150]).lathe(
                        v(0.0, 0.03, 0.0),
                        &[(0.0, 0.0), (0.2, 0.0), (0.2, 0.03), (0.0, 0.03)],
                        8,
                    );
                });
            });
            for s in [1.0, -1.0] {
                for k in 0..4 {
                    let z = -1.7 + k as f32 * 0.85;
                    b.ink(Mat::Glow, [[255, 170, 90], [120, 190, 255]][k % 2]).slab(
                        v(1.01 * s, 0.95, z),
                        0.03,
                        1.0,
                        0.3,
                    );
                    b.ink(Mat::Stone, [200, 192, 178]).slab(v(1.1 * s, -0.1, z + 0.42), 0.24, 2.1, 0.18);
                }
            }
        }
    }
    b.done()
}

pub fn windmill() -> Mesh {
    let mut b = based(71);
    b.rig(Rig::Spin);
    b.ink(Mat::Stone, [226, 216, 196]).lathe(v(0.0, -0.4, 0.0), &[(1.15, 0.0), (0.72, 3.2)], 12);
    b.dye(Mat::Tile, 220).cone(v(0.0, 2.8, 0.0), 0.95, 1.1, 12);
    b.ink(Mat::Wood, [130, 92, 62]).lathe(v(0.0, 1.1, 0.0), &[(0.96, 0.0), (1.3, 0.06), (1.3, 0.12), (0.9, 0.12)], 12);
    b.at(v(0.0, 0.0, 1.0), |b| {
        b.door(v(0.0, -0.05, 0.02), 0.5, 0.95, [120, 76, 48], [246, 238, 220]);
    });
    let hub = v(0.0, 2.95, 1.05);
    b.joint(1, hub, |b| {
        b.ink(Mat::Wood, [110, 76, 52]).log(hub - v(0.0, 0.0, 0.5), hub + v(0.0, 0.0, 0.1), 0.1, 7);
        for k in 0..4 {
            b.posed(hub, Quat::from_rotation_z(k as f32 * PI / 2.0 + 0.3), |b| {
                b.ink(Mat::Wood, [130, 92, 62]).slab(Vec3::ZERO, 0.09, 2.15, 0.06);
                b.ink(Mat::Cloth, [246, 238, 220]);
                b.sheet(&[v(0.05, 0.45, 0.02), v(0.52, 0.45, 0.06), v(0.52, 2.1, 0.06), v(0.05, 2.1, 0.02)]);
                b.fine(|b| {
                    b.ink(Mat::Wood, [130, 92, 62]);
                    for t in 0..5 {
                        b.slab(v(0.28, 0.5 + t as f32 * 0.39, 0.05), 0.5, 0.03, 0.03);
                    }
                });
            });
        }
    });
    b.done()
}

/// กังหันลมผลิตไฟฟ้า
pub fn turbine() -> Mesh {
    let mut b = based(72);
    b.rig(Rig::Spin);
    b.ink(Mat::Plain, [240, 244, 248]).lathe(v(0.0, -0.3, 0.0), &[(0.26, 0.0), (0.11, 5.4)], 12);
    b.block(v(0.0, 4.98, 0.0), v(0.3, 0.3, 0.8), 0.1);
    let hub = v(0.0, 5.13, 0.48);
    b.joint(1, hub, |b| {
        b.ink(Mat::Plain, [240, 244, 248]).ball(hub, v(0.15, 0.15, 0.22), 6, 0.0);
        for k in 0..3 {
            b.posed(hub, Quat::from_rotation_z(k as f32 * TAU / 3.0), |b| {
                b.sheet(&[v(-0.05, 0.1, 0.0), v(0.15, 0.3, 0.04), v(0.05, 2.4, 0.0), v(-0.02, 2.4, 0.0)]);
                b.dye(Mat::Plain, 240).sheet(&[
                    v(-0.015, 2.0, 0.012),
                    v(0.075, 2.0, 0.012),
                    v(0.052, 2.38, 0.012),
                    v(-0.015, 2.38, 0.012),
                ]);
                b.ink(Mat::Plain, [240, 244, 248]);
            });
        }
    });
    b.done()
}

pub fn factory(k: usize) -> Mesh {
    let mut b = based(720 + k as i32);
    plinth(&mut b, 4.2, 3.6, 0.1, [120, 116, 114]);
    if k == 0 {
        b.ink(Mat::Brick, [164, 84, 66]).slab(v(-0.3, 0.1, 0.0), 3.2, 1.9, 2.8);
        // หลังคาฟันเลื่อย
        for t in 0..3 {
            let x = -1.9 + t as f32 * 1.066;
            b.ink(Mat::Tile, [92, 98, 110]).face(&[
                v(x, 2.0, 1.4),
                v(x + 1.066, 2.75, 1.4),
                v(x + 1.066, 2.75, -1.4),
                v(x, 2.0, -1.4),
            ]);
            b.ink(Mat::Glass, [110, 160, 176]).face(&[
                v(x + 1.066, 2.0, 1.4),
                v(x + 1.066, 2.0, -1.4),
                v(x + 1.066, 2.75, -1.4),
                v(x + 1.066, 2.75, 1.4),
            ]);
            b.ink(Mat::Brick, [164, 84, 66]).face(&[v(x, 2.0, 1.4), v(x + 1.066, 2.0, 1.4), v(x + 1.066, 2.75, 1.4)]);
            b.face(&[v(x + 1.066, 2.0, -1.4), v(x, 2.0, -1.4), v(x + 1.066, 2.75, -1.4)]);
        }
        b.sides(3.2, 2.8, |b, wide| {
            for x in [-0.33, 0.0, 0.33] {
                b.window(v(x * wide - 0.3, 0.6, 0.0), 0.56, 0.8, [70, 74, 84]);
            }
        });
        for (x, z, h) in [(1.75, -0.8, 5.2), (1.75, 0.25, 4.5)] {
            b.ink(Mat::Brick, [150, 78, 64]).lathe(
                v(x, 0.0, z),
                &[(0.42, 0.0), (0.27, h), (0.36, h + 0.08), (0.36, h + 0.3), (0.24, h + 0.3)],
                12,
            );
            b.dye(Mat::Plain, 235).lathe(v(x, 0.0, z), &[(0.312, h - 0.75), (0.295, h - 0.3)], 12);
        }
    } else {
        // โรงกลั่น ถังกลมกับท่อ
        for (x, z, r) in [(-1.05, -0.7, 0.85), (0.8, -0.9, 0.72)] {
            b.ink(Mat::Metal, [178, 182, 190]).ball(v(x, 1.15, z), Vec3::splat(r), 9, 0.0);
            b.ink(Mat::Metal, [120, 124, 134]);
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU;
                b.log(
                    v(x + a.cos() * r * 0.8, -0.2, z + a.sin() * r * 0.8),
                    v(x + a.cos() * r * 0.86, 1.05, z + a.sin() * r * 0.86),
                    0.05,
                    5,
                );
            }
            b.lathe(v(x, 1.13, z), &[(r * 1.01, 0.0), (r * 1.04, 0.03), (r * 1.01, 0.06)], 16);
        }
        b.dye(Mat::Metal, 230).drum(v(1.0, 0.1, 0.95), 0.75, 0.75, 1.9, 16);
        b.ink(Mat::Plain, [236, 238, 240]).lathe(v(1.0, 0.1, 0.95), &[(0.765, 0.8), (0.765, 1.15)], 16);
        b.ink(Mat::Metal, [226, 176, 56]);
        b.arc(v(-1.05, 2.0, -0.7), v(-0.1, 3.0, -0.8), v(0.8, 1.6, -0.9), (0.11, 0.11), 8, 8);
        b.arc(v(1.0, 2.0, 0.95), v(0.2, 2.8, 0.6), v(-0.9, 0.9, 0.75), (0.13, 0.13), 8, 8);
        b.ink(Mat::Brick, [150, 90, 74]).block(v(-1.05, 0.1, 1.0), v(1.4, 1.3, 1.1), 0.04);
        b.ink(Mat::Metal, [196, 92, 60]).lathe(
            v(-1.2, 1.3, 1.0),
            &[(0.3, 0.0), (0.2, 3.0), (0.27, 3.1), (0.27, 3.3), (0.18, 3.3)],
            12,
        );
        b.fine(|b| {
            vent(b, v(-0.7, 1.4, 1.2), 0.24);
            b.at(v(-1.05, 0.1, 1.55), |b| {
                b.door(Vec3::ZERO, 0.5, 0.8, [60, 66, 76], [226, 176, 56]);
            });
        });
    }
    b.done()
}

/// ฐานปล่อยยาน
pub fn gantry() -> Mesh {
    let mut b = based(73);
    b.ink(Mat::Plain, [150, 152, 162]).lathe(
        v(0.0, -0.6, 0.0),
        &[(2.6, 0.0), (2.4, 0.8), (2.0, 0.86), (0.0, 0.86)],
        20,
    );
    b.ink(Mat::Metal, [214, 84, 52]);
    let mast = |b: &mut Build, x: f32, z: f32| {
        b.slab(v(x, 0.2, z), 0.12, 6.8, 0.12);
    };
    for (x, z) in [(-1.7, 0.4), (-1.7, -0.4), (-0.95, 0.4), (-0.95, -0.4)] {
        mast(&mut b, x, z);
    }
    b.fine(|b| {
        for t in 0..9 {
            let y = 0.4 + t as f32 * 0.74;
            for z in [0.4, -0.4] {
                b.log(v(-1.7, y, z), v(-0.95, y + 0.74, z), 0.03, 4).log(v(-0.95, y, z), v(-1.7, y + 0.74, z), 0.03, 4);
            }
            b.slab(v(-1.32, y, 0.0), 0.87, 0.05, 0.9);
        }
        for y in [2.6, 4.6] {
            b.slab(v(-0.55, y, 0.0), 0.9, 0.12, 0.3);
        }
    });
    b.ink(Mat::Glow, [60, 236, 226]).lathe(Vec3::ZERO, &[(2.22, 0.225), (2.1, 0.262)], 20);
    b.ink(Mat::Glow, [255, 80, 70]).ball(v(-1.32, 7.2, 0.0), Vec3::splat(0.09), 5, 0.0);
    b.done()
}

pub fn rocket() -> Mesh {
    let mut b = based(74);
    let white: Rgb = [240, 244, 250];
    b.ink(Mat::Plain, white).lathe(
        v(0.0, 0.3, 0.0),
        &[(0.42, 0.2), (0.6, 0.7), (0.62, 3.4), (0.5, 4.5), (0.26, 5.4), (0.0, 6.0)],
        18,
    );
    b.dye(Mat::Plain, 245).lathe(v(0.0, 0.3, 0.0), &[(0.625, 1.0), (0.632, 1.35)], 18);
    b.lathe(v(0.0, 0.3, 0.0), &[(0.425, 4.86), (0.262, 5.42), (0.0, 6.02)], 18);
    b.ink(Mat::Metal, [110, 114, 126]).lathe(v(0.0, 0.0, 0.0), &[(0.46, 0.0), (0.26, 0.5)], 14);
    for k in 0..3 {
        b.turned(Vec3::ZERO, k as f32 * TAU / 3.0, |b| {
            b.dye(Mat::Plain, 235).sheet(&[
                v(0.55, 1.5, 0.0),
                v(0.58, 0.5, 0.0),
                v(1.2, -0.05, 0.0),
                v(1.15, 0.6, 0.0),
            ]);
        });
    }
    b.posed(v(0.0, 3.4, 0.6), Quat::from_rotation_x(PI / 2.0), |b| {
        b.ink(Mat::Metal, [190, 160, 90]).lathe(Vec3::ZERO, &[(0.0, 0.0), (0.27, 0.0), (0.24, 0.07), (0.0, 0.07)], 14);
        b.ink(Mat::Glow, [150, 226, 255]).lathe(
            v(0.0, 0.06, 0.0),
            &[(0.0, 0.0), (0.18, 0.0), (0.15, 0.04), (0.0, 0.04)],
            12,
        );
    });
    b.done()
}

/// รูปปั้นเทพ 0 เทพผู้ปรานี 1 เทพผู้น่ากลัว
pub fn statue(k: usize) -> Mesh {
    let mut b = based(75);
    let c: Rgb = [[248, 206, 100], [74, 72, 84]][k];
    plinth(&mut b, 2.0, 2.0, 0.55, [176, 170, 160]);
    b.ink(Mat::Stone, [196, 190, 180]).block(v(0.0, 0.55, 0.0), v(1.4, 0.45, 1.4), 0.08);
    b.ink(Mat::Metal, c);
    b.lathe(v(0.0, 1.0, 0.0), &[(0.6, 0.0), (0.42, 0.9), (0.44, 1.6), (0.3, 2.0), (0.0, 2.1)], 14);
    b.ball(v(0.0, 3.36, 0.0), v(0.34, 0.4, 0.34), 8, 0.0);
    for s in [1.0, -1.0] {
        let hand = if k == 0 { v(1.05 * s, 3.5, 0.35) } else { v(0.9 * s, 2.6, 0.75) };
        b.arc(v(0.36 * s, 2.86, 0.0), v(0.95 * s, 2.5, 0.2), hand, (0.17, 0.11), 6, 8);
        if k == 0 {
            b.ink(Mat::Glow, [255, 236, 170]).ball(hand + v(0.0, 0.2, 0.0), Vec3::splat(0.12), 5, 0.0);
        } else {
            b.ink(Mat::Glow, [255, 70, 50]).ball(v(0.13 * s, 3.42, 0.3), v(0.06, 0.04, 0.04), 4, 0.0);
            b.ink(Mat::Metal, c).arc(
                v(0.24 * s, 3.62, 0.0),
                v(0.55 * s, 3.9, 0.0),
                v(0.42 * s, 4.4, 0.0),
                (0.1, 0.01),
                5,
                6,
            );
        }
        b.ink(Mat::Metal, c);
    }
    if k == 0 {
        b.ink(Mat::Metal, blend(c, [255; 3], 0.3)).posed(v(0.0, 3.5, -0.24), Quat::from_rotation_x(PI / 2.0), |b| {
            b.lathe(Vec3::ZERO, &[(0.62, 0.0), (0.72, 0.0), (0.72, 0.05), (0.62, 0.05)], 20);
        });
    }
    b.done()
}
