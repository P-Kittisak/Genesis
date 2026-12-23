//! ภาพพิกเซลทั้งหมดของเกม วาดด้วยโค้ดแล้วเรียงลงแผ่นเดียว 16 พิกเซลเท่ากับหนึ่งช่องแผนที่

use crate::paint::{Canvas, Rgb, TINT, shade};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Sprite {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}

pub struct Art {
    pub size: u16,
    /// RGBA ความทึบ TINT หมายถึงใช้สีอาณาจักร ความทึบต่ำกว่านั้นคือภาพโปร่งสำหรับเอฟเฟกต์
    pub pixels: Vec<u8>,
    pub oak: [Sprite; 4],
    pub pine: [Sprite; 3],
    /// ต้นไม้มีหิมะเกาะ
    pub snow_oak: [Sprite; 4],
    pub snow_pine: [Sprite; 3],
    pub snow_jungle: [Sprite; 3],
    pub snow_acacia: [Sprite; 2],
    pub snow_hill: [Sprite; 3],
    pub jungle: [Sprite; 3],
    pub acacia: [Sprite; 2],
    pub cactus: [Sprite; 2],
    pub bush: [Sprite; 2],
    pub mountain: [Sprite; 4],
    pub snow_mountain: [Sprite; 4],
    pub hill: [Sprite; 3],
    /// ตามลำดับ Res: ทองแดง เหล็ก ถ่านหิน น้ำมัน ม้า ทอง
    pub ore: [Sprite; 6],
    pub house: [[Sprite; 4]; 8],
    pub hall: [Sprite; 8],
    pub temple: [Sprite; 3],
    pub windmill: Sprite,
    pub factory: [Sprite; 2],
    pub gantry: Sprite,
    pub rocket: Sprite,
    pub walker: [Sprite; 2],
    pub worker: [Sprite; 2],
    pub soldier: [[Sprite; 2]; 3],
    pub wagon: [Sprite; 3],
    pub boat: [Sprite; 3],
    pub flag: [Sprite; 2],
    pub flame: [Sprite; 3],
    pub cloud: [Sprite; 2],
    pub drop: Sprite,
    pub spark: Sprite,
    pub puff: Sprite,
    pub glow: Sprite,
    pub shadow: Sprite,
    pub meteor: Sprite,
    pub star: Sprite,
    /// คำอธิษฐาน: ฝน รักษา ช่วยรบ แล้วตามด้วยจดหมาย คำสัญญา และเด็กหลง
    pub bubble: [Sprite; 6],
    pub skull: Sprite,
    pub heart: Sprite,
    /// ปีกขึ้นและปีกลง หันขวา
    pub dragon: [Sprite; 2],
    pub wolf: [Sprite; 2],
    /// หนวดยักษ์โบกไปมา
    pub vine: [Sprite; 3],
    pub saucer: Sprite,
    pub bird: [Sprite; 2],
    pub whale: Sprite,
    /// รูปปั้นของเทพผู้ใจดี และของเทพที่คนกลัว
    pub statue: [Sprite; 2],
    pub child: [Sprite; 2],
    pub petal: Sprite,
    pub flake: Sprite,
    pub arrow: Sprite,
    /// มือเทพที่กำลังหยิบ
    pub hand: Sprite,
    pub snowman: Sprite,
}

const INK: Rgb = [38, 30, 36];
const SIZE: u16 = 512;

struct Sheet {
    pixels: Vec<u8>,
    x: u16,
    y: u16,
    row: u16,
}

impl Sheet {
    fn put(&mut self, c: Canvas) -> Sprite {
        let (w, h) = (c.w as u16, c.h as u16);
        if self.x + w + 1 > SIZE {
            (self.x, self.y, self.row) = (1, self.y + self.row + 1, 0);
        }
        let s = Sprite { x: self.x, y: self.y, w, h };
        assert!(s.y + h < SIZE, "แผ่นภาพเต็ม");
        for y in 0..h {
            for x in 0..w {
                let at = ((s.y + y) as usize * SIZE as usize + (s.x + x) as usize) * 4;
                self.pixels[at..at + 4].copy_from_slice(&c.px[(y as i32 * c.w + x as i32) as usize]);
            }
        }
        self.x += w + 1;
        self.row = self.row.max(h);
        s
    }
}

impl Art {
    pub fn paint() -> Art {
        let mut s = Sheet { pixels: vec![0; SIZE as usize * SIZE as usize * 4], x: 1, y: 1, row: 0 };
        let mut art = Art {
            size: SIZE,
            pixels: Vec::new(),
            oak: [([74, 128, 52], 0), ([92, 146, 58], 1), ([62, 112, 54], 2), ([118, 150, 60], 3)]
                .map(|(c, k)| s.put(oak(c, k))),
            pine: [[44, 96, 70], [54, 108, 72], [38, 82, 66]].map(|c| s.put(pine(c))),
            snow_oak: [([74, 128, 52], 0), ([92, 146, 58], 1), ([62, 112, 54], 2), ([118, 150, 60], 3)]
                .map(|(c, k)| s.put(snowy(oak(shade(c, 0.86), k)))),
            snow_pine: [[44, 96, 78], [54, 108, 84], [38, 82, 74]].map(|c| s.put(snowy(pine(c)))),
            snow_jungle: [[36, 116, 56], [52, 132, 48], [30, 100, 62]].map(|c| s.put(snowy(jungle(shade(c, 0.86))))),
            snow_acacia: [[128, 140, 58], [146, 146, 66]].map(|c| s.put(snowy(acacia(c)))),
            snow_hill: [0, 1, 2].map(|k| s.put(snowy(hill(k)))),
            jungle: [[36, 116, 56], [52, 132, 48], [30, 100, 62]].map(|c| s.put(jungle(c))),
            acacia: [[128, 140, 58], [146, 146, 66]].map(|c| s.put(acacia(c))),
            cactus: [0, 1].map(|k| s.put(cactus(k))),
            bush: [[104, 146, 62], [128, 148, 70]].map(|c| s.put(bush(c))),
            mountain: [0, 1, 2, 3].map(|k| s.put(mountain(k, false))),
            snow_mountain: [0, 1, 2, 3].map(|k| s.put(mountain(k, true))),
            hill: [0, 1, 2].map(|k| s.put(hill(k))),
            ore: [0, 1, 2, 3, 4, 5].map(|k| s.put(ore(k))),
            house: [0, 1, 2, 3, 4, 5, 6, 7].map(|age| [0, 1, 2, 3].map(|k| s.put(house(age, k)))),
            hall: [0, 1, 2, 3, 4, 5, 6, 7].map(|age| s.put(hall(age))),
            temple: [0, 1, 2].map(|k| s.put(temple(k))),
            windmill: s.put(windmill()),
            factory: [0, 1].map(|k| s.put(factory(k))),
            gantry: s.put(gantry()),
            rocket: s.put(rocket()),
            walker: [0, 1].map(|f| s.put(person(f, 0))),
            worker: [0, 1].map(|f| s.put(person(f, 1))),
            soldier: [0, 1, 2].map(|era| [0, 1].map(|f| s.put(soldier(era, f)))),
            wagon: [0, 1, 2].map(|k| s.put(wagon(k))),
            boat: [0, 1, 2].map(|k| s.put(boat(k))),
            flag: [0, 1].map(|f| s.put(flag(f))),
            flame: [0, 1, 2].map(|f| s.put(flame(f))),
            cloud: [0, 1].map(|k| s.put(cloud(k))),
            drop: s.put(Canvas::text(&["w", "w", "b", "b"], ink)),
            spark: s.put(Canvas::text(&["WW", "WW"], ink)),
            puff: s.put(soft(16, 1.0)),
            glow: s.put(soft(48, 2.2)),
            shadow: s.put(shadow()),
            meteor: s.put(meteor()),
            star: s.put(Canvas::text(&["..W..", "..W..", "WWWWW", "..W..", "..W.."], ink)),
            bubble: [0, 1, 2, 3, 4, 5].map(|k| s.put(bubble(k))),
            skull: s.put(Canvas::text(&[".www.", "wwwww", "wkwkw", "wwwww", ".w.w."], ink).outline(INK)),
            heart: s.put(Canvas::text(&[".r.r.", "rrrrr", "rrrrr", ".rrr.", "..r.."], ink)),
            dragon: [0, 1].map(|f| s.put(dragon(f))),
            wolf: [0, 1].map(|f| s.put(wolf(f))),
            vine: [0, 1, 2].map(|f| s.put(vine(f))),
            saucer: s.put(saucer()),
            bird: [["w...w", ".w.w.", "..k.."], [".....", "wwkww", "....."]].map(|r| s.put(Canvas::text(&r, ink))),
            whale: s.put(whale()),
            statue: [0, 1].map(|k| s.put(statue(k))),
            child: [["y.N.y", ".ys..", ".yyy.", "..y..", ".n.n."], ["..N..", "yysyy", "..y..", "..y..", "..n.."]]
                .map(|r| s.put(Canvas::text(&r, ink).outline(INK))),
            petal: s.put(Canvas::text(&["p.", "pP"], ink)),
            flake: s.put(Canvas::text(&[".W.", "WWW", ".W."], ink)),
            arrow: s.put(Canvas::text(&["r....n....W.", "rrnnnnnnnWWW", "r....n....W."], ink).outline(INK)),
            hand: s.put(hand()),
            snowman: s.put(
                Canvas::text(
                    &[".kkk.", "kkkkk", ".www.", ".kwk.", ".woo.", "rrrrr", "wwkww", "wwwww", "wwkww", ".www."],
                    ink,
                )
                .outline(INK),
            ),
        };
        art.pixels = s.pixels;
        art
    }

    pub fn all(&self) -> Vec<Sprite> {
        let mut v = Vec::new();
        let groups: [&[Sprite]; 32] = [
            &self.oak,
            &self.pine,
            &self.snow_oak,
            &self.snow_pine,
            &self.snow_jungle,
            &self.snow_acacia,
            &self.snow_hill,
            &self.jungle,
            &self.acacia,
            &self.cactus,
            &self.bush,
            &self.mountain,
            &self.snow_mountain,
            &self.hill,
            &self.ore,
            &self.hall,
            &self.temple,
            &self.factory,
            &self.walker,
            &self.worker,
            &self.wagon,
            &self.boat,
            &self.flag,
            &self.flame,
            &self.cloud,
            &self.bubble,
            &self.dragon,
            &self.wolf,
            &self.vine,
            &self.bird,
            &self.statue,
            &self.child,
        ];
        groups.iter().for_each(|g| v.extend_from_slice(g));
        self.house.iter().for_each(|g| v.extend_from_slice(g));
        self.soldier.iter().for_each(|g| v.extend_from_slice(g));
        v.extend([self.windmill, self.gantry, self.rocket, self.drop, self.spark, self.puff, self.glow]);
        v.extend([self.shadow, self.meteor, self.star, self.skull, self.heart]);
        v.extend([self.saucer, self.whale, self.petal, self.flake, self.arrow, self.hand, self.snowman]);
        v
    }
}

fn ink(c: char) -> [u8; 4] {
    let solid = |r, g, b| [r, g, b, 255];
    match c {
        'W' => solid(255, 255, 255),
        'w' => solid(226, 236, 244),
        'k' => solid(38, 30, 36),
        'b' => solid(110, 170, 230),
        'B' => solid(58, 112, 196),
        'r' => solid(214, 66, 60),
        'R' => solid(140, 36, 44),
        'g' => solid(150, 150, 158),
        'G' => solid(96, 98, 110),
        'n' => solid(122, 82, 52),
        'N' => solid(86, 58, 42),
        's' => solid(232, 184, 140),
        'y' => solid(246, 204, 84),
        'o' => solid(238, 142, 54),
        'l' => solid(214, 178, 122),
        'p' => solid(255, 196, 214),
        'P' => solid(240, 140, 172),
        'v' => solid(150, 84, 160),
        'V' => solid(98, 52, 116),
        'c' => solid(150, 236, 220),
        'T' => [255, 255, 255, TINT],
        't' => [186, 186, 186, TINT],
        _ => [0; 4],
    }
}

fn oak(c: Rgb, k: i32) -> Canvas {
    let mut a = Canvas::new(13, 15);
    a.rect(5, 10, 3, 5, [104, 72, 48]);
    a.rect(5, 10, 1, 5, [130, 92, 60]);
    let lean = (k % 2) as f32;
    a.ball(4.5, 7.0, 3.6, 3.4, shade(c, 0.9));
    a.ball(8.8, 6.6 + lean, 3.4, 3.4, shade(c, 0.84));
    a.ball(6.4 + lean * 0.4, 4.8, 4.2, 3.8, c);
    a.outline(shade(c, 0.4))
}

/// หิมะเกาะด้านบนของทรงพุ่ม
fn snowy(mut a: Canvas) -> Canvas {
    for x in 0..a.w {
        let Some(top) = (0..a.h).find(|y| a.get(x, *y)[3] > 0) else { continue };
        let thick = 2 + (x * 5 + 1) % 3;
        for y in top + 1..(top + 1 + thick).min(a.h - 4) {
            if a.get(x, y + 1)[3] > 0 {
                a.dot(x, y, if y == top + thick { [196, 214, 230] } else { [240, 246, 250] });
            }
        }
    }
    a
}

fn pine(c: Rgb) -> Canvas {
    let mut a = Canvas::new(11, 17);
    a.rect(5, 13, 2, 4, [92, 64, 46]);
    for (tier, (top, half)) in [(1, 2), (4, 3), (8, 4)].into_iter().enumerate() {
        for row in 0..5 {
            let half = (row + 1) * half / 4;
            for x in -half..=half {
                let light = if x < -half / 3 {
                    1.25
                } else if x > half / 2 {
                    0.72
                } else {
                    1.0
                };
                a.dot(5 + x, top + row + tier as i32 / 2, shade(c, light - row as f32 * 0.03));
            }
        }
    }
    a.outline(shade(c, 0.4))
}

fn jungle(c: Rgb) -> Canvas {
    let mut a = Canvas::new(15, 18);
    a.rect(7, 9, 2, 9, [112, 86, 58]);
    a.ball(4.0, 8.4, 3.4, 2.4, shade(c, 0.85));
    a.ball(11.2, 7.6, 3.2, 2.5, shade(c, 0.8));
    a.ball(7.6, 5.0, 5.2, 3.6, c);
    a.outline(shade(c, 0.4))
}

fn acacia(c: Rgb) -> Canvas {
    let mut a = Canvas::new(15, 12);
    a.rect(7, 5, 1, 7, [116, 84, 54]);
    a.dot(6, 6, [116, 84, 54]);
    a.dot(8, 5, [116, 84, 54]);
    a.ball(7.5, 3.6, 6.2, 2.3, c);
    a.outline(shade(c, 0.42))
}

fn cactus(k: i32) -> Canvas {
    let mut a = Canvas::new(8, 10);
    let c = [84, 138, 78];
    a.rect(3, 1, 2, 9, c);
    a.rect(3, 1, 1, 9, shade(c, 1.25));
    a.rect(1, 3 + k, 1, 3, c);
    a.dot(2, 5 + k, c);
    a.rect(6, 2 + k, 1, 3, shade(c, 0.8));
    a.dot(5, 4 + k, c);
    a.outline(shade(c, 0.4))
}

fn bush(c: Rgb) -> Canvas {
    let mut a = Canvas::new(8, 6);
    a.ball(4.0, 3.2, 3.0, 2.2, c);
    a.outline(shade(c, 0.5))
}

fn mountain(k: i32, snow: bool) -> Canvas {
    let (w, h) = (26 + k % 2 * 4, 20 + k * 2);
    let mut a = Canvas::new(w, h);
    let rock: Rgb = [[134, 124, 120], [122, 116, 122], [144, 128, 112], [116, 112, 118]][k as usize];
    let peak = w / 2 + k - 2;
    for y in 1..h {
        let grow = (y as f32 / h as f32).powf(0.85);
        let jag = |n: i32| ((y * 7 + n * 13 + k * 5) % 5) as f32 * 0.35;
        let left = (peak as f32 - grow * peak as f32 + jag(1)) as i32;
        let right = (peak as f32 + grow * (w - peak) as f32 - jag(2)) as i32;
        let ridge = peak + ((y * 3 + k) % 7) / 3 - y / 5;
        for x in left.max(1)..right.min(w - 1) {
            let mut by: f32 = if x < ridge { 1.2 } else { 0.72 };
            if (x * 5 + y * 3 + k) % 11 == 0 {
                by -= 0.14;
            }
            let cap = (h as f32 * if snow { 0.7 } else { 0.3 }) as i32 + (x * 5 + k * 3) % 4;
            let c = if y < cap { [232, 238, 246] } else { rock };
            a.dot(x, y, shade(c, if y < cap { by.max(0.8) } else { by }));
        }
    }
    a.outline([66, 58, 66])
}

fn hill(k: i32) -> Canvas {
    let mut a = Canvas::new(16, 8);
    let c: Rgb = [[140, 144, 88], [130, 136, 92], [150, 146, 96]][k as usize];
    a.ball(8.0 + k as f32 - 1.0, 7.6, 6.6, 6.2, c);
    a.outline(shade(c, 0.55))
}

fn ore(k: usize) -> Canvas {
    if k == 4 {
        return Canvas::text(&["......nn.", "......nnn", ".nnnnnnN.", "nnnnnnn..", "N.n..n...", "..N..N..."], ink)
            .outline(INK);
    }
    let gem: Rgb = [[222, 128, 72], [176, 92, 84], [44, 42, 52], [30, 26, 40], [0, 0, 0], [250, 210, 80]][k];
    let mut a = Canvas::new(11, 8);
    a.ball(5.5, 5.0, 4.4, 2.8, if k == 3 { [58, 50, 60] } else { [132, 128, 134] });
    for (x, y) in [(3, 4), (4, 4), (6, 3), (7, 5), (5, 6), (6, 4)] {
        a.dot(x, y, gem);
    }
    a.dot(4, 3, shade(gem, 1.35));
    a.outline(INK)
}

/// หลังคาจั่วมองจากด้านหน้า สอบขึ้นด้านบน
fn roof(a: &mut Canvas, x: i32, y: i32, w: i32, h: i32, slope: i32, color: Option<Rgb>) {
    for row in 0..h {
        let cut = (h - 1 - row) * slope / h.max(1);
        for i in x + cut..x + w - cut {
            let light = if row == 0 {
                1.15
            } else if row == h - 1 {
                0.7
            } else if row % 2 == 0 {
                0.92
            } else {
                1.0
            };
            match color {
                Some(c) => a.dot(i, y + row, shade(c, light)),
                None => a.tint(i, y + row, (212.0 * light) as u8),
            }
        }
    }
}

fn windows(a: &mut Canvas, x: i32, y: i32, cols: i32, rows: i32, c: Rgb) {
    for r in 0..rows {
        for i in 0..cols {
            a.dot(x + i * 2, y + r * 2, c);
        }
    }
}

fn wall(a: &mut Canvas, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    a.rect(x, y, w, h, c);
    a.rect(x + w - 1, y, 1, h, shade(c, 0.78));
    a.rect(x, y + h - 1, w, 1, shade(c, 0.82));
}

fn house(age: usize, k: i32) -> Canvas {
    const DOOR: Rgb = [72, 48, 40];
    const LIT: Rgb = [250, 214, 120];
    match age {
        0 => {
            let hide: Rgb = [[176, 136, 96], [160, 118, 82], [188, 150, 108], [150, 112, 84]][k as usize];
            let mut a = Canvas::new(10, 9);
            for y in 1..8 {
                let half = y * 4 / 7;
                for x in -half..=half {
                    a.dot(4 + x, y, shade(hide, if x < 0 { 1.12 } else { 0.85 }));
                }
            }
            a.rect(4, 5, 1, 3, DOOR);
            a.tint(2, 6, 190);
            a.tint(6, 6, 190);
            a.outline(INK)
        }
        1 => {
            let mut a = Canvas::new(12, 11);
            wall(&mut a, 2, 6, 8, 4, [[196, 158, 112], [182, 142, 104], [206, 170, 126], [172, 136, 104]][k as usize]);
            a.rect(5, 7, 2, 3, DOOR);
            roof(
                &mut a,
                1,
                2,
                10,
                5,
                4,
                Some([[208, 174, 92], [194, 158, 84], [214, 184, 108], [180, 150, 86]][k as usize]),
            );
            a.outline(INK)
        }
        2 => {
            let clay: Rgb = [[214, 180, 134], [202, 164, 118], [222, 192, 150], [192, 156, 116]][k as usize];
            let mut a = Canvas::new(12, 12 + k % 2 * 2);
            let h = a.h;
            wall(&mut a, 1, h - 7, 10, 6, clay);
            a.rect(1, h - 8, 10, 1, shade(clay, 1.14));
            if k % 2 == 1 {
                wall(&mut a, 2, h - 12, 6, 4, shade(clay, 1.05));
                a.dot(4, h - 10, DOOR);
            }
            a.rect(5, h - 4, 2, 3, DOOR);
            a.tint_rect(8, h - 5, 2, 2, 210);
            a.dot(3, h - 5, DOOR);
            a.outline(INK)
        }
        3 => {
            let mut a = Canvas::new(14, 12);
            wall(&mut a, 2, 6, 10, 5, [[236, 226, 206], [226, 212, 188], [240, 232, 216], [222, 206, 184]][k as usize]);
            roof(&mut a, 1, 2, 12, 4, 3, (k % 2 == 0).then_some([198, 98, 64]));
            a.rect(6, 8, 2, 3, DOOR);
            a.dot(4, 8, DOOR);
            a.dot(9, 8, DOOR);
            a.outline(INK)
        }
        4 => {
            let mut a = Canvas::new(13, 15);
            let plaster = [[232, 218, 190], [218, 200, 170], [226, 208, 186], [210, 194, 170]][k as usize];
            wall(&mut a, 2, 8, 9, 6, plaster);
            for x in [2, 6, 10] {
                a.rect(x, 8, 1, 6, [112, 78, 54]);
            }
            a.rect(2, 10, 9, 1, [112, 78, 54]);
            roof(&mut a, 1, 1, 11, 7, 4, (k == 3).then_some([122, 104, 92]));
            a.rect(4, 11, 2, 3, DOOR);
            a.dot(8, 12, LIT);
            if k == 1 {
                a.rect(9, 1, 2, 3, [130, 122, 122]);
            }
            a.outline(INK)
        }
        5 => {
            let paint = [[226, 178, 128], [206, 196, 170], [214, 152, 126], [170, 188, 194]][k as usize];
            let mut a = Canvas::new(12, 18);
            wall(&mut a, 2, 6, 8, 11, paint);
            roof(&mut a, 1, 1, 10, 5, 3, (k % 2 == 1).then_some([150, 82, 66]));
            for y in [7, 10, 13] {
                a.dot(3, y, [92, 104, 128]);
                a.dot(5, y, [92, 104, 128]);
                a.dot(8, y, LIT);
            }
            a.rect(5, 14, 2, 3, DOOR);
            a.outline(INK)
        }
        6 => {
            let brick = [[162, 84, 68], [142, 78, 70], [178, 104, 78], [128, 100, 96]][k as usize];
            let mut a = Canvas::new(14, 19 + k);
            let h = a.h;
            wall(&mut a, 1, 5, 12, h - 6, brick);
            roof(&mut a, 1, 2, 12, 3, 1, (k % 2 == 0).then_some([86, 82, 92]));
            a.rect(10, 0, 2, 3, shade(brick, 0.7));
            windows(&mut a, 3, 7, 5, (h - 12) / 2, LIT);
            windows(&mut a, 3, 7, 2, 1, [80, 84, 104]);
            a.rect(6, h - 4, 2, 3, DOOR);
            a.outline(INK)
        }
        _ => {
            let h = [26, 34, 22, 40][k as usize];
            let glass: Rgb = [[104, 156, 196], [126, 140, 168], [92, 172, 178], [148, 168, 196]][k as usize];
            let mut a = Canvas::new(13, h);
            wall(&mut a, 2, 4, 9, h - 5, glass);
            a.rect(2, 4, 2, h - 5, shade(glass, 1.22));
            for y in (6..h - 3).step_by(2) {
                for x in [4, 6, 8] {
                    let lit = (x * 3 + y * 5 + k * 7) % 4 != 0;
                    a.dot(x, y, if lit { [252, 232, 168] } else { shade(glass, 0.6) });
                }
            }
            a.tint_rect(2, 3, 9, 1, 235);
            if k % 2 == 1 {
                a.rect(6, 0, 1, 3, [210, 214, 224]);
            }
            a.outline(INK)
        }
    }
}

fn hall(age: usize) -> Canvas {
    const DOOR: Rgb = [72, 48, 40];
    match age {
        0 => {
            // เสาโทเทมกับกองไฟ
            let mut a = Canvas::new(14, 17);
            a.rect(3, 2, 3, 14, [150, 104, 68]);
            a.tint_rect(3, 4, 3, 2, 230);
            a.tint_rect(3, 9, 3, 2, 230);
            a.rect(2, 2, 5, 1, [178, 130, 86]);
            a.dot(3, 7, INK);
            a.dot(5, 7, INK);
            a.rect(8, 14, 5, 2, [96, 66, 48]);
            a.rect(9, 11, 3, 3, [240, 146, 48]);
            a.rect(10, 9, 1, 4, [252, 216, 96]);
            a.outline(INK)
        }
        1 => {
            let mut a = Canvas::new(22, 14);
            wall(&mut a, 2, 8, 18, 5, [178, 138, 98]);
            roof(&mut a, 1, 2, 20, 6, 3, Some([204, 168, 92]));
            a.tint_rect(1, 7, 20, 1, 220);
            a.rect(10, 9, 3, 4, DOOR);
            a.outline(INK)
        }
        2 => {
            // ซิกกูแรต
            let mut a = Canvas::new(26, 20);
            for (i, (x, w)) in [(1, 24), (5, 16), (9, 8)].into_iter().enumerate() {
                wall(&mut a, x, 13 - i as i32 * 5, w, 6, shade([216, 182, 132], 0.94 + i as f32 * 0.06));
            }
            for i in 0..12 {
                a.rect(12, 7 + i, 2, 1, if i % 2 == 0 { [238, 214, 170] } else { [186, 150, 106] });
            }
            a.tint_rect(9, 2, 8, 1, 235);
            a.outline(INK)
        }
        3 => {
            // วิหารเสาหิน
            let mut a = Canvas::new(26, 18);
            a.rect(2, 15, 22, 2, [206, 198, 184]);
            for x in (4..22).step_by(4) {
                a.rect(x, 8, 2, 7, [242, 236, 222]);
                a.rect(x + 2, 8, 2, 7, [122, 110, 112]);
            }
            a.rect(3, 7, 20, 1, [226, 218, 202]);
            roof(&mut a, 2, 2, 22, 5, 9, None);
            a.outline(INK)
        }
        4 => {
            // ปราสาท
            let mut a = Canvas::new(28, 26);
            let stone = [164, 160, 164];
            wall(&mut a, 4, 13, 20, 12, stone);
            for x in (4..24).step_by(3) {
                a.rect(x, 12, 2, 1, stone);
            }
            for x in [2, 20] {
                wall(&mut a, x, 9, 6, 16, shade(stone, 1.08));
                roof(&mut a, x, 4, 6, 5, 3, None);
                a.dot(x + 2, 13, INK);
            }
            wall(&mut a, 10, 7, 8, 9, shade(stone, 1.12));
            roof(&mut a, 9, 1, 10, 6, 4, None);
            a.rect(12, 19, 4, 6, DOOR);
            a.dot(13, 10, [250, 214, 120]);
            a.outline(INK)
        }
        5 => {
            // วังมีโดม
            let mut a = Canvas::new(30, 25);
            wall(&mut a, 2, 13, 26, 11, [232, 214, 178]);
            a.ball(15.0, 9.5, 6.0, 6.0, [92, 156, 142]);
            wall(&mut a, 9, 10, 12, 5, [240, 226, 194]);
            a.rect(14, 1, 2, 3, [246, 204, 84]);
            a.tint_rect(2, 12, 7, 1, 225);
            a.tint_rect(21, 12, 7, 1, 225);
            for x in (4..27).step_by(3) {
                a.rect(x, 16, 1, 3, [92, 104, 128]);
            }
            a.rect(13, 18, 4, 6, DOOR);
            a.outline(INK)
        }
        6 => {
            // รัฐสภากับหอนาฬิกา
            let mut a = Canvas::new(28, 32);
            wall(&mut a, 2, 18, 24, 13, [176, 142, 112]);
            roof(&mut a, 1, 14, 26, 4, 2, Some([82, 96, 104]));
            wall(&mut a, 11, 6, 6, 14, [192, 158, 124]);
            roof(&mut a, 10, 1, 8, 5, 4, None);
            a.rect(12, 8, 4, 4, [250, 246, 226]);
            a.dot(13, 9, INK);
            a.dot(14, 10, INK);
            windows(&mut a, 4, 21, 3, 4, [250, 214, 120]);
            windows(&mut a, 19, 21, 3, 4, [250, 214, 120]);
            a.rect(12, 25, 4, 6, DOOR);
            a.outline(INK)
        }
        _ => {
            // หอคอยยอดแหลม
            let mut a = Canvas::new(22, 50);
            for y in 8..49 {
                let half = 2 + (y - 8) / 7;
                for x in -half..=half {
                    let c = if (y / 2) % 2 == 0 { [142, 196, 224] } else { [94, 140, 180] };
                    a.dot(
                        10 + x,
                        y,
                        shade(
                            c,
                            if x < -half / 2 {
                                1.25
                            } else if x > half / 2 {
                                0.74
                            } else {
                                1.0
                            },
                        ),
                    );
                }
            }
            a.rect(10, 1, 1, 8, [236, 240, 248]);
            a.rect(10, 0, 1, 1, [255, 90, 80]);
            a.tint_rect(6, 24, 9, 2, 245);
            a.tint_rect(8, 12, 5, 1, 245);
            a.rect(8, 45, 5, 4, [52, 60, 84]);
            a.outline(INK)
        }
    }
}

fn temple(k: usize) -> Canvas {
    match k {
        0 => {
            // วงหินตั้ง
            let mut a = Canvas::new(18, 12);
            for (x, y, h) in [(2, 3, 5), (7, 1, 6), (13, 3, 5), (4, 7, 4), (11, 7, 4)] {
                wall(&mut a, x, y, 2, h, [150, 150, 156]);
            }
            a.rect(6, 1, 9, 1, [168, 168, 174]);
            a.tint_rect(8, 8, 2, 2, 240);
            a.outline(INK)
        }
        1 => {
            // เจดีย์หลายชั้น
            let mut a = Canvas::new(18, 24);
            for (i, (x, w)) in [(2, 14), (4, 10), (6, 6)].into_iter().enumerate() {
                let y = 17 - i as i32 * 6;
                wall(&mut a, x + 1, y, w - 2, 5, [224, 198, 152]);
                roof(&mut a, x - 1, y - 2, w + 2, 3, 2, None);
            }
            a.rect(8, 0, 2, 4, [250, 210, 84]);
            a.rect(8, 19, 2, 3, [72, 48, 40]);
            a.outline(INK)
        }
        _ => {
            // มหาวิหาร
            let mut a = Canvas::new(22, 32);
            wall(&mut a, 4, 16, 14, 15, [214, 206, 200]);
            roof(&mut a, 3, 10, 16, 6, 6, None);
            for x in [2, 16] {
                wall(&mut a, x, 12, 4, 19, [226, 218, 210]);
                roof(&mut a, x, 4, 4, 8, 2, Some([96, 108, 128]));
            }
            a.ball(11.0, 20.0, 2.4, 2.4, [236, 160, 90]);
            a.rect(9, 25, 4, 6, [72, 48, 40]);
            a.rect(11, 6, 1, 5, [250, 210, 84]);
            a.outline(INK)
        }
    }
}

fn windmill() -> Canvas {
    let mut a = Canvas::new(17, 21);
    wall(&mut a, 6, 9, 6, 11, [216, 204, 184]);
    roof(&mut a, 5, 5, 8, 4, 3, None);
    a.rect(8, 16, 2, 4, [72, 48, 40]);
    for i in 1..8 {
        for (dx, dy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            a.dot(8 + dx * i, 8 + dy * i, [240, 232, 214]);
            if i > 3 {
                a.dot(8 + dx * i, 8 + dy * i - dy, [206, 186, 150]);
            }
        }
    }
    a.outline(INK)
}

fn factory(k: i32) -> Canvas {
    let mut a = Canvas::new(26, 24);
    let brick = [[146, 84, 72], [122, 104, 104]][k as usize];
    wall(&mut a, 2, 13, 22, 10, brick);
    for i in 0..4 {
        for y in 0..4 {
            a.rect(3 + i * 5 + y, 12 - y, 5 - y, 1, [92, 90, 102]);
        }
    }
    for x in [17, 21] {
        a.rect(x, 1, 3, 13, shade(brick, 0.86));
        a.rect(x, 1, 1, 13, shade(brick, 1.1));
        a.rect(x, 2, 3, 1, [226, 218, 208]);
    }
    windows(&mut a, 4, 15, 7, 2, [250, 204, 110]);
    a.tint_rect(4, 19, 5, 4, 200);
    a.outline(INK)
}

fn gantry() -> Canvas {
    let mut a = Canvas::new(26, 34);
    a.rect(1, 30, 24, 3, [138, 140, 150]);
    a.rect(1, 30, 24, 1, [176, 178, 188]);
    for y in 2..30 {
        a.dot(3, y, [206, 84, 62]);
        a.dot(7, y, [206, 84, 62]);
        a.dot(3 + y % 5, y, [170, 66, 54]);
    }
    for y in [6, 14, 22] {
        a.rect(8, y, 4, 1, [206, 84, 62]);
    }
    a.outline(INK)
}

fn rocket() -> Canvas {
    Canvas::text(
        &[
            "...T...", "..TTt..", "..wwg..", ".wwwgg.", ".wBBgg.", ".wBBgg.", ".wwwgg.", ".wwwgg.", ".TTTtt.",
            ".wwwgg.", ".wwwgg.", ".wwwgg.", ".wwwgg.", ".TTTtt.", ".wwwgg.", ".wwwgg.", "twwwggt", "TwwwggT",
            "Tt.G.tT", "T..G..T",
        ],
        ink,
    )
    .outline(INK)
}

fn person(frame: i32, tool: i32) -> Canvas {
    let rows: [&str; 6] = match (frame, tool) {
        (0, 0) => [".N..", ".s..", "TTT.", ".T..", ".n..", "n.n."],
        (_, 0) => [".N..", ".s..", "TTT.", ".T..", ".n..", ".n.."],
        (0, _) => [".l.g", ".s.n", "TTTn", ".T.n", ".n..", "n.n."],
        _ => [".l..", ".s.g", "TTTn", ".T.n", ".n.n", ".n.."],
    };
    Canvas::text(&rows, ink)
}

fn soldier(era: usize, frame: i32) -> Canvas {
    let legs = if frame == 0 { "k.k." } else { ".k.." };
    match era {
        0 => Canvas::text(&["...g", ".N.n", ".s.n", "TTTn", "tT.n", ".n.n", legs], ink),
        1 => Canvas::text(&["....g", ".gg.n", ".sg.n", "TTTsn", "TTg.n", ".Tg.n", &format!("{legs}n")], ink),
        _ => Canvas::text(&["..GGG.....", "..GTTGGGGG", ".GGGGGG...", "GTTTTTTG..", "kgkgkgkgk.", ".kkkkkkk.."], ink),
    }
}

fn wagon(k: usize) -> Canvas {
    match k {
        0 => {
            Canvas::text(&["...ll......", "..lTTl..nn.", ".nlTTlnnnk.", ".nnnnnnn...", ".n..n.n.n.."], ink).outline(INK)
        }
        1 => Canvas::text(
            &["..wwww......", ".wwwwww.....", ".wTTTTw.nn..", ".nnnnnnnnnk.", ".kNk.kNnnn..", "..k...k.n.n."],
            ink,
        )
        .outline(INK),
        _ => {
            Canvas::text(&["TTTTTT.ggg.", "TTTTTT.gbbg", "ttttttggggg", "GGGGGGGGGGG", ".kk....kk.."], ink).outline(INK)
        }
    }
}

fn boat(k: usize) -> Canvas {
    match k {
        0 => Canvas::text(
            &["....n....", "...TnT...", "..TTnTT..", ".TTTnTTT.", "....n....", "nnnnnnnnn", ".NNNNNNN."],
            ink,
        )
        .outline(INK),
        1 => Canvas::text(
            &[
                "....n...n...",
                "..TTnTTTnT..",
                ".TTTnTTTnTT.",
                ".TTTnTTTnTT.",
                "..ttnttTnt..",
                "....n...n...",
                "nnnnnnnnnnnn",
                ".nynynynynN.",
                "..NNNNNNNN..",
            ],
            ink,
        )
        .outline(INK),
        _ => Canvas::text(
            &[
                "....TT..GG...",
                "....TT..GG...",
                "..wwwwwwwww..",
                "..wbwbwbwbw..",
                "GGGGGGGGGGGGG",
                ".rrrrrrrrrrr.",
                "..NNNNNNNNN..",
            ],
            ink,
        )
        .outline(INK),
    }
}

fn flag(frame: i32) -> Canvas {
    let mut a = Canvas::new(9, 14);
    a.rect(1, 1, 1, 13, [186, 172, 150]);
    for x in 0..6 {
        let y = 1 + ((x + frame * 2) / 2) % 2;
        a.tint_rect(2 + x, y, 1, 4, if x % 2 == 0 { 255 } else { 215 });
    }
    a.outline(INK)
}

fn flame(f: usize) -> Canvas {
    let rows: [&[&str]; 3] = [
        &["...o...", "..oo...", "..oyo..", ".ooyoo.", ".oyWyo.", "..yWy.."],
        &["..o....", "..oo.o.", ".oyoo..", ".oyyoo.", ".oyWyo.", "..yWy.."],
        &["....o..", ".o.oo..", "..oyoo.", ".ooyyo.", ".oyWyo.", "..yWy.."],
    ];
    Canvas::text(rows[f], ink)
}

fn cloud(k: i32) -> Canvas {
    let mut a = Canvas::new(34, 16);
    let c = [198, 208, 224];
    for (x, y, r) in [(8.0, 10.0, 5.5), (15.0, 7.5 - k as f32, 7.0), (23.0, 8.5 + k as f32, 6.2), (28.0, 11.0, 4.6)] {
        a.ball(x, y, r, r * 0.78, c);
    }
    a.px.iter_mut().filter(|p| p[3] > 0).for_each(|p| p[3] = 190);
    a
}

/// จุดนุ่มสีขาว ทึบตรงกลางจางออกขอบ
fn soft(size: i32, power: f32) -> Canvas {
    let mut a = Canvas::new(size, size);
    let half = size as f32 / 2.0;
    for y in 0..size {
        for x in 0..size {
            let d = ((x as f32 + 0.5 - half).powi(2) + (y as f32 + 0.5 - half).powi(2)).sqrt() / half;
            let v = (1.0 - d).max(0.0).powf(power);
            a.raw(x, y, [255, 255, 255, (v * 250.0) as u8]);
        }
    }
    a
}

fn shadow() -> Canvas {
    let mut a = Canvas::new(16, 8);
    for y in 0..8 {
        for x in 0..16 {
            let (dx, dy) = ((x as f32 - 7.5) / 8.0, (y as f32 - 3.5) / 4.0);
            if dx * dx + dy * dy <= 1.0 {
                a.raw(x, y, [255, 255, 255, 255]);
            }
        }
    }
    a
}

fn meteor() -> Canvas {
    let mut a = Canvas::new(16, 16);
    a.ball(8.0, 8.0, 6.6, 6.4, [128, 92, 82]);
    for (x, y) in [(5, 6), (9, 9), (10, 5), (6, 10)] {
        a.rect(x, y, 2, 1, [82, 58, 60]);
    }
    a.outline([255, 170, 70])
}

fn bubble(k: usize) -> Canvas {
    let icon = [
        ["..B..", ".BBB.", "BBbBB", "BBBBB", ".BBB."],
        [".rrr.", "rrWrr", "rWWWr", "rrWrr", ".rrr."],
        ["GGGGG", "GTTTG", "GTTTG", ".GTG.", "..G.."],
        ["nnnnn", "nNwNn", "nwNwn", "nwwwn", "nnnnn"],
        ["..o..", "..o..", "..o..", ".....", "..o.."],
        [".ooo.", "...o.", "..oo.", ".....", "..o.."],
    ][k];
    let mut a = Canvas::new(13, 13);
    a.rect(2, 1, 9, 9, [252, 248, 236]);
    a.rect(1, 2, 11, 7, [252, 248, 236]);
    a.rect(5, 10, 3, 1, [252, 248, 236]);
    a.dot(6, 11, [252, 248, 236]);
    let i = Canvas::text(&icon, ink);
    for y in 0..5 {
        for x in 0..5 {
            if i.get(x, y)[3] > 0 {
                a.raw(4 + x, 3 + y, i.get(x, y));
            }
        }
    }
    a.outline(INK)
}

fn dragon(frame: usize) -> Canvas {
    let rows: [[&str; 18]; 2] = [
        [
            "",
            "",
            ".........R.....R",
            ".........RR...RR",
            "........RoR..RoR",
            "........RoRR.RoRR......rr",
            "........RooR.RooR.....rrrr",
            "........RooRRRooR.....ryrrr",
            ".........RooRRooR....rrrrrrr",
            ".........RoorRRorr..rrr.wrr",
            ".r.......rrrrrrrrrrrrr",
            ".rr.....rrrrrrrrrrrrr",
            "..rr..rrrrrroooooorr",
            "...rrrrrrr.oooooorr",
            "....rrrr...rr..rr",
            "...........rk..rk",
            "",
            "............................",
        ],
        [
            "",
            "",
            "",
            "",
            "",
            ".......................rr",
            "......................rrrr",
            "......................ryrrr",
            ".....................rrrrrrr",
            "....................rrr.wrr",
            ".r.......rrrrrrrrrrrrr",
            ".rr.....rRRrrrRRrrrrr",
            "..rr..rrRooRroRooRrr",
            "...rrrrRooR.ooRooR",
            "....rrrRooR..RooR",
            ".......RoR...RoR",
            ".......RR....RR",
            "............................",
        ],
    ];
    Canvas::text(&rows[frame], ink).outline(INK)
}

fn wolf(frame: usize) -> Canvas {
    let rows: [[&str; 6]; 2] = [
        [".........G.G", "G........GGGG", ".GggggggGGkGG", "..gGGGGGGGGGk", "..GG....GG...", ".G..G..G..G.."],
        [".........G.G", ".........GGGG", "GGggggggGGkGG", "..gGGGGGGGGGk", "..GG....GG...", "...GG...GG..."],
    ];
    Canvas::text(&rows[frame], ink).outline(INK)
}

/// หนวดโค้งเรียวขึ้นไป มีปุ่มดูดด้านใน
fn vine(frame: usize) -> Canvas {
    let mut a = Canvas::new(34, 44);
    let lean = [-1.0, 0.0, 1.0][frame];
    for step in 0..110 {
        let t = step as f32 / 110.0;
        let x = 16.0 + (t * 4.4 + lean * 0.5).sin() * 9.0 * t + lean * 3.0 * t;
        let y = 42.0 - t * 38.0 + (t - 0.8).max(0.0) * 24.0;
        let r = 5.2 * (1.0 - t).powf(0.8) + 1.0;
        a.ball(x, y, r, r, [142, 78, 154]);
    }
    for step in (6..100).step_by(9) {
        let t = step as f32 / 110.0;
        let x = 16.0 + (t * 4.4 + lean * 0.5).sin() * 9.0 * t + lean * 3.0 * t - 2.6 * (1.0 - t);
        let y = 42.0 - t * 38.0 + (t - 0.8).max(0.0) * 24.0;
        a.rect(x as i32, y as i32, 2, 1, [236, 184, 206]);
    }
    a.outline(INK)
}

fn saucer() -> Canvas {
    let mut a = Canvas::new(30, 15);
    a.ball(15.0, 5.6, 6.0, 5.0, [138, 226, 214]);
    a.dot(13, 3, [255, 255, 255]);
    a.dot(12, 4, [255, 255, 255]);
    a.rect(14, 5, 3, 3, [88, 160, 96]);
    a.dot(14, 6, INK);
    a.dot(16, 6, INK);
    a.ball(15.0, 9.6, 13.4, 3.6, [174, 178, 192]);
    for (k, x) in (4..27).step_by(4).enumerate() {
        a.rect(x, 10, 2, 1, if k % 2 == 0 { [250, 214, 90] } else { [240, 96, 84] });
    }
    a.outline(INK)
}

fn whale() -> Canvas {
    Canvas::text(
        &[
            ".....BBBBBB........",
            "...BBBBBBBBBB....B.B",
            "..BBBBBBBBBBBBB..BBB",
            ".BBkBBBBBBBBBBBBBBB",
            ".bbbbbbBBBBBBBBBB",
            "...wbwbwbbb",
        ],
        ink,
    )
}

fn statue(kind: usize) -> Canvas {
    let (stone, base): (Rgb, Rgb) = [([246, 214, 120], [206, 196, 180]), ([92, 84, 100], [70, 62, 74])][kind];
    let mut a = Canvas::new(13, 25);
    a.rect(1, 21, 11, 3, base);
    a.rect(2, 20, 9, 1, shade(base, 1.2));
    for y in 9..20 {
        let half = 1 + (y - 8) / 4;
        for x in -half..=half {
            a.dot(6 + x, y, shade(stone, if x < 0 { 1.12 } else { 0.8 }));
        }
    }
    a.ball(6.5, 6.6, 2.4, 2.6, stone);
    if kind == 0 {
        // แขนกางรับ และรัศมีเหนือหัว
        a.rect(2, 11, 3, 1, stone);
        a.rect(8, 11, 3, 1, shade(stone, 0.85));
        a.dot(2, 10, stone);
        a.dot(10, 10, stone);
        a.rect(4, 2, 5, 1, [255, 244, 190]);
    } else {
        // แขนชูสายฟ้า และเขา
        a.rect(9, 8, 1, 4, stone);
        a.rect(9, 3, 1, 5, [250, 214, 90]);
        a.dot(10, 5, [250, 214, 90]);
        a.dot(8, 6, [250, 214, 90]);
        a.dot(4, 3, stone);
        a.dot(8, 3, stone);
        a.dot(5, 6, [255, 80, 60]);
        a.dot(7, 6, [255, 80, 60]);
    }
    a.outline(INK)
}

fn hand() -> Canvas {
    // นิ้วโป้งกับนิ้วชี้หนีบลงมาจากแขนเสื้อขลิบทอง นิ้วที่เหลืองออยู่ด้านหลัง
    Canvas::text(
        &[
            "....yyyyyyyyy...",
            "....yoyoyoyoy...",
            "....yyyyyyyyy...",
            ".....wwwwwww....",
            "....WWwwwwwww...",
            "...WWwwwwwwwww..",
            "..WWwwwwwwwwwww.",
            ".WWwwWwwwgwwgwww",
            ".Www.WwwwgwwgwwG",
            ".Www.WwwgwwgwwwG",
            ".Www.WwwgwwgwwG.",
            ".Www.WwwgGGgGG..",
            "..Ww.WwwG.......",
            "..Www.WwG.......",
            "...Ww.WwG.......",
            "...WwwWwG.......",
            "....wwwG........",
        ],
        ink,
    )
    .outline(INK)
}
