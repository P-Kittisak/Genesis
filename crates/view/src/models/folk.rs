//! คน สัตว์ และสิ่งมีชีวิตจากนอกโลก

use crate::mesh::{Build, Mat, Mesh, Rgb, Rig, shade, v};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// ช่องสีที่เปลี่ยนตามตัวคน ใช้ใน tint ของจุด
pub const SKIN: u8 = 200;
pub const HAIR: u8 = 150;
pub const TROUSER: u8 = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dress {
    Fur,
    Tunic,
    Robe,
    Coat,
    Suit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gear {
    None,
    Hoe,
    Club,
    Spear,
    Sword,
    Rifle,
    Blaster,
}

fn key(b: &mut Build, mat: Mat, code: u8) -> &mut Build {
    b.dye(mat, 255).recode(code)
}

/// คนสูง 1 หน่วย หัวโตเล็กน้อยให้มองจากไกลแล้วรู้ว่าเป็นคน
pub fn human(dress: Dress, long: bool, gear: Gear, size: f32) -> Mesh {
    let mut b = Build::new();
    b.rig(Rig::Human);
    b.scaled(size, |b| body(b, dress, long, gear));
    b.done()
}

fn body(b: &mut Build, dress: Dress, long: bool, gear: Gear) {
    let hip = 0.36;
    let soldier = !matches!(gear, Gear::None | Gear::Hoe);
    for (bone, s) in [(4u8, 1.0f32), (5, -1.0)] {
        b.joint(bone, v(0.072 * s, hip, 0.0), |b| {
            let foot = v(0.075 * s, 0.05, 0.0);
            match dress {
                Dress::Fur | Dress::Tunic => key(b, Mat::Skin, SKIN),
                _ => key(b, Mat::Cloth, TROUSER),
            };
            b.tube(&[(v(0.07 * s, hip + 0.02, 0.0), 0.068), (v(0.074 * s, 0.2, 0.004), 0.052), (foot, 0.044)], 7);
            b.ink(Mat::Plain, if dress == Dress::Suit { [236, 240, 244] } else { [74, 50, 38] });
            b.ball(foot + v(0.0, -0.012, 0.03), v(0.052, 0.04, 0.085), 4, 0.0);
        });
    }
    let cloth = |b: &mut Build| {
        b.dye(if dress == Dress::Suit { Mat::Plain } else { Mat::Cloth }, 255);
    };
    match dress {
        Dress::Fur => {
            key(b, Mat::Skin, SKIN)
                .tube(&[(v(0.0, 0.36, 0.0), 0.1), (v(0.0, 0.5, 0.0), 0.11), (v(0.0, 0.64, 0.0), 0.085)], 9);
            b.ink(Mat::Cloth, [152, 110, 70]);
            b.lathe(v(0.0, 0.24, 0.0), &[(0.155, 0.0), (0.125, 0.12), (0.118, 0.25)], 9);
            b.dye(Mat::Cloth, 255).lathe(v(0.0, 0.45, 0.0), &[(0.125, 0.0), (0.127, 0.04)], 9);
            b.ink(Mat::Cloth, [130, 92, 60])
                .tube(&[(v(-0.09, 0.44, 0.075), 0.04), (v(0.02, 0.56, 0.085), 0.045), (v(0.1, 0.65, 0.03), 0.04)], 5);
        }
        Dress::Robe => {
            cloth(b);
            b.lathe(
                v(0.0, 0.09, 0.0),
                &[(0.0, 0.0), (0.18, 0.0), (0.13, 0.26), (0.128, 0.42), (0.085, 0.56), (0.0, 0.6)],
                10,
            );
            b.ink(Mat::Cloth, [230, 208, 150]).lathe(v(0.0, 0.37, 0.0), &[(0.139, 0.0), (0.138, 0.035)], 10);
        }
        _ => {
            cloth(b);
            let low = if dress == Dress::Tunic { 0.22 } else { 0.31 };
            let skirt = if dress == Dress::Tunic { 0.155 } else { 0.13 };
            b.lathe(
                Vec3::ZERO,
                &[(0.0, low), (skirt, low), (0.115, 0.42), (0.128, 0.55), (0.09, 0.66), (0.0, 0.69)],
                10,
            );
            let belt: Rgb = if dress == Dress::Suit { [60, 230, 220] } else { [92, 62, 42] };
            b.ink(if dress == Dress::Suit { Mat::Glow } else { Mat::Plain }, belt);
            b.lathe(v(0.0, 0.4, 0.0), &[(0.122, 0.0), (0.122, 0.035)], 10);
        }
    }
    for (bone, s) in [(2u8, 1.0f32), (3, -1.0)] {
        b.joint(bone, v(0.13 * s, 0.61, 0.0), |b| {
            if dress == Dress::Fur {
                key(b, Mat::Skin, SKIN)
            } else {
                b.dye(Mat::Cloth, 232)
            };
            b.tube(
                &[(v(0.115 * s, 0.62, 0.0), 0.046), (v(0.165 * s, 0.5, 0.01), 0.04), (v(0.175 * s, 0.4, 0.03), 0.034)],
                6,
            );
            key(b, Mat::Skin, SKIN).ball(v(0.177 * s, 0.375, 0.035), Vec3::splat(0.04), 4, 0.0);
            b.tiny(|b| {
                // ปลายแขนเสื้อหรือกำไล และนิ้วโป้ง
                if dress == Dress::Fur {
                    b.ink(Mat::Plain, [232, 214, 170])
                } else {
                    b.dye(Mat::Cloth, 170)
                };
                b.log(v(0.172 * s, 0.425, 0.024), v(0.175 * s, 0.402, 0.029), 0.042, 7);
                key(b, Mat::Skin, SKIN).ball(v(0.152 * s, 0.372, 0.06), v(0.014, 0.022, 0.014), 3, 0.0);
            });
            if s < 0.0 {
                hold(b, gear, v(-0.177, 0.375, 0.04));
            } else if matches!(gear, Gear::Spear | Gear::Sword) {
                b.posed(v(0.21, 0.42, 0.03), Quat::from_rotation_y(PI / 2.0) * Quat::from_rotation_x(PI / 2.0), |b| {
                    b.dye(Mat::Metal, 255).lathe(
                        v(0.0, 0.0, 0.0),
                        &[(0.0, -0.02), (0.13, -0.02), (0.12, 0.02), (0.0, 0.05)],
                        12,
                    );
                    b.ink(Mat::Metal, [232, 200, 110]).ball(v(0.0, 0.045, 0.0), v(0.04, 0.03, 0.04), 3, 0.0);
                });
            }
        });
    }
    b.tiny(|b| {
        let brass: Rgb = [224, 180, 84];
        match dress {
            Dress::Fur => {
                // สร้อยเขี้ยวสัตว์
                for k in 0..7 {
                    let a = (k as f32 / 6.0 - 0.5) * 1.9;
                    b.ink(Mat::Plain, [244, 234, 208]).cone(
                        v(a.sin() * 0.088, 0.6 - a.cos() * 0.035, a.cos() * 0.088),
                        0.011,
                        0.034,
                        4,
                    );
                }
            }
            _ => {
                b.dye(Mat::Cloth, 178).lathe(v(0.0, 0.625, 0.0), &[(0.086, 0.0), (0.07, 0.04), (0.062, 0.042)], 9);
                if dress != Dress::Robe {
                    b.ink(Mat::Metal, brass).slab(v(0.0, 0.398, 0.122), 0.042, 0.04, 0.012);
                    b.ink(Mat::Plain, [104, 74, 50]).block(v(0.1, 0.35, 0.062), v(0.05, 0.07, 0.05), 0.012);
                }
                if matches!(dress, Dress::Coat | Dress::Robe) {
                    for k in 0..3 {
                        let y = 0.48 + k as f32 * 0.05;
                        b.ink(Mat::Metal, brass).ball(v(0.0, y, 0.124 - k as f32 * 0.006), Vec3::splat(0.0095), 3, 0.0);
                    }
                }
            }
        }
    });
    b.joint(1, v(0.0, 0.68, 0.0), |b| {
        let c = v(0.0, 0.81, 0.0);
        key(b, Mat::Skin, SKIN).log(v(0.0, 0.64, 0.0), v(0.0, 0.72, 0.0), 0.045, 6);
        b.ball(c, v(0.135, 0.145, 0.13), 7, 0.0);
        b.ball(c + v(0.0, -0.025, 0.13), v(0.022, 0.024, 0.026), 3, 0.0);
        b.fine(|b| {
            for s in [1.0, -1.0] {
                b.ink(Mat::Plain, [250, 250, 250]).ball(c + v(0.05 * s, 0.018, 0.108), v(0.03, 0.036, 0.02), 4, 0.0);
                b.ink(Mat::Plain, [38, 30, 34]).ball(c + v(0.049 * s, 0.014, 0.122), v(0.016, 0.021, 0.012), 4, 0.0);
                key(b, Mat::Skin, SKIN).ball(c + v(0.135 * s, -0.01, 0.0), v(0.02, 0.035, 0.026), 3, 0.0);
            }
            b.ink(Mat::Plain, [150, 66, 62]).slab(c + v(0.0, -0.075, 0.112), 0.05, 0.012, 0.012);
        });
        b.tiny(|b| {
            // คิ้ว ประกายตา และแก้มแดง
            for s in [1.0, -1.0] {
                key(b, Mat::Leaf, HAIR).posed(c + v(0.05 * s, 0.058, 0.118), Quat::from_rotation_z(-0.18 * s), |b| {
                    b.slab(Vec3::ZERO, 0.046, 0.011, 0.014);
                });
                b.ink(Mat::Plain, [255; 3]).ball(c + v(0.049 * s + 0.007, 0.022, 0.133), Vec3::splat(0.0055), 3, 0.0);
                b.ink(Mat::Skin, [236, 132, 116]).ball(c + v(0.083 * s, -0.036, 0.098), v(0.021, 0.014, 0.01), 3, 0.0);
            }
        });
        let hat = head_wear(b, dress, gear, c);
        if !hat {
            key(b, Mat::Leaf, HAIR);
            b.ball(c + v(0.0, 0.05, -0.022), v(0.15, 0.13, 0.142), 6, 0.16);
            for k in 0..5 {
                let a = k as f32 * 0.6 - 1.2;
                b.ball(c + v(a.sin() * 0.1, 0.13 - a.abs() * 0.02, 0.05), v(0.05, 0.04, 0.05), 3, 0.3);
            }
        }
        if long && !soldier {
            key(b, Mat::Leaf, HAIR);
            b.tube(
                &[(c + v(0.0, 0.02, -0.11), 0.1), (c + v(0.0, -0.12, -0.13), 0.085), (c + v(0.0, -0.25, -0.12), 0.03)],
                7,
            );
        }
    });
}

/// คืน true ถ้าคลุมผมหมด
fn head_wear(b: &mut Build, dress: Dress, gear: Gear, c: Vec3) -> bool {
    match (dress, gear) {
        (_, Gear::Spear) => {
            b.ink(Mat::Metal, [214, 158, 84]).dome(c + v(0.0, 0.0, -0.01), 0.155, 0.17, 10);
            b.dye(Mat::Cloth, 255).block(c + v(0.0, 0.14, -0.03), v(0.035, 0.11, 0.24), 0.012);
            true
        }
        (_, Gear::Sword) => {
            b.ink(Mat::Metal, [176, 184, 196]).dome(c + v(0.0, -0.02, 0.0), 0.16, 0.19, 10);
            b.lathe(c + v(0.0, -0.13, 0.0), &[(0.15, 0.0), (0.16, 0.12)], 10);
            b.ink(Mat::Plain, [30, 30, 38]).slab(c + v(0.0, 0.0, 0.155), 0.15, 0.03, 0.02);
            b.dye(Mat::Cloth, 255).ball(c + v(0.0, 0.2, -0.05), v(0.035, 0.09, 0.07), 4, 0.2);
            true
        }
        (_, Gear::Rifle) => {
            b.ink(Mat::Plain, [84, 96, 74]).dome(c + v(0.0, 0.03, 0.0), 0.165, 0.13, 10);
            b.lathe(c + v(0.0, 0.03, 0.0), &[(0.0, -0.005), (0.2, -0.005), (0.165, 0.02)], 10);
            true
        }
        (_, Gear::Blaster) => {
            b.ink(Mat::Plain, [232, 236, 242]).ball(c, v(0.17, 0.175, 0.17), 7, 0.0);
            b.ink(Mat::Glow, [70, 230, 255]).block(c + v(0.0, -0.02, 0.13), v(0.22, 0.07, 0.09), 0.02);
            true
        }
        (Dress::Tunic, Gear::Hoe) => {
            b.ink(Mat::Thatch, [222, 188, 112]).lathe(
                c + v(0.0, 0.06, 0.0),
                &[(0.0, 0.0), (0.27, 0.0), (0.0, 0.17)],
                11,
            );
            true
        }
        (Dress::Coat, _) => {
            b.ink(Mat::Cloth, [56, 50, 58]);
            b.lathe(
                c + v(0.0, 0.07, 0.0),
                &[(0.0, 0.0), (0.2, 0.0), (0.2, 0.018), (0.135, 0.03), (0.125, 0.18), (0.0, 0.185)],
                11,
            );
            b.dye(Mat::Cloth, 255).lathe(c + v(0.0, 0.1, 0.0), &[(0.139, 0.0), (0.137, 0.04)], 11);
            key(b, Mat::Leaf, HAIR).ball(c + v(0.0, 0.0, -0.03), v(0.145, 0.1, 0.125), 5, 0.1);
            true
        }
        _ => false,
    }
}

fn hold(b: &mut Build, gear: Gear, p: Vec3) {
    match gear {
        Gear::None => {}
        Gear::Hoe => {
            b.ink(Mat::Wood, [140, 100, 62]).log(p + v(0.0, -0.32, 0.03), p + v(0.0, 0.5, -0.02), 0.014, 5);
            b.ink(Mat::Metal, [150, 154, 164]).slab(p + v(0.0, 0.47, 0.05), 0.09, 0.03, 0.16);
        }
        Gear::Club => {
            b.ink(Mat::Wood, [132, 92, 58]);
            b.tube(
                &[(p + v(0.0, -0.05, 0.0), 0.02), (p + v(0.0, 0.2, 0.05), 0.035), (p + v(0.0, 0.36, 0.08), 0.06)],
                6,
            );
            b.ink(Mat::Stone, [150, 146, 140]).rock(p + v(0.0, 0.3, 0.1), Vec3::splat(0.13));
        }
        Gear::Spear => {
            b.ink(Mat::Wood, [150, 112, 72]).log(p + v(0.0, -0.36, 0.0), p + v(0.0, 0.72, 0.0), 0.014, 5);
            b.ink(Mat::Metal, [226, 190, 120]).lathe(
                p + v(0.0, 0.7, 0.0),
                &[(0.012, 0.0), (0.038, 0.05), (0.0, 0.19)],
                5,
            );
        }
        Gear::Sword => {
            b.ink(Mat::Metal, [206, 214, 226]).slab(p + v(0.0, 0.05, 0.05), 0.012, 0.44, 0.04);
            b.ink(Mat::Metal, [214, 178, 92]).slab(p + v(0.0, 0.03, 0.05), 0.03, 0.03, 0.15);
        }
        Gear::Rifle => {
            b.ink(Mat::Wood, [112, 74, 48]).slab(p + v(0.02, -0.02, 0.0), 0.03, 0.2, 0.06);
            b.ink(Mat::Metal, [70, 74, 84]).log(p + v(0.02, 0.1, 0.02), p + v(0.02, 0.56, 0.02), 0.013, 5);
        }
        Gear::Blaster => {
            b.ink(Mat::Plain, [228, 232, 240]).block(p + v(0.02, -0.03, 0.06), v(0.05, 0.07, 0.3), 0.015);
            b.ink(Mat::Glow, [80, 240, 255]).log(p + v(0.02, 0.0, 0.2), p + v(0.02, 0.0, 0.32), 0.018, 6);
        }
    }
}

fn four_legs(b: &mut Build, color: Rgb, (hx, hz): (f32, f32), high: f32, r: f32, hoof: Rgb) {
    for (k, (sx, sz)) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].into_iter().enumerate() {
        b.joint(2 + k as u8, v(hx * sx, high, hz * sz), |b| {
            b.ink(Mat::Plain, color);
            let knee = v(hx * sx, high * 0.48, hz * sz - 0.02);
            b.tube(
                &[(v(hx * sx, high + 0.05, hz * sz), r * 1.4), (knee, r * 0.8), (v(hx * sx, 0.04, hz * sz), r * 0.75)],
                6,
            );
            b.ink(Mat::Plain, hoof).drum(v(hx * sx, 0.0, hz * sz + 0.01), r, r * 0.85, 0.08, 6);
        });
    }
}

pub(super) fn horse_body(b: &mut Build, c: Rgb) {
    b.ink(Mat::Plain, c).tube(
        &[
            (v(0.0, 0.86, -0.5), 0.16),
            (v(0.0, 0.86, -0.25), 0.23),
            (v(0.0, 0.84, 0.15), 0.22),
            (v(0.0, 0.9, 0.45), 0.17),
        ],
        9,
    );
    four_legs(b, c, (0.12, 0.36), 0.7, 0.055, [50, 40, 38]);
    b.joint(1, v(0.0, 0.95, 0.45), |b| {
        b.ink(Mat::Plain, c)
            .tube(&[(v(0.0, 0.88, 0.4), 0.16), (v(0.0, 1.15, 0.62), 0.11), (v(0.0, 1.28, 0.72), 0.1)], 8);
        b.tube(&[(v(0.0, 1.3, 0.68), 0.1), (v(0.0, 1.2, 0.9), 0.075), (v(0.0, 1.13, 1.02), 0.055)], 7);
        b.ink(Mat::Leaf, shade(c, 0.45))
            .tube(&[(v(0.0, 1.38, 0.62), 0.05), (v(0.0, 1.18, 0.48), 0.06), (v(0.0, 1.0, 0.3), 0.04)], 5);
        for s in [1.0, -1.0] {
            b.ink(Mat::Plain, c).cone(v(0.055 * s, 1.36, 0.66), 0.03, 0.12, 4);
        }
    });
    b.ink(Mat::Leaf, shade(c, 0.45)).arc(
        v(0.0, 0.94, -0.62),
        v(0.0, 0.8, -0.85),
        v(0.0, 0.42, -0.78),
        (0.05, 0.04),
        4,
        5,
    );
}

pub fn wolf() -> Mesh {
    let mut b = Build::new();
    b.rig(Rig::Beast);
    let fur: Rgb = [104, 108, 120];
    b.ink(Mat::Leaf, fur);
    b.tube(
        &[
            (v(0.0, 0.5, -0.42), 0.09),
            (v(0.0, 0.52, -0.25), 0.15),
            (v(0.0, 0.55, 0.1), 0.18),
            (v(0.0, 0.6, 0.32), 0.15),
        ],
        8,
    );
    b.ink(Mat::Leaf, [74, 78, 92])
        .tube(&[(v(0.0, 0.62, -0.35), 0.06), (v(0.0, 0.72, 0.05), 0.09), (v(0.0, 0.74, 0.3), 0.05)], 6);
    four_legs(&mut b, shade(fur, 0.85), (0.1, 0.26), 0.45, 0.042, [60, 60, 70]);
    b.joint(1, v(0.0, 0.62, 0.34), |b| {
        b.ink(Mat::Leaf, fur).ball(v(0.0, 0.72, 0.44), v(0.14, 0.13, 0.15), 6, 0.1);
        b.tube(&[(v(0.0, 0.69, 0.5), 0.085), (v(0.0, 0.66, 0.68), 0.05)], 7);
        b.ink(Mat::Plain, [30, 28, 34]).ball(v(0.0, 0.68, 0.7), Vec3::splat(0.028), 3, 0.0);
        b.ink(Mat::Plain, [250, 250, 245]).slab(v(0.0, 0.6, 0.62), 0.07, 0.03, 0.06);
        for s in [1.0, -1.0] {
            b.ink(Mat::Leaf, [74, 78, 92]).cone(v(0.075 * s, 0.81, 0.4), 0.05, 0.14, 4);
            b.ink(Mat::Glow, [255, 214, 70]).ball(v(0.06 * s, 0.74, 0.565), v(0.022, 0.018, 0.012), 3, 0.0);
        }
    });
    b.ink(Mat::Leaf, fur).arc(v(0.0, 0.52, -0.42), v(0.0, 0.5, -0.7), v(0.0, 0.32, -0.82), (0.07, 0.03), 5, 6);
    b.done()
}

pub fn deer() -> Mesh {
    let mut b = Build::new();
    b.rig(Rig::Beast);
    let c: Rgb = [176, 124, 78];
    b.ink(Mat::Plain, c).tube(
        &[(v(0.0, 0.68, -0.38), 0.1), (v(0.0, 0.7, -0.15), 0.16), (v(0.0, 0.7, 0.2), 0.15), (v(0.0, 0.76, 0.36), 0.1)],
        8,
    );
    b.ink(Mat::Plain, [244, 236, 220]).ball(v(0.0, 0.74, -0.45), v(0.07, 0.08, 0.06), 4, 0.0);
    four_legs(&mut b, c, (0.085, 0.27), 0.58, 0.036, [50, 40, 38]);
    b.joint(1, v(0.0, 0.76, 0.34), |b| {
        b.ink(Mat::Plain, c).tube(&[(v(0.0, 0.74, 0.32), 0.09), (v(0.0, 1.02, 0.46), 0.06)], 7);
        b.tube(&[(v(0.0, 1.05, 0.42), 0.075), (v(0.0, 1.0, 0.6), 0.045)], 7);
        for s in [1.0, -1.0] {
            b.ink(Mat::Wood, [214, 196, 160]);
            b.arc(v(0.04 * s, 1.1, 0.42), v(0.2 * s, 1.3, 0.34), v(0.14 * s, 1.5, 0.4), (0.022, 0.01), 4, 4);
            b.log(v(0.13 * s, 1.28, 0.38), v(0.2 * s, 1.36, 0.5), 0.012, 4);
        }
    });
    b.done()
}

pub fn sheep() -> Mesh {
    let mut b = Build::new();
    b.rig(Rig::Beast).ink(Mat::Leaf, [240, 236, 224]).ball(v(0.0, 0.42, 0.0), v(0.21, 0.2, 0.3), 6, 0.2);
    four_legs(&mut b, [70, 60, 58], (0.1, 0.16), 0.28, 0.03, [40, 34, 34]);
    b.joint(1, v(0.0, 0.46, 0.26), |b| {
        b.ink(Mat::Plain, [70, 60, 58]).ball(v(0.0, 0.48, 0.34), v(0.08, 0.09, 0.11), 5, 0.0);
        b.ink(Mat::Leaf, [240, 236, 224]).ball(v(0.0, 0.55, 0.3), v(0.09, 0.05, 0.08), 4, 0.2);
    });
    b.done()
}

pub fn bird() -> Mesh {
    let mut b = Build::new();
    b.rig(Rig::Wings).ink(Mat::Plain, [246, 246, 250]).ball(Vec3::ZERO, v(0.09, 0.08, 0.26), 5, 0.0);
    b.ink(Mat::Plain, [240, 160, 60]).cone(v(0.0, 0.0, 0.24), 0.03, 0.08, 4);
    for (bone, s) in [(1u8, 1.0f32), (2, -1.0)] {
        b.joint(bone, v(0.05 * s, 0.03, 0.0), |b| {
            b.ink(Mat::Plain, [228, 230, 240]);
            b.sheet(&[
                v(0.05 * s, 0.03, 0.12),
                v(0.45 * s, 0.05, 0.08),
                v(0.5 * s, 0.05, -0.06),
                v(0.05 * s, 0.03, -0.12),
            ]);
            b.ink(Mat::Plain, [70, 74, 88]);
            b.sheet(&[v(0.45 * s, 0.05, 0.08), v(0.8 * s, 0.03, -0.12), v(0.5 * s, 0.05, -0.06)]);
        });
    }
    b.done()
}

pub fn whale() -> Mesh {
    let mut b = Build::new();
    let c: Rgb = [70, 104, 150];
    b.ink(Mat::Plain, c);
    b.tube(
        &[
            (v(0.0, 0.1, 2.0), 0.35),
            (v(0.0, 0.2, 1.5), 0.75),
            (v(0.0, 0.2, 0.3), 0.95),
            (v(0.0, 0.1, -1.2), 0.55),
            (v(0.0, 0.25, -2.3), 0.16),
        ],
        12,
    );
    b.ink(Mat::Plain, [214, 224, 232]);
    b.tube(&[(v(0.0, -0.12, 1.95), 0.28), (v(0.0, -0.1, 1.2), 0.72), (v(0.0, -0.1, 0.0), 0.82)], 10);
    b.ink(Mat::Plain, shade(c, 0.85));
    for s in [1.0, -1.0] {
        b.sheet(&[v(0.0, 0.3, -2.1), v(0.95 * s, 0.5, -2.9), v(0.35 * s, 0.4, -2.75), v(0.0, 0.3, -2.45)]);
        b.sheet(&[v(0.8 * s, 0.0, 0.9), v(1.7 * s, -0.15, 0.2), v(1.3 * s, -0.1, 0.1), v(0.8 * s, 0.0, 0.4)]);
        b.ink(Mat::Plain, [20, 24, 34]).ball(v(0.72 * s, 0.25, 1.45), Vec3::splat(0.07), 4, 0.0);
        b.ink(Mat::Plain, shade(c, 0.85));
    }
    b.done()
}

pub fn dragon() -> Mesh {
    let mut b = Build::new();
    b.rig(Rig::Wings).seed(9);
    let (red, dark, belly): (Rgb, Rgb, Rgb) = ([196, 48, 38], [120, 24, 32], [240, 168, 84]);
    b.ink(Mat::Tile, red);
    b.tube(
        &[
            (v(0.0, 0.0, -3.6), 0.05),
            (v(0.25, 0.1, -2.9), 0.14),
            (v(-0.1, 0.05, -2.0), 0.26),
            (v(0.0, 0.0, -1.0), 0.48),
            (v(0.0, 0.0, 0.0), 0.62),
            (v(0.0, 0.12, 0.9), 0.46),
            (v(0.0, 0.55, 1.6), 0.28),
            (v(0.0, 0.95, 2.15), 0.24),
        ],
        11,
    );
    b.ink(Mat::Tile, belly).tube(
        &[(v(0.0, -0.18, -1.2), 0.3), (v(0.0, -0.2, 0.0), 0.5), (v(0.0, 0.0, 0.9), 0.38), (v(0.0, 0.45, 1.62), 0.22)],
        9,
    );
    b.ink(Mat::Tile, red).ball(v(0.0, 1.05, 2.4), v(0.32, 0.28, 0.4), 6, 0.08);
    b.tube(&[(v(0.0, 1.03, 2.6), 0.24), (v(0.0, 0.98, 3.05), 0.15), (v(0.0, 0.98, 3.2), 0.09)], 8);
    b.ink(Mat::Plain, dark).tube(&[(v(0.0, 0.84, 2.5), 0.15), (v(0.0, 0.76, 3.0), 0.09)], 7);
    b.ink(Mat::Glow, [255, 150, 50]).ball(v(0.0, 0.88, 2.95), v(0.09, 0.05, 0.14), 4, 0.0);
    for s in [1.0, -1.0] {
        b.ink(Mat::Glow, [255, 226, 90]).ball(v(0.22 * s, 1.15, 2.62), v(0.05, 0.06, 0.07), 4, 0.0);
        b.ink(Mat::Plain, [240, 226, 196]);
        b.arc(v(0.18 * s, 1.24, 2.25), v(0.34 * s, 1.6, 2.0), v(0.3 * s, 1.75, 1.55), (0.07, 0.01), 5, 5);
        for z in [2.75, 2.95, 3.1] {
            b.cone(v(0.1 * s, 0.86, z), 0.03, 0.1, 4);
        }
        b.ink(Mat::Tile, dark);
        for z in [0.7, -0.6] {
            b.tube(
                &[
                    (v(0.35 * s, -0.2, z), 0.17),
                    (v(0.5 * s, -0.55, z + 0.1), 0.1),
                    (v(0.48 * s, -0.85, z + 0.25), 0.07),
                ],
                6,
            );
        }
    }
    b.ink(Mat::Plain, belly);
    for k in 0..11 {
        let z = 1.5 - k as f32 * 0.42;
        let y = if z > 0.9 { 0.75 } else { 0.55 - (0.3 - z).max(0.0) * 0.16 };
        b.cone(v(0.0, y - 0.05, z), 0.09, 0.3 - k as f32 * 0.014, 4);
    }
    for (bone, s) in [(1u8, 1.0f32), (2, -1.0)] {
        b.joint(bone, v(0.35 * s, 0.35, 0.4), |b| {
            let (root, elbow) = (v(0.35 * s, 0.35, 0.5), v(1.6 * s, 0.95, 0.7));
            let tips = [v(3.3 * s, 0.8, 0.3), v(3.0 * s, 0.55, -0.8), v(2.1 * s, 0.35, -1.4), v(0.9 * s, 0.2, -1.2)];
            b.ink(Mat::Tile, dark).log(root, elbow, 0.1, 6);
            for t in tips {
                b.tube(&[(elbow, 0.07), (elbow.lerp(t, 0.6) + v(0.0, 0.08, 0.0), 0.045), (t, 0.015)], 5);
            }
            b.ink(Mat::Cloth, [232, 96, 52]);
            for w in tips.windows(2) {
                let mid = (w[0] + w[1]) / 2.0 + (elbow - (w[0] + w[1]) / 2.0) * 0.16;
                b.sheet(&[elbow, w[0], mid]).sheet(&[elbow, mid, w[1]]);
            }
            b.sheet(&[elbow, tips[3], root - v(0.0, 0.05, 1.0), root]);
        });
    }
    b.done()
}

pub fn tentacle() -> Mesh {
    let mut b = Build::new();
    b.rig(Rig::Tentacle).seed(3);
    let c: Rgb = [132, 58, 150];
    let path: Vec<_> = (0..=16)
        .map(|k| {
            let f = k as f32 / 16.0;
            (v((f * 2.6).sin() * 0.5 * f, f * 6.4 - 0.3, 0.0), 0.72 * (1.0 - f).powf(0.75) + 0.05)
        })
        .collect();
    b.ink(Mat::Skin, c).tube(&path, 12);
    b.ink(Mat::Skin, [236, 158, 206]);
    for (p, r) in path.iter().skip(1).step_by(1).take(13) {
        for s in [0.42f32, -0.42] {
            let n = v(s.sin(), 0.0, s.cos());
            b.posed(*p + n * *r * 0.96, Quat::from_rotation_y(s) * Quat::from_rotation_x(PI / 2.0), |b| {
                b.lathe(Vec3::ZERO, &[(r * 0.3, -0.02), (r * 0.32, 0.05), (r * 0.17, 0.06), (r * 0.1, 0.0)], 8);
            });
        }
    }
    b.ink(Mat::Stone, [118, 98, 88]);
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU;
        b.rock(v(a.cos() * 1.05, -0.1, a.sin() * 1.05), v(0.6, 0.5, 0.55));
    }
    b.done()
}

pub fn saucer() -> Mesh {
    let mut b = Build::new();
    b.rig(Rig::Hover);
    b.ink(Mat::Metal, [104, 98, 104]);
    b.lathe(
        Vec3::ZERO,
        &[(0.0, -0.5), (0.7, -0.46), (0.9, -0.34), (2.2, -0.1), (2.5, 0.05), (2.2, 0.2), (1.1, 0.42), (0.95, 0.5)],
        28,
    );
    b.ink(Mat::Metal, [150, 128, 96]).lathe(v(0.0, 0.0, 0.0), &[(2.44, 0.02), (2.56, 0.05), (2.44, 0.09)], 28);
    b.ink(Mat::Glow, [70, 226, 255]).lathe(v(0.0, 0.0, 0.0), &[(1.52, -0.245), (1.72, -0.2)], 28);
    b.lathe(v(0.0, -0.53, 0.0), &[(0.0, 0.0), (0.5, 0.02)], 20);
    b.ink(Mat::Glass, [26, 28, 40]).dome(v(0.0, 0.46, 0.0), 0.9, 0.72, 18);
    b.around(10, 1.72, |b, k| {
        b.ink(Mat::Glow, if k % 2 == 0 { [255, 92, 70] } else { [70, 226, 255] });
        b.block(v(0.0, 0.25, 0.0), v(0.34, 0.08, 0.16), 0.03);
        b.ink(Mat::Metal, [80, 76, 84]).block(v(0.0, 0.2, -0.4), v(0.1, 0.16, 0.5), 0.02);
    });
    b.done()
}

/// มือเทพคว่ำลง นิ้วชี้กับนิ้วโป้งจีบอยู่ที่จุดกำเนิด
pub fn hand() -> Mesh {
    let mut b = Build::new();
    let c: Rgb = [250, 246, 238];
    b.ink(Mat::Skin, c);
    b.tube(&[(v(0.55, 1.95, -0.1), 0.34), (v(0.42, 1.55, -0.05), 0.4), (v(0.3, 1.2, 0.0), 0.36)], 12);
    b.arc(v(0.12, 1.2, 0.22), v(-0.35, 0.95, 0.25), v(-0.06, 0.0, 0.03), (0.15, 0.085), 7, 9);
    b.arc(v(0.45, 1.15, 0.28), v(0.6, 0.55, 0.36), v(0.08, 0.02, 0.05), (0.16, 0.09), 7, 9);
    for (k, z) in [0.05f32, -0.16, -0.36].into_iter().enumerate() {
        let k = k as f32;
        b.arc(
            v(0.05 + k * 0.08, 1.2, z),
            v(-0.55 + k * 0.1, 0.9, z),
            v(-0.32 + k * 0.12, 0.34 + k * 0.08, z),
            (0.145, 0.09),
            7,
            9,
        );
    }
    b.ink(Mat::Metal, [255, 208, 90]);
    b.posed(v(0.53, 1.88, -0.09), Quat::from_rotation_z(-0.31), |b| {
        b.lathe(Vec3::ZERO, &[(0.4, -0.12), (0.45, -0.06), (0.45, 0.08), (0.4, 0.14)], 16);
        b.around(8, 0.45, |b, _| {
            b.ink(Mat::Glow, [255, 150, 70]).ball(Vec3::ZERO, v(0.05, 0.06, 0.03), 4, 0.0);
        });
    });
    b.done()
}
