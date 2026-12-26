//! บ้านเรือนตามวัฒนธรรมและยุค

use super::things::{barrel, crate_box, lantern, pot, tusk};
use crate::mesh::{Build, Mat, Mesh, Rgb, Rig, blend, shade, v};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// หน้าตาประจำวัฒนธรรม: ไทย กรีก ทุ่งหญ้า นอร์ดิก จีน มายา
#[derive(Clone, Copy)]
pub struct Look {
    pub wall: Rgb,
    pub wall_mat: Mat,
    pub trim: Rgb,
    pub roof: Rgb,
    pub roof_mat: Mat,
    pub top: Top,
    /// ยกพื้นสูง
    pub stilts: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Top {
    Gable,
    Low,
    Yurt,
    Steep,
    Flare,
    Thatch,
}

pub const LOOKS: [Look; 6] = [
    Look {
        wall: [168, 104, 62],
        wall_mat: Mat::Wood,
        trim: [226, 178, 84],
        roof: [198, 78, 42],
        roof_mat: Mat::Tile,
        top: Top::Gable,
        stilts: 0.75,
    },
    Look {
        wall: [240, 232, 214],
        wall_mat: Mat::Plaster,
        trim: [66, 122, 176],
        roof: [208, 106, 66],
        roof_mat: Mat::Tile,
        top: Top::Low,
        stilts: 0.0,
    },
    Look {
        wall: [234, 224, 200],
        wall_mat: Mat::Cloth,
        trim: [190, 80, 58],
        roof: [224, 212, 186],
        roof_mat: Mat::Cloth,
        top: Top::Yurt,
        stilts: 0.0,
    },
    Look {
        wall: [126, 84, 56],
        wall_mat: Mat::Wood,
        trim: [226, 206, 168],
        roof: [92, 124, 66],
        roof_mat: Mat::Thatch,
        top: Top::Steep,
        stilts: 0.0,
    },
    Look {
        wall: [236, 222, 200],
        wall_mat: Mat::Plaster,
        trim: [172, 44, 38],
        roof: [64, 92, 96],
        roof_mat: Mat::Tile,
        top: Top::Flare,
        stilts: 0.0,
    },
    Look {
        wall: [214, 186, 142],
        wall_mat: Mat::Stone,
        trim: [44, 158, 150],
        roof: [196, 162, 92],
        roof_mat: Mat::Thatch,
        top: Top::Thatch,
        stilts: 0.0,
    },
];

fn based(seed: i32) -> Build {
    let mut b = Build::new();
    b.seed(seed);
    b
}

/// ฐานหินยื่นลงดิน กันบ้านลอยบนเนิน
pub(super) fn plinth(b: &mut Build, w: f32, d: f32, up: f32, c: Rgb) {
    b.ink(Mat::Stone, c).block(v(0.0, -0.7, 0.0), v(w, 0.7 + up, d), 0.05);
}

fn steps(b: &mut Build, p: Vec3, w: f32, high: f32, n: usize) {
    b.fine(|b| {
        for k in 0..n {
            let h = high * (k + 1) as f32 / n as f32;
            b.slab(p + v(0.0, 0.0, (n - k) as f32 * 0.16 - 0.08), w, h, 0.18);
        }
    });
}

/// หลังคาตามวัฒนธรรมบนผนังกว้าง `w` ลึก `d` ที่ความสูงของ `p`
pub(super) fn roof(b: &mut Build, look: &Look, p: Vec3, w: f32, d: f32) {
    let wall = (look.wall_mat, look.wall);
    match look.top {
        Top::Gable => {
            let h = d * 0.78;
            b.ink(wall.0, shade(wall.1, 1.08)).gable_walls(p, w, d, h * 0.86);
            b.ink(look.roof_mat, look.roof).gable(p + v(0.0, 0.03, 0.0), w + 0.55, d + 0.7, h, 0.34);
            b.ink(look.roof_mat, shade(look.roof, 0.82)).gable(
                p + v(0.0, -0.24, 0.0),
                w + 0.95,
                d + 1.25,
                h * 0.92,
                0.26,
            );
            b.fine(|b| {
                // ช่อฟ้าและป้านลม
                for s in [1.0f32, -1.0] {
                    let tip = p + v((w + 0.55) / 2.0 * s, h + 0.36, 0.0);
                    b.ink(Mat::Metal, look.trim);
                    b.arc(
                        tip - v(0.05 * s, 0.1, 0.0),
                        tip + v(0.16 * s, 0.14, 0.0),
                        tip + v(0.06 * s, 0.46, 0.0),
                        (0.06, 0.012),
                        5,
                        5,
                    );
                    for z in [1.0, -1.0] {
                        let x = (w + 0.6) / 2.0 * s;
                        b.log(p + v(x, h + 0.34, 0.0), p + v(x, 0.36, z * (d + 0.7) / 2.0), 0.045, 4);
                    }
                }
            });
        }
        Top::Low => {
            b.ink(look.roof_mat, look.roof).hip(p, w + 0.4, d + 0.4, d * 0.34, 0.0, 0.0);
        }
        Top::Yurt => {}
        Top::Steep => {
            let h = d * 0.95;
            b.ink(wall.0, wall.1).gable_walls(p, w, d, h * 0.9);
            b.ink(look.roof_mat, look.roof).gable(p, w + 0.5, d + 0.55, h, 0.0);
            b.fine(|b| {
                b.ink(Mat::Wood, shade(wall.1, 0.8));
                for s in [1.0f32, -1.0] {
                    let x = (w + 0.52) / 2.0 * s;
                    for z in [1.0, -1.0] {
                        let foot = p + v(x, 0.0, z * (d + 0.55) / 2.0);
                        let top = p + v(x, h + 0.08, 0.0);
                        b.log(foot, top + (top - foot) * 0.18, 0.05, 4);
                    }
                }
                b.log(p + v(-w / 2.0 - 0.3, h + 0.04, 0.0), p + v(w / 2.0 + 0.3, h + 0.04, 0.0), 0.06, 5);
            });
        }
        Top::Flare => {
            let h = d * 0.62;
            b.ink(look.roof_mat, look.roof).hip(p, w + 0.95, d + 0.95, h, 1.0, 0.0);
            b.fine(|b| {
                b.ink(Mat::Tile, shade(look.roof, 0.7));
                let long = ((w - d) / 2.0).max(0.12);
                b.block(p + v(0.0, h - 0.06, 0.0), v(long * 2.0 + 0.3, 0.16, 0.16), 0.03);
                for s in [1.0f32, -1.0] {
                    let e = p + v(s * (long + 0.12), h, 0.0);
                    b.arc(e, e + v(0.16 * s, 0.04, 0.0), e + v(0.2 * s, 0.26, 0.0), (0.07, 0.03), 4, 5);
                }
                b.ink(Mat::Plain, look.trim).slab(p + v(0.0, -0.1, 0.0), w + 0.3, 0.1, d + 0.3);
            });
        }
        Top::Thatch => {
            let h = d * 0.95;
            b.ink(look.roof_mat, shade(look.roof, 0.86)).hip(p + v(0.0, -0.1, 0.0), w + 0.6, d + 0.6, h, 0.0, 0.12);
            b.ink(look.roof_mat, look.roof).hip(
                p + v(0.0, h * 0.24, 0.0),
                w * 0.82 + 0.2,
                d * 0.82 + 0.2,
                h * 0.82,
                0.0,
                0.1,
            );
            b.fine(|b| {
                b.ink(Mat::Wood, [120, 84, 54]).log(
                    p + v(-w * 0.3, h * 1.04, 0.0),
                    p + v(w * 0.3, h * 1.04, 0.0),
                    0.06,
                    5,
                );
            });
        }
    }
}

/// ยุคหิน: โขดหิน หนังสัตว์ งา และไม้ปัก
pub fn hut(k: usize) -> Mesh {
    let mut b = based(100 + k as i32 * 7);
    let rock: Rgb = [178, 168, 150];
    match k {
        0 => {
            // เพิงผ้าขึงระหว่างหินกับเสา
            b.ink(Mat::Stone, rock)
                .rock(v(-0.9, -0.1, -0.5), v(1.7, 1.7, 1.5))
                .rock(v(0.6, -0.1, -0.95), v(1.0, 0.9, 0.9));
            b.ink(Mat::Wood, [132, 98, 64]).log(v(0.95, -0.2, 0.75), v(1.05, 1.95, 0.85), 0.07, 6).log(
                v(-1.0, -0.2, 0.95),
                v(-1.1, 1.75, 1.05),
                0.06,
                6,
            );
            b.dye(Mat::Cloth, 236).drape(
                [v(-1.1, 1.62, 1.1), v(1.05, 1.8, 0.95), v(0.9, 0.9, -1.0), v(-0.9, 1.4, -0.7)],
                0.24,
                6,
            );
            b.fine(|b| {
                b.ink(Mat::Cloth, [246, 240, 226]).drape(
                    [v(-0.35, 1.62, 0.72), v(0.3, 1.66, 0.7), v(0.22, 1.33, 0.1), v(-0.3, 1.34, 0.1)],
                    0.15,
                    3,
                );
                pot(b, v(0.4, 0.0, 0.5), 0.2, [168, 100, 66]);
                tusk(b, v(1.35, 0.0, 0.1), 0.5, 1.0);
            });
        }
        1 => {
            // กระโจมหนัง
            b.ink(Mat::Cloth, [206, 170, 122]).lathe(Vec3::ZERO, &[(1.18, -0.1), (0.72, 1.05), (0.13, 2.25)], 9);
            b.dye(Mat::Cloth, 240).lathe(Vec3::ZERO, &[(0.985, 0.42), (0.86, 0.72)], 9);
            b.ink(Mat::Plain, [44, 34, 32]).face(&[v(-0.26, 0.0, 1.17), v(0.26, 0.0, 1.17), v(0.0, 1.05, 0.76)]);
            b.ink(Mat::Wood, [128, 92, 60]);
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU + 0.3;
                b.log(v(a.cos() * 0.12, 2.1, a.sin() * 0.12), v(a.cos() * -0.3, 2.75, a.sin() * -0.3), 0.03, 4);
            }
            b.fine(|b| {
                b.ink(Mat::Stone, rock).around(11, 1.22, |b, k| {
                    b.rock(v(0.0, -0.08, 0.0), Vec3::splat(0.26 + (k % 3) as f32 * 0.07));
                });
            });
        }
        2 => {
            // หินซ้อนมีหนังคลุมและงาโค้ง
            b.ink(Mat::Stone, rock).rock(v(0.0, -0.1, 0.0), v(2.3, 1.75, 2.0));
            b.ink(Mat::Plain, [40, 32, 34]).ball(v(0.0, 0.42, 0.9), v(0.36, 0.52, 0.14), 6, 0.0);
            b.dye(Mat::Cloth, 230).drape(
                [v(-0.7, 1.42, 0.72), v(0.75, 1.38, 0.72), v(0.55, 1.6, -0.25), v(-0.55, 1.65, -0.25)],
                -0.06,
                5,
            );
            for s in [1.0, -1.0] {
                b.ink(Mat::Plain, [240, 230, 206]).arc(
                    v(0.62 * s, -0.1, 1.05),
                    v(1.05 * s, 1.35, 1.1),
                    v(0.12 * s, 1.75, 0.98),
                    (0.12, 0.02),
                    7,
                    7,
                );
            }
            b.fine(|b| {
                b.ink(Mat::Wood, [122, 88, 58]).log(v(1.1, 0.0, 0.4), v(1.25, 1.9, 0.5), 0.04, 5);
                b.ink(Mat::Plain, [238, 230, 210]).ball(v(1.27, 1.98, 0.5), v(0.14, 0.13, 0.16), 5, 0.1);
            });
        }
        _ => {
            // บ้านไม้พาดกับหิน
            b.ink(Mat::Stone, rock).rock(v(0.0, -0.1, -0.8), v(2.3, 1.45, 1.1));
            b.ink(Mat::Wood, [140, 104, 70]);
            for k in 0..9 {
                let x = -0.96 + k as f32 * 0.24;
                b.log(v(x, -0.1, 0.95), v(x * 0.9, 1.55 + (k % 2) as f32 * 0.12, -0.55), 0.085, 6);
            }
            b.dye(Mat::Cloth, 236).drape(
                [v(-0.45, 0.05, 1.02), v(0.45, 0.05, 1.02), v(0.34, 1.02, 0.2), v(-0.34, 1.02, 0.2)],
                -0.05,
                4,
            );
            b.fine(|b| {
                b.ink(Mat::Leaf, [112, 148, 66]).leaves(v(0.0, 1.2, -0.35), v(1.0, 0.35, 0.6), 26, 0.45);
            });
        }
    }
    b.done()
}

/// บ้านยุค 1 ถึง 5
pub fn house(style: usize, age: usize, k: usize) -> Mesh {
    let mut b = based(1000 + style as i32 * 97 + age as i32 * 13 + k as i32);
    let mut look = LOOKS[style];
    if look.top == Top::Yurt && age < 5 {
        yurt(&mut b, age, k);
        return b.done();
    }
    // ยุคแรกเป็นดินกับฟาง ยุคหลังเป็นกระเบื้อง
    if age == 1 {
        look.roof = blend([204, 170, 100], look.roof, 0.12);
        look.roof_mat = Mat::Thatch;
        if look.wall_mat != Mat::Wood {
            (look.wall, look.wall_mat) = (blend([204, 164, 116], look.wall, 0.25), Mat::Plaster);
        }
        if look.top == Top::Low {
            look.top = Top::Steep;
        }
    }
    if look.top == Top::Yurt {
        look = Look { top: Top::Flare, wall_mat: Mat::Plaster, roof: [52, 120, 128], roof_mat: Mat::Tile, ..look };
    }
    if style == 3 && age >= 4 {
        (look.roof, look.roof_mat) = ([96, 74, 62], Mat::Tile);
        if age == 5 {
            (look.wall, look.wall_mat) = ([[190, 66, 50], [232, 190, 92]][k % 2], Mat::Wood);
        }
    }
    if style == 5 && age >= 3 {
        (look.wall, look.wall_mat) = ([[232, 214, 178], [214, 110, 80]][k % 2], Mat::Plaster);
    }
    let floors = [0, 1, 1, 1, 2, 2][age] + usize::from(age == 5 && k == 1);
    let (w, d) = (2.15 + k as f32 * 0.35 + age as f32 * 0.09, 1.75 + (k % 2) as f32 * 0.2);
    let story = 1.22;
    let up = if look.stilts > 0.0 && age < 5 { look.stilts } else { 0.14 };
    let frame = if style == 1 || style == 4 { look.trim } else { shade(look.trim, 0.95) };
    let trunk = shade(look.wall, 0.72);
    if up > 0.4 {
        b.ink(Mat::Wood, trunk);
        for x in [-1.0, 0.0, 1.0] {
            for z in [-1.0, 1.0] {
                b.log(v(x * w * 0.44, -0.6, z * d * 0.42), v(x * w * 0.44, up, z * d * 0.42), 0.08, 6);
            }
        }
        b.ink(Mat::Wood, shade(look.wall, 0.86)).slab(v(0.0, up - 0.08, 0.22), w + 0.3, 0.1, d + 0.7);
        b.fine(|b| {
            b.ink(Mat::Wood, trunk);
            for k in 0..5 {
                let f = k as f32 / 4.0;
                b.slab(v(0.0, up * f - 0.03, d / 2.0 + 1.0 - f * 0.45), 0.62, 0.05, 0.16);
            }
            for s in [1.0, -1.0] {
                b.log(v(0.33 * s, -0.1, d / 2.0 + 1.05), v(0.33 * s, up, d / 2.0 + 0.52), 0.04, 4);
            }
            for x in [-1.0f32, -0.55, 0.55, 1.0] {
                b.slab(v(x * w * 0.5, up, d / 2.0 + 0.5), 0.05, 0.36, 0.05);
            }
            for s in [1.0, -1.0] {
                b.slab(v(s * w * 0.39, up + 0.34, d / 2.0 + 0.5), w * 0.24, 0.05, 0.06);
            }
            pot(b, v(-w * 0.3, 0.0, 0.1), 0.24, [150, 88, 58]);
        });
    } else {
        plinth(&mut b, w + 0.24, d + 0.24, up, [150, 142, 130]);
        b.ink(Mat::Stone, [164, 156, 144]);
        steps(&mut b, v(0.0, 0.0, d / 2.0 + 0.1), 0.7, up, 2);
    }
    let mut y = up;
    for f in 0..floors {
        let grow = if f > 0 && (style == 3 || style == 0) { 0.18 } else { 0.0 };
        let (w, d) = (w + grow, d + grow);
        b.ink(look.wall_mat, if f > 0 && style == 3 { [236, 224, 200] } else { look.wall });
        b.slab(v(0.0, y, 0.0), w, story, d);
        if matches!(look.wall_mat, Mat::Wood | Mat::Plaster) && style != 1 {
            b.fine(|b| {
                b.ink(Mat::Wood, trunk);
                for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                    b.slab(v(x * w * 0.5, y, z * d * 0.5), 0.12, story, 0.12);
                }
                if f > 0 {
                    b.sides(w, d, |b, wide| {
                        b.slab(v(0.0, y - 0.05, 0.0), wide + 0.12, 0.1, 0.12);
                        if style == 3 {
                            for s in [1.0, -1.0] {
                                b.log(v(s * wide * 0.46, y, 0.02), v(s * wide * 0.12, y + story, 0.02), 0.035, 4);
                            }
                        }
                    });
                }
            });
        }
        b.sides(w, d, |b, wide| {
            let n = if wide > 2.4 { 2 } else { 1 };
            let front = (wide - w).abs() < 0.01;
            for j in 0..n {
                let x = if n == 1 { 0.0 } else { (j as f32 - 0.5) * wide * 0.56 };
                if f == 0 && front && n == 1 {
                    continue;
                }
                b.window(v(x, y + 0.42, 0.0), 0.36, 0.5, frame);
            }
        });
        if f == 0 {
            let color = [shade(look.trim, 0.72), [112, 72, 46], look.trim][(k + style) % 3];
            b.at(v(0.0, 0.0, d / 2.0), |b| {
                b.door(v(0.0, y, 0.0), 0.5, 0.92, color, frame);
            });
        }
        y += story;
    }
    let (rw, rd) = if floors > 1 && (style == 3 || style == 0) { (w + 0.18, d + 0.18) } else { (w, d) };
    if style == 1 && k == 0 && age > 1 {
        // บ้านดาดฟ้าแบบเกาะกรีก
        b.ink(Mat::Plaster, [246, 240, 226]).slab(v(0.0, y, 0.0), w + 0.1, 0.16, d + 0.1);
        b.ink(Mat::Plaster, look.trim).dome(v(-w * 0.2, y + 0.12, 0.0), 0.62, 0.6, 14);
        b.fine(|b| {
            b.ink(Mat::Plaster, [246, 240, 226]).sides(w + 0.1, d + 0.1, |b, wide| {
                b.slab(v(0.0, y + 0.14, -0.06), wide, 0.18, 0.12);
            });
            pot(b, v(w * 0.32, y + 0.14, 0.3), 0.2, [196, 108, 70]);
        });
    } else {
        roof(&mut b, &look, v(0.0, y, 0.0), rw, rd);
    }
    // ธงประจำอาณาจักรเหนือประตู ทำให้รู้ว่าเมืองของใคร
    b.dye(Mat::Cloth, 240);
    b.at(v(0.0, 0.0, d / 2.0), |b| {
        let y = up + 1.02;
        b.drape([v(-0.42, y, 0.62), v(0.42, y, 0.62), v(0.42, y + 0.28, 0.03), v(-0.42, y + 0.28, 0.03)], 0.05, 3);
    });
    if age >= 3 && style != 0 {
        b.ink(Mat::Brick, [158, 104, 84]).block(v(w * 0.28, y - 0.1, -d * 0.2), v(0.34, d * 0.95 + 0.4, 0.34), 0.03);
    }
    b.fine(|b| {
        match k % 3 {
            0 => barrel(b, v(w / 2.0 + 0.3, 0.0, d * 0.3), 0.22),
            1 => {
                crate_box(b, v(-w / 2.0 - 0.32, 0.0, 0.35), 0.36);
                crate_box(b, v(-w / 2.0 - 0.28, 0.0, -0.12), 0.28);
            }
            _ => pot(b, v(w / 2.0 + 0.3, 0.0, 0.2), 0.24, [176, 104, 70]),
        }
        if style == 4 {
            for s in [1.0, -1.0] {
                lantern(b, v(0.42 * s, up + 0.9, d / 2.0 + 0.3), [255, 92, 60]);
            }
        }
        if age >= 4 {
            b.ink(Mat::Leaf, [96, 150, 62]).leaves(v(-w * 0.3, 0.2, d / 2.0 + 0.25), v(0.34, 0.2, 0.16), 12, 0.22);
            b.ink(Mat::Plain, [238, 96, 110]).ball(v(-w * 0.34, 0.38, d / 2.0 + 0.36), Vec3::splat(0.05), 3, 0.0);
            b.ball(v(-w * 0.2, 0.34, d / 2.0 + 0.4), Vec3::splat(0.05), 3, 0.0);
        }
    });
    b.tiny(|b| {
        lived_in(b, style, age, k, (w, d), (up, y));
        if age >= 3 && style != 0 {
            let top = y + d * 0.95 + 0.3;
            b.ink(Mat::Stone, [150, 142, 134]).slab(v(w * 0.28, top, -d * 0.2), 0.42, 0.06, 0.42);
            b.ink(Mat::Plain, [196, 104, 72]);
            for x in [-0.08, 0.08] {
                b.drum(v(w * 0.28 + x, top + 0.06, -d * 0.2), 0.06, 0.05, 0.16, 7);
            }
        }
    });
    b.done()
}

/// ร่องรอยของคนอยู่: ค้ำชายคา หินรองฐาน กองฟืน เถาไม้เลื้อย ราวตากผ้า และรางน้ำ
fn lived_in(b: &mut Build, style: usize, age: usize, k: usize, (w, d): (f32, f32), (up, y): (f32, f32)) {
    let beam = shade(LOOKS[style].wall, 0.62);
    b.ink(Mat::Wood, if style == 1 || style == 5 { [122, 86, 58] } else { beam });
    b.sides(w, d, |b, wide| {
        for j in 0..4 {
            let x = (j as f32 / 3.0 - 0.5) * wide * 0.84;
            b.slab(v(x, y - 0.12, 0.09), 0.055, 0.08, 0.2);
            b.log(v(x, y - 0.3, 0.01), v(x, y - 0.08, 0.17), 0.018, 4);
        }
    });
    if up < 0.4 {
        // หินรองฐานไม่เท่ากันสักก้อน
        for j in 0..14 {
            let a = j as f32 / 14.0 * TAU + b.between(-0.1, 0.1);
            let (c, s) = (a.cos(), a.sin());
            let far = 1.0 / (c.abs() / (w / 2.0 + 0.17)).max(s.abs() / (d / 2.0 + 0.17));
            let p = v(c * far, -0.06, s * far);
            if p.z > d * 0.4 && p.x.abs() < 0.42 {
                continue;
            }
            let size = b.between(0.14, 0.27);
            let tone = b.between(0.82, 1.08);
            b.ink(Mat::Stone, shade([160, 152, 140], tone)).rock(p, v(size * 1.2, size, size));
        }
    }
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    if age <= 4 {
        // กองฟืนข้างบ้าน
        for row in 0..3 {
            for j in 0..4 - row {
                let z = -d * 0.32 + (j as f32 + row as f32 * 0.5) * 0.125;
                let p = v(side * (w / 2.0 + 0.24), 0.05 + row as f32 * 0.105, z);
                let tone = b.between(0.85, 1.12);
                b.ink(Mat::Wood, shade([150, 108, 70], tone)).log(
                    p - v(0.17, 0.0, 0.0),
                    p + v(0.17, 0.0, 0.0),
                    0.058,
                    6,
                );
            }
        }
    } else {
        // รางน้ำฝนกับท่อลงดิน
        b.ink(Mat::Metal, [120, 126, 134]);
        for z in [1.0f32, -1.0] {
            b.log(
                v(-w / 2.0 - 0.1, y - 0.03, z * (d / 2.0 + 0.1)),
                v(w / 2.0 + 0.1, y - 0.03, z * (d / 2.0 + 0.1)),
                0.035,
                6,
            );
        }
        let x = side * (w / 2.0 + 0.09);
        b.log(v(x, y - 0.03, d / 2.0 + 0.08), v(x, 0.05, d / 2.0 + 0.08), 0.03, 6);
        b.log(v(x, 0.07, d / 2.0 + 0.08), v(x, 0.03, d / 2.0 + 0.26), 0.03, 6);
    }
    if age >= 2 && (style + k + age).is_multiple_of(2) {
        // ไม้เลื้อยที่มุมบ้าน
        b.ink(Mat::Leaf, [92, 148, 58]);
        for j in 0..5 {
            let f = j as f32 / 4.0;
            let p = v(-side * (w / 2.0 + 0.02 - f * 0.05), up + 0.2 + f * 0.95, d * 0.42 - f * 0.12);
            b.leaves(p, v(0.13, 0.2, 0.2 - f * 0.08), 8, 0.19);
            b.ink(Mat::Leaf, [92, 148, 58]);
        }
    }
    if (2..5).contains(&age) {
        // ราวตากผ้าหลังบ้าน
        let z = -d / 2.0 - 0.55;
        b.ink(Mat::Wood, [140, 104, 70]);
        for x in [-0.8, 0.8] {
            b.log(v(x, -0.15, z), v(x, 0.95, z), 0.03, 5);
        }
        b.log(v(-0.8, 0.92, z), v(0.8, 0.92, z), 0.01, 3);
        for (j, c) in [[244, 240, 228], [206, 96, 72], [110, 150, 190]].into_iter().enumerate() {
            let x = -0.5 + j as f32 * 0.48;
            b.ink(Mat::Cloth, c).drape(
                [v(x - 0.17, 0.42, z + 0.05), v(x + 0.17, 0.4, z + 0.03), v(x + 0.17, 0.92, z), v(x - 0.17, 0.92, z)],
                0.03,
                3,
            );
        }
    }
}

fn yurt(b: &mut Build, age: usize, k: usize) {
    let r = 1.12 + k as f32 * 0.18 + age as f32 * 0.04;
    let felt: Rgb = [[232, 222, 200], [222, 206, 176], [240, 234, 220]][k % 3];
    b.ink(Mat::Stone, [150, 142, 128]).lathe(v(0.0, -0.5, 0.0), &[(r + 0.16, 0.0), (r + 0.12, 0.56), (0.0, 0.58)], 14);
    b.ink(Mat::Cloth, felt).lathe(Vec3::ZERO, &[(r, 0.05), (r * 1.02, 1.0), (r * 1.06, 1.06), (0.3, 1.78)], 16);
    b.dye(Mat::Cloth, 240).lathe(Vec3::ZERO, &[(r * 1.035, 0.74), (r * 1.045, 0.98)], 16);
    b.ink(Mat::Wood, [168, 78, 50]).drum(v(0.0, 1.72, 0.0), 0.32, 0.26, 0.16, 10);
    b.at(v(0.0, 0.0, r * 1.0), |b| {
        b.door(v(0.0, 0.05, 0.0), 0.5, 0.86, [186, 74, 46], [232, 186, 90]);
    });
    b.fine(|b| {
        b.ink(Mat::Wood, [146, 110, 74]);
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU + 0.2;
            let c = v(a.cos(), 0.0, a.sin());
            b.log(c * r * 1.07 + v(0.0, 1.06, 0.0), c * 0.3 + v(0.0, 1.8, 0.0), 0.022, 4);
        }
        b.ink(Mat::Plain, [120, 84, 58]);
        for y in [0.35, 0.62] {
            b.lathe(Vec3::ZERO, &[(r * 1.03, y), (r * 1.035, y + 0.05)], 16);
        }
        b.ink(Mat::Wood, [140, 104, 70]);
        for s in [1.0, -1.0] {
            b.log(v(s * 1.0 + 0.5, -0.1, r + 0.55), v(s * 1.0 + 0.5, 0.62, r + 0.55), 0.04, 4);
        }
        b.log(v(-0.5, 0.52, r + 0.55), v(1.5, 0.52, r + 0.55), 0.03, 4);
        pot(b, v(-r - 0.15, 0.0, 0.3), 0.22, [130, 86, 60]);
    });
    if age >= 3 {
        b.ink(Mat::Metal, [240, 196, 80]).cone(v(0.0, 1.86, 0.0), 0.08, 0.5, 6);
        b.dye(Mat::Cloth, 250).sheet(&[v(0.0, 2.02, 0.0), v(0.5, 2.12, 0.0), v(0.0, 2.3, 0.0)]);
    }
}

/// บ้านที่มองจากไกลมาก หลังคาเป็นสีอาณาจักร
pub fn far_house(tall: f32) -> Mesh {
    let mut b = based(9);
    b.ink(Mat::Plain, [226, 214, 192]).slab(v(0.0, -0.4, 0.0), 2.6, 1.6 + tall, 2.3);
    b.dye(Mat::Plain, 240);
    if tall > 2.0 {
        b.slab(v(0.0, 1.2 + tall, 0.0), 2.7, 0.4, 2.4);
    } else {
        b.hip(v(0.0, 1.2 + tall, 0.0), 3.0, 2.7, 1.5, 0.0, 0.0);
    }
    b.done()
}

/// ตึกแถวยุคอุตสาหกรรม `k` เปลี่ยนสีและทรงหลังคา
pub fn town_house(k: usize) -> Mesh {
    let mut b = based(3000 + k as i32);
    let (brick, trim): (Rgb, Rgb) = [
        ([176, 82, 62], [238, 226, 204]),
        ([206, 158, 104], [120, 60, 50]),
        ([132, 92, 84], [226, 214, 190]),
        ([92, 120, 130], [240, 232, 214]),
        ([188, 108, 76], [70, 84, 90]),
    ][k % 5];
    let floors = 2 + k % 3;
    let (w, d, story) = (2.3 + (k % 2) as f32 * 0.4, 2.0, 1.15);
    plinth(&mut b, w + 0.16, d + 0.16, 0.12, [128, 122, 118]);
    let h = floors as f32 * story;
    b.ink(Mat::Brick, brick).slab(v(0.0, 0.12, 0.0), w, h, d);
    b.ink(Mat::Plaster, trim).slab(v(0.0, 0.12 + h, 0.0), w + 0.2, 0.14, d + 0.2);
    for f in 0..floors {
        let y = 0.12 + f as f32 * story;
        b.sides(w, d, |b, wide| {
            let front = (wide - w).abs() < 0.01;
            for x in if f == 0 || !front { [-0.33, 0.33, 9.0] } else { [-0.33, 0.33, 0.0] } {
                if x < 9.0 {
                    b.window(v(x * wide, y + 0.36, 0.0), 0.34, 0.58, trim);
                }
            }
        });
        if f > 0 {
            b.fine(|b| {
                b.ink(Mat::Plaster, trim).slab(v(0.0, y - 0.04, 0.0), w + 0.08, 0.08, d + 0.08);
            });
        }
    }
    b.at(v(0.0, 0.12, d / 2.0), |b| {
        b.door(Vec3::ZERO, 0.46, 0.9, [54, 78, 74], trim);
    });
    b.dye(Mat::Cloth, 236).at(v(0.0, 0.0, d / 2.0), |b| {
        b.drape([v(-0.75, 1.12, 0.62), v(0.75, 1.12, 0.62), v(0.75, 1.42, 0.03), v(-0.75, 1.42, 0.03)], 0.03, 3);
    });
    let top = v(0.0, 0.26 + h, 0.0);
    match k % 3 {
        0 => {
            b.ink(Mat::Tile, [78, 82, 96]).hip(top, w + 0.1, d + 0.1, 0.95, 0.0, 0.55);
            b.at(top + v(0.0, 0.16, d / 2.0 - 0.12), |b| {
                b.ink(Mat::Plaster, trim).slab(v(0.0, 0.0, -0.15), 0.6, 0.6, 0.4);
                b.window(v(0.0, 0.1, 0.05), 0.3, 0.38, trim);
                b.ink(Mat::Tile, [78, 82, 96]).posed(v(0.0, 0.6, -0.15), glam::Quat::from_rotation_y(PI / 2.0), |b| {
                    b.gable(Vec3::ZERO, 0.6, 0.8, 0.3, 0.0);
                });
            });
        }
        1 => {
            b.ink(Mat::Brick, brick).gable_walls(top, w, d, 0.95);
            b.ink(Mat::Tile, [150, 74, 58]).gable(top, w + 0.24, d + 0.3, 1.0, 0.0);
        }
        _ => {
            b.ink(Mat::Plaster, trim).sides(w + 0.2, d + 0.2, |b, wide| {
                b.slab(top + v(0.0, 0.0, -0.06), wide, 0.3, 0.12);
            });
            b.fine(|b| water_tank(b, top + v(0.4, 0.0, -0.3), 0.36));
        }
    }
    b.ink(Mat::Brick, shade(brick, 0.8)).block(top + v(-w * 0.3, -0.1, -d * 0.24), v(0.36, 1.45, 0.36), 0.03);
    b.tiny(|b| {
        // ฟันปลาใต้บัว หินมุมตึก ท่อน้ำ และระเบียงเหล็กดัด
        b.ink(Mat::Plaster, shade(trim, 0.94)).sides(w, d, |b, wide| {
            let n = (wide / 0.17) as usize;
            for j in 0..n {
                b.slab(v(((j as f32 + 0.5) / n as f32 - 0.5) * wide, h + 0.02, 0.05), 0.08, 0.1, 0.1);
            }
        });
        for (x, z) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            for j in 0..(h / 0.23) as usize {
                let long = if j % 2 == 0 { 0.26 } else { 0.17 };
                let p = v(x * (w / 2.0 - long / 2.0 + 0.025), 0.13 + j as f32 * 0.23, z * (d / 2.0 - 0.1 + 0.025));
                b.slab(p, long, 0.205, 0.2);
            }
        }
        b.ink(Mat::Metal, [70, 74, 82]).log(
            v(w / 2.0 + 0.05, 0.1, -d * 0.36),
            v(w / 2.0 + 0.05, h + 0.1, -d * 0.36),
            0.035,
            6,
        );
        b.at(v(0.0, 0.12 + story, d / 2.0), |b| {
            b.ink(Mat::Plaster, trim).slab(v(0.0, 0.2, 0.2), 0.62, 0.06, 0.4);
            b.door(v(0.0, 0.26, 0.0), 0.34, 0.68, [86, 66, 56], trim);
            b.ink(Mat::Metal, [46, 48, 56]);
            for j in 0..9 {
                b.log(v(-0.29 + j as f32 * 0.0725, 0.26, 0.38), v(-0.29 + j as f32 * 0.0725, 0.52, 0.38), 0.009, 4);
            }
            for s in [1.0f32, -1.0] {
                b.log(v(s * 0.29, 0.52, 0.02), v(s * 0.29, 0.52, 0.38), 0.014, 4);
                b.log(v(s * 0.29, 0.26, 0.2), v(s * 0.29, 0.52, 0.2), 0.009, 4);
                b.log(v(s * 0.24, 0.0, 0.02), v(s * 0.24, 0.2, 0.32), 0.016, 4);
            }
            b.log(v(-0.29, 0.52, 0.38), v(0.29, 0.52, 0.38), 0.016, 4);
        });
        b.ink(Mat::Stone, [150, 142, 134]).slab(top + v(-w * 0.3, 1.33, -d * 0.24), 0.44, 0.05, 0.44);
    });
    b.fine(|b| {
        b.ink(Mat::Plain, [196, 104, 72]).drum(top + v(-w * 0.3 - 0.07, 1.33, -d * 0.24), 0.07, 0.06, 0.24, 7);
        b.drum(top + v(-w * 0.3 + 0.09, 1.33, -d * 0.24), 0.07, 0.06, 0.18, 7);
        super::things::street_lamp(b, v(w / 2.0 + 0.32, 0.0, d / 2.0 + 0.3), 1.5, [255, 214, 130]);
    });
    b.done()
}

pub(super) fn water_tank(b: &mut Build, p: Vec3, r: f32) {
    b.ink(Mat::Wood, [90, 66, 52]);
    for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        b.log(p + v(x * r * 0.7, 0.0, z * r * 0.7), p + v(x * r * 0.6, r * 1.2, z * r * 0.6), 0.03, 4);
    }
    b.ink(Mat::Wood, [150, 106, 72]).drum(p + v(0.0, r * 1.2, 0.0), r, r * 0.96, r * 1.6, 12);
    b.ink(Mat::Metal, [110, 116, 124]).cone(p + v(0.0, r * 2.8, 0.0), r * 1.1, r * 0.7, 12);
}

/// บ้านและตึกยุคอวกาศ: ขาว เขียวน้ำทะเล และไฟนีออน
pub fn future(k: usize) -> Mesh {
    let mut b = based(4000 + k as i32);
    let (white, dark): (Rgb, Rgb) = ([228, 232, 240], [92, 100, 122]);
    let neon: Rgb = [[60, 236, 226], [240, 84, 224], [255, 180, 60], [90, 160, 255]][k % 4];
    let tint: Rgb = [[28, 150, 160], [150, 76, 190], [214, 140, 40], [40, 92, 176]][k % 4];
    plinth(&mut b, 3.0, 3.0, 0.1, [112, 114, 126]);
    match k {
        // หอคอยเห็ดสามต้น
        0 => {
            for (x, z, h, r) in [(-0.75, -0.55, 5.4, 1.05), (0.8, -0.2, 3.9, 0.9), (-0.25, 0.85, 2.7, 0.78)] {
                let p = v(x, 0.0, z);
                b.ink(Mat::Metal, [150, 154, 172]).lathe(
                    p,
                    &[(0.36, 0.0), (0.3, 0.3), (0.27, h - 0.5), (0.5, h - 0.2)],
                    14,
                );
                b.ink(Mat::Plain, white).lathe(p, &[(0.3, h - 0.3), (r, h - 0.08), (r, h), (r * 0.9, h)], 16);
                b.dye(Mat::Glass, 235).lathe(p, &[(r * 0.94, h), (r * 0.98, h + 0.42)], 16);
                b.ink(Mat::Plain, white).lathe(
                    p,
                    &[(r * 1.04, h + 0.42), (r, h + 0.52), (r * 0.5, h + 0.62), (0.0, h + 0.64)],
                    16,
                );
                b.ink(Mat::Glow, neon).lathe(p, &[(r * 1.01, h - 0.05), (r * 1.015, h)], 16);
                b.fine(|b| {
                    b.ink(Mat::Metal, dark).log(p + v(0.1, h + 0.6, 0.0), p + v(0.1, h + 1.6, 0.0), 0.02, 5);
                    b.ink(Mat::Glow, [255, 70, 70]).ball(p + v(0.1, h + 1.62, 0.0), Vec3::splat(0.05), 4, 0.0);
                    for q in 0..5 {
                        b.ink(Mat::Glow, [220, 240, 255]).slab(
                            p + v(0.0, 0.8 + q as f32 * 0.42, 0.29),
                            0.16,
                            0.05,
                            0.04,
                        );
                    }
                });
            }
        }
        // ตึกกระจกบิดลด
        1 => {
            let mut y = 0.1;
            for t in 0..4 {
                let w = 2.3 - t as f32 * 0.42;
                let h = 1.9 - t as f32 * 0.2;
                b.ink(Mat::Windows, tint).slab(v(0.0, y, 0.0), w, h, w);
                b.ink(Mat::Plain, white).block(v(0.0, y + h - 0.04, 0.0), v(w + 0.16, 0.14, w + 0.16), 0.03);
                b.fine(|b| {
                    b.ink(Mat::Plain, white);
                    for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                        b.slab(v(x * w * 0.5, y, z * w * 0.5), 0.12, h, 0.12);
                    }
                    b.ink(Mat::Glow, neon).sides(w, w, |b, wide| {
                        b.slab(v(0.0, y + h + 0.02, 0.085), wide * 0.96, 0.05, 0.02);
                    });
                });
                y += h + 0.06;
            }
            b.ink(Mat::Metal, dark).log(v(0.0, y, 0.0), v(0.0, y + 1.6, 0.0), 0.04, 6);
            b.ink(Mat::Glow, [255, 70, 70]).ball(v(0.0, y + 1.62, 0.0), Vec3::splat(0.07), 4, 0.0);
        }
        // ร้านค้าใต้ฐานวงแหวน
        2 => {
            b.ink(Mat::Plain, white).block(v(0.0, 0.1, 0.0), v(2.5, 1.35, 1.9), 0.1);
            b.at(v(0.0, 0.1, 0.95), |b| {
                b.ink(Mat::Plain, [42, 40, 60]).slab(v(0.0, 0.2, 0.0), 1.8, 0.85, 0.06);
                b.ink(Mat::Glow, neon).slab(v(0.0, 0.92, 0.05), 1.7, 0.06, 0.05);
                b.ink(Mat::Glow, [255, 206, 140]).slab(v(-0.4, 0.34, 0.03), 0.5, 0.4, 0.04);
                b.ink(Mat::Glow, [120, 220, 255]).slab(v(0.35, 0.3, 0.03), 0.34, 0.5, 0.04);
                b.ink(Mat::Plain, white).slab(v(0.0, 0.16, 0.12), 1.8, 0.08, 0.24);
                b.dye(Mat::Cloth, 245).drape(
                    [v(-1.0, 1.02, 0.55), v(1.0, 1.02, 0.55), v(1.0, 1.24, 0.02), v(-1.0, 1.24, 0.02)],
                    0.03,
                    4,
                );
            });
            b.ink(Mat::Metal, [150, 154, 172]).lathe(v(0.0, 1.4, -0.2), &[(0.42, 0.0), (0.34, 1.3), (0.7, 1.5)], 14);
            b.ink(Mat::Plain, white).lathe(
                v(0.0, 1.4, -0.2),
                &[(0.6, 1.4), (1.25, 1.6), (1.25, 1.72), (1.1, 1.72)],
                18,
            );
            b.ink(Mat::Glass, tint).lathe(v(0.0, 1.4, -0.2), &[(1.14, 1.72), (1.18, 2.2)], 18);
            b.ink(Mat::Plain, white).lathe(v(0.0, 1.4, -0.2), &[(1.26, 2.2), (1.2, 2.32), (0.0, 2.44)], 18);
            b.fine(|b| {
                b.ink(Mat::Metal, dark).log(v(0.3, 3.8, -0.2), v(0.3, 5.3, -0.2), 0.02, 5);
                b.ink(Mat::Plain, white).lathe(v(-0.4, 3.85, -0.3), &[(0.04, 0.0), (0.04, 0.3), (0.34, 0.5)], 12);
                super::things::vent(b, v(1.0, 1.45, 0.4), 0.3);
            });
        }
        // บ้านแคปซูลซ้อน
        3 => {
            for (x, y, z, yaw) in [(0.0, 0.1, 0.0, 0.0), (0.3, 1.22, -0.2, 0.5), (-0.2, 2.34, 0.1, -0.35)] {
                b.turned(v(x, y, z), yaw, |b| {
                    b.ink(Mat::Plain, white).block(Vec3::ZERO, v(2.3, 1.05, 1.5), 0.28);
                    b.dye(Mat::Plain, 220).block(v(0.0, 0.42, 0.0), v(2.34, 0.14, 1.54), 0.05);
                    for s in [1.0, -1.0] {
                        b.ink(Mat::Glass, tint).ball(v(1.02 * s, 0.52, 0.0), v(0.28, 0.36, 0.52), 7, 0.0);
                    }
                    b.at(v(0.0, 0.0, 0.75), |b| {
                        b.ink(Mat::Glow, [255, 224, 168]).block(v(-0.5, 0.58, 0.0), v(0.5, 0.26, 0.03), 0.01);
                        b.block(v(0.45, 0.58, 0.0), v(0.5, 0.26, 0.03), 0.01);
                        b.ink(Mat::Glow, neon).slab(v(0.0, 0.05, 0.02), 1.6, 0.04, 0.03);
                    });
                });
            }
            b.fine(|b| {
                b.ink(Mat::Leaf, [70, 178, 110]).leaves(v(0.55, 3.45, 0.0), v(0.5, 0.2, 0.4), 20, 0.3);
                b.leaves(v(-0.85, 2.4, 0.3), v(0.3, 0.14, 0.3), 12, 0.24);
            });
        }
        // ตึกแผงโซลาร์
        _ => {
            b.ink(Mat::Windows, [52, 60, 92]).slab(v(0.0, 0.1, 0.0), 1.9, 6.4, 1.6);
            b.ink(Mat::Plain, white).block(v(-0.98, 0.1, 0.0), v(0.22, 7.0, 1.72), 0.05).block(
                v(0.98, 0.1, 0.0),
                v(0.22, 6.6, 1.72),
                0.05,
            );
            b.ink(Mat::Glass, [36, 72, 160]);
            b.posed(v(0.0, 6.5, 0.0), glam::Quat::from_rotation_x(0.5), |b| {
                b.block(v(0.0, 0.2, 0.0), v(1.7, 0.07, 1.6), 0.02);
            });
            b.fine(|b| {
                b.ink(Mat::Glow, neon);
                for s in [1.0, -1.0] {
                    b.slab(v(1.1 * s, 0.3, 0.5), 0.03, 6.0, 0.06);
                }
                b.ink(Mat::Glow, [240, 84, 224]).slab(v(0.0, 4.6, 0.82), 1.2, 0.7, 0.04);
                b.ink(Mat::Plain, white).slab(v(0.0, 4.78, 0.85), 0.8, 0.1, 0.02).slab(
                    v(-0.1, 5.02, 0.85),
                    0.6,
                    0.1,
                    0.02,
                );
            });
        }
    }
    b.tiny(|b| tomorrow(b, k, white, dark, neon));
    b.rig(Rig::Still);
    b.done()
}

/// ของชิ้นเล็กบนตึกยุคอวกาศ: ครีบ ราวกันตก เสาสัญญาณ เครื่องระบายอากาศ และไฟบอกทาง
fn tomorrow(b: &mut Build, k: usize, white: Rgb, dark: Rgb, neon: Rgb) {
    let dish = |b: &mut Build, p: Vec3, r: f32| {
        b.ink(Mat::Metal, dark).log(p, p + v(0.0, r * 1.4, 0.0), r * 0.09, 6);
        b.posed(p + v(0.0, r * 1.5, 0.0), glam::Quat::from_rotation_x(0.9), |b| {
            b.ink(Mat::Plain, white).lathe(Vec3::ZERO, &[(0.0, 0.0), (r * 0.7, r * 0.14), (r, r * 0.42)], 14);
            b.lathe(Vec3::ZERO, &[(r, r * 0.42), (r * 0.7, r * 0.17), (0.0, r * 0.03)], 14);
            b.ink(Mat::Metal, dark).log(Vec3::ZERO, v(0.0, r * 0.8, 0.0), r * 0.05, 5);
        });
    };
    match k {
        0 => {
            for (x, z, h, r) in [(-0.75, -0.55, 5.4f32, 1.05f32), (0.8, -0.2, 3.9, 0.9), (-0.25, 0.85, 2.7, 0.78)] {
                let p = v(x, 0.0, z);
                b.at(p, |b| {
                    b.ink(Mat::Plain, white).around(18, r * 0.98, |b, _| {
                        b.slab(v(0.0, h, 0.0), 0.028, 0.43, 0.04);
                    });
                    b.ink(Mat::Metal, dark).around(12, 0.3, |b, j| {
                        b.slab(v(0.0, 0.2, 0.0), 0.03, h - 0.7, if j % 3 == 0 { 0.07 } else { 0.03 });
                    });
                    b.around(10, r * 0.62, |b, _| {
                        b.log(v(0.0, h - 0.2, -r * 0.25), v(0.0, h - 0.06, r * 0.26), 0.018, 4);
                    });
                    b.ink(Mat::Glow, [255, 236, 190]).around(9, r * 0.9, |b, j| {
                        if j % 2 == 0 {
                            b.slab(v(0.0, h + 0.1, 0.0), 0.16, 0.2, 0.02);
                        }
                    });
                });
                dish(b, p + v(-r * 0.4, h + 0.58, 0.1), 0.17);
            }
        }
        1 => {
            let mut y = 0.1;
            for t in 0..4 {
                let (w, h) = (2.3 - t as f32 * 0.42, 1.9 - t as f32 * 0.2);
                b.ink(Mat::Metal, [206, 212, 226]).sides(w, w, |b, wide| {
                    let n = (wide / 0.42).round() as usize;
                    for j in 1..n {
                        b.slab(v((j as f32 / n as f32 - 0.5) * wide, y, 0.02), 0.035, h, 0.07);
                    }
                    for j in 1..4 {
                        b.slab(v(0.0, y + h * j as f32 / 4.0, 0.012), wide, 0.03, 0.045);
                    }
                });
                let next = 2.3 - (t + 1) as f32 * 0.42;
                if t < 3 {
                    b.ink(Mat::Leaf, [84, 170, 96]);
                    for s in [1.0f32, -1.0] {
                        b.leaves(v(s * (w + next) * 0.25, y + h + 0.2, w * 0.36), v(0.13, 0.1, 0.13), 7, 0.17);
                        b.ink(Mat::Leaf, [84, 170, 96]);
                    }
                }
                y += h + 0.06;
            }
            dish(b, v(0.3, y - 0.02, 0.2), 0.2);
            super::things::vent(b, v(-0.28, y - 0.02, -0.2), 0.22);
        }
        2 => {
            b.ink(Mat::Metal, [206, 212, 226]).at(v(0.0, 1.4, -0.2), |b| {
                b.around(20, 1.17, |b, _| {
                    b.slab(v(0.0, 1.72, 0.0), 0.026, 0.5, 0.05);
                });
                b.around(12, 0.8, |b, _| {
                    b.log(v(0.0, 1.46, -0.3), v(0.0, 1.62, 0.4), 0.02, 4);
                });
            });
            b.ink(Mat::Plain, shade(white, 0.86)).sides(2.5, 1.9, |b, wide| {
                for j in 0..4 {
                    b.slab(v((j as f32 / 3.0 - 0.5) * wide * 0.8, 0.24, 0.01), 0.03, 1.0, 0.03);
                }
            });
            dish(b, v(0.55, 3.8, 0.1), 0.24);
            b.ink(Mat::Glow, neon).slab(v(0.0, 1.24, 0.98), 1.2, 0.09, 0.03);
        }
        3 => {
            for (x, y, z, yaw) in [(0.0, 0.1, 0.0, 0.0), (0.3, 1.22, -0.2, 0.5), (-0.2, 2.34, 0.1, -0.35f32)] {
                b.turned(v(x, y, z), yaw, |b| {
                    b.ink(Mat::Metal, dark);
                    for s in [1.0f32, -1.0] {
                        for j in 0..3 {
                            b.slab(v(-0.7 + j as f32 * 0.7, 0.2, s * 0.755), 0.02, 0.7, 0.02);
                        }
                        b.log(v(-0.86, 0.9, s * 0.7), v(0.86, 0.9, s * 0.7), 0.018, 5);
                    }
                    b.ink(Mat::Plain, shade(white, 0.8)).block(v(0.55, 1.03, -0.2), v(0.4, 0.12, 0.3), 0.03);
                    b.ink(Mat::Metal, dark).drum(v(-0.5, 1.03, -0.3), 0.13, 0.13, 0.08, 12);
                    b.ink(Mat::Glass, [36, 72, 160]).posed(
                        v(-0.1, 1.08, 0.25),
                        glam::Quat::from_rotation_x(0.3),
                        |b| {
                            b.slab(Vec3::ZERO, 0.62, 0.03, 0.4);
                        },
                    );
                });
            }
            dish(b, v(0.15, 3.4, -0.2), 0.22);
        }
        _ => {
            b.ink(Mat::Metal, [206, 212, 226]);
            for s in [1.0f32, -1.0] {
                for j in 0..14 {
                    b.slab(v(0.0, 0.5 + j as f32 * 0.43, s * 0.81), 1.74, 0.028, 0.05);
                }
                for x in [-0.46, 0.0, 0.46] {
                    b.slab(v(x, 0.1, s * 0.81), 0.03, 6.4, 0.06);
                }
            }
            b.posed(v(0.0, 6.5, 0.0), glam::Quat::from_rotation_x(0.5), |b| {
                for j in 0..6 {
                    b.slab(v(-0.8 + j as f32 * 0.32, 0.27, 0.0), 0.018, 0.012, 1.58);
                }
                for j in 0..4 {
                    b.slab(v(0.0, 0.27, -0.6 + j as f32 * 0.4), 1.68, 0.012, 0.018);
                }
            });
        }
    }
    b.ink(Mat::Glow, neon).around(8, 1.52, |b, j| {
        if j % 2 == 1 {
            b.drum(v(0.0, 0.08, 0.0), 0.04, 0.03, 0.1, 6);
        }
    });
}
